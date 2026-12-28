//! land judges the checks once every workflow that must run has (backlog land-waits-every-workflow), and says a
//! check that main's last landing had and this one lacks (backlog land-names-a-missing-check). GitHub shows a
//! workflow's checks only once its run has registered, so a late one was not missed by the checks that had come.
//! The fake's checks are all of the workflow ci.yml, known to GitHub as CI; pages.yaml's run is the late one.
use crate::world::{commit_file, git, write, Landed, Repo, World};

const CI: &str = ".github/workflows/ci.yml";
const PAGES: &str = ".github/workflows/pages.yaml";
const EVERY: &str = "  pull_request:";
const PUSH: &str = "  push:\n    branches: [main]";

fn workflow(name: &str, on: &str) -> String {
    format!(
        "name: {name}\non:\n{on}\njobs:\n  a:\n    runs-on: ubuntu-latest\n    steps:\n      - run: \"true\"\n"
    )
}

/// A clone on a branch with one change, its tree holding ci.yml and pages.yaml, which starts on `on`.
fn scenario(world: &World, branch: &str, on: &str) -> Repo {
    let r = Repo::new(world, branch);
    let both = format!("{PUSH}\n{EVERY}");
    commit_file(&r.w, CI, &workflow("CI", &both), "ci: checks");
    commit_file(&r.w, PAGES, &workflow("pages", on), "ci: pages");
    git(&r.w, &["push", "-q", "origin", "main"]);
    git(&r.w, &["checkout", "-q", "-b", branch]);
    commit_file(&r.w, "a", "a\n", "feat: a");
    git(&r.w, &["push", "-q", "-u", "origin", branch]);
    r
}

fn land(world: &World, r: &Repo, branch: &str, env: &[(&str, &str)]) -> Landed {
    let mut run = world
        .land(&r.w)
        .env("FAKE_DIR", &r.fake)
        .env("FAKE_BRANCH", branch)
        .env("FAKE_ROLLUPS", "SUCCESS")
        .env("LAND_RELEASE", "0")
        .args(&["--no-manual", "."]);
    for (k, v) in env {
        run = run.env(k, v);
    }
    run.go()
}

fn merged(r: &Repo) -> bool {
    !r.fake_lines("merges").is_empty()
}

fn lands(r: &Repo, l: &Landed, case: &str) {
    assert_eq!(l.rc, 0, "{case}: land exited {}: {}", l.rc, l.all());
    assert!(merged(r), "{case}: not merged: {}", l.all());
}

fn refuses(r: &Repo, l: &Landed, case: &str, said: &[&str]) {
    assert_ne!(l.rc, 0, "{case}: land merged: {}", l.all());
    assert!(!merged(r), "{case}: a merge was made: {}", l.all());
    assert!(l.said(said), "{case}: {said:?} not said: {}", l.all());
}

/// The second workflow's run registers after the first's checks have passed: waited for, then merged.
pub fn a_workflow_not_reported_yet_is_waited_for() {
    let world = World::new("rerun");
    let r = scenario(&world, "late", EVERY);
    // reads: 0 the head, 1 after the watch (CI passed, pages not there), 2 the next round
    let l = land(&world, &r, "late", &[("FAKE_PAGES_FROM", "2")]);
    lands(&r, &l, "late");
    // a run cancelled and run again: the newer one says
    let r2 = scenario(&world, "again", EVERY);
    let l2 = land(&world, &r2, "again", &[("FAKE_PAGES_RUN", "again")]);
    lands(&r2, &l2, "again");
    assert!(
        l.said(&["pages.yaml", "not reported", "waiting"]),
        "the late workflow is not named: {}",
        l.all()
    );
}

