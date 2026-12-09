//! Whether a repository declares its checks once (backlog item checks-declared-once, research github-as-a-mirror):
//! its Makefile's `land-check` is the one list - what land's local route runs on the merged tree - and a GitHub
//! workflow kept for pull requests only calls it. A workflow step that runs anything else on a pull request is a
//! second list of checks; a step that `uses:` an action (checkout, a toolchain) is not a check and is let be.
use serde_norway::Value;
use std::path::Path;

/// One thing that keeps the checks from being declared once, said in a line.
#[derive(Debug, PartialEq, Eq)]
pub struct Finding {
    pub said: String,
}

/// The one step a pull-request workflow runs.
pub const THE_STEP: &str = "make land-check";

/// What keeps `repo`'s checks from being declared once: no land-check, a workflow that runs a second list.
pub fn check(repo: &Path) -> Vec<Finding> {
    let mut out = vec![];
    let declares = repo.join("Makefile").is_file()
        && std::process::Command::new("make")
            .args(["-n", "land-check"])
            .current_dir(repo)
            .output()
            .is_ok_and(|o| o.status.success());
    if !declares {
        out.push(Finding {
            said: "Makefile: no land-check - the checks land's local route runs are not declared"
                .into(),
        });
    }
    let dir = repo.join(".github").join("workflows");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "yml" || x == "yaml"))
        .collect();
    files.sort();
    for f in files {
        let name = format!(
            ".github/workflows/{}",
            f.file_name().unwrap_or_default().to_string_lossy()
        );
        match std::fs::read_to_string(&f).map(|t| serde_norway::from_str::<Value>(&t)) {
            Ok(Ok(v)) => out.extend(second_lists(&name, &v)),
            _ => out.push(Finding {
                said: format!("{name}: not YAML that can be read"),
            }),
        }
    }
    out
}

/// Whether the workflow runs on a pull request: `on: pull_request`, a list naming it, or a map with its key.
fn on_pull_request(v: &Value) -> bool {
    // YAML 1.1 reads a bare `on` as true; a reader of 1.2 keeps it a string
    let on = v.get("on").or_else(|| v.get(Value::Bool(true)));
    let is = |s: &str| s == "pull_request" || s == "pull_request_target";
    match on {
        Some(Value::String(s)) => is(s),
        Some(Value::Sequence(l)) => l.iter().any(|x| x.as_str().is_some_and(is)),
        Some(Value::Mapping(m)) => m.keys().any(|k| k.as_str().is_some_and(is)),
        _ => false,
    }
}

/// Each `run:` step of a pull-request workflow that is not the one step.
fn second_lists(name: &str, v: &Value) -> Vec<Finding> {
    if !on_pull_request(v) {
        return vec![];
    }
    let mut out = vec![];
    let Some(Value::Mapping(jobs)) = v.get("jobs") else {
        return out;
    };
    for (job, body) in jobs {
        let job = job.as_str().unwrap_or("?");
        let Some(Value::Sequence(steps)) = body.get("steps") else {
            continue;
        };
        for (i, step) in steps.iter().enumerate() {
            let Some(run) = step.get("run").and_then(Value::as_str) else {
                continue;
            };
            if run.trim() != THE_STEP {
                let first = run.trim().lines().next().unwrap_or("");
                out.push(Finding {
                    said: format!("{name}: job {job}, step {}, runs `{first}` on a pull request - a second list of checks; move it into land-check and run `{THE_STEP}`", i + 1),
                });
            }
        }
    }
    out
}

/// The report: each finding, then a line of the whole.
pub fn report(repo: &Path, findings: &[Finding]) -> String {
    let mut s: String = findings.iter().map(|f| format!("{}\n", f.said)).collect();
    if findings.is_empty() {
        s.push_str(&format!(
            "checks-declared: {} declares its checks once (make land-check)\n",
            repo.display()
        ));
    } else {
        s.push_str(&format!(
            "checks-declared: {} - {} to fix\n",
            repo.display(),
            findings.len()
        ));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn yaml(s: &str) -> Value {
        serde_norway::from_str(s).unwrap()
    }

    /// ideal-agent's .github/workflows/ci.yml at a766de2, cut to two jobs.
    const CI: &str = "name: ci\non:\n  push:\n    branches: [main]\n  pull_request:\njobs:\n  rust:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - run: cargo fmt --check\n  licences:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - name: Every tracked file has a licence (REUSE.toml or an SPDX line)\n        run: sh bin/check-licences.sh\n";

    #[test]
    fn a_workflow_with_its_own_steps_is_a_second_list() {
        let f = second_lists("ci.yml", &yaml(CI));
        assert_eq!(f.len(), 2, "{f:?}");
        assert!(
            f[0].said
                .starts_with("ci.yml: job rust, step 2, runs `cargo fmt --check`"),
            "{}",
            f[0].said
        );
    }

    #[test]
    fn the_shallow_workflow_only_calls_land_check() {
        let shallow = "on: [pull_request, push]\njobs:\n  check:\n    steps:\n      - uses: actions/checkout@v4\n      - run: make land-check\n";
        assert!(second_lists("ci.yml", &yaml(shallow)).is_empty());
    }

    #[test]
    fn a_workflow_not_on_pull_requests_is_not_asked() {
        let gather = "on:\n  schedule:\n    - cron: '0 * * * *'\njobs:\n  g:\n    steps:\n      - run: ./gather.sh\n";
        assert!(second_lists("gather.yml", &yaml(gather)).is_empty());
        assert!(on_pull_request(&yaml("on: pull_request\n")));
    }
}
