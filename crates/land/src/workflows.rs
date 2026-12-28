//! What the workflows say of the checks a pull request must have. GitHub lists a check only once its run has
//! registered, so the checks that came cannot say that one is still to come (backlog land-waits-every-workflow), nor
//! that one no longer comes at all (backlog land-names-a-missing-check).
//!
//! What ran is asked of GitHub, by the workflow's file: a check carries the workflow's name as GitHub stored it from
//! main, so by name a pull request that renames a workflow would never be done, and two of one name would be one.
use super::proc::{default_branch, gh, git, git_says, oneline};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The workflows a pull request runs, by file: whether each starts on every pull request (`pull_request` with no
/// filter). One with a filter (paths, branches, types) may rightly stay silent, and which it is cannot be told from
/// outside: it is judged when it reports.
pub struct Workflows(BTreeMap<String, bool>);

/// Whether a workflow's text starts it on every pull request; none for a text that is no workflow (actionlint's to
/// say, guards.rs).
fn on_every_pr(text: &str) -> Option<bool> {
    let v: Value = serde_norway::from_str(text).ok()?;
    Some(match v.get("on")? {
        Value::String(event) => event == "pull_request",
        Value::Array(events) => events.iter().any(|e| e == "pull_request"),
        Value::Object(events) => events.get("pull_request").is_some_and(|filter| {
            filter.is_null() || filter.as_object().is_some_and(serde_json::Map::is_empty)
        }),
        _ => false,
    })
}

/// Whether GitHub runs the whole `make land-check` on every pull request too, by the workflows of the tree at `wt`: a
/// second check of the same commit, on a machine that keeps no builds of land's. A job or step that may be passed
/// over or fail unseen (if, continue-on-error), or that runs a part of it (LAND_CHECK_PART), is none.
pub fn check_runs_there_too(wt: &Path) -> bool {
    let whole = |v: &Value| {
        v.get("if").is_none()
            && v.get("continue-on-error").is_none()
            && v["env"].get("LAND_CHECK_PART").is_none()
    };
    let step = |v: &Value| text(v, "run").trim() == "make land-check" && whole(v);
    let job = |v: &Value| {
        whole(v)
            && v["steps"]
                .as_array()
                .is_some_and(|steps| steps.iter().any(step))
    };
    let runs_it =
        |v: &Value| whole(v) && v["jobs"].as_object().is_some_and(|j| j.values().any(job));
    std::fs::read_dir(wt.join(".github/workflows"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| std::fs::read_to_string(e.path()).ok())
        .any(|t| {
            on_every_pr(&t) == Some(true)
                && serde_norway::from_str::<Value>(&t).is_ok_and(|v| runs_it(&v))
        })
}

impl Workflows {
    /// Those of the tree GitHub runs for the head commit: the head merged with main as it is now, not the folder
    /// here, which may stand behind main or hold what is not committed.
    pub fn of(dir: &Path, head: &str) -> Result<Workflows, String> {
        let main = default_branch(dir);
        let fetched = git(dir, &["fetch", "-q", "origin", &main]);
        if !fetched.ok {
            return Err(oneline(&fetched.stderr));
        }
        let here = |c: &str| git(dir, &["cat-file", "-e", &format!("{c}^{{commit}}")]).ok;
        if !here(head) {
            // a release bot's pull request: its commit was never here
            let fetched = git(dir, &["fetch", "-q", "origin", head]);
            if !fetched.ok {
                return Err(oneline(&fetched.stderr));
            }
        }
        let merged = git(
            dir,
            &[
                "merge-tree",
                "--write-tree",
                "--no-messages",
                &format!("origin/{main}"),
                head,
            ],
        );
        // in conflict GitHub runs nothing and the merge is refused in its own place: then the head's own files
        let tree = match merged.stdout.lines().next() {
            Some(tree) if merged.ok => tree.to_string(),
            _ => format!("{head}^{{tree}}"),
        };
        let files = git(
            dir,
            &[
                "ls-tree",
                "--full-tree",
                "--name-only",
                &tree,
                ".github/workflows/",
            ],
        );
        if !files.ok {
            return Err(oneline(&files.stderr));
        }
        Ok(Workflows(
            files
                .stdout
                .lines()
                .filter(|f| f.ends_with(".yml") || f.ends_with(".yaml"))
                .filter_map(|f| {
                    let text = git_says(dir, &["cat-file", "blob", &format!("{tree}:{f}")]);
                    Some((f.to_string(), on_every_pr(&text)?))
                })
                .collect(),
        ))
    }
}

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or("")
}

fn asked(dir: &Path, args: &[&str]) -> Result<Value, String> {
    let o = gh(dir, args);
    if !o.ok {
        return Err(oneline(&o.stderr));
    }
    serde_json::from_str(&o.stdout).map_err(|e| e.to_string())
}

/// The runs GitHub started for the pull request on this head commit; a push's run on the same commit is not one.
fn runs(dir: &Path, head: &str) -> Result<Vec<Value>, String> {
    let path = format!(
        "repos/{{owner}}/{{repo}}/actions/runs?head_sha={head}&event=pull_request&per_page=100"
    );
    let v = asked(dir, &["api", &path])?;
    v["workflow_runs"]
        .as_array()
        .cloned()
        .ok_or_else(|| "no workflow_runs in the answer".to_string())
}

/// A run's workflow file (GitHub adds `@REF` to one from elsewhere).
fn file(run: &Value) -> &str {
    text(run, "path").split('@').next().unwrap_or("")
}

/// The workflows switched off on GitHub, which never report.
fn disabled(dir: &Path) -> BTreeSet<String> {
    asked(
        dir,
        &["api", "repos/{owner}/{repo}/actions/workflows?per_page=100"],
    )
    .ok()
    .and_then(|v| v["workflows"].as_array().cloned())
    .unwrap_or_default()
    .iter()
    .filter(|w| text(w, "state").starts_with("disabled"))
    .map(|w| text(w, "path").to_string())
    .collect()
}

/// How a workflow without a run stands.
pub const NO_RUN: &str = "no run yet";

/// A workflow that must run and is not done.
pub struct Late {
    /// its file and how it stands
    pub said: String,
    /// its run is there and will end: queued behind another, or running with its checks done
    pub unfinished: bool,
}

/// The workflows that start on every pull request and are not done on this head: no run yet, or a run whose checks
/// may still be to come (queued behind another, held for approval). `none_is_fine`: a pull request that has no run
/// at all needs none (one a workflow's own token opened starts none).
pub fn late(
    dir: &Path,
    head: &str,
    workflows: &Workflows,
    none_is_fine: bool,
) -> Result<Vec<Late>, String> {
    crate::realises!(
        crate::ideas::D_2026_12_28_LAND_WAITS_FOR_EVERY_WORKFLOW,
        "3af5a2f831a0c83c"
    );
    let runs = runs(dir, head)?;
    if none_is_fine && runs.is_empty() {
        return Ok(Vec::new());
    }
    let mut late: BTreeMap<&str, (String, bool)> = BTreeMap::new();
    for (path, _) in workflows.0.iter().filter(|(_, every)| **every) {
        let newest = runs
            .iter()
            .filter(|r| file(r) == path)
            .max_by_key(|r| (text(r, "run_started_at"), r["id"].as_u64()));
        let stands = match newest {
            None => (NO_RUN.to_string(), false),
            Some(r) if text(r, "status") != "completed" => {
                (format!("its run is {}", text(r, "status")), true)
            }
            Some(r) => match text(r, "conclusion") {
                "success" | "skipped" | "neutral" => continue,
                other => (format!("its run ended {other}"), false),
            },
        };
        late.insert(path, stands);
    }
    if !late.is_empty() {
        let off = disabled(dir);
        late.retain(|path, _| !off.contains(*path));
    }
    Ok(late
        .into_iter()
        .map(|(path, (stands, unfinished))| Late {
            said: format!("{path} (not reported: {stands})"),
            unfinished,
        })
        .collect())
}

/// A check as a person knows it: its workflow and its name; a status by its context.
fn full_name(check: &Value) -> String {
    match (text(check, "workflowName"), text(check, "name")) {
        ("", "") => text(check, "context").to_string(),
        ("", name) => name.to_string(),
        (workflow, name) => format!("{workflow} / {name}"),
    }
}

/// The run a check belongs to, from its link; none for a check that is not GitHub Actions'.
fn run_of(check: &Value) -> Option<u64> {
    text(check, "detailsUrl")
        .split("/actions/runs/")
        .nth(1)?
        .split('/')
        .next()?
        .parse()
        .ok()
}

fn checks(v: &Value) -> &[Value] {
    v["statusCheckRollup"].as_array().map_or(&[], Vec::as_slice)
}

/// The checks the last of main's landings had and `now` lacks, with that landing's number. Not counted: land's own
/// status, posted after this look; a check of a run no pull request started (main's own push runs, Pages) and of a
/// workflow that need not run on every pull request.
fn missing(
    dir: &Path,
    main: &str,
    now: &Value,
    workflows: &Workflows,
) -> Result<Option<(u64, Vec<String>)>, String> {
    // listed by when they were opened, so the one merged last is looked for among the latest
    let landings = asked(
        dir,
        &[
            "pr",
            "list",
            "--state",
            "merged",
            "--base",
            main,
            "--limit",
            "10",
            "--json",
            "number,mergedAt,headRefOid,statusCheckRollup",
        ],
    )?;
    let landings = landings.as_array().ok_or("not a list")?;
    let Some(last) = landings
        .iter()
        .filter(|l| !checks(l).is_empty())
        .max_by_key(|l| text(l, "mergedAt"))
    else {
        return Ok(None);
    };
    let here: BTreeSet<String> = checks(now).iter().map(full_name).collect();
    let gone: Vec<&Value> = checks(last)
        .iter()
        .filter(|c| text(c, "context") != super::local::STATUS && !here.contains(&full_name(c)))
        .collect();
    if gone.is_empty() {
        return Ok(None);
    }
    let started: BTreeMap<u64, String> = runs(dir, text(last, "headRefOid"))?
        .iter()
        .filter_map(|r| Some((r["id"].as_u64()?, file(r).to_string())))
        .collect();
    let gone: BTreeSet<String> = gone
        .into_iter()
        .filter(|c| match run_of(c) {
            None => true,
            Some(run) => started
                .get(&run)
                .is_some_and(|path| workflows.0.get(path).copied().unwrap_or(true)),
        })
        .map(full_name)
        .collect();
    Ok((!gone.is_empty()).then(|| {
        (
            last["number"].as_u64().unwrap_or(0),
            gone.into_iter().collect(),
        )
    }))
}

/// The line that says which checks main's last landing had and this pull request lacks; none when none is missing.
/// A notice, never a refusal: a check is taken away on purpose too.
pub fn missing_line(dir: &Path, now: &Value, workflows: &Workflows) -> Option<String> {
    let main = default_branch(dir);
    match missing(dir, &main, now, workflows) {
        Ok(None) => None,
        Ok(Some((number, gone))) => Some(format!(
            "land: NOTE {main}'s last landing (pull request {number}) had checks this one lacks: {} - if they were not taken away on purpose, look why",
            gone.join(", ")
        )),
        Err(why) => Some(format!(
            "land: the checks of {main}'s last landing could not be read ({why}) - one that no longer runs would not be named"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::{check_runs_there_too, on_every_pr};

    #[test]
    fn the_same_check_runs_there_only_when_every_pull_request_runs_it() {
        let dir = std::env::temp_dir().join(format!("land-there-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!check_runs_there_too(&dir), "no workflow");
        std::fs::create_dir_all(dir.join(".github/workflows")).unwrap();
        let says = |on: &str, run: &str| {
            let text = format!(
                "on:\n  {on}\njobs:\n  a:\n    steps:\n      - uses: x/y@v1\n      - run: {run}\n"
            );
            std::fs::write(dir.join(".github/workflows/ci.yml"), text).unwrap();
            check_runs_there_too(&dir)
        };
        assert!(says("pull_request:", "make land-check"));
        assert!(!says("push:", "make land-check"));
        assert!(!says("pull_request: {paths: [a]}", "make land-check"));
        assert!(!says("pull_request:", "make land-check-changelog"));
        assert!(!says(
            "pull_request:",
            "|\n          # make land-check\n          true"
        ));
        for part in [
            "make land-check\n        env:\n          LAND_CHECK_PART: changelog",
            "make land-check\n        if: always()",
            "make land-check\n        continue-on-error: true",
            "make land-check\n    if: github.event_name == 'push'",
            "make land-check\n    env:\n      LAND_CHECK_PART: changelog",
            "make land-check\nenv:\n  LAND_CHECK_PART: changelog",
        ] {
            assert!(!says("pull_request:", part), "{part}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_workflow_starts_on_every_pull_request_only_without_a_filter() {
        for (on, every) in [
            ("on: pull_request", true),
            ("on: [push, pull_request]", true),
            ("on:\n  pull_request:", true),
            ("on:\n  pull_request: {}", true),
            ("\"on\":\n  push:\n  pull_request:", true),
            ("on: push", false),
            ("on: [push, pull_request_target]", false),
            ("on:\n  pull_request_target:", false),
            ("on:\n  pull_request:\n    paths: [docs]", false),
            ("on:\n  pull_request:\n    branches: [main]", false),
            ("on:\n  pull_request:\n    types: [labeled]", false),
        ] {
            assert_eq!(
                on_every_pr(&format!("name: n\n{on}\njobs: {{}}\n")),
                Some(every),
                "{on}"
            );
        }
        assert_eq!(on_every_pr("a: [\n"), None);
        assert_eq!(on_every_pr("jobs: {}\n"), None);
    }
}
