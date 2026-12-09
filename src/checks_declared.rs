//! Whether a repository declares its checks once (backlog item checks-declared-once, research github-as-a-mirror):
//! its Makefile's `land-check` is the one list - what land's local route runs on the merged tree - and a GitHub
//! workflow kept for pull requests only calls it. A workflow step that runs anything else on a pull request is a
//! second list of checks; a step that `uses:` an action (checkout, a toolchain) is not a check and is let be.
//! A step `make T ...` whose every target is land-check or one of its prerequisites (as make itself reads the
//! Makefile, transitively) runs a part of the one list, not a second one: a repository whose required checks are
//! separate jobs keeps them (backlog item checks-declared-prereqs; argenv's four jobs, its MSRV one on another
//! toolchain).
use serde_norway::Value;
use std::collections::BTreeSet;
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
    let parts = prerequisites(repo);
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
            Ok(Ok(v)) => out.extend(second_lists(&name, &v, &parts)),
            _ => out.push(Finding {
                said: format!("{name}: not YAML that can be read"),
            }),
        }
    }
    out
}

/// land-check and every target it needs, transitively, as make reads `repo`'s Makefile (its database, `make -pnqr`,
/// which runs no recipe - though make still remakes a makefile the Makefile includes and has a rule for, as
/// `make -n land-check` does); land-check alone when make cannot say.
pub fn prerequisites(repo: &Path) -> BTreeSet<String> {
    let db = std::process::Command::new("make")
        .args(["-pnqr", "land-check"])
        .env("LC_ALL", "C")
        .current_dir(repo)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    prerequisites_in(&db, "land-check")
}

/// `goal` and what it needs, transitively, read from the "# Files" section of make's database: each rule a line
/// `target: prerequisites` (order-only ones after `|` too), a target-specific variable (`t: V := x`) skipped.
fn prerequisites_in(db: &str, goal: &str) -> BTreeSet<String> {
    let files = db
        .strip_prefix("# Files\n")
        .or_else(|| db.split_once("\n# Files\n").map(|(_, rest)| rest))
        .unwrap_or("")
        .split("\n# files hash")
        .next()
        .unwrap_or("");
    let mut needs: std::collections::BTreeMap<&str, Vec<&str>> = Default::default();
    for line in files.lines() {
        if line.starts_with(['#', '\t', ' ']) {
            continue;
        }
        let Some((target, rest)) = line.split_once(':') else {
            continue;
        };
        let rest = rest.strip_prefix(':').unwrap_or(rest);
        if rest.contains('=') {
            continue;
        }
        needs
            .entry(target.trim())
            .or_default()
            .extend(rest.split_whitespace().filter(|p| *p != "|"));
    }
    let mut seen = BTreeSet::new();
    let mut todo = vec![goal];
    while let Some(t) = todo.pop() {
        if seen.insert(t.to_string()) {
            todo.extend(needs.get(t).into_iter().flatten());
        }
    }
    seen
}

/// Whether a run step is `make TARGET...` with every target among `parts`.
fn runs_a_part(run: &str, parts: &BTreeSet<String>) -> bool {
    let mut words = run.split_whitespace();
    if words.next() != Some("make") || run.trim().contains('\n') {
        return false;
    }
    let targets: Vec<&str> = words.collect();
    !targets.is_empty() && targets.iter().all(|t| parts.contains(*t))
}

/// Whether a step runs its command elsewhere than this Makefile at the repository's root: another folder, another
/// shell, or an environment naming another makefile (MAKEFLAGS, MFLAGS, MAKEFILES; other variables are let be).
fn runs_elsewhere(step: &Value) -> bool {
    step.get("working-directory").is_some() || step.get("shell").is_some() || sets_make(step)
}

/// Whether `v`'s env sets one of make's own variables.
fn sets_make(v: &Value) -> bool {
    v.get("env").is_some_and(|e| {
        ["MAKEFLAGS", "MFLAGS", "MAKEFILES"]
            .iter()
            .any(|k| e.get(*k).is_some())
    })
}

