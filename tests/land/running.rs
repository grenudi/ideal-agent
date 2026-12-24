//! A landing says it runs before anything slow, and a second land on the same branch is refused while the first
//! runs (backlog land-says-it-runs; lab-tools' owner, 2026-12-23): the first holds an exclusive lock the kernel lets
//! go when it ends, however it ends. A gh that refuses everything: the landing stops at its first GitHub step.
use crate::world::{commit_file, git, World};

pub fn a_second_land_on_a_branch_is_refused_while_one_runs() {
    let world = World::new("refuse");
    let s = world.at("s");
    std::fs::create_dir_all(&s).expect("s");
    git(&s, &["init", "-q", "--bare", "-b", "main", "o.git"]);
    git(&s, &["clone", "-q", "o.git", "w"]);
    let w = s.join("w");
    commit_file(&w, "a", "a\n", "feat: base");
    git(&w, &["push", "-q", "origin", "HEAD:main"]);
    git(&w, &["fetch", "-q", "origin"]);
    git(&w, &["checkout", "-q", "-b", "mine"]);
    commit_file(&w, "x", "x\n", "feat: a change");
    let lock = w.join(".git/land-running/mine.lock");

    // another land holds the branch - here, this test's process holds its lock
    let held = ideal_agent::land::cache::hold(&lock, false, false).expect("the lock");
    std::fs::write(&lock, "pid 4242, since 2026-12-24T10:00:00+01:00\n").expect("who");
    let l = world.land(&w).go();
    assert!(
        l.said(&["another land is running on mine (pid 4242", "nothing done"]),
        "a second land was not refused: {}",
        l.all()
    );

    // the other has ended (its lock let go): this one goes on, says its first line, and lets go at its end
    drop(held);
    let l = world.land(&w).go();
    assert!(
        l.said(&["land: landing mine", "each step is said as it goes"]),
        "the landing's first line was not said: {}",
        l.all()
    );
    assert!(
        ideal_agent::land::cache::hold(&lock, false, false).is_some(),
        "the lock outlived its landing"
    );

    // a release is held across the repository: another land releasing - from whatever branch - refuses this one's
    // (held only once a release is made: the repository has a release workflow)
    std::fs::create_dir_all(w.join(".github/workflows")).expect("workflows");
    std::fs::write(
        w.join(".github/workflows/release.yml"),
        "on: push\njobs:\n  release:\n    steps:\n      - uses: release-plz/action@v0\n",
    )
    .expect("workflow");
    let release = w.join(".git/land-running/.release.lock");
    let held = ideal_agent::land::cache::hold(&release, false, false).expect("the release lock");
    let l = world.land(&w).args(&["--release", "."]).go();
    assert!(
        l.said(&["another land is running a release here", "nothing done"]),
        "a second release was not refused: {}",
        l.all()
    );
    drop(held);
}

/// land says the version it runs, and lands nothing: what a pin check asks (backlog land-says-its-version).
pub fn land_says_its_version() {
    let world = World::new("refuse");
    let s = world.at("v");
    std::fs::create_dir_all(&s).expect("v");
    let l = world.land(&s).args(&["--version"]).go();
    assert_eq!(l.rc, 0, "land --version exited {}: {}", l.rc, l.all());
    assert!(
        l.said_line(&format!("land {}", env!("CARGO_PKG_VERSION"))),
        "the version was not said: {}",
        l.all()
    );
}

/// A landing nobody named says so at its start (backlog pin-job-signs): the job or session that ran it sees the gap.
pub fn an_unnamed_landing_says_so() {
    let world = World::new("refuse");
    let s = world.at("u");
    std::fs::create_dir_all(&s).expect("u");
    git(&s, &["init", "-q", "--bare", "-b", "main", "o.git"]);
    git(&s, &["clone", "-q", "o.git", "w"]);
    let w = s.join("w");
    commit_file(&w, "a", "a\n", "feat: base");
    git(&w, &["push", "-q", "origin", "HEAD:main"]);
    git(&w, &["checkout", "-q", "-b", "mine"]);
    commit_file(&w, "x", "x\n", "feat: a change");
    let l = world.land(&w).env("AGENT_NAME", "").go();
    assert!(
        l.said(&["no AGENT_NAME", "Landed-by: unknown"]),
        "an unnamed landing did not say so: {}",
        l.all()
    );
    let named = world.land(&w).go();
    assert!(
        !named.said(&["no AGENT_NAME"]),
        "a named landing said it was unnamed: {}",
        named.all()
    );
}
