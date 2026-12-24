use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use regex::Regex;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

const STAGES: [&str; 6] = [
    "spec",
    "ui-design",
    "technical-design",
    "test-design",
    "implement",
    "verify",
];
const FILES: [&str; 4] = [
    "spec.md",
    "ui-design.md",
    "technical-design.md",
    "test-cases.md",
];

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("internal regex")
}
fn is_id(s: &str) -> bool {
    re(r"^[a-z0-9]+(?:-[a-z0-9]+)*$").is_match(s)
}
fn full_hash(s: &str) -> bool {
    re(r"^[0-9a-f]{64}$").is_match(s)
}
fn revision(s: &str) -> bool {
    re(r"^[0-9a-f]{40}(?:[0-9a-f]{24})?$").is_match(s)
}
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn body(text: &str) -> String {
    let stripped = re(r"(?m)^Status:[ \t]*[^\r\n]+").replacen(text, 1, "");
    re(r"(?m)^#{1,6}[ \t]+History[ \t]*$")
        .split(&stripped)
        .next()
        .unwrap_or("")
        .to_string()
}
fn fingerprint(text: &str) -> String {
    sha(body(text).as_bytes())
}
fn read_json(path: &Path) -> Result<Value> {
    let value: Value = serde_json::from_str(&fs::read_to_string(path)?)
        .with_context(|| format!("invalid JSON in {}", path.display()))?;
    if !value.is_object() {
        bail!("{}: expected JSON object", path.display());
    }
    Ok(value)
}
fn approved(text: &str) -> Option<String> {
    let status = re(r"(?m)^Status:[ \t]*([^\r\n]+)");
    let rows: Vec<_> = status.captures_iter(text).collect();
    if rows.len() != 1 {
        return Some("expected exactly one Status line".into());
    }
    let parts: Vec<_> = rows[0][1].split('·').map(str::trim).collect();
    if parts[0] != "approved" {
        return Some(format!("{} (approval required)", parts[0]));
    }
    if parts.len() != 4
        || parts[1].is_empty()
        || !re(r"^\d{4}-\d\d-\d\dT\d\d:\d\d(?::\d\d)?Z$").is_match(parts[2])
    {
        return Some("approval requires reviewer, UTC timestamp and hash".into());
    }
    let pattern = re(r"^sha256:([0-9a-f]{8,64})$");
    let Some(hit) = pattern.captures(parts[3]) else {
        return Some("invalid approval hash (8–64 hex characters)".into());
    };
    let b = body(text);
    let candidates = [b.clone(), b.trim().to_string(), format!("{}\n", b.trim())];
    if candidates
        .iter()
        .any(|c| sha(c.as_bytes()).starts_with(&hit[1]))
    {
        None
    } else {
        Some("stale approval hash".into())
    }
}
fn declared_inputs(text: &str) -> Result<BTreeMap<String, String>> {
    let pattern = re(r"(?m)^Inputs:[ \t]*([^\r\n]*)$");
    let rows: Vec<_> = pattern.captures_iter(text).collect();
    if rows.len() > 1 {
        bail!("duplicate Inputs lines");
    }
    let mut result = BTreeMap::new();
    if let Some(row) = rows.first() {
        for entry in row[1].split(',') {
            let (key, digest) = entry
                .trim()
                .split_once('@')
                .context("Inputs require artifact@full-sha256")?;
            if key.is_empty()
                || !full_hash(digest)
                || result.insert(key.into(), digest.into()).is_some()
            {
                bail!("Inputs must contain unique artifact@full-sha256 entries");
            }
        }
    }
    Ok(result)
}
#[derive(Debug)]
struct Meta {
    initiative: Option<String>,
    deps: Vec<String>,
}
struct Project {
    root: PathBuf,
}
impl Project {
    fn specs(&self) -> PathBuf {
        self.root.join("docs/specs")
    }
    fn features(&self) -> Result<Vec<String>> {
        if !self.specs().is_dir() {
            return Ok(Vec::new());
        }
        let mut names = Vec::new();
        for entry in fs::read_dir(self.specs())? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                if let Some(name) = entry.file_name().to_str().filter(|n| is_id(n)) {
                    names.push(name.to_owned());
                }
            }
        }
        names.sort();
        Ok(names)
    }
    fn folder(&self, name: &str) -> Result<PathBuf> {
        if !is_id(name) {
            bail!("feature must be a kebab-case identifier");
        }
        let dir = self.specs().join(name);
        if !dir.is_dir() || dir.is_symlink() || !dir.canonicalize()?.starts_with(&self.root) {
            bail!("unknown feature: {name}");
        }
        Ok(dir)
    }
    fn meta(&self, feature: &str) -> Result<Meta> {
        let path = self.folder(feature)?.join("feature.json");
        if !path.exists() {
            return Ok(Meta {
                initiative: None,
                deps: vec![],
            });
        }
        let data = read_json(&path)?;
        let initiative = match data.get("initiative") {
            Some(value) => Some(
                value
                    .as_str()
                    .filter(|n| is_id(n))
                    .context("initiative must be a kebab-case identifier")?
                    .to_owned(),
            ),
            None => None,
        };
        let mut deps = Vec::new();
        if let Some(value) = data.get("depends_on") {
            for item in value
                .as_array()
                .context("depends_on must be an array of unique feature IDs")?
            {
                let name = item
                    .as_str()
                    .filter(|n| is_id(n))
                    .context("invalid dependency ID")?
                    .to_owned();
                if deps.contains(&name) {
                    bail!("duplicate dependency: {name}");
                }
                deps.push(name);
            }
        }
        Ok(Meta { initiative, deps })
    }
    fn artifact(&self, feature: &str, filename: &str) -> Result<Option<String>> {
        let path = self.folder(feature)?.join(filename);
        if !path.is_file() || path.is_symlink() {
            return Ok(None);
        }
        Ok(Some(fs::read_to_string(path)?))
    }
    fn has_ui(&self, feature: &str) -> Result<bool> {
        if self.artifact(feature, "ui-design.md")?.is_some() {
            return Ok(true);
        }
        let spec = self.artifact(feature, "spec.md")?.unwrap_or_default();
        if re(r"(?mi)^\|\s*(?:desktop|mobile)\s*\|\s*yes\s*\|").is_match(&spec) {
            return Ok(true);
        }
        let pat = re(r"(?m)^Targets:[ \t]*(.+)$");
        let units = pat.captures(&spec);
        let ui = re(r"(?i)(^|[-_])(?:frontend|client|web|mobile|app)([-_]|$)");
        Ok(units
            .map(|c| {
                c[1].split(',').any(|p| {
                    ui.is_match(
                        p.trim()
                            .trim_matches('`')
                            .trim_end_matches('/')
                            .rsplit('/')
                            .next()
                            .unwrap_or(""),
                    )
                })
            })
            .unwrap_or(false))
    }
    fn required(&self, feature: &str, stage: &str) -> Result<Vec<&'static str>> {
        let index = STAGES
            .iter()
            .position(|s| *s == stage)
            .context("unknown stage")?;
        let ui = self.has_ui(feature)?;
        Ok(FILES
            .iter()
            .take(index)
            .copied()
            .filter(|f| ui || *f != "ui-design.md")
            .collect())
    }
    fn validate(&self, feature: &str, stage: &str, stack: &mut Vec<String>) -> Result<Vec<String>> {
        if stack.iter().any(|s| s == feature) {
            let mut cycle = stack.clone();
            cycle.push(feature.into());
            return Ok(vec![format!("dependency cycle: {}", cycle.join(" -> "))]);
        }
        self.folder(feature)?;
        let meta = self.meta(feature)?;
        if stage == "spec" {
            return Ok(vec![]);
        }
        let mut errors = Vec::new();
        let mut expected = BTreeMap::new();
        stack.push(feature.into());
        for dep in meta.deps {
            match self.validate(&dep, "ui-design", stack) {
                Ok(items) => {
                    errors.extend(items);
                    if let Some(text) = self.artifact(&dep, "spec.md")? {
                        expected.insert(format!("{dep}/spec.md"), fingerprint(&text));
                    }
                }
                Err(e) => errors.push(e.to_string()),
            }
        }
        stack.pop();
        for filename in self.required(feature, stage)? {
            let label = format!("{feature}/{filename}");
            let Some(text) = self.artifact(feature, filename)? else {
                errors.push(format!("{label}: missing required artifact"));
                continue;
            };
            if filename == "spec.md" {
                if !re(r"(?m)^Targets:[ \t]*\S").is_match(&text) {
                    errors.push(format!(
                        "{label}: missing Targets; cannot determine applicable UI gate"
                    ));
                }
                if self.has_ui(feature)? && !re(r"(?m)^#{1,6}[ \t]+Surfaces[ \t]*$").is_match(&text)
                {
                    errors.push(format!("{label}: missing Surfaces for UI feature"));
                }
            }
            if let Some(reason) = approved(&text) {
                errors.push(format!("{label}: {reason}"));
            }
            match declared_inputs(&text) {
                Ok(inputs) => {
                    for (k, v) in &expected {
                        if inputs.get(k) != Some(v) {
                            errors.push(format!("{label}: missing or stale input {k}"));
                        }
                    }
                    for k in inputs.keys() {
                        if !expected.contains_key(k) {
                            errors.push(format!("{label}: undeclared input {k}"));
                        }
                    }
                }
                Err(e) => errors.push(format!("{label}: {e}")),
            }
            expected.insert(filename.into(), fingerprint(&text));
            if filename == "test-cases.md" {
                if let Err(e) = self.case_ids(feature) {
                    errors.push(format!("{label}: {e}"));
                }
            }
        }
        let mut seen = BTreeSet::new();
        errors.retain(|e| seen.insert(e.clone()));
        Ok(errors)
    }
    fn case_ids(&self, feature: &str) -> Result<BTreeSet<String>> {
        let text = self.artifact(feature, "test-cases.md")?.unwrap_or_default();
        let hist = re(r"(?m)^#{1,6}[ \t]+History[ \t]*$");
        let text = hist.split(&text).next().unwrap_or("");
        let pattern = re(r"(?m)^#{2,6}[ \t]+(TC-[a-z0-9]+(?:-[a-z0-9]+)*-\d{3})(?:[ \t]|$)");
        let matches: Vec<_> = pattern.captures_iter(text).collect();
        if matches.is_empty() {
            bail!("test-cases.md must contain unique TC headings");
        }
        let mut ids = BTreeSet::new();
        for (i, m) in matches.iter().enumerate() {
            let id = &m[1];
            if !id.starts_with(&format!("TC-{feature}-")) {
                bail!("case ID must match feature");
            }
            if !ids.insert(id.to_owned()) {
                bail!("test-cases.md must contain unique TC headings");
            }
            let start = m.get(0).unwrap().end();
            let end = matches
                .get(i + 1)
                .map(|m| m.get(0).unwrap().start())
                .unwrap_or(text.len());
            let status_re = re(r"(?m)^[-*][ \t]+\*\*Status:\*\*[ \t]+(\w+)[ \t]*$");
            let statuses: Vec<_> = status_re.captures_iter(&text[start..end]).collect();
            if statuses.len() != 1 || &statuses[0][1] != "approved" {
                bail!("{id} must carry exactly one approved per-case Status");
            }
        }
        Ok(ids)
    }
    fn evidence(&self, feature: &str, path: &Path, candidate: &str) -> Result<Vec<String>> {
        let mut errors = self.validate(feature, "verify", &mut vec![])?;
        if !revision(candidate) {
            errors.push("candidate revision must be a full Git commit hash".into());
        }
        let check = (|| -> Result<()> {
            let data = read_json(path)?;
            let ids = self.case_ids(feature)?;
            if data["feature"].as_str() != Some(feature) {
                errors.push("evidence feature mismatch".into());
            }
            if data["revision"].as_str() != Some(candidate) {
                errors.push("candidate revision mismatch".into());
            }
            let expected =
                fingerprint(&self.artifact(feature, "test-cases.md")?.unwrap_or_default());
            if data["test_cases_sha256"].as_str() != Some(expected.as_str()) {
                errors.push("approved test case revision mismatch".into());
            }
            if data["run_url"]
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .is_none()
            {
                errors.push("missing external run reference".into());
            }
            let rows = data["results"]
                .as_array()
                .context("results must be a list")?;
            let mut seen = BTreeSet::new();
            for row in rows {
                let id = row["id"].as_str().context("result requires a case ID")?;
                if !seen.insert(id.to_owned()) {
                    errors.push(format!("duplicate case {id}"));
                }
                if row["status"].as_str() != Some("passed") {
                    errors.push(format!(
                        "{id}: {}",
                        row["status"].as_str().unwrap_or("missing status")
                    ));
                }
            }
            errors.extend(
                ids.difference(&seen)
                    .map(|id| format!("missing result {id}")),
            );
            errors.extend(
                seen.difference(&ids)
                    .map(|id| format!("unexpected result {id}")),
            );
            Ok(())
        })();
        if let Err(e) = check {
            errors.push(e.to_string());
        }
        Ok(errors)
    }
    fn status(&self, feature: &str, results: Option<&Path>, candidate: Option<&str>) -> Value {
        match self.status_inner(feature, results, candidate) {
            Ok(row) => row,
            Err(e) => {
                json!({"feature":feature,"initiative":null,"depends_on":[],"stage":"blocked","blockers":[e.to_string()]})
            }
        }
    }
    fn status_inner(
        &self,
        feature: &str,
        results: Option<&Path>,
        candidate: Option<&str>,
    ) -> Result<Value> {
        let meta = self.meta(feature)?;
        let mut stage = "verify";
        let mut blockers = vec![];
        for next in &STAGES[1..] {
            let errors = self.validate(feature, next, &mut vec![])?;
            if !errors.is_empty() {
                stage = next;
                blockers = errors;
                break;
            }
        }
        if blockers.is_empty() {
            if self
                .folder(feature)?
                .join("reports/implementation.md")
                .is_file()
            {
                blockers.push("independent candidate-bound verification required".into());
            } else {
                stage = "implement";
            }
        }
        let mut approvals = BTreeMap::new();
        for f in self.required(feature, "verify")? {
            let state = self
                .artifact(feature, f)?
                .map(|t| approved(&t).unwrap_or_else(|| "approved".into()))
                .unwrap_or_else(|| "missing".into());
            approvals.insert(f, state);
        }
        let total = self.case_ids(feature).map(|s| s.len()).unwrap_or(0);
        let mut proof = json!({"state":"not verified","passed":0,"total":total});
        if let (Some(dir), Some(rev)) = (results, candidate) {
            let path = dir.join(format!("{feature}.json"));
            if path.is_file() {
                let errors = self.evidence(feature, &path, rev)?;
                if errors.is_empty() {
                    stage = "archive";
                    blockers.clear();
                    proof = json!({"state":"passed","passed":total,"total":total,"revision":rev,"blockers":[]});
                } else {
                    proof = json!({"state":"blocked","passed":0,"total":total,"revision":rev,"blockers":errors});
                }
            }
        }
        Ok(
            json!({"feature":feature,"initiative":meta.initiative,"depends_on":meta.deps,"stage":stage,"blockers":blockers,"approvals":approvals,"verification":proof}),
        )
    }
    fn archive(&self, initiative: &str, results: &Path, candidate: &str) -> Result<Vec<String>> {
        if !is_id(initiative) {
            bail!("initiative must be a kebab-case identifier");
        }
        let parent = self.root.join("docs/changes/archive");
        let dest = parent.join(initiative);
        if dest.exists() || dest.is_symlink() {
            bail!("archive already exists: {initiative}");
        }
        let mut members = Vec::new();
        for name in self.features()? {
            if self.meta(&name)?.initiative.as_deref() == Some(initiative) {
                members.push(name);
            }
        }
        if members.is_empty() {
            bail!("unknown initiative: {initiative}");
        }
        let mut errors = Vec::new();
        for name in &members {
            errors.extend(
                self.evidence(name, &results.join(format!("{name}.json")), candidate)?
                    .into_iter()
                    .map(|e| format!("{name}: {e}")),
            );
        }
        if !errors.is_empty() {
            return Ok(errors);
        }
        fs::create_dir_all(&parent)?;
        let tmp = tempfile::Builder::new()
            .prefix(".archive-")
            .tempdir_in(&parent)?;
        let snapshot = tmp.path().join(initiative);
        fs::create_dir(&snapshot)?;
        let mut entries = BTreeMap::new();
        for name in members {
            let src = self.folder(&name)?;
            let target = snapshot.join(&name);
            fs::create_dir(&target)?;
            let mut files = BTreeMap::new();
            for filename in FILES.into_iter().chain([
                "tech-debt.md",
                "feature.json",
                "reports/implementation.md",
                "reports/test-handover.md",
                "reports/verification.md",
            ]) {
                let path = src.join(filename);
                if path.is_file()
                    && !path.is_symlink()
                    && path.canonicalize()?.starts_with(src.canonicalize()?)
                {
                    let output = target.join(filename);
                    fs::create_dir_all(output.parent().unwrap())?;
                    fs::copy(&path, &output)?;
                    files.insert(filename, sha(&fs::read(output)?));
                }
            }
            let proof = read_json(&results.join(format!("{name}.json")))?;
            entries.insert(name,json!({"files":files,"run_url":proof["run_url"],"test_cases_sha256":proof["test_cases_sha256"]}));
        }
        fs::write(
            snapshot.join("manifest.json"),
            serde_json::to_string_pretty(
                &json!({"initiative":initiative,"revision":candidate,"features":entries}),
            )? + "\n",
        )?;
        fs::rename(&snapshot, &dest)?;
        Ok(vec![])
    }
}