/// One that must run and does not, or whose run stands queued or held: refused in the end, named, nothing merged.
/// Two workflows of one name are two; an answer that cannot be read is not a pass.
pub fn a_workflow_that_never_reports_refuses() {
    let world = World::new("rerun");
    for (branch, env, said) in [
        ("never", vec![], "no run yet"),
        (
            "held",
            vec![("FAKE_PAGES_RUN", "action_required")],
            "action_required",
        ),
    ] {
        let r = scenario(&world, branch, EVERY);
        let l = land(&world, &r, branch, &env);
        refuses(&r, &l, branch, &["pages.yaml", said, "not merged"]);
    }
    // a run that is there is waited for longer than one that may never come: here 400 s, 40 looks
    let r = scenario(&world, "queued", EVERY);
    let l = land(
        &world,
        &r,
        "queued",
        &[("FAKE_PAGES_RUN", "queued"), ("LAND_STUCK_AFTER", "400")],
    );
    refuses(
        &r,
        &l,
        "queued",
        &["after 40 looks", "pages.yaml", "queued"],
    );
    let r = scenario(&world, "twins", EVERY);
    commit_file(&r.w, PAGES, &workflow("CI", EVERY), "ci: a twin's name");
    let l = land(&world, &r, "twins", &[]);
    refuses(&r, &l, "twins", &["pages.yaml", "not merged"]);
    let r = scenario(&world, "unread-runs", PUSH);
    let l = land(&world, &r, "unread-runs", &[("FAKE_RUNS_REFUSED", "1")]);
    refuses(&r, &l, "unread", &["could not be read", "not merged"]);
}

/// A workflow with a filter, one of a push alone, one of pull_request_target and one switched off on GitHub may
/// rightly stay silent.
pub fn a_filtered_workflow_is_not_waited_for() {
    let world = World::new("rerun");
    for (branch, on, env) in [
        ("paths", "  pull_request:\n    paths: [\"docs/**\"]", vec![]),
        ("push", PUSH, vec![]),
        (
            "target",
            "  pull_request_target:\n    types: [labeled]",
            vec![],
        ),
        ("off", EVERY, vec![("FAKE_PAGES_OFF", "1")]),
    ] {
        let r = scenario(&world, branch, on);
        let l = land(&world, &r, branch, &env);
        lands(&r, &l, branch);
        assert!(!l.said(&["not reported"]), "{branch}: waited: {}", l.all());
    }
}

/// What must run is read from the head merged with main, by file: a workflow this change renames has run though its
/// checks carry the old name; one main took away since, or one never committed, is not waited for; one main has
/// added since is.
pub fn the_workflows_are_those_github_runs() {
    let world = World::new("rerun");
    let on_main = |r: &Repo, change: &dyn Fn(&std::path::Path)| {
        let other = r.s.join("other");
        git(
            &r.s,
            &[
                "clone",
                "-q",
                r.bare.to_str().expect("path"),
                other.to_str().expect("path"),
            ],
        );
        change(&other);
        git(&other, &["push", "-q", "origin", "HEAD:main"]);
    };

    let r = scenario(&world, "renamed", PUSH);
    commit_file(&r.w, CI, &workflow("checks", EVERY), "ci: a new name");
    let l = land(&world, &r, "renamed", &[]);
    lands(&r, &l, "renamed");

    let r = scenario(&world, "taken-away", EVERY);
    on_main(&r, &|w| {
        git(w, &["rm", "-q", PAGES]);
        git(w, &["commit", "-q", "-m", "ci: no pages"]);
    });
    let l = land(&world, &r, "taken-away", &[]);
    lands(&r, &l, "taken away");

    let r = scenario(&world, "uncommitted", PUSH);
    git(&r.w, &["config", "status.showUntrackedFiles", "no"]);
    write(
        &r.w.join(".github/workflows/new.yml"),
        &workflow("n", EVERY),
    );
    let l = land(&world, &r, "uncommitted", &[]);
    lands(&r, &l, "uncommitted");

    let r = scenario(&world, "added", PUSH);
    on_main(&r, &|w| {
        commit_file(
            w,
            ".github/workflows/new.yml",
            &workflow("n", EVERY),
            "ci: n",
        );
    });
    let l = land(&world, &r, "added", &[]);
    // GitHub starts nothing for a main that moved: the way on is said
    let way = &["new.yml", "not merged", "rebase on it and land again"];
    refuses(&r, &l, "added", way);
}

fn check(run: u32, workflow: &str, name: &str) -> String {
    format!(
        r#"{{"__typename":"CheckRun","workflowName":"{workflow}","name":"{name}","detailsUrl":"https://github.com/o/r/actions/runs/{run}/job/5"}}"#
    )
}