/// Whether a workflow's or a job's `defaults.run`, or its env, moves its run steps elsewhere.
fn runs_elsewhere_by_default(v: &Value) -> bool {
    sets_make(v)
        || v.get("defaults")
            .and_then(|d| d.get("run"))
            .is_some_and(runs_elsewhere)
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

/// Each `run:` step of a pull-request workflow that is not the one step or a part of it (`make T` with T among
/// `parts`, land-check and its prerequisites).
fn second_lists(name: &str, v: &Value, parts: &BTreeSet<String>) -> Vec<Finding> {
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
        let elsewhere_by_default = runs_elsewhere_by_default(v) || runs_elsewhere_by_default(body);
        for (i, step) in steps.iter().enumerate() {
            let Some(run) = step.get("run").and_then(Value::as_str) else {
                continue;
            };
            let here = !elsewhere_by_default && !runs_elsewhere(step);
            if !(here && (run.trim() == THE_STEP || runs_a_part(run, parts))) {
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

    fn the_check() -> BTreeSet<String> {
        BTreeSet::from(["land-check".to_string()])
    }

    /// ideal-agent's .github/workflows/ci.yml at a766de2, cut to two jobs.
    const CI: &str = "name: ci\non:\n  push:\n    branches: [main]\n  pull_request:\njobs:\n  rust:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - run: cargo fmt --check\n  licences:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - name: Every tracked file has a licence (REUSE.toml or an SPDX line)\n        run: sh bin/check-licences.sh\n";

    #[test]
    fn a_workflow_with_its_own_steps_is_a_second_list() {
        let f = second_lists("ci.yml", &yaml(CI), &the_check());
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
        assert!(second_lists("ci.yml", &yaml(shallow), &the_check()).is_empty());
    }

    /// `LC_ALL=C make -pnqr land-check`'s "# Files" section (GNU make 4.4.1, 2026-12-09) for a Makefile whose
    /// land-check: lint test msrv, lint: fmt, msrv: | ord, and other: VAR := 1 beside its rule.
    const FILES: &str = "# Files\n\n# Not a target:\nland-check: lint test msrv\n#  Phony target (prerequisite of .PHONY).\n\nlint: fmt\n#  recipe to execute (from 'Makefile', line 5):\n\t@true\n\nMakefile:\nfmt:\n.DEFAULT:\nord:\ntest:\nmsrv: | ord\nother: VAR := 1\nother:\n.SUFFIXES:\n.PHONY: land-check lint test msrv other\n\n# files hash-table stats:\n";

    #[test]
    fn land_checks_prerequisites_are_read_from_makes_database() {
        let p = prerequisites_in(FILES, "land-check");
        let want: Vec<&str> = vec!["fmt", "land-check", "lint", "msrv", "ord", "test"];
        assert_eq!(p.iter().map(String::as_str).collect::<Vec<_>>(), want);
    }

    /// argenv-opencommons/argenv's case (backlog item checks-declared-prereqs, 2026-12-09): its four required jobs
    /// each run their own target, and each is a prerequisite of land-check.
    #[test]
    fn a_job_running_a_prerequisite_of_land_check_is_no_second_list() {
        let ci = "on: pull_request\njobs:\n  lint:\n    steps:\n      - uses: actions/checkout@v4\n      - run: make lint\n  msrv:\n    steps:\n      - run: make msrv\n  all:\n    steps:\n      - run: make land-check\n  other:\n    steps:\n      - run: make other\n";
        let p = prerequisites_in(FILES, "land-check");
        let f = second_lists("ci.yml", &yaml(ci), &p);
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(
            f[0].said.contains("job other, step 1, runs `make other`"),
            "{}",
            f[0].said
        );
    }

    /// A step that runs its make elsewhere - another folder, other MAKEFLAGS, another shell, by itself, its job's or
    /// its workflow's defaults - runs another list than this Makefile's (the review of checks-declared-prereqs).
    #[test]
    fn a_part_run_elsewhere_is_a_second_list() {
        let p = prerequisites_in(FILES, "land-check");
        for ci in [
            "on: pull_request\njobs:\n  a:\n    steps:\n      - run: make lint\n        working-directory: sub\n",
            "on: pull_request\njobs:\n  a:\n    steps:\n      - run: make lint\n        env:\n          MAKEFLAGS: -f other.mk\n",
            "on: pull_request\njobs:\n  a:\n    steps:\n      - run: make lint\n        shell: pwsh\n",
            "on: pull_request\njobs:\n  a:\n    defaults:\n      run:\n        working-directory: sub\n    steps:\n      - run: make lint\n",
            "on: pull_request\ndefaults:\n  run:\n    working-directory: sub\njobs:\n  a:\n    steps:\n      - run: make land-check\n",
        ] {
            assert_eq!(second_lists("ci.yml", &yaml(ci), &p).len(), 1, "{ci}");
        }
    }

    /// `make -pnqr` of a Makefile with `dd:: e` (GNU make 4.4.1, 2026-12-09): a double-colon rule's prerequisites.
    #[test]
    fn a_double_colon_rule_is_read() {
        let db = "\n# Files\nland-check: dd\ndd::\ndd:: e\ne:\n\n# files hash-table stats:\n";
        let p = prerequisites_in(db, "land-check");
        assert_eq!(p.into_iter().collect::<Vec<_>>(), ["dd", "e", "land-check"]);
    }

    #[test]
    fn prerequisites_are_asked_of_make() {
        let d = std::env::temp_dir().join(format!("checks-declared-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(
            d.join("Makefile"),
            "land-check: lint test\nlint:\n\t@true\ntest:\n\t@true\nother:\n\t@true\n",
        )
        .unwrap();
        let p = prerequisites(&d);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(
            p.into_iter().collect::<Vec<_>>(),
            ["land-check", "lint", "test"]
        );
    }

    #[test]
    fn a_workflow_not_on_pull_requests_is_not_asked() {
        let gather = "on:\n  schedule:\n    - cron: '0 * * * *'\njobs:\n  g:\n    steps:\n      - run: ./gather.sh\n";
        assert!(second_lists("gather.yml", &yaml(gather), &the_check()).is_empty());
        assert!(on_pull_request(&yaml("on: pull_request\n")));
    }
}
