//! A repository released here (decision 2026-12-09-releases-made-locally; grenudi/one-research research
//! github-as-a-mirror): a release-plz config and no release-plz workflow. After the change lands, land runs
//! release-plz release-pr on origin's main with its GitHub token, lands the release PR by the repository's route,
//! then release-plz release on the main it landed. release-plz's own behaviour the fake keeps is read from its
//! source (release_plz_core 0.43.0, src/command/release_pr/mod.rs: release-pr refuses a detached HEAD and opens
//! its PR against the branch it is on; release-plz 0.4.3 src/main.rs: `--output json` prints {"prs": [...]} and
//! {"releases": [...]} alone on stdout).
use crate::fakes::RELEASE_BRANCH;
use crate::world::{commit_file, git, Landed, Repo, World};

/// A fresh origin whose main declares `land-check: true` and keeps release-plz.toml, and a clone on `branch` with
/// one commit (file a).
fn scenario(world: &World, branch: &str) -> Repo {
    let r = Repo::new(world, branch);
    commit_file(&r.w, "Makefile", "land-check:\n\ttrue\n", "chore: init");
    commit_file(
        &r.w,
        "release-plz.toml",
        "[workspace]\n",
        "chore: release-plz",
    );
    git(&r.w, &["push", "-q", "origin", "main"]);
    git(&r.w, &["checkout", "-q", "-b", branch]);
    commit_file(&r.w, "a", "a\n", "feat: a");
    r
}

fn release_world() -> World {
    let w = World::new("release");
    w.fake("rustc");
    w.fake("release-plz");
    w
}

/// Cargo's home in the world, with a crates.io token placed as `cargo login` places it, or none.
fn cargo_home(world: &World, token: bool) -> std::path::PathBuf {
    let home = world.home.join(".cargo");
    std::fs::create_dir_all(&home).expect("cargo home");
    if token {
        crate::world::write(
            &home.join("credentials.toml"),
            "[registry]\ntoken = \"cio_FAKE\"\n",
        );
    }
    home
}

fn land(world: &World, r: &Repo, branch: &str, route: &str, env: &[(&str, &str)]) -> Landed {
    let mut run = world
        .land(&r.w)
        .env("FAKE_DIR", &r.fake)
        .env("FAKE_BARE", &r.bare)
        .env("FAKE_BRANCH", branch)
        .env("CARGO_HOME", world.home.join(".cargo"))
        .env("CARGO_REGISTRY_TOKEN", "")
        .args(&["--route", route, "."]);
    for (k, v) in env {
        run = run.env(k, v);
    }
    run.go()
}

/// The fake release-plz's calls whose verb is `verb`.
fn calls(r: &Repo, verb: &str) -> Vec<String> {
    r.fake_lines("release-plz")
        .into_iter()
        .filter(|l| l.starts_with(&format!("{verb} ")))
        .collect()
}

/// Asserts the release made here: release-pr once, on the branch main, with the token, its copies and target under
/// land's cache; release once, on main as it stands after the release PR landed; said.
fn released_here(world: &World, r: &Repo, l: &Landed) {
    let pr = calls(r, "release-pr");
    assert_eq!(pr.len(), 1, "release-pr not run once: {pr:?}\n{}", l.all());
    let cache = world.cache.join("land").to_string_lossy().to_string();
    assert!(
        crate::world::said_in(
            &pr[0],
            &[
                "token=set",
                &format!("tmp={cache}"),
                &format!("target={cache}"),
                "branch=main"
            ]
        ),
        "release-pr not run on main with the token, on disk under land's cache: {}",
        pr[0]
    );
    let main = r.main_at();
    // the local route squashes it here (#7 in its title); the fake GitHub's merge moves main to the branch
    let subject = git(&r.bare, &["log", "-1", "--format=%s", "refs/heads/main"]);
    assert!(
        subject.starts_with("chore: release v0.2.0"),
        "main is not the release PR: {subject}"
    );
    let rel = calls(r, "release");
    assert_eq!(rel.len(), 1, "release not run once: {rel:?}\n{}", l.all());
    assert!(
        rel[0].contains(&format!("at={main}")) && rel[0].contains("token=set"),
        "release not run on the main the release PR landed ({main}): {}",
        rel[0]
    );
    assert!(
        l.said(&["release PR 7", "made here by release-plz"]),
        "the release PR is not said: {}",
        l.all()
    );
    assert!(
        l.said(&["released x 0.2.0 from"]),
        "the release is not said: {}",
        l.all()
    );
    assert!(
        no_release_clone(world),
        "the release clone or the release PR's worktree was left in the cache"
    );
    assert!(
        !git(&r.w, &["worktree", "list"]).contains("/release-pr"),
        "the release PR's worktree is still registered"
    );
}

