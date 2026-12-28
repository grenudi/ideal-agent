//! What a landing's builds leave (practice 48; lab-tools' owner, 2026-12-28): the shared target keeps what the next
//! check can use, and not the repository's own builds once it is large; the landed worktree keeps no build output -
//! unless work not committed says its owner is still there.
use crate::world::{commit_file, git, run, write, Landed, Repo, World};
use std::path::{Path, PathBuf};

/// A workspace whose one member `own` depends on `dep`, a crate outside it, and whose check builds it with real cargo.
fn scenario(world: &World) -> (Repo, PathBuf) {
    let r = Repo::new(world, "crates");
    let dep = r.s.join("dep");
    write(
        &dep.join("Cargo.toml"),
        "[package]\nname = \"outer-dep\"\nversion = \"1.0.0\"\nedition = \"2021\"\n[workspace]\n",
    );
    write(&dep.join("src/lib.rs"), "pub fn n() -> u8 { 1 }\n");
    let manifest = format!(
        "[package]\nname = \"own-crate\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n[dependencies]\nouter-dep = {{ path = {:?} }}\n",
        dep.display().to_string()
    );
    write(&r.w.join("Cargo.toml"), &manifest);
    write(
        &r.w.join("src/main.rs"),
        "fn main() { println!(\"{}\", outer_dep::n()); }\n",
    );
    write(&r.w.join(".gitignore"), "target/\nkept/\n");
    run(&r.w, "cargo", &["generate-lockfile", "--offline"]);
    // a second workspace, built into the same target
    let tool = r.w.join("tool");
    write(
        &tool.join("Cargo.toml"),
        "[package]\nname = \"own-crate-tool\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n",
    );
    write(&tool.join("src/main.rs"), "fn main() {}\n");
    run(&tool, "cargo", &["generate-lockfile", "--offline"]);
    git(&r.w, &["add", "."]);
    commit_file(
        &r.w,
        "Makefile",
        // 7 MB that are nobody's crate: the target is over half of the 12M limit below, and under it without ours
        "land-check:\n\tcargo build --offline --locked\n\tcargo build --offline --locked --release\n\tcargo build --offline --locked --manifest-path tool/Cargo.toml\n\thead -c 7000000 /dev/urandom > $$CARGO_TARGET_DIR/blob\n",
        "chore: init",
    );
    git(&r.w, &["push", "-q", "origin", "main"]);
    // a worktree of its own, as `branch` makes it
    let wt = r.s.join("wt");
    git(
        &r.w,
        &["worktree", "add", "-q", "-b", "one", &wt.to_string_lossy()],
    );
    commit_file(&wt, "a", "a\n", "feat: a");
    // into each one's own target, whatever CARGO_TARGET_DIR says (land's own check sets it)
    let build = ["build", "-q", "--offline", "--locked", "--target-dir"];
    for at in [&wt, &r.w] {
        run(at, "cargo", &[&build[..], &["target"]].concat());
    }
    write(&wt.join("kept/notes"), "ignored, and not cargo's\n");
    assert!(wt.join("target/.rustc_info.json").is_file());
    (r, wt)
}

fn land(world: &World, r: &Repo, wt: &Path) -> Landed {
    let l = world
        .land(wt)
        .env("FAKE_DIR", &r.fake)
        .env("FAKE_BARE", &r.bare)
        .env("FAKE_BRANCH", "one")
        .env("LAND_RELEASE", "0")
        .env("LAND_CACHE_LIMIT", "12M")
        .args(&["--route", "local", "."])
        .go();
    assert_eq!(l.rc, 0, "the landing failed: {}", l.all());
    l
}

/// The files under `at` whose name holds `part`.
fn named(at: &Path, part: &str) -> usize {
    let mut todo = vec![at.to_path_buf()];
    let mut n = 0;
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                todo.push(e.path());
            } else if e.file_name().to_string_lossy().contains(part) {
                n += 1;
            }
        }
    }
    n
}

