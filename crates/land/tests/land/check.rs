//! land runs a repository's `make land-check` on the branch it is about to merge (was lab-machine's
//! tests/land-check.sh): a failing check - a tool missing on this host included - stops the landing before anything
//! is pushed and names why; a passing one lets it go on; no switch skips it. A gh that refuses everything.
use crate::world::{commit_file, git, World};

pub fn a_failing_check_stops_before_the_push() {
    let world = World::new("refuse");
    let s = world.at("s");
    std::fs::create_dir_all(&s).expect("s");
    git(&s, &["init", "-q", "--bare", "-b", "main", "o.git"]);
    git(&s, &["clone", "-q", "o.git", "w"]);
    let w = s.join("w");
    let bare = s.join("o.git");
    // the check needs a tool only some hosts have (docs' needs rhizoid >= 0.3.9); here: labtool
    commit_file(
        &w,
        "Makefile",
        "land-check:\n\t@command -v labtool >/dev/null 2>&1 || { echo \"land-check: no labtool on this host\" >&2; exit 1; }\n\t@labtool\n",
        "feat: base",
    );
    git(&w, &["push", "-q", "origin", "HEAD:main"]);
    git(&w, &["fetch", "-q", "origin"]);
    git(&w, &["checkout", "-q", "-b", "mine"]);
    commit_file(&w, "x", "x\n", "feat: a change");
    let pushed = || !git(&bare, &["for-each-ref", "refs/heads/mine"]).is_empty();
    let land = || world.land(&w).path_after("/usr/bin:/bin");

    // 1. the tool is missing: refused, named, nothing pushed
    let l = land().go();
    assert!(
        l.said(&["make land-check failed - nothing pushed"]),
        "1: a missing tool did not stop the landing: {}",
        l.all()
    );
    assert!(
        l.said(&["no labtool on this host"]),
        "1: the check's reason was not passed on: {}",
        l.all()
    );
    assert!(
        !pushed(),
        "1: the branch was pushed though land-check failed"
    );

    // 2. the tool is there but says no: refused the same way
    world.fake("labtool");
    let l = land().go();
    assert!(
        l.said(&["unknown field pins"]),
        "2: a failing tool did not stop the landing: {}",
        l.all()
    );
    assert!(!pushed(), "2: the branch was pushed though the tool failed");

    // 3. the tool passes: land goes on past the check (and stops later at the refusing gh)
    let l = land().env("FAKE_LABTOOL", "pass").go();
    assert!(
        l.said(&["make land-check passed"]),
        "3: a passing check was not reported: {}",
        l.all()
    );
    // its last lines are kept in the landing's output (lab-tools' landing-check builder, 2026-12-24)
    assert!(
        l.said(&["land-check said: checked crates: host, devlab (both changed)"]),
        "3: a passing check's last line is not shown: {}",
        l.all()
    );

    // 4. no switch skips it: LAND_CHECK=0, the old switch, still runs the check and refuses
    world.unfake("labtool");
    let l = land().env("LAND_CHECK", "0").go();
    assert!(
        l.said(&["make land-check failed - nothing pushed"]),
        "4: LAND_CHECK=0 skipped the check: {}",
        l.all()
    );

    // 5. a title too long is refused before the check, which can take minutes (lab-tools' owner, 2026-12-28)
    world.fake("labtool");
    commit_file(&w, "y", "y\n", &format!("feat: {}", "y".repeat(96)));
    let l = land().env("FAKE_LABTOOL", "pass").go();
    assert!(
        l.rc != 0 && l.said(&["a commit title is 102 characters"]) && !l.said(&["land-check"]),
        "5: the check ran before the title was read: {}",
        l.all()
    );
    // case 3 pushed the branch: what is new here is not on it
    assert_ne!(
        git(&bare, &["rev-parse", "refs/heads/mine"]),
        git(&w, &["rev-parse", "HEAD"]),
        "5: the commit was pushed"
    );
}