/// By GitHub's route: the change merged, then release PR 7 merged by GitHub, then released from main.
pub fn the_release_is_made_here_by_githubs_route() {
    let world = release_world();
    cargo_home(&world, true);
    let r = scenario(&world, "one");
    let l = land(&world, &r, "one", "github", &[]);
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert!(
        r.fake_lines("merge")
            .iter()
            .any(|m| m.starts_with("pr merge 7")),
        "release PR 7 was not merged: {:?}",
        r.fake_lines("merge")
    );
    released_here(&world, &r, &l);
}

/// By the local route: the release PR checked here like any change, main moved to it with land/check posted, no
/// GitHub merge; then released from main.
pub fn the_release_pr_lands_by_the_local_route() {
    let world = release_world();
    cargo_home(&world, true);
    let r = scenario(&world, "one");
    let l = land(&world, &r, "one", "local", &[]);
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    let main = r.main_at();
    assert!(
        r.fake_lines("api").iter().any(|a| crate::world::said_in(
            a,
            &[&format!("statuses/{main} "), "context=land/check"]
        )),
        "no status land/check on the release commit {main}: {:?}",
        r.fake_lines("api")
    );
    assert!(
        r.fake_lines("merge").is_empty(),
        "GitHub was asked to merge: {:?}",
        r.fake_lines("merge")
    );
    assert!(
        !crate::world::git_ok(
            &r.bare,
            &[
                "rev-parse",
                "-q",
                "--verify",
                &format!("refs/heads/{RELEASE_BRANCH}")
            ]
        ),
        "the release PR's branch was not deleted"
    );
    released_here(&world, &r, &l);
}

/// No crates.io token: the release PR is made but left open, main keeps the change alone, nothing is published, and
/// the author's one command is named.
pub fn no_token_leaves_the_release_pr() {
    let world = release_world();
    cargo_home(&world, false);
    let r = scenario(&world, "one");
    let l = land(&world, &r, "one", "github", &[]);
    assert_eq!(l.rc, 1, "land exited {}: {}", l.rc, l.all());
    assert_eq!(
        git(&r.bare, &["log", "-1", "--format=%s", "refs/heads/main"]),
        "feat: a",
        "main is not the change alone"
    );
    assert!(
        !r.fake_lines("merge")
            .iter()
            .any(|m| m.starts_with("pr merge 7")),
        "release PR 7 was merged"
    );
    assert!(calls(&r, "release").is_empty(), "release ran with no token");
    assert!(no_release_clone(&world), "the release clone was left");
    assert!(
        l.said(&[
            "no crates.io token here",
            "release PR 7 is left open",
            "cargo login"
        ]),
        "the author's command is not named: {}",
        l.all()
    );
}

/// A repository with CI: the release PR is a person's (land's token), so its checks are waited for like any PR's -
/// GitHub registers them a moment after it opens, and "none yet" is not "none" (review of this change).
pub fn a_release_prs_ci_is_waited_for() {
    let world = release_world();
    cargo_home(&world, true);
    let r = Repo::new(&world, "one");
    commit_file(&r.w, "Makefile", "land-check:\n\ttrue\n", "chore: init");
    commit_file(
        &r.w,
        "release-plz.toml",
        "[workspace]\n",
        "chore: release-plz",
    );
    commit_file(
        &r.w,
        ".github/workflows/ci.yml",
        "name: CI\non: pull_request\njobs:\n  a:\n    runs-on: ubuntu-latest\n    steps:\n      - run: \"true\"\n",
        "ci: a check",
    );
    git(&r.w, &["push", "-q", "origin", "main"]);
    git(&r.w, &["checkout", "-q", "-b", "one"]);
    commit_file(&r.w, "a", "a\n", "feat: a");
    let l = land(&world, &r, "one", "github", &[("FAKE_CI", "1")]);
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert!(
        l.said(&["checks passed on 7"]),
        "the release PR's checks were not waited for: {}",
        l.all()
    );
    assert!(
        r.fake_lines("checks-7").len() > 1,
        "the release PR's checks were looked at once only"
    );
    released_here(&world, &r, &l);
}