/// A target over half of the cache's limit loses the repository's own builds after the check.
pub fn a_large_target_keeps_only_the_dependencies_builds() {
    let world = World::new("local");
    let (r, wt) = scenario(&world);
    let l = land(&world, &r, &wt);
    let cache = world.cache.join("land");
    assert!(
        named(&cache, "outer_dep") > 0,
        "the dependency's build went too: {}",
        l.all()
    );
    assert_eq!(
        named(&cache, "own_crate") + named(&cache, "own-crate"),
        0,
        "the repository's own builds stayed: {}",
        l.all()
    );
}

/// The next landing's check builds only what changed, in a worktree that is a fresh one all the same - and never
/// takes an old build for a new tree: not when a file goes back to what it was two landings ago, nor when a check
/// wrote to one while it ran (lab-tools' owner, 2026-12-28: each landing built all of its crates again).
pub fn a_check_builds_again_only_what_changed() {
    let main_that = |says: &str| format!("fn main() {{ println!(\"{says}\"); }}\n");
    let world = World::new("local");
    let r = Repo::new(&world, "again");
    for (name, says) in [("still", "still"), ("moving", "one")] {
        write(
            &r.w.join(name).join("Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
        write(&r.w.join(name).join("src/main.rs"), &main_that(says));
    }
    write(
        &r.w.join("Cargo.toml"),
        "[workspace]\nmembers = [\"still\", \"moving\"]\nresolver = \"2\"\n",
    );
    write(&r.w.join(".gitignore"), "target/\nleft\n");
    // GitHub runs the same check from nothing: only then are old times given
    write(
        &r.w.join(".github/workflows/ci.yml"),
        "name: ci\non: pull_request\njobs:\n  a:\n    runs-on: ubuntu-latest\n    steps:\n      - run: make land-check\n",
    );
    run(&r.w, "cargo", &["generate-lockfile", "--offline"]);
    // what cargo built (Compiling) and what the program says go to a log outside. While `broken` is there the check
    // tries a source of its own and puts the committed one back after
    let (log, broken) = (r.s.join("log"), r.s.join("broken"));
    let lines = [
        "test ! -e left && touch left".to_string(),
        format!(
            "if [ -e {b} ]; then mv moving/src/main.rs {b}.was && cp {b} moving/src/main.rs; fi",
            b = broken.display()
        ),
        format!("cargo build --offline --locked 2>>{}", log.display()),
        format!(
            "if [ -e {b} ]; then mv {b}.was moving/src/main.rs; fi",
            b = broken.display()
        ),
        format!("$$CARGO_TARGET_DIR/debug/moving >>{}", log.display()),
    ];
    git(&r.w, &["add", "."]);
    commit_file(
        &r.w,
        "Makefile",
        &format!("land-check:\n\t{}\n", lines.join("\n\t")),
        "chore: init",
    );
    git(&r.w, &["push", "-q", "origin", "main"]);
    let landed = |n: usize, file: &str, text: &str| {
        let branch = format!("b{n}");
        git(&r.w, &["fetch", "-q", "origin"]);
        git(
            &r.w,
            &["checkout", "-q", "--no-track", "-b", &branch, "origin/main"],
        );
        commit_file(&r.w, file, text, &format!("feat: change {n}"));
        let _ = std::fs::remove_file(&log);
        let l = world
            .land(&r.w)
            .env("FAKE_DIR", &r.fake)
            .env("FAKE_BARE", &r.bare)
            .env("FAKE_BRANCH", &branch)
            .env("LAND_RELEASE", "0")
            .env("FAKE_LOCAL_CI", "1")
            .env("FAKE_ROLLUPS", "SUCCESS")
            .args(&["--route", "local", "."])
            .go();
        assert_eq!(l.rc, 0, "landing {n} failed: {}", l.all());
        std::fs::read_to_string(&log).expect("the check's log")
    };
    let moving = "moving/src/main.rs";
    let first = landed(1, "a", "a\n");
    assert!(
        first.contains("Compiling still") && first.contains("Compiling moving"),
        "{first}"
    );
    assert!(
        !first.contains("debuginfo"),
        "built with debug information, five times the size: {first}"
    );
    // what an older land left beside it goes
    let place = std::fs::read_dir(world.cache.join("land"))
        .expect("the cache")
        .flatten()
        .find(|e| e.file_name().to_string_lossy().starts_with("w-"))
        .expect("the clone's folder")
        .path();
    write(&place.join("target-own/debug/old"), "old\n");
    let second = landed(2, moving, &main_that("two"));
    assert!(!place.join("target-own").exists() && place.join("target-lean").is_dir());
    assert!(
        !second.contains("Compiling still"),
        "an unchanged crate was built again: {second}"
    );
    assert!(second.ends_with("two\n"), "an old build was run: {second}");
    let back = landed(3, moving, &main_that("one"));
    assert!(back.ends_with("one\n"), "an old build was run: {back}");
    // the check wrote a file (left) into the worktree each time, and the next one is a fresh one
    let other = landed(4, "a", "b\n");
    assert!(
        other.contains("Compiling still") && other.contains("Compiling moving"),
        "a file cargo may not follow changed, and old builds were trusted: {other}"
    );
    // put back with the time it had: only what git and the programs cannot set tells
    let still = "still/src/main.rs";
    write(&broken, &main_that("broken"));
    let tried = landed(5, still, &main_that("5"));
    assert!(tried.ends_with("broken\n"), "{tried}");
    std::fs::remove_file(&broken).expect("the try ends");
    // and that build was made by a clock an hour fast, set right since: no new time is later than it
    let hour = std::time::Duration::from_secs(3600);
    let mut todo = vec![world.cache.join("land")];
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                todo.push(e.path());
            } else if let Ok(f) = std::fs::File::open(e.path()) {
                let made = f.metadata().and_then(|m| m.modified()).expect("its time");
                f.set_modified(made + hour).expect("its time set");
            }
        }
    }
    let after = landed(6, still, &main_that("6"));
    assert!(
        after.ends_with("one\n"),
        "the build of a source the check had put back was run: {after}"
    );
}

