//! land approves a release PR's runs held for approval before it waits on them (was lab-machine's
//! tests/land-approve.sh; docs item land-approves-release-pr-runs). Measured on argenv-opencommons/argenv,
//! 2026-12-08: with approval_policy first_time_contributors, GitHub holds every run on a release-plz PR (author
//! app/github-actions) as action_required; the PR then shows "no checks reported" (argenv #62); POST
//! .../actions/runs/ID/approve with the author's gh login was accepted (run 43900966278, then passed).
//! `land --release` lands PR 7 of the fake gh.
use crate::world::{commit_file, Landed, Repo, World};

/// A fresh origin and a clone on main, released by release-plz, with a pull_request workflow.
fn scenario(world: &World, name: &str) -> Repo {
    let r = Repo::new(world, name);
    commit_file(
        &r.w,
        ".github/workflows/ci.yml",
        "name: CI\non: pull_request\njobs:\n  a:\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo release-plz\n",
        "ci: release",
    );
    crate::world::git(&r.w, &["push", "-q", "origin", "main"]);
    r
}

fn land(world: &World, r: &Repo, env: &[(&str, &str)]) -> Landed {
    let mut run = world
        .land(&r.w)
        .env("FAKE_DIR", &r.fake)
        .env("FAKE_AUTHOR", "app/github-actions")
        .args(&["--release", "."]);
    for (k, v) in env {
        run = run.env(k, v);
    }
    run.go()
}

fn approved(r: &Repo, id: &str) -> bool {
    r.fake.join(format!("approved-{id}")).exists()
}

/// Cases 1 and 4, a bot's release PR: both held runs approved, said, waited on, merged; only approvals reach the
/// API, never the repository's approval setting.
pub fn a_bots_held_runs_are_approved() {
    let world = World::new("approve");
    let r = scenario(&world, "one");
    let l = land(&world, &r, &[]);
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert!(
        approved(&r, "901") && approved(&r, "902"),
        "not both held runs approved: {:?}",
        r.fake_lines("api")
    );
    assert!(
        l.said(&["approved run 901 of 7"]),
        "the approval of 901 is not said: {}",
        l.all()
    );
    assert!(
        l.said(&["approved run 902 of 7"]),
        "the approval of 902 is not said"
    );
    assert!(
        l.said(&["checks passed on 7"]),
        "the checks were not waited on: {}",
        l.all()
    );
    assert!(l.said(&["land: released"]), "not merged: {}", l.all());
    for call in r.fake_lines("api") {
        assert!(
            call == "api -X POST repos/{owner}/{repo}/actions/runs/901/approve"
                || call == "api -X POST repos/{owner}/{repo}/actions/runs/902/approve",
            "4: another API call was made: {call}"
        );
    }
}

/// 2. a release PR by a person: nothing approved.
pub fn a_persons_release_pr_is_not() {
    let world = World::new("approve");
    let r = scenario(&world, "two");
    land(&world, &r, &[("FAKE_AUTHOR", "grenudi")]);
    assert!(
        r.fake_lines("api").is_empty(),
        "a person's release PR had runs approved: {:?}",
        r.fake_lines("api")
    );
}

/// 3. GitHub refuses the approval: land stops, not merged.
pub fn a_refused_approval_stops() {
    let world = World::new("approve");
    let r = scenario(&world, "three");
    let l = land(&world, &r, &[("FAKE_APPROVE_REFUSED", "1")]);
    assert_ne!(l.rc, 0, "land exited 0");
    assert!(
        l.said(&["approval of run 901", "refused", "not merged"]),
        "no refusal line: {}",
        l.all()
    );
    assert!(!r.fake.join("merged").exists(), "merged");
}

/// 5. GitHub registers the held runs only at the third look: land looks again before believing "no checks".
pub fn runs_registered_late_are_approved() {
    let world = World::new("approve");
    let r = scenario(&world, "five");
    let l = land(&world, &r, &[("FAKE_HELD_FROM", "3")]);
    assert!(
        approved(&r, "901") && approved(&r, "902"),
        "runs held late were not approved: {}",
        l.all()
    );
    assert!(
        l.said(&["checks passed on 7"]),
        "the checks were not waited on: {}",
        l.all()
    );
}

/// 6. the author as an older gh names it (github-actions, no app/): its runs are approved.
pub fn the_older_bot_name_is_a_bot() {
    let world = World::new("approve");
    let r = scenario(&world, "six");
    let l = land(&world, &r, &[("FAKE_AUTHOR", "github-actions")]);
    assert!(
        approved(&r, "901"),
        "a PR by github-actions had no run approved: {}",
        l.all()
    );
}

/// 7. gh run list fails once: asked again, approved, merged.
pub fn one_failed_run_list_is_asked_again() {
    let world = World::new("approve");
    let r = scenario(&world, "seven");
    let l = land(&world, &r, &[("FAKE_LIST_FAILS_ONCE", "1")]);
    assert!(
        l.rc == 0 && l.said(&["land: released"]),
        "one failed gh run list stopped land: {}",
        l.all()
    );
}

/// 2b. a person's release PR is said once, not at each look.
pub fn a_persons_pr_is_said_once() {
    let world = World::new("approve");
    let r = scenario(&world, "two-b");
    let l = land(&world, &r, &[("FAKE_AUTHOR", "grenudi")]);
    assert_eq!(
        l.count("is by grenudi, not a release bot"),
        1,
        "the person's PR is not said once: {}",
        l.all()
    );
}
