//! land re-runs, once, a check stuck in_progress past its usual time whose job log has ended (was lab-machine's
//! tests/land-stuck.sh; 2026-11-24: walleye's land waited 72 minutes on a job that had passed and still showed
//! in_progress). The run is cancelled and seen completed before it is re-run - docs.github.com/en/rest/actions/
//! workflow-runs ("Cancel a workflow run", "Re-run a workflow") and the orchestration session's word, 2026-11-24, that
//! GitHub refuses a re-run while the run is in_progress; the fake gh refuses a re-run before a cancel to hold that
//! reading. A run already completed (google-walleye-lab#1416, 2026-11-28) is re-run directly, never cancelled.
use crate::world::{commit_file, git, Landed, Repo, World};

/// A fresh origin and a clone on `branch` with one commit, pushed.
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

/// Lands with a one-second limit.
fn land(world: &World, r: &Repo, branch: &str, env: &[(&str, &str)]) -> Landed {
    let mut run = world
        .land(&r.w)
        .env("FAKE_DIR", &r.fake)
        .env("FAKE_BRANCH", branch)
        .env("LAND_RELEASE", "0")
        .env("LAND_STUCK_AFTER", "1")
        .args(&["--no-manual", "."]);
    for (k, v) in env {
        run = run.env(k, v);
    }
    run.go()
}

fn reruns(r: &Repo) -> Vec<String> {
    r.fake_lines("reruns")
}

fn events(r: &Repo) -> Vec<String> {
    r.fake_lines("events")
}

/// 1. stuck and its log ended: re-run once (run 77), said, merged.
pub fn a_stall_with_its_log_ended_is_re_run() {
    let world = World::new("stuck");
    let r = scenario(&world, "one");
    let l = land(&world, &r, "one", &[("FAKE_LOG_ENDED", "1")]);
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert_eq!(reruns(&r), ["77"], "not one re-run of run 77");
    assert!(
        l.said(&["stuck in_progress", "log ended", "re-running run 77"]),
        "the re-run is not said: {}",
        l.all()
    );
    assert!(
        l.said(&["land: merged into"]),
        "land did not merge after the re-run: {}",
        l.all()
    );
}

/// 2. stuck but its log goes on (the job runs): no re-run; it passes at last (the "rerun" file stands for a pass).
pub fn a_running_job_is_waited_on() {
    let world = World::new("stuck");
    let r = scenario(&world, "two");
    let pass = r.fake.join("rerun");
    let passer = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(3));
        std::fs::write(pass, "").expect("pass");
    });
    let l = land(&world, &r, "two", &[]);
    passer.join().expect("the pass");
    assert!(reruns(&r).is_empty(), "a running job was re-run");
    assert!(!l.said(&["re-running"]), "land says it re-ran: {}", l.all());
    assert!(
        l.said(&["land: merged into"]),
        "land did not merge once the check passed: {}",
        l.all()
    );
}

/// 3. stuck again after the re-run: refused, one re-run only.
pub fn a_second_stall_refuses() {
    let world = World::new("stuck");
    let r = scenario(&world, "three");
    let l = land(
        &world,
        &r,
        "three",
        &[("FAKE_LOG_ENDED", "1"), ("FAKE_STUCK_FOR_EVER", "1")],
    );
    assert_ne!(l.rc, 0, "a second stall landed");
    assert_eq!(reruns(&r).len(), 1, "re-runs: {:?}", reruns(&r));
    assert!(
        l.said(&["stalled again after one re-run", "not merged"]),
        "no refusal line: {}",
        l.all()
    );
    assert!(!r.fake.join("merged").exists(), "merged");
}

/// 4. the usual time: one gh run list call, its median named (no LAND_STUCK_AFTER).
pub fn the_usual_time_is_read_once() {
    let world = World::new("stuck");
    let r = scenario(&world, "four");
    let l = land(
        &world,
        &r,
        "four",
        &[("FAKE_LOG_ENDED", "1"), ("LAND_STUCK_AFTER", "")],
    );
    assert_eq!(
        r.fake_lines("run-list").len(),
        1,
        "gh run list calls: {:?}",
        r.fake_lines("run-list")
    );
    assert!(
        l.said(&["checks usually take 60 s"]),
        "the usual time is not said: {}",
        l.all()
    );
}

/// 5. cancelled first, then re-run.
pub fn cancelled_before_re_run() {
    let world = World::new("stuck");
    let r = scenario(&world, "five");
    let l = land(&world, &r, "five", &[("FAKE_LOG_ENDED", "1")]);
    assert_eq!(events(&r), ["cancel", "rerun"]);
    assert!(
        l.said(&["run 77 cancelled; waiting"]),
        "the cancel is not said: {}",
        l.all()
    );
    assert!(
        l.said_line("land: re-running run 77"),
        "the re-run is not said: {}",
        l.all()
    );
    assert!(l.said(&["land: merged into"]), "no merge: {}", l.all());
}

