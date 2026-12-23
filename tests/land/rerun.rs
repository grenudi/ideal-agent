//! land merges only on checks that passed (backlog land-merges-on-a-rerun). lab-tools #890, 2026-12-23: its check
//! "build, test, lint" stalled, its run was cancelled and its job re-run, and land said "checks passed" and merged
//! while the check was in_progress again - gh's watch counts a cancelled check as neither failed nor pending. The
//! checks are read from the rollup after the watch and again right before the merge; a check passes only by a
//! conclusion of success, skipped or neutral.
use crate::world::{commit_file, git, Landed, Repo, World};

fn scenario(world: &World, branch: &str) -> Repo {
    let r = Repo::new(world, branch);
    git(
        &r.w,
        &["commit", "-q", "--allow-empty", "-m", "chore: init"],
    );
    git(&r.w, &["push", "-q", "origin", "main"]);
    git(&r.w, &["checkout", "-q", "-b", branch]);
    commit_file(&r.w, "a", "a\n", "feat: a");
    git(&r.w, &["push", "-q", "-u", "origin", branch]);
    r
}

fn land(world: &World, r: &Repo, branch: &str, rollups: &str) -> Landed {
    land_with(world, r, branch, rollups, &[])
}

fn land_with(world: &World, r: &Repo, branch: &str, rollups: &str, env: &[(&str, &str)]) -> Landed {
    let mut run = world
        .land(&r.w)
        .env("FAKE_DIR", &r.fake)
        .env("FAKE_BRANCH", branch)
        .env("FAKE_ROLLUPS", rollups)
        .env("LAND_RELEASE", "0")
        .args(&["--no-manual", "."]);
    for (k, v) in env {
        run = run.env(k, v);
    }
    run.go()
}

/// The merges the fake was asked for (a merge's body spans lines: one is a line that opens with the command).
fn merges(r: &Repo) -> Vec<String> {
    r.fake_lines("merges")
        .into_iter()
        .filter(|l| l.starts_with("pr merge"))
        .collect()
}

/// #890 as it went: cancelled when the watch ended, in_progress after the re-run, then passed. land waits through
/// both and merges only after the pass, on the head commit it read.
pub fn a_cancelled_then_re_run_check_is_waited_on() {
    let world = World::new("rerun");
    let r = scenario(&world, "rerun-wait");
    // the commit checked here, before land goes back to main
    let here = git(&r.w, &["rev-parse", "HEAD"]);
    let l = land(&world, &r, "rerun-wait", "CANCELLED,IN_PROGRESS,SUCCESS");
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert!(
        l.said(&["build, test, lint"]),
        "the waited check is not named: {}",
        l.all()
    );
    let merges = merges(&r);
    assert_eq!(merges.len(), 1, "not one merge: {merges:?}");
    assert!(
        merges[0].contains(&format!("--match-head-commit {here}")),
        "the merge is not tied to the head checked here ({here}): {merges:?}"
    );
    assert!(
        r.fake_lines("rollup-reads").len() >= 4,
        "the checks were not read again before the merge: {}",
        l.all()
    );
}

/// A check passed when the watch ended but is in_progress again right before the merge: not merged.
pub fn a_check_running_again_at_the_merge_stops_it() {
    let world = World::new("rerun");
    let r = scenario(&world, "rerun-late");
    // reads: the head, after the watch, right before the merge
    let l = land(&world, &r, "rerun-late", "SUCCESS,SUCCESS,IN_PROGRESS");
    assert_ne!(l.rc, 0, "land merged: {}", l.all());
    assert!(
        r.fake_lines("merges").is_empty(),
        "a merge was made: {}",
        l.all()
    );
    assert!(
        l.said(&["not merged"]),
        "the refusal is not said: {}",
        l.all()
    );
}

/// A failed conclusion in the rollup refuses, though the watch ended well.
pub fn a_failed_check_in_the_rollup_refuses() {
    let world = World::new("rerun");
    let r = scenario(&world, "rerun-fail");
    let l = land(&world, &r, "rerun-fail", "FAILURE");
    assert_ne!(l.rc, 0, "land merged: {}", l.all());
    assert!(r.fake_lines("merges").is_empty(), "a merge was made");
    assert!(
        l.said(&["build, test, lint", "not merged"]),
        "the failed check is not named: {}",
        l.all()
    );
}

/// The plain merge refused (a protected branch) and a check re-run before the --admin retry: the bypass is never
/// taken over it - the checks are judged again before each try.
pub fn a_re_run_before_the_admin_retry_stops_it() {
    let world = World::new("rerun");
    let r = scenario(&world, "rerun-admin");
    let l = land_with(
        &world,
        &r,
        "rerun-admin",
        "SUCCESS,SUCCESS,SUCCESS,IN_PROGRESS",
        &[("FAKE_PLAIN_MERGE_REFUSED", "1")],
    );
    assert_ne!(l.rc, 0, "land merged: {}", l.all());
    let m = merges(&r);
    assert!(
        m.iter().all(|l| !l.contains("--admin")),
        "--admin was taken over a re-run check: {m:?}"
    );
}

/// The PR's head moved after its checks passed (a push by another): not merged, whatever its own checks say.
pub fn a_moved_head_is_never_merged() {
    let world = World::new("rerun");
    let r = scenario(&world, "rerun-moved");
    let here = git(&r.w, &["rev-parse", "HEAD"]);
    let heads = format!("{here},{here},bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb");
    let l = land_with(
        &world,
        &r,
        "rerun-moved",
        "SUCCESS",
        &[("FAKE_HEADS", &heads)],
    );
    assert_ne!(l.rc, 0, "land merged: {}", l.all());
    assert!(merges(&r).is_empty(), "a merge was made: {}", l.all());
    assert!(
        l.said(&["head moved"]),
        "the moved head is not said: {}",
        l.all()
    );
    // and a PR whose head is not the commit checked here is never judged at all
    let r = scenario(&world, "rerun-other");
    let l = land_with(
        &world,
        &r,
        "rerun-other",
        "SUCCESS",
        &[("FAKE_HEADS", "cccccccccccccccccccccccccccccccccccccccc")],
    );
    assert_ne!(l.rc, 0, "land merged another's head: {}", l.all());
    assert!(merges(&r).is_empty(), "a merge was made: {}", l.all());
}

/// A check seen when the checks passed, gone from the rollup right before the merge: missing, not passed.
pub fn a_check_gone_missing_stops_the_merge() {
    let world = World::new("rerun");
    let r = scenario(&world, "rerun-missing");
    let l = land(&world, &r, "rerun-missing", "SUCCESS,SUCCESS,MISSING");
    assert_ne!(l.rc, 0, "land merged: {}", l.all());
    assert!(merges(&r).is_empty(), "a merge was made: {}", l.all());
    assert!(
        l.said(&["build, test, lint (missing)"]),
        "the missing check is not named: {}",
        l.all()
    );
}

/// A failed run and a later one on the same head that passed (a title edited and its check run again): the newest
/// says, and land merges.
pub fn the_newest_run_of_a_check_says() {
    let world = World::new("rerun");
    let r = scenario(&world, "rerun-newest");
    let l = land(&world, &r, "rerun-newest", "SUPERSEDED");
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert_eq!(merges(&r).len(), 1, "not merged: {}", l.all());
}
