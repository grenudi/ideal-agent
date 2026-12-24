//! land never stops without saying why (was lab-machine's tests/land-push.sh; the 2026-11-18 sign: `land
//! --no-manual` on a branch rebased onto a newer origin/main, its PR open on the old head, exited with no output and
//! pushed nothing). A fake gh whose failures FAKE_* switch.
use crate::world::{commit_file, executable, git, Landed, Repo, World};
use std::path::{Path, PathBuf};

/// A fresh origin, a clone on `branch` (one commit, pushed) and a second clone `o`.
fn scenario(world: &World, branch: &str) -> (Repo, PathBuf) {
    let r = Repo::new(world, branch);
    git(
        &r.w,
        &["commit", "-q", "--allow-empty", "-m", "chore: init"],
    );
    git(&r.w, &["push", "-q", "origin", "main"]);
    let o = r.other();
    git(&r.w, &["checkout", "-q", "-b", branch]);
    commit_file(&r.w, "a", "a\n", "feat: a");
    git(&r.w, &["push", "-q", "-u", "origin", branch]);
    (r, o)
}

/// Another hand lands a commit on origin's main, then the branch is rebased onto it.
fn newer_main(r: &Repo, o: &Path) {
    commit_file(o, "n", "n\n", "chore: newer");
    git(o, &["push", "-q", "origin", "HEAD:main"]);
    git(&r.w, &["fetch", "-q", "origin"]);
    git(&r.w, &["rebase", "-q", "origin/main"]);
}

fn land(world: &World, r: &Repo, branch: &str, env: &[(&str, &str)]) -> Landed {
    let mut run = world
        .land(&r.w)
        .env("FAKE_DIR", &r.fake)
        .env("FAKE_BRANCH", branch)
        .env("LAND_RELEASE", "1")
        .args(&["--no-manual", "."]);
    for (k, v) in env {
        run = run.env(k, v);
    }
    run.go()
}

/// 1. a rebased own branch, its PR already open on the old head: pushed with a lease, land goes on.
pub fn a_rebased_branch_is_pushed_with_a_lease() {
    let world = World::new("push");
    let (r, o) = scenario(&world, "feat");
    std::fs::write(r.fake.join("pr"), "").expect("pr");
    newer_main(&r, &o);
    let old = git(&r.bare, &["rev-parse", "refs/heads/feat"]);
    let l = land(&world, &r, "feat", &[]);
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.err);
    let now = git(&r.bare, &["rev-parse", "refs/heads/feat"]);
    assert_ne!(now, old, "the rebased branch was not pushed");
    assert_eq!(
        now,
        git(&r.w, &["rev-parse", "feat"]),
        "remote feat is not the rebased head"
    );
    assert!(
        l.said(&["land: merged into"]),
        "land did not go on to the merge: {}",
        l.all()
    );
    assert_eq!(
        r.main_at(),
        git(&o, &["rev-parse", "HEAD"]),
        "origin main was touched"
    );
}

/// 2. the remote refuses the push: a line, exit 1.
pub fn a_refused_push_is_said() {
    let world = World::new("push");
    let (r, _) = scenario(&world, "nope");
    executable(
        &r.bare.join("hooks/pre-receive"),
        "#!/bin/sh\necho \"remote: hook says no\" >&2\nexit 1\n",
    );
    commit_file(&r.w, "b", "b\n", "feat: b");
    let l = land(&world, &r, "nope", &[]);
    assert_eq!(l.rc, 1, "land exited {}", l.rc);
    assert!(
        l.err.contains("land: push of nope refused"),
        "no refusal line: {}",
        l.err
    );
    assert!(
        l.err.contains("nothing landed"),
        "the refusal does not say nothing landed: {}",
        l.err
    );
    assert!(
        l.err.contains("hook says no"),
        "git's own reason was hidden: {}",
        l.err
    );
}

/// Case 3, a stale lease: another hand pushes to the branch after land looked at the remote (a git in front of the
/// real one does it just before the leased push) - land refuses, the other hand's commit stays; and land on main
/// stops before any push.
pub fn a_stale_lease_is_a_refusal() {
    let world = World::new("push");
    let (r, o) = scenario(&world, "lease");
    newer_main(&r, &o);
    world.fake("git");
    let o_dir = o.to_string_lossy().to_string();
    let l = land(
        &world,
        &r,
        "lease",
        &[("FAKE_MOVE_REMOTE", "1"), ("FAKE_O", &o_dir)],
    );
    world.unfake("git");
    assert_eq!(l.rc, 1, "land exited {}: {}", l.rc, l.err);
    assert!(
        l.err.contains("land: push of lease refused"),
        "no refusal line for the stale lease: {}",
        l.err
    );
    assert_eq!(
        git(&r.bare, &["log", "-1", "--format=%s", "refs/heads/lease"]),
        "feat: x",
        "the other hand's commit on the remote branch was overwritten"
    );
    git(&r.w, &["checkout", "-q", "main"]);
    let l = world
        .land(&r.w)
        .env("FAKE_DIR", &r.fake)
        .env("FAKE_BRANCH", "main")
        .args(&["--no-manual", "."])
        .go();
    assert!(
        l.rc == 2 && l.said(&["on main - nothing to land"]),
        "land on main did not stop with its refusal (rc={}): {}",
        l.rc,
        l.all()
    );
}