fn install(project: &Project) -> Result<()> {
    fs::create_dir_all(project.specs())?;
    fs::create_dir_all(project.root.join("docs/changes"))?;
    let runtime = project.root.join(".dxp/tooling");
    macro_rules! copy_embedded {
        ($base:expr, $($file:literal),+ $(,)?) => {
            $(write_new(&$base.join($file), include_bytes!(concat!("../", $file)))?;)+
        };
    }
    copy_embedded!(
        runtime,
        "agents.md",
        "repo-layout.md",
        "spec-template.md",
        "design-ui-template.md",
        "design-technical-template.md",
        "test-cases-template.md",
        "sdd-verify.py",
        "references/workflow.md",
        "references/governance.md",
        "references/explore.md",
        "references/spec.md",
        "references/ui-design.md",
        "references/technical-design.md",
        "references/test-design.md",
        "references/implement.md",
        "references/verify.md"
    );
    let skill_dir = project.root.join(".agents");
    copy_embedded!(
        skill_dir,
        "skills/dxp-explore/SKILL.md",
        "skills/dxp-spec/SKILL.md",
        "skills/dxp-ui-design/SKILL.md",
        "skills/dxp-technical-design/SKILL.md",
        "skills/dxp-test-design/SKILL.md",
        "skills/dxp-implement/SKILL.md",
        "skills/dxp-verify/SKILL.md"
    );
    println!("DXP initialized. Run dxp-spec status");
    Ok(())
}
fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::create_dir_all(path.parent().context("missing parent path")?)?;
    let mut options = fs::OpenOptions::new();
    match options.write(true).create_new(true).open(path) {
        Ok(mut file) => file.write_all(bytes)?,
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e.into()),
    }
    Ok(())
}
#[derive(Parser)]
#[command(name = "dxp-spec", version, about = "DXP Way governed SDD workflow")]
struct Cli {
    #[arg(long, default_value = ".", global = true)]
    root: PathBuf,
    #[command(subcommand)]
    command: Action,
}
#[derive(clap::Args)]
struct DisplayArgs {
    feature: Option<String>,
    #[arg(long)]
    json: bool,
    #[arg(long, requires = "results_dir")]
    revision: Option<String>,
    #[arg(long, requires = "revision")]
    results_dir: Option<PathBuf>,
}
#[derive(Subcommand)]
enum Action {
    Init,
    List(DisplayArgs),
    Status(DisplayArgs),
    View(DisplayArgs),
    Fingerprint {
        path: PathBuf,
    },
    Validate {
        feature: String,
        #[arg(long, value_parser=clap::builder::PossibleValuesParser::new(STAGES))]
        stage: String,
    },
    Verify {
        feature: String,
        #[arg(long)]
        revision: String,
        #[arg(long, conflicts_with = "runner", required_unless_present = "runner")]
        results: Option<PathBuf>,
        #[arg(long, num_args=1.., allow_hyphen_values=true)]
        runner: Vec<String>,
    },
    Archive {
        initiative: String,
        #[arg(long)]
        revision: String,
        #[arg(long)]
        results_dir: PathBuf,
    },
}
fn report(errors: Vec<String>) -> ExitCode {
    if errors.is_empty() {
        println!("OK");
        ExitCode::SUCCESS
    } else {
        for e in errors {
            println!("BLOCK: {e}");
        }
        ExitCode::from(2)
    }
}
fn display(project: &Project, args: DisplayArgs, interactive: bool, compact: bool) -> Result<()> {
    let names = if let Some(f) = &args.feature {
        vec![f.clone()]
    } else {
        project.features()?
    };
    let rows: Vec<Value> = names
        .iter()
        .map(|n| project.status(n, args.results_dir.as_deref(), args.revision.as_deref()))
        .collect();
    if args.json {
        println!("{}", serde_json::to_string_pretty(&rows)?);
        return Ok(());
    }
    println!(
        "{:24} {:20} {:20} BLOCKERS",
        "FEATURE", "INITIATIVE", "NEXT GATE"
    );
    for row in rows {
        let blockers = row["blockers"].as_array().map(|a| a.len()).unwrap_or(0);
        println!(
            "{:24} {:20} {:20} {}",
            row["feature"].as_str().unwrap_or("?"),
            row["initiative"].as_str().unwrap_or("-"),
            row["stage"].as_str().unwrap_or("?"),
            blockers
        );
        if !compact {
            if let Some(errors) = row["blockers"].as_array() {
                for e in errors {
                    println!("  - {}", e.as_str().unwrap_or("?"));
                }
            }
            if let Some(approvals) = row["approvals"].as_object() {
                for (f, state) in approvals {
                    println!("  {f}: {}", state.as_str().unwrap_or("?"));
                }
            }
            if let Some(proof) = row["verification"].as_object() {
                println!(
                    "  verification: {} ({}/{})",
                    proof["state"].as_str().unwrap_or("?"),
                    proof["passed"],
                    proof["total"]
                );
            }
        }
    }
    if interactive && args.feature.is_none() && io::stdin().is_terminal() {
        loop {
            print!("Feature ID for detail (enter to quit): ");
            io::stdout().flush()?;
            let mut input = String::new();
            if io::stdin().read_line(&mut input)? == 0 || input.trim().is_empty() {
                break;
            }
            println!(
                "{}",
                serde_json::to_string_pretty(&project.status(
                    input.trim(),
                    args.results_dir.as_deref(),
                    args.revision.as_deref()
                ))?
            );
        }
    }
    Ok(())
}
fn execute(cli: Cli) -> Result<ExitCode> {
    let project = Project {
        root: cli
            .root
            .canonicalize()
            .context("project root does not exist")?,
    };
    match cli.command {
        Action::Init => install(&project)?,
        Action::List(args) => display(&project, args, false, true)?,
        Action::Status(args) => display(&project, args, false, false)?,
        Action::View(args) => display(&project, args, true, false)?,
        Action::Fingerprint { path } => println!("{}", fingerprint(&fs::read_to_string(path)?)),
        Action::Validate { feature, stage } => {
            return Ok(report(project.validate(&feature, &stage, &mut vec![])?))
        }
        Action::Verify {
            feature,
            revision: candidate,
            results,
            runner,
        } => {
            if let Some(path) = results {
                return Ok(report(project.evidence(&feature, &path, &candidate)?));
            }
            let gates = project.validate(&feature, "verify", &mut vec![])?;
            if !gates.is_empty() {
                return Ok(report(gates));
            }
            if !revision(&candidate) || runner.is_empty() {
                return Ok(report(vec![
                    "full candidate revision and nonempty runner required".into(),
                ]));
            }
            let tmp = tempfile::tempdir()?;
            let path = tmp.path().join("results.json");
            let cases = project
                .artifact(&feature, "test-cases.md")?
                .context("missing tests")?;
            let status = Command::new(&runner[0])
                .args(&runner[1..])
                .current_dir(&project.root)
                .env("DXP_FEATURE", &feature)
                .env("DXP_REVISION", &candidate)
                .env("DXP_CASES_SHA256", fingerprint(&cases))
                .env("DXP_RESULT_PATH", &path)
                .status()
                .context("external runner could not start")?;
            if !status.success() {
                return Ok(report(vec![format!("external runner exited {status}")]));
            }
            return Ok(report(project.evidence(&feature, &path, &candidate)?));
        }
        Action::Archive {
            initiative,
            revision,
            results_dir,
        } => {
            return Ok(report(project.archive(
                &initiative,
                &results_dir,
                &revision,
            )?));
        }
    }
    Ok(ExitCode::SUCCESS)
}
fn main() -> ExitCode {
    match execute(Cli::parse()) {
        Ok(code) => code,
        Err(e) => {
            println!("BLOCK: {e:#}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprint_excludes_status_and_history_but_not_behavior() {
        let first = "Status: draft\n# Behavior\n## History\nOne";
        let second = "Status: approved · owner · 2026-12-24T11:00Z · sha256:deadbeef\n# Behavior\n## History\nTwo";
        assert_eq!(fingerprint(first), fingerprint(second));
        assert_ne!(
            fingerprint(first),
            fingerprint(&first.replace("Behavior", "Other"))
        );
    }

    #[test]
    fn approval_detects_changed_body() {
        let draft = "Status: draft\n# Spec\n";
        let signed = draft.replace(
            "draft",
            &format!(
                "approved · owner · 2026-12-24T11:00Z · sha256:{}",
                fingerprint(draft)
            ),
        );
        assert_eq!(approved(&signed), None);
        assert_eq!(
            approved(&signed.replace("# Spec", "# Changed")),
            Some("stale approval hash".into())
        );
    }

    #[test]
    fn duplicate_inputs_are_rejected() {
        let hash = "a".repeat(64);
        assert!(declared_inputs(&format!("Inputs: spec.md@{hash}, spec.md@{hash}")).is_err());
        assert!(declared_inputs("Inputs: spec.md@bad").is_err());
        assert_eq!(
            declared_inputs(&format!("Inputs: spec.md@{hash}"))
                .unwrap()
                .get("spec.md"),
            Some(&hash)
        );
    }
}