pub fn a_landed_worktree_keeps_no_build_output() {
    let world = World::new("local");
    let (r, wt) = scenario(&world);
    let l = land(&world, &r, &wt);
    assert!(
        !wt.join("target").exists(),
        "the landed worktree kept its target: {}",
        l.all()
    );
    assert!(
        l.said(&["land: landed, so its build output went: ", "wt/target"]),
        "it is not said: {}",
        l.all()
    );
    assert!(
        wt.join("kept/notes").is_file(),
        "an ignored folder that is not cargo's went"
    );
    assert!(
        r.w.join("target").is_dir(),
        "the clone's main checkout lost its target"
    );
}

/// A program still running from the landed worktree's target (a test, a build begun beside the landing) keeps it.
pub fn a_build_in_use_stays() {
    let world = World::new("local");
    let (r, wt) = scenario(&world);
    let mut at_work = std::process::Command::new("sleep")
        .arg("60")
        .current_dir(wt.join("target"))
        .spawn()
        .expect("a program at work");
    let l = land(&world, &r, &wt);
    at_work.kill().expect("it was running");
    at_work.wait().expect("it ended");
    assert!(
        wt.join("target").is_dir(),
        "the target went from under a running program: {}",
        l.all()
    );
    assert!(l.said(&["is in use and stays"]), "not said: {}", l.all());
}

pub fn work_not_committed_keeps_its_builds() {
    let world = World::new("local");
    let (r, wt) = scenario(&world);
    write(&wt.join("next"), "the next piece, begun\n");
    let l = land(&world, &r, &wt);
    assert!(
        wt.join("target").is_dir(),
        "the builds of work still under way went: {}",
        l.all()
    );
}
