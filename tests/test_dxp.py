import hashlib
import json
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

CLI = Path(__file__).resolve().parents[1] / "target/debug/dxp-spec"

def digest(body):
    return hashlib.sha256(body.encode()).hexdigest()

class WorkflowTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.specs = self.root / "docs/specs"
        self.specs.mkdir(parents=True)

    def cli(self, *args):
        return subprocess.run([str(CLI), "--root", str(self.root), *args],
                              capture_output=True, text=True)

    def write(self, feature, name, body, approved=True):
        path = self.specs / feature / name
        path.parent.mkdir(parents=True, exist_ok=True)
        content = "Status: approved · Human · 2026-12-24T11:00Z · sha256:" + digest("\n" + body) if approved else "Status: draft"
        path.write_text(content + "\n" + body, encoding="utf8")
        return digest("\n" + body)

    def feature(self, name="billing", ui=False):
        a = self.write(name, "spec.md", "# Spec\nTargets: backend\n## Surfaces\n" + ("desktop" if ui else "none — backend only") + "\n")
        inputs = {"spec.md": a}
        if ui:
            inputs["ui-design.md"] = self.write(name, "ui-design.md", "Inputs: spec.md@" + a + "\n# UI\n")
        b = self.write(name, "technical-design.md", "Inputs: " + ", ".join(k+"@"+v for k,v in inputs.items()) + "\n# Design\n")
        inputs["technical-design.md"] = b
        c = self.write(name, "test-cases.md", "Inputs: " + ", ".join(k+"@"+v for k,v in inputs.items()) + "\n# Cases\n### TC-"+name+"-001 — first\n- **Status:** approved\n### TC-"+name+"-002 — second\n- **Status:** approved\n")
        return c

    def test_missing_artifact_blocks_implementation_but_not_spec_authoring(self):
        self.write("billing", "spec.md", "# Spec\nTargets: backend\n", approved=False)
        self.assertEqual(self.cli("validate", "billing", "--stage", "spec").returncode, 0)
        result = self.cli("validate", "billing", "--stage", "implement")
        self.assertEqual(result.returncode, 2, result.stderr)
        self.assertIn("draft", result.stdout)
        self.assertIn("technical-design.md", result.stdout)

    def test_approved_artifacts_pass_then_stale_input_blocks(self):
        self.feature()
        result = self.cli("validate", "billing", "--stage", "implement")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.write("billing", "spec.md", "# Changed spec\nTargets: backend\n")
        result = self.cli("validate", "billing", "--stage", "implement")
        self.assertEqual(result.returncode, 2)
        self.assertIn("stale input", result.stdout)

    def test_ui_required_when_spec_has_client(self):
        self.feature()
        self.write("billing", "spec.md", "# Spec\nTargets: frontend\n## Surfaces\ndesktop\n")
        self.assertIn("ui-design.md", self.cli("validate", "billing", "--stage", "implement").stdout)

    def test_forged_short_hash_and_absent_status_block(self):
        self.feature()
        p = self.specs / "billing/spec.md"
        t = p.read_text()
        p.write_text(re.sub(r"sha256:[0-9a-f]+", "sha256:a", t))
        self.assertIn("hash", self.cli("validate", "billing", "--stage", "implement").stdout)
        p.write_text("# no status")
        self.assertIn("Status", self.cli("validate", "billing", "--stage", "implement").stdout)

    def test_dependency_cycle_blocks_without_blocking_unrelated_feature(self):
        for name in ("billing", "checkout", "inbox"):
            self.feature(name)
        (self.specs/"billing/feature.json").write_text(json.dumps({"depends_on":["checkout"],"initiative":"payments"}))
        (self.specs/"checkout/feature.json").write_text(json.dumps({"depends_on":["billing"],"initiative":"payments"}))
        result = self.cli("validate", "billing", "--stage", "implement")
        self.assertIn("cycle", result.stdout)
        self.assertEqual(result.returncode, 2)
        self.assertEqual(self.cli("validate", "inbox", "--stage", "implement").returncode, 0)
        result = self.cli("status", "--json")
        data = json.loads(result.stdout)
        self.assertEqual(len(data), 3)
        self.assertEqual(next(x for x in data if x["feature"]=="billing")["initiative"],"payments")

    def test_evidence_requires_exact_case_set_and_candidate(self):
        case_hash = self.feature()
        evidence = self.root / "run.json"
        data = {"revision":"a"*40, "feature":"billing", "test_cases_sha256":case_hash, "run_url":"https://qa.example/run/1",
                "results":[{"id":"TC-billing-001","status":"passed"},{"id":"TC-billing-002","status":"passed"}]}
        evidence.write_text(json.dumps(data))
        args = ("verify","billing","--revision","a"*40,"--results",str(evidence))
        self.assertEqual(self.cli(*args).returncode, 0)
        for rows in (data["results"][:1], data["results"]+[{"id":"TC-billing-003","status":"passed"}],
                     [data["results"][0]]*2, [data["results"][0],{"id":"TC-billing-002","status":"skipped"}]):
            evidence.write_text(json.dumps(dict(data, results=rows)))
            self.assertEqual(self.cli(*args).returncode, 2)
        evidence.write_text(json.dumps(dict(data, revision="b"*40)))
        self.assertEqual(self.cli(*args).returncode, 2)

    def test_cli_public_command_name(self):
        version = self.cli("--version")
        self.assertEqual(version.returncode,0)
        self.assertTrue(version.stdout.startswith("dxp-spec "),version.stdout)
        self.assertIn("Usage: dxp-spec",self.cli("--help").stdout)

    def test_init_installs_skills_without_overwriting(self):
        result = self.cli("init")
        self.assertEqual(result.returncode, 0, result.stderr)
        path = self.root/".agents/skills/dxp-explore/SKILL.md"
        self.assertTrue(path.is_file())
        path.write_text("local customization")
        self.assertEqual(self.cli("init").returncode,0)
        self.assertEqual(path.read_text(),"local customization")
        for stage in ("spec","ui-design","technical-design","test-design","implement","verify"):
            self.assertTrue((self.root/".agents/skills"/("dxp-"+stage)/"SKILL.md").is_file())

    def test_draft_case_blocks_even_when_artifact_is_approved(self):
        self.feature()
        p = self.specs/"billing/test-cases.md"
        old = p.read_text()
        changed = old.split("\n",1)[1].replace("**Status:** approved","**Status:** draft",1)
        self.write("billing","test-cases.md",changed)
        result=self.cli("validate","billing","--stage","implement")
        self.assertEqual(result.returncode,2)
        self.assertIn("TC-billing-001",result.stdout)

    def test_backend_under_app_directory_does_not_invent_ui_requirement(self):
        p = self.write("billing","spec.md","# Spec\nTargets: app/backend\n## Surfaces\nno UI surface\n")
        result = self.cli("validate","billing","--stage","technical-design")
        self.assertEqual(result.returncode,0,result.stdout)

    def test_dashboard_displays_approval_states_and_candidate_evidence(self):
        case_hash = self.feature()
        results = self.root/"results"
        results.mkdir()
        (results/"billing.json").write_text(json.dumps({"feature":"billing","revision":"a"*40,"test_cases_sha256":case_hash,
            "run_url":"https://qa.example/1","results":[{"id":"TC-billing-001","status":"passed"},{"id":"TC-billing-002","status":"passed"}]}))
        r = self.cli("view","--json","--revision","a"*40,"--results-dir",str(results))
        row = json.loads(r.stdout)[0]
        self.assertEqual(row["approvals"]["spec.md"],"approved")
        self.assertEqual(row["verification"]["state"],"passed")
        self.assertEqual(row["verification"]["passed"],2)
        r = self.cli("view","--json","--revision","b"*40,"--results-dir",str(results))
        self.assertEqual(json.loads(r.stdout)[0]["verification"]["state"],"blocked")

    def test_archive_preflights_entire_initiative_and_preserves_living_specs(self):
        results = self.root / "results"
        results.mkdir()
        for name in ("billing", "checkout"):
            case_hash = self.feature(name)
            (self.specs/name/"feature.json").write_text(json.dumps({"initiative":"payments"}))
            data = {"feature":name, "revision":"a"*40,"test_cases_sha256":case_hash,"run_url":"https://qa.example/"+name,
                    "results":[{"id":"TC-"+name+"-001","status":"passed"},{"id":"TC-"+name+"-002","status":"passed"}]}
            (results/(name+".json")).write_text(json.dumps(data))
        args = ("archive","payments","--revision","a"*40,"--results-dir",str(results))
        archived = self.root/"docs/changes/archive/payments"
        original = (results/"checkout.json").read_text()
        (results/"checkout.json").write_text("{}")
        self.assertEqual(self.cli(*args).returncode, 2)
        self.assertFalse(archived.exists())
        (results/"checkout.json").write_text(original)
        self.assertEqual(self.cli(*args).returncode, 0)
        self.assertTrue((archived/"billing/spec.md").exists())
        self.assertTrue((self.specs/"billing/spec.md").exists())
        self.assertEqual(json.loads((archived/"manifest.json").read_text())["revision"],"a"*40)
        self.assertEqual(self.cli(*args).returncode, 2)

    def test_runner_results_checked_and_failure_blocks(self):
        case_hash = self.feature()
        script = self.root/"runner.py"
        data = {"feature":"billing","revision":"a"*40,"test_cases_sha256":case_hash,"run_url":"https://qa.example/1",
                "results":[{"id":"TC-billing-001","status":"passed"},{"id":"TC-billing-002","status":"passed"}]}
        script.write_text("import json,os,pathlib\npathlib.Path(os.environ['DXP_RESULT_PATH']).write_text("+repr(json.dumps(data))+")\n")
        args = ("verify","billing","--revision","a"*40,"--runner",sys.executable,str(script))
        self.assertEqual(self.cli(*args).returncode,0)
        script.write_text(script.read_text()+"raise SystemExit(1)\n")
        self.assertEqual(self.cli(*args).returncode,2)

    def test_installed_cli_can_reinitialize_and_unknown_feature_blocks(self):
        self.assertEqual(self.cli("init").returncode,0)
        r = subprocess.run([str(CLI),"--root",str(self.root),"init"],capture_output=True,text=True)
        self.assertEqual(r.returncode,0,r.stdout+r.stderr)
        self.assertEqual(self.cli("validate","not-found","--stage","implement").returncode,2)

if __name__ == "__main__":
    unittest.main()