/// 6. a refused cancel stops, with no re-run.
pub fn a_refused_cancel_stops() {
    let world = World::new("stuck");
    let r = scenario(&world, "six");
    let l = land(
        &world,
        &r,
        "six",
        &[("FAKE_LOG_ENDED", "1"), ("FAKE_CANCEL_REFUSED", "1")],
    );
    assert_ne!(l.rc, 0, "landed");
    assert!(reruns(&r).is_empty(), "re-run after a refused cancel");
    assert!(
        l.said(&["cancel of run 77 was refused", "not merged"]),
        "no refusal line: {}",
        l.all()
    );
}

/// 7. a run that never completes after the cancel: a bounded wait, then it stops.
pub fn a_run_that_never_completes_stops() {
    let world = World::new("stuck");
    let r = scenario(&world, "seven");
    let l = land(
        &world,
        &r,
        "seven",
        &[
            ("FAKE_LOG_ENDED", "1"),
            ("FAKE_NEVER_COMPLETES", "1"),
            ("LAND_CANCEL_WAIT", "10"),
        ],
    );
    assert_ne!(l.rc, 0, "landed");
    assert!(
        reruns(&r).is_empty(),
        "re-run of a run that never completed"
    );
    assert!(
        l.said(&["did not complete within 10 s", "not merged"]),
        "no bound line: {}",
        l.all()
    );
}

/// 8. a run already completed with one job left in_progress: re-run directly, no cancel, each step said, merged.
pub fn a_completed_run_is_re_run_directly() {
    let world = World::new("stuck");
    let r = scenario(&world, "eight");
    let l = land(
        &world,
        &r,
        "eight",
        &[("FAKE_LOG_ENDED", "1"), ("FAKE_RUN_COMPLETED", "1")],
    );
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert_eq!(events(&r), ["rerun"]);
    assert!(
        l.said(&["run 77 is already completed"]),
        "the direct re-run is not said: {}",
        l.all()
    );
    assert!(
        l.said_line("land: re-running run 77"),
        "the re-run is not said"
    );
    assert!(l.said(&["land: merged into"]), "no merge: {}", l.all());
}

/// 9. the completed run stalls again after its one re-run: refused, one re-run only.
pub fn a_completed_run_stalling_again_refuses() {
    let world = World::new("stuck");
    let r = scenario(&world, "nine");
    let l = land(
        &world,
        &r,
        "nine",
        &[
            ("FAKE_LOG_ENDED", "1"),
            ("FAKE_RUN_COMPLETED", "1"),
            ("FAKE_STUCK_FOR_EVER", "1"),
        ],
    );
    assert_ne!(l.rc, 0, "a second stall landed");
    assert_eq!(reruns(&r).len(), 1, "re-runs: {:?}", reruns(&r));
    assert!(
        l.said(&["stalled again after one re-run", "not merged"]),
        "no refusal line: {}",
        l.all()
    );
}

/// Case ten: in_progress for ever, its job's log never readable as ended (google-walleye-lab #2036, 2026-12-23:
/// land waited 12 hours). A bounded number of looks past the limit, then a refusal naming it; never a wait without end.
pub fn a_check_stuck_with_nothing_to_re_run_refuses_in_time() {
    let world = World::new("stuck");
    let r = scenario(&world, "ten");
    let l = land(&world, &r, "ten", &[("FAKE_STUCK_FOR_EVER", "1")]);
    assert_ne!(l.rc, 0, "landed");
    assert!(reruns(&r).is_empty(), "re-run without an ended log");
    assert!(
        l.said(&[
            "is still not done after",
            "none can be re-run as stuck",
            "not merged"
        ]),
        "no bounded refusal: {}",
        l.all()
    );
}

/// Case eleven: as case ten, and every third watch breaks. The looks past the limit are counted across the broken
/// watches, never from the start again: the refusal comes after the same eight.
pub fn a_broken_watch_does_not_start_the_looks_again() {
    let world = World::new("stuck");
    let r = scenario(&world, "eleven");
    let env = [
        ("FAKE_STUCK_FOR_EVER", "1"),
        ("FAKE_WATCH_BREAKS_EACH", "3"),
        ("FAKE_ROLLUPS", "IN_PROGRESS"),
    ];
    let l = land(&world, &r, "eleven", &env);
    assert_ne!(l.rc, 0, "landed");
    assert!(
        l.said(&["is still not done after 8 looks", "not merged"]),
        "{}",
        l.all()
    );
    assert_eq!(r.fake_lines("watches").len(), 11, "{}", l.all());
}