/// 4. gh pr create fails: a line, exit 1.
pub fn a_failed_pr_create_is_said() {
    let world = World::new("push");
    let (r, _) = scenario(&world, "mk");
    let l = land(&world, &r, "mk", &[("FAKE_CREATE_FAIL", "1")]);
    assert_eq!(l.rc, 1, "land exited {}", l.rc);
    assert!(
        crate::world::said_in(&l.err, &["land: ", "pull request"]),
        "no line about the failed pull request: {}",
        l.err
    );
}

/// 5. gh pr merge fails, plain and admin: a line, exit 1.
pub fn a_failed_merge_is_said() {
    let world = World::new("push");
    let (r, _) = scenario(&world, "mg");
    let l = land(&world, &r, "mg", &[("FAKE_MERGE_FAIL", "1")]);
    assert_eq!(l.rc, 1, "land exited {}", l.rc);
    assert!(
        l.err.contains("land: merge of 1 refused"),
        "no line about the failed merge: {}",
        l.err
    );
}

/// 5b. the plain merge fails, the admin retry works: land goes on.
pub fn an_admin_retry_that_works_goes_on() {
    let world = World::new("push");
    let (r, _) = scenario(&world, "mg2");
    let l = land(&world, &r, "mg2", &[("FAKE_MERGE_PLAIN_FAIL", "1")]);
    assert!(
        l.rc == 0 && l.said(&["land: merged into"]),
        "rc={} {}",
        l.rc,
        l.all()
    );
}

/// 5c. both merges fail but the PR shows merged: land goes on.
pub fn a_merge_that_stands_goes_on() {
    let world = World::new("push");
    let (r, _) = scenario(&world, "mg3");
    let l = land(&world, &r, "mg3", &[("FAKE_MERGE_FAIL_BUT_MERGED", "1")]);
    assert!(
        l.rc == 0 && l.said(&["land: merged into"]),
        "rc={} {}",
        l.rc,
        l.all()
    );
}

/// 6. main cannot be pulled after the merge: a line, exit 1.
pub fn a_failed_pull_of_main_is_said() {
    let world = World::new("push");
    let (r, _) = scenario(&world, "pl");
    let l = land(&world, &r, "pl", &[("FAKE_MERGE_BREAKS_ORIGIN", "1")]);
    assert_eq!(l.rc, 1, "land exited {}", l.rc);
    assert!(
        l.err
            .contains("land: the merge went through, but updating main here failed"),
        "no line about the failed pull of main: {}",
        l.err
    );
}

/// 7. someone else pushed to the branch since this clone last looked: their commit is never overwritten.
pub fn a_foreign_commit_is_never_overwritten() {
    let world = World::new("push");
    let (r, o) = scenario(&world, "fo");
    git(&o, &["fetch", "-q", "origin"]);
    git(&o, &["checkout", "-q", "-B", "fo", "origin/fo"]);
    commit_file(&o, "f", "f\n", "feat: foreign");
    git(&o, &["push", "-q", "origin", "fo"]);
    commit_file(&r.w, "m", "m\n", "feat: mine");
    let l = land(&world, &r, "fo", &[]);
    assert_eq!(l.rc, 1, "land exited {}", l.rc);
    assert!(
        l.err.contains("land: push of fo refused"),
        "no refusal line: {}",
        l.err
    );
    assert_eq!(
        git(&r.bare, &["log", "-1", "--format=%s", "refs/heads/fo"]),
        "feat: foreign",
        "the foreign commit on the remote branch was overwritten"
    );
}

/// 8. the release-PR lookup fails (a repository that releases with release-plz): a line, exit 1.
pub fn a_failed_release_lookup_is_said() {
    let world = World::new("push");
    let (r, o) = scenario(&world, "rl");
    commit_file(
        &o,
        ".github/workflows/r.yml",
        "name: r\non: push\njobs:\n  a:\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo release-plz\n",
        "ci: release",
    );
    git(&o, &["push", "-q", "origin", "HEAD:main"]);
    git(&r.w, &["fetch", "-q", "origin"]);
    git(&r.w, &["rebase", "-q", "origin/main"]);
    let l = land(&world, &r, "rl", &[]);
    assert_eq!(l.rc, 1, "land exited {}: {}", l.rc, l.all());
    assert!(
        l.err.contains("land: could not list the pull requests"),
        "no line about the failed pr list: {}",
        l.err
    );
}