/// `land --release` with no release PR due: main is released as it stands (it finishes a release whose publish
/// failed after its PR landed).
pub fn land_release_with_no_pr_releases_main() {
    let world = release_world();
    cargo_home(&world, true);
    let r = scenario(&world, "one");
    git(&r.w, &["checkout", "-q", "main"]);
    let l = world
        .land(&r.w)
        .env("FAKE_DIR", &r.fake)
        .env("FAKE_BARE", &r.bare)
        .env("FAKE_BRANCH", "one")
        .env("FAKE_NOTHING", "1")
        .env("CARGO_HOME", world.home.join(".cargo"))
        .env("CARGO_REGISTRY_TOKEN", "")
        .args(&["--release", "."])
        .go();
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    let rel = calls(&r, "release");
    assert_eq!(rel.len(), 1, "release not run once: {rel:?}");
    assert!(
        rel[0].contains(&format!("at={}", r.main_at())),
        "release not run on main: {}",
        rel[0]
    );
    assert!(
        l.said(&["no release PR - releasing what main holds"]),
        "not said: {}",
        l.all()
    );
}

/// The publish fails after the release PR landed: said, with the state main is in and the command that finishes it.
pub fn a_failed_publish_names_land_release() {
    let world = release_world();
    cargo_home(&world, true);
    let r = scenario(&world, "one");
    let l = land(&world, &r, "one", "github", &[("FAKE_RELEASE_FAILS", "1")]);
    assert_eq!(l.rc, 1, "land exited {}: {}", l.rc, l.all());
    assert!(
        l.said(&["release-plz release failed"]),
        "the failure is not said: {}",
        l.all()
    );
    assert!(
        l.said(&[
            "release PR 7 is landed",
            "main holds a version not yet published",
            "land --release"
        ]),
        "the way to finish it is not said: {}",
        l.all()
    );
    assert!(no_release_clone(&world), "the release clone was left");
}

/// What land says when another land holds the repository's landing lock.
const WAITS: &str = "waiting for this repository's landing lock";

/// Another landing holds the repository's landing lock (its check runs): `land --release` waits, said, and main does
/// not move until it is let go (lab-tools PR #929: a release moved main under a 25-minute check). The release PR is
/// made only then, so from a main that holds what that land brought. By GitHub's route, whose merge took no lock; by
/// the local one the release PR's landing is under the lock already held (the_release_pr_lands_by_the_local_route
/// would hang on a second one).
pub fn a_release_waits_for_the_landing_lock() {
    let world = release_world();
    cargo_home(&world, true);
    let r = scenario(&world, "one");
    git(&r.w, &["checkout", "-q", "main"]);
    let main = r.main_at();
    let held = crate::world::hold(&r.w.join(".git/land.lock"));
    let l = world
        .land(&r.w)
        .env("FAKE_DIR", &r.fake)
        .env("FAKE_BARE", &r.bare)
        .env("FAKE_BRANCH", "one")
        .env("CARGO_HOME", world.home.join(".cargo"))
        .env("CARGO_REGISTRY_TOKEN", "")
        .args(&["--route", "github", "--release", "."])
        .go_until(WAITS, || {
            std::thread::sleep(std::time::Duration::from_secs(1));
            assert_eq!(r.main_at(), main, "main moved while the lock was held");
            assert!(
                r.fake_lines("release-plz").is_empty(),
                "release-plz ran while the lock was held: {:?}",
                r.fake_lines("release-plz")
            );
            drop(held);
        });
    assert!(l.said(&[WAITS]), "it did not wait, said: {}", l.all());
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    released_here(&world, &r, &l);
}

