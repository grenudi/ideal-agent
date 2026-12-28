//! What a landing's builds leave (practice 48; lab-tools' owner, 2026-12-28): the shared target keeps the dependencies'
//! builds and not the repository's own, and the landed worktree keeps no build output - unless work not committed says
//! its owner is still there.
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
        "land-check:\n\tcargo build --offline --locked\n\tcargo build --offline --locked --release\n\tcargo build --offline --locked --manifest-path tool/Cargo.toml\n",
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

pub fn a_check_keeps_only_the_dependencies_builds() {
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