/// Main's last landing (the one merged last, not the one listed first) had a check that is gone: one line names it
/// and the landing goes on. Not named: land's own status, a check of a workflow that need not run on every pull
/// request, and one of a run no pull request started (Pages' own, a push's).
pub fn a_check_the_last_landing_had_is_named() {
    let world = World::new("rerun");
    let r = scenario(&world, "gone", "  pull_request:\n    paths: [docs]");
    let last = format!(
        r#"[{{"number":9,"mergedAt":"2026-12-01T00:00:00Z","headRefOid":"aa","statusCheckRollup":[{}]}},
            {{"number":8,"mergedAt":"2026-12-02T00:00:00Z","headRefOid":"bb","statusCheckRollup":[{},{},{},{},{},
              {{"__typename":"StatusContext","context":"land/check"}},{{"__typename":"StatusContext","context":"outside"}}]}}]"#,
        check(1, "CI", "older still"),
        check(1, "CI", "build, test, lint"),
        check(1, "CI", "deny"),
        check(3, "spelling", "typos"),
        check(2, "pages", "built"),
        check(99, "pages build and deployment", "deploy"),
    );
    let l = land(
        &world,
        &r,
        "gone",
        &[("FAKE_LAST_LANDINGS", &last), ("FAKE_PAGES_RUN", "queued")],
    );
    lands(&r, &l, "gone");
    let all = l.all();
    let said: Vec<&str> = all.lines().filter(|l| l.contains("last landing")).collect();
    assert_eq!(said.len(), 1, "not one line: {all}");
    assert!(
        said[0].contains("(pull request 8)")
            && said[0].contains(": CI / deny, outside, spelling / typos - "),
        "not the checks that are gone: {}",
        said[0]
    );
}

/// Nothing missing: nothing said. The last landings unread: said, and no refusal.
pub fn nothing_missing_says_nothing_and_unread_is_said() {
    let world = World::new("rerun");
    let r = scenario(&world, "same", PUSH);
    let last = format!(
        r#"[{{"number":8,"mergedAt":"2026-12-02T00:00:00Z","headRefOid":"bb","statusCheckRollup":[{}]}}]"#,
        check(1, "CI", "build, test, lint")
    );
    let l = land(&world, &r, "same", &[("FAKE_LAST_LANDINGS", &last)]);
    lands(&r, &l, "same");
    assert!(
        !l.said(&["last landing"]),
        "a line for nothing: {}",
        l.all()
    );

    let r = scenario(&world, "unread", PUSH);
    let l = land(&world, &r, "unread", &[("FAKE_LAST_LANDINGS", "refused")]);
    lands(&r, &l, "unread");
    assert!(
        l.said(&["last landing", "could not be read"]),
        "the unread landings are not said: {}",
        l.all()
    );
}

/// A release bot's pull request (approve.rs' fake, PR 7): once its held runs are approved, or where none was held
/// and some ran, a workflow without a run is waited for as on any pull request; one that started no run needs none.
pub fn a_bots_release_waits_for_every_workflow_too() {
    let world = World::new("approve");
    let release = |name: &str, held: bool, env: &[(&str, &str)]| {
        let r = Repo::new(&world, name);
        // land looks for a release pull request where a workflow names its tool
        let ci = workflow("CI", EVERY).replace("\"true\"", "echo release-plz");
        commit_file(&r.w, CI, &ci, "ci: release-plz");
        commit_file(&r.w, PAGES, &workflow("pages", EVERY), "ci: pages");
        git(&r.w, &["push", "-q", "origin", "main"]);
        if !held {
            write(&r.fake.join("approved-901"), "");
            write(&r.fake.join("approved-902"), "");
        }
        let mut run = world
            .land(&r.w)
            .env("FAKE_DIR", &r.fake)
            .env("FAKE_AUTHOR", "app/github-actions")
            .args(&["--release", "."]);
        for (k, v) in env {
            run = run.env(k, v);
        }
        let l = run.go();
        (l, r.fake.join("merged").exists())
    };
    for (name, held) in [("bot-held", true), ("bot-unheld", false)] {
        let (l, merged) = release(name, held, &[]);
        assert!(
            l.rc != 0 && !merged && l.said(&["pages.yaml", "not merged"]),
            "{name}: merged past a late workflow ({}): {}",
            l.rc,
            l.all()
        );
    }
    for (name, env) in [
        ("bot-done", ("FAKE_PAGES_FROM", "0")),
        ("bot-no-runs", ("FAKE_NO_RUNS", "1")),
        // held only once the first checks had passed: approved then, not left to stand
        ("bot-held-late", ("FAKE_HELD_LATE", "1")),
    ] {
        let (l, merged) = release(name, false, &[env]);
        assert!(l.rc == 0 && merged, "{name} ({}): {}", l.rc, l.all());
    }
}