/// A repository whose workflow releases it, its bot's release PR open (the fake's PR 1, on RELEASE_BRANCH).
fn bots_release_pr(world: &World) -> Repo {
    let r = Repo::new(world, "bot");
    commit_file(
        &r.w,
        ".github/workflows/release.yml",
        "on: push\njobs:\n  release:\n    steps:\n      - uses: release-plz/action@v0\n",
        "ci: release",
    );
    git(&r.w, &["push", "-q", "origin", "main"]);
    git(&r.w, &["checkout", "-q", "-b", RELEASE_BRANCH]);
    commit_file(&r.w, "VERSION", "0.2.0\n", "chore: release v0.2.0");
    git(&r.w, &["push", "-q", "origin", RELEASE_BRANCH]);
    git(&r.w, &["checkout", "-q", "main"]);
    crate::world::write(&r.fake.join("pr"), "");
    r
}

/// `land --release` of the bot's release PR, the landing lock held until it says it waits; `meanwhile` is what the
/// other land does before it lets go.
fn land_bots_release_behind_a_lock(world: &World, r: &Repo, meanwhile: impl FnOnce()) -> Landed {
    let held = crate::world::hold(&r.w.join(".git/land.lock"));
    world
        .land(&r.w)
        .env("FAKE_DIR", &r.fake)
        .env("FAKE_BARE", &r.bare)
        .env("FAKE_BRANCH", RELEASE_BRANCH)
        .args(&["--release", "."])
        .go_until(WAITS, || {
            std::thread::sleep(std::time::Duration::from_secs(1));
            assert!(
                r.fake_lines("merge").is_empty(),
                "merged while the lock was held: {:?}",
                r.fake_lines("merge")
            );
            meanwhile();
            drop(held);
        })
}

/// A bot's release PR, on GitHub's route, waits for the landing lock too, then is merged.
pub fn a_bots_release_pr_waits_for_the_landing_lock() {
    let world = release_world();
    let r = bots_release_pr(&world);
    let l = land_bots_release_behind_a_lock(&world, &r, || {});
    assert!(l.said(&[WAITS]), "it did not wait, said: {}", l.all());
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert!(
        r.fake_lines("merge")
            .iter()
            .any(|m| m.starts_with("pr merge 1 ")),
        "the release PR was not merged once the lock was let go: {}",
        l.all()
    );
    assert!(
        l.said(&["released - chore: release v0.2.0"]),
        "the release is not said: {}",
        l.all()
    );
}

/// Another land merged the release PR while this one waited: said, and not merged a second time.
pub fn a_release_pr_merged_meanwhile_is_left() {
    let world = release_world();
    let r = bots_release_pr(&world);
    let l = land_bots_release_behind_a_lock(&world, &r, || {
        let branch = format!("refs/heads/{RELEASE_BRANCH}");
        git(&r.bare, &["update-ref", "refs/heads/main", &branch]);
    });
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert!(
        l.said(&["release PR 1 is merged already"]),
        "not said: {}",
        l.all()
    );
    assert!(
        r.fake_lines("merge").is_empty(),
        "merged a second time: {:?}",
        r.fake_lines("merge")
    );
}

/// No release clone or release-PR worktree is left in land's cache.
fn no_release_clone(world: &World) -> bool {
    let Ok(places) = world.cache.join("land").read_dir() else {
        return true;
    };
    places.flatten().all(|p| {
        p.path().read_dir().map_or(true, |inside| {
            inside.flatten().all(|e| {
                let n = e.file_name().to_string_lossy().to_string();
                n != "release" && n != "release-pr"
            })
        })
    })
}

/// Every package up to date: no release PR, nothing released, said.
pub fn nothing_to_release_is_said() {
    let world = release_world();
    cargo_home(&world, true);
    let r = scenario(&world, "one");
    let l = land(&world, &r, "one", "github", &[("FAKE_NOTHING", "1")]);
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert_eq!(calls(&r, "release-pr").len(), 1, "release-pr not run once");
    assert!(
        calls(&r, "release").is_empty(),
        "release ran with nothing to release"
    );
    assert!(
        l.said_line("land: no release PR (nothing to release)"),
        "not said: {}",
        l.all()
    );
}

/// LAND_RELEASE=0: no release-plz run at all, and said how to make it.
pub fn land_release_0_makes_none() {
    let world = release_world();
    cargo_home(&world, true);
    let r = scenario(&world, "one");
    let l = land(&world, &r, "one", "github", &[("LAND_RELEASE", "0")]);
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert!(r.fake_lines("release-plz").is_empty(), "release-plz ran");
    assert!(
        l.said(&["no release made (LAND_RELEASE=0); land --release makes it"]),
        "not said: {}",
        l.all()
    );
}
