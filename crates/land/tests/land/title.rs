//! The squash commit's title is a conventional commit, never the branch name (was lab-machine's
//! tests/land-title.sh; docs item land-squash-title-is-conventional; seen 2026-12-08 on grenudi/rust-lowering-chains-
//! lensed #6 and rust-ide-one #58: `gh pr create --fill` titles a PR of several commits with the branch name, and
//! GitHub's squash takes the PR title). A fake gh records each merge's arguments.
use crate::world::{commit_file, git, Landed, Repo, World};

/// A fresh origin and a clone on `branch` holding two commits: feat(x): y, then fix: z.
fn scenario(world: &World, branch: &str) -> Repo {
    let r = Repo::new(world, &branch.replace('/', "-"));
    git(
        &r.w,
        &["commit", "-q", "--allow-empty", "-m", "chore: init"],
    );
    git(&r.w, &["push", "-q", "origin", "main"]);
    git(&r.w, &["checkout", "-q", "-b", branch]);
    commit_file(&r.w, "a", "a\n", "feat(x): y");
    commit_file(&r.w, "b", "b\n", "fix: z");
    r
}

/// Lands with the PR titled `title`.
fn land(world: &World, r: &Repo, branch: &str, title: &str, plain_merge_fails: bool) -> Landed {
    let mut run = world
        .land(&r.w)
        .env("FAKE_DIR", &r.fake)
        .env("FAKE_BRANCH", branch)
        .env("FAKE_TITLE", title)
        .env("LAND_RELEASE", "0")
        .args(&["--no-manual", "."]);
    if plain_merge_fails {
        run = run.env("FAKE_MERGE_PLAIN_FAIL", "1");
    }
    run.go()
}

/// Each --subject the merges were given.
fn subjects(r: &Repo) -> Vec<String> {
    let args = r.fake_lines("merge");
    args.windows(2)
        .filter(|w| w[0] == "--subject")
        .map(|w| w[1].clone())
        .collect()
}

pub fn a_branch_named_pr_squashes_as_its_first_commit() {
    let world = World::new("title");
    let r = scenario(&world, "builder/x-y");
    let l = land(&world, &r, "builder/x-y", "builder/x-y", false);
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert_eq!(subjects(&r), ["feat(x): y (#1)"]);
}

pub fn a_conventional_title_is_kept() {
    let world = World::new("title");
    let r = scenario(&world, "two");
    let l = land(&world, &r, "two", "fix(a): b", false);
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert_eq!(subjects(&r), ["fix(a): b (#1)"]);
}

pub fn the_admin_retry_carries_the_subject() {
    let world = World::new("title");
    let r = scenario(&world, "three");
    let l = land(&world, &r, "three", "three", true);
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert_eq!(
        subjects(&r),
        ["feat(x): y (#1)", "feat(x): y (#1)"],
        "not both merges were given the subject"
    );
}

pub fn no_second_number() {
    let world = World::new("title");
    let r = scenario(&world, "four");
    land(&world, &r, "four", "fix(a): b (#1)", false);
    assert_eq!(subjects(&r), ["fix(a): b (#1)"]);
}
