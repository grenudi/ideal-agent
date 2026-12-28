//! The local route (decision 2026-12-09-land-merges-locally-github-a-mirror): main moves only to a tree checked
//! here, and the commit says so. A local bare repository is origin; the fake gh records each api call and merge (a PR
//! shows MERGED once origin's main holds its branch), a fake rustc is the installed one (9.9.9), and a pin it is not
//! is fetched from a dist server made here in Rust's layout (item land-honours-the-pin).
use crate::world::{commit_file, git, git_ok, run, write, Landed, Repo, World};
use std::path::{Path, PathBuf};

/// A fresh origin whose main declares `land-check: CHECK` (no land-check when empty), a clone on `branch` with one
/// commit (file a), and a second clone `o`.
fn scenario(world: &World, branch: &str, check: &str) -> (Repo, PathBuf) {
    let r = Repo::new(world, branch);
    let makefile = if check.is_empty() {
        "all:\n\ttrue\n".to_string()
    } else {
        format!("land-check:\n\t{check}\n")
    };
    commit_file(&r.w, "Makefile", &makefile, "chore: init");
    git(&r.w, &["push", "-q", "origin", "main"]);
    let o = r.other();
    git(&r.w, &["checkout", "-q", "-b", branch]);
    commit_file(&r.w, "a", "a\n", "feat: a");
    (r, o)
}

/// Another hand lands `file` on origin's main.
fn main_gains(o: &Path, file: &str) {
    commit_file(o, file, &format!("{file}\n"), &format!("chore: {file}"));
    git(o, &["push", "-q", "origin", "HEAD:main"]);
}

fn local_world() -> World {
    let w = World::new("local");
    w.fake("rustc");
    w
}

fn land(world: &World, r: &Repo, branch: &str, args: &[&str], dist: Option<&str>) -> Landed {
    let mut run = world
        .land(&r.w)
        .env("FAKE_DIR", &r.fake)
        .env("FAKE_BARE", &r.bare)
        .env("FAKE_BRANCH", branch)
        .env("LAND_RELEASE", "0")
        .args(args)
        .args(&["."]);
    if let Some(d) = dist {
        run = run.env("LAND_RUST_DIST", d);
    }
    run.go()
}

/// A trailer of origin's main.
fn trailer(r: &Repo, key: &str) -> String {
    let v = git(
        &r.bare,
        &[
            "log",
            "-1",
            &format!("--format=%(trailers:key={key},valueonly)"),
            "refs/heads/main",
        ],
    );
    v.lines().next().unwrap_or("").to_string()
}

/// The local route pushes the commit it will land before its own check, so GitHub's checks run on it meanwhile, and
/// main moves only when both are green (backlog land-checks-side-by-side; lab-tools' owner and the Top, 2026-12-24).
pub fn github_checks_run_beside_the_local_check() {
    let run = |branch: &str, ci: &str| {
        let world = local_world();
        let (r, _o) = scenario(&world, branch, "true");
        let before = r.main_at();
        let l = world
            .land(&r.w)
            .env("FAKE_DIR", &r.fake)
            .env("FAKE_BARE", &r.bare)
            .env("FAKE_BRANCH", branch)
            .env("FAKE_LOCAL_CI", "1")
            .env("FAKE_ROLLUPS", ci)
            .env("LAND_RELEASE", "0")
            .args(&["--route", "local", "."])
            .go();
        (l, before, r.main_at())
    };
    let (l, before, after) = run("side-red", "FAILURE");
    assert_ne!(l.rc, 0, "landed over a failed GitHub check: {}", l.all());
    assert_eq!(after, before, "main moved over a failed GitHub check");
    assert!(
        l.said(&["pushed to side-red - GitHub's checks run on it while the local check runs"]),
        "the push before the check is not said: {}",
        l.all()
    );
    assert!(l.said(&["a check failed on 1"]), "{}", l.all());
    let (l, before, after) = run("side-green", "SUCCESS");
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert_ne!(after, before, "main did not move when both were green");
}

/// The local route too waits for a workflow whose run has not registered (backlog land-waits-every-workflow): it
/// never comes, main stays and land/check is not posted green; it comes late, main moves.
pub fn a_late_workflow_holds_main_here_too() {
    let run = |branch: &str, from: &str, keep: bool| {
        let world = local_world();
        let (r, _o) = scenario(&world, branch, "true");
        let pages = "name: pages\non: pull_request\njobs:\n  a:\n    runs-on: ubuntu-latest\n    steps:\n      - run: \"true\"\n";
        commit_file(&r.w, ".github/workflows/pages.yaml", pages, "ci: pages");
        let before = r.main_at();
        let mut land = world
            .land(&r.w)
            .env("FAKE_DIR", &r.fake)
            .env("FAKE_BARE", &r.bare)
            .env("FAKE_BRANCH", branch)
            .env("FAKE_LOCAL_CI", "1")
            .env("FAKE_ROLLUPS", "SUCCESS")
            .env("FAKE_PAGES_FROM", from)
            .env("LAND_RELEASE", "0")
            .args(&["--route", "local"]);
        if keep {
            land = land.args(&["--keep-commits"]);
        }
        let l = land.args(&["."]).go();
        let green = r
            .fake_lines("api")
            .iter()
            .any(|a| a.contains("state=success"));
        (l, before == r.main_at(), green)
    };
    for keep in [false, true] {
        let (l, stayed, green) = run("pages-never", "", keep);
        assert!(l.rc != 0 && stayed && !green, "keep {keep}: {}", l.all());
        assert!(l.said(&["pages.yaml", "no run yet"]), "{}", l.all());
        let (l, stayed, green) = run("pages-late", "3", keep);
        assert!(l.rc == 0 && !stayed && green, "keep {keep}: {}", l.all());
        assert!(l.said(&["pages.yaml", "waiting"]), "{}", l.all());
    }
}

/// `land --keep-commits` (backlog land-keeps-commits; lab-tools' owner, 2026-12-24): a branch of two commits, each with
/// its own conventional title, lands as those two commits - not one squash - main fast-forwarded to them, the checks
/// run once, the trailers on the last; the first commit's message is as it was. The GitHub route refuses the flag.
pub fn kept_commits_land_as_they_are() {
    let world = local_world();
    let (r, _o) = scenario(&world, "keep", "true");
    commit_file(&r.w, "b", "b\n", "fix(b): the second change");
    let l = land(
        &world,
        &r,
        "keep",
        &["--route", "local", "--keep-commits"],
        None,
    );
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    let titles = git(&r.bare, &["log", "-2", "--format=%s", "refs/heads/main"]);
    assert_eq!(
        titles.lines().collect::<Vec<_>>(),
        ["fix(b): the second change", "feat: a"],
        "the commits were not kept: {}",
        l.all()
    );
    assert!(
        !trailer(&r, "Checked-tree").is_empty() && !trailer(&r, "Checked-with").is_empty(),
        "the last commit carries no Checked trailers"
    );
    assert_eq!(
        trailer(&r, "Landed-by"),
        "tester.abc123",
        "no Landed-by on the last"
    );
    let first = git(&r.bare, &["log", "-1", "--format=%B", "refs/heads/main~1"]);
    assert!(
        !first.contains("Checked-tree"),
        "the first commit was changed: {first}"
    );
    assert!(
        l.said(&["2 commit(s) kept as they are"]),
        "not said: {}",
        l.all()
    );

    // behind main: rebased, its commits still kept, main fast-forwarded past the other hand's
    let world = local_world();
    let (r, o) = scenario(&world, "keep-behind", "true");
    commit_file(&r.w, "b", "b\n", "fix(b): the second change");
    main_gains(&o, "c");
    let l = land(
        &world,
        &r,
        "keep-behind",
        &["--route", "local", "--keep-commits"],
        None,
    );
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert!(
        l.said(&["is behind origin/main - rebasing it, its commits kept"]),
        "{}",
        l.all()
    );
    let titles = git(&r.bare, &["log", "-3", "--format=%s", "refs/heads/main"]);
    assert_eq!(
        titles.lines().collect::<Vec<_>>(),
        ["fix(b): the second change", "feat: a", "chore: c"],
        "not kept on top of main: {}",
        l.all()
    );

    // the review's cases (2026-12-24): staged work never lands; a merge in the range is refused; a body with a
    // `---` line still carries its trailers as trailers
    let world = local_world();
    let (r, _o) = scenario(&world, "keep-staged", "true");
    write(&r.w.join("staged"), "not committed\n");
    git(&r.w, &["add", "staged"]);
    let l = land(
        &world,
        &r,
        "keep-staged",
        &["--route", "local", "--keep-commits"],
        None,
    );
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    let files = git(
        &r.bare,
        &["ls-tree", "--name-only", "-r", "refs/heads/main"],
    );
    assert!(
        !files.lines().any(|f| f == "staged"),
        "staged work landed: {files}"
    );

    let world = local_world();
    let (r, _o) = scenario(&world, "keep-merge", "true");
    git(&r.w, &["checkout", "-q", "-b", "side"]);
    commit_file(&r.w, "side", "s\n", "feat: side");
    git(&r.w, &["checkout", "-q", "keep-merge"]);
    git(
        &r.w,
        &["merge", "-q", "--no-ff", "-m", "chore: merge side", "side"],
    );
    let l = land(
        &world,
        &r,
        "keep-merge",
        &["--route", "local", "--keep-commits"],
        None,
    );
    assert_ne!(l.rc, 0, "a merge landed with --keep-commits");
    assert!(l.said(&["holds a merge commit"]), "{}", l.all());

    let world = local_world();
    let (r, _o) = scenario(&world, "keep-divider", "true");
    commit_file(&r.w, "d", "d\n", "docs: d\n\nbefore\n---\nafter");
    let l = land(
        &world,
        &r,
        "keep-divider",
        &["--route", "local", "--keep-commits"],
        None,
    );
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert!(
        !trailer(&r, "Checked-tree").is_empty(),
        "the trailers are not read as trailers past a ---"
    );

    // GitHub's route squashes: the flag is refused there, before any push
    let world = local_world();
    let (r, _o) = scenario(&world, "keep-gh", "true");
    let l = land(
        &world,
        &r,
        "keep-gh",
        &["--route", "github", "--keep-commits"],
        None,
    );
    assert_ne!(l.rc, 0, "land kept commits on GitHub's route");
    assert!(
        l.said(&["--keep-commits is the local route's for now"]),
        "{}",
        l.all()
    );
}

/// Main moves between land's rebase and its merge (backlog land-rebases-on-a-race): another hand records a row and
/// regenerates the page, so the branch's squash conflicts with main in rows and page. In a repository that declares
/// `make land-regen`, land rebases once more itself - settling both - and lands, rather than sending the session to
/// rebase by hand.
pub fn main_moving_under_the_merge_is_rebased_on_once() {
    let world = local_world();
    let r = Repo::new(&world, "race");
    let makefile = "land-check:\n\ttrue\nland-regen:\n\tmkdir -p docs\n\tsed \"s/^/- /\" data/rows.json > docs/rows.md\n";
    write(&r.w.join("Makefile"), makefile);
    write(&r.w.join("data/rows.json"), "{\"id\":\"r1\"}\n");
    run(&r.w, "make", &["-s", "land-regen"]);
    git(&r.w, &["add", "."]);
    git(&r.w, &["commit", "-qm", "chore: init"]);
    git(&r.w, &["push", "-q", "origin", "main"]);
    let o = r.other();
    git(&r.w, &["checkout", "-q", "-b", "race"]);
    let rows = r.w.join("data/rows.json");
    let mut t = std::fs::read_to_string(&rows).expect("rows");
    t.push_str("{\"id\":\"mine\"}\n");
    write(&rows, &t);
    run(&r.w, "make", &["-s", "land-regen"]);
    git(&r.w, &["commit", "-qam", "docs: record mine"]);
    world.fake("git");
    let l = world
        .land(&r.w)
        .env("FAKE_DIR", &r.fake)
        .env("FAKE_BARE", &r.bare)
        .env("FAKE_BRANCH", "race")
        .env("FAKE_O", &o)
        .env("FAKE_MOVE_MAIN_AT_FETCH", "2")
        .env("LAND_RELEASE", "0")
        .args(&["--route", "local", "."])
        .go();
    world.unfake("git");
    assert!(
        r.fake.join("main-moved").exists(),
        "main did not move under the landing: {}",
        l.all()
    );
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert!(
        l.said(&["main moved while landing", "rebasing on it once more"]),
        "the second rebase is not said: {}",
        l.all()
    );
    let landed = git(&r.bare, &["show", "refs/heads/main:data/rows.json"]);
    assert!(
        landed.contains("\"mine\"") && landed.contains("\"theirs\""),
        "a row was lost: {landed}"
    );
}

/// A repository whose default branch is master (61 of the author's, decision
/// 2026-12-09-land-reads-the-default-branch): its pull request is opened on master, master moves to the checked
/// squash, and no main is made on origin. The clone's origin/HEAD names a main that is gone, so land asks the remote.
pub fn a_master_repository_lands_on_master() {
    let world = local_world();
    let s = world.at("m");
    let bare = s.join("origin.git");
    let w = s.join("w");
    let fake = s.join("fake");
    std::fs::create_dir_all(&fake).expect("fake");
    git(&s, &["init", "-q", "--bare", "-b", "master", "origin.git"]);
    git(&s, &["clone", "-q", "origin.git", "w"]);
    git_ok(&w, &["checkout", "-q", "-b", "master"]);
    commit_file(&w, "Makefile", "land-check:\n\ttest -f a\n", "chore: init");
    git(&w, &["push", "-q", "origin", "master"]);
    // origin/HEAD left naming a main the remote no longer has (a renamed default): land must ask the remote
    git_ok(
        &w,
        &[
            "symbolic-ref",
            "refs/remotes/origin/HEAD",
            "refs/remotes/origin/main",
        ],
    );
    git(&w, &["checkout", "-q", "-b", "one"]);
    commit_file(&w, "a", "a\n", "feat: a");
    let before = git(&bare, &["rev-parse", "refs/heads/master"]);
    let l = world
        .land(&w)
        .env("FAKE_DIR", &fake)
        .env("FAKE_BARE", &bare)
        .env("FAKE_BRANCH", "one")
        .env("FAKE_TRUNK", "master")
        .env("LAND_RELEASE", "0")
        .args(&["--route", "local", "."])
        .go();
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert_eq!(
        git(&bare, &["rev-parse", "refs/heads/master^"]),
        before,
        "master did not move to a commit on the old master"
    );
    assert_eq!(
        git(&bare, &["log", "-1", "--format=%s", "refs/heads/master"]),
        "feat: a (#1)"
    );
    assert!(
        !git_ok(&bare, &["rev-parse", "-q", "--verify", "refs/heads/main"]),
        "land made a main on origin"
    );
    let created = crate::world::read(&fake.join("create"));
    assert!(
        created.contains("--base master"),
        "the pull request was not opened on master: {created}"
    );
}

/// Case 1, it lands: origin's main is the checked squash, and says so; status land/check posted on it; no GitHub
/// merge; the branch deleted; the fresh worktree removed.
pub fn main_moves_to_the_checked_squash() {
    let world = local_world();
    let (r, _) = scenario(&world, "one", "test -f a");
    let before = r.main_at();
    let l = land(&world, &r, "one", &["--route", "local"], None);
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    let main = r.main_at();
    assert_ne!(main, before, "main did not move");
    assert_eq!(
        git(&r.bare, &["rev-parse", "refs/heads/main^"]),
        before,
        "main's new commit is not on the old main"
    );
    assert_eq!(
        trailer(&r, "Checked-tree"),
        git(&r.bare, &["rev-parse", "refs/heads/main^{tree}"]),
        "Checked-tree is not the commit's tree"
    );
    assert!(
        trailer(&r, "Checked-with").contains("make land-check"),
        "Checked-with: {}",
        trailer(&r, "Checked-with")
    );
    assert_eq!(trailer(&r, "Landed-by"), "tester.abc123");
    assert_eq!(
        git(&r.bare, &["log", "-1", "--format=%s", "refs/heads/main"]),
        "feat: a (#1)"
    );
    assert!(
        r.fake_lines("api").iter().any(|a| crate::world::said_in(
            a,
            &[
                &format!("statuses/{main} "),
                "state=success",
                "context=land/check"
            ]
        )),
        "no status land/check on the commit: {:?}",
        r.fake_lines("api")
    );
    assert!(
        r.fake_lines("merge").is_empty(),
        "GitHub was asked to merge"
    );
    assert!(
        !git_ok(&r.bare, &["rev-parse", "-q", "--verify", "refs/heads/one"]),
        "the branch was not deleted"
    );
    for place in std::fs::read_dir(world.cache.join("land"))
        .expect("land's cache")
        .flatten()
    {
        if place.file_name().to_string_lossy().starts_with("w-") {
            assert!(
                !place.path().join("check").exists(),
                "the fresh worktree was left in {}",
                place.path().display()
            );
        }
    }
    assert_eq!(
        git(&r.w, &["worktree", "list"]).lines().count(),
        1,
        "a worktree is left registered"
    );
    assert!(
        l.said(&["land: merged into owner/repo"]),
        "no merged line: {}",
        l.all()
    );
}

/// 2. the check runs on the merged tree, not the branch: a file main gained after the cut is there.
pub fn the_merged_tree_is_checked() {
    let world = local_world();
    let (r, o) = scenario(&world, "two", "test -f a && test -f m");
    main_gains(&o, "m");
    let l = land(&world, &r, "two", &["--route", "local"], None);
    assert_eq!(
        l.rc,
        0,
        "the merged tree was not what was checked: {}",
        l.all()
    );
    for f in ["m", "a"] {
        assert!(
            git_ok(
                &r.bare,
                &["cat-file", "-e", &format!("refs/heads/main:{f}")]
            ),
            "main lacks {f}"
        );
    }
}

/// 3. the check runs in a fresh worktree: an untracked file of the session's worktree is not there.
pub fn a_fresh_worktree_is_checked() {
    let world = local_world();
    let (r, _) = scenario(&world, "three", "test ! -e leak");
    write(&r.w.join("leak"), "x\n");
    let l = land(&world, &r, "three", &["--route", "local"], None);
    assert_eq!(
        l.rc,
        0,
        "the check saw the session's untracked file: {}",
        l.all()
    );
}

/// 4. a failing check moves nothing: main as it was, no status, its reason passed on.
pub fn a_failing_check_moves_nothing() {
    let world = local_world();
    let (r, _) = scenario(
        &world,
        "four",
        "echo \"the graph does not hold\" >&2; false",
    );
    let before = r.main_at();
    let l = land(&world, &r, "four", &["--route", "local"], None);
    assert_eq!(l.rc, 1, "land exited {}", l.rc);
    assert_eq!(r.main_at(), before, "main moved");
    // the commit was pushed for GitHub's checks before the local check ran: it is marked red, never green
    let api = r.fake_lines("api").join("\n");
    assert!(
        api.contains("state=failure") && !api.contains("state=success"),
        "the failed check's commit is not marked red: {api}"
    );
    // and the pull request's branch is back at the branch's own head: no failed commit there reads as checked
    let here = git(&r.w, &["rev-parse", "HEAD"]);
    let there = git(&r.bare, &["rev-parse", "refs/heads/four"]);
    assert_eq!(
        there, here,
        "the PR branch still holds the failed candidate"
    );
    assert!(
        l.said(&["make land-check failed on the merged tree - nothing landed"]),
        "no refusal line: {}",
        l.all()
    );
    assert!(
        l.said(&["the graph does not hold"]),
        "the check's reason was not passed on"
    );
}

/// 5. a branch that conflicts with main moves nothing.
pub fn a_conflict_moves_nothing() {
    let world = local_world();
    let (r, o) = scenario(&world, "five", "true");
    commit_file(&o, "a", "theirs\n", "chore: a");
    git(&o, &["push", "-q", "origin", "HEAD:main"]);
    let before = r.main_at();
    let l = land(&world, &r, "five", &["--route", "local"], None);
    assert_eq!(l.rc, 1, "land exited {}", l.rc);
    assert_eq!(r.main_at(), before, "main moved");
    assert!(
        l.said(&["conflicts with main"]),
        "no conflict line: {}",
        l.all()
    );
}

/// 6. a repository that declares no land-check is refused on the local route, before anything is pushed.
pub fn no_land_check_is_refused() {
    let world = local_world();
    let (r, _) = scenario(&world, "six", "");
    let before = r.main_at();
    let l = land(&world, &r, "six", &["--route", "local"], None);
    assert!(
        l.rc == 1 && l.said(&["declares no land-check", "nothing pushed"]),
        "rc={} {}",
        l.rc,
        l.all()
    );
    assert_eq!(r.main_at(), before, "main moved");
    assert!(
        !git_ok(&r.bare, &["rev-parse", "-q", "--verify", "refs/heads/six"]),
        "the branch was pushed though it cannot land"
    );
}

/// 7. a check that rewrites a tracked file (cargo without --locked) is refused.
pub fn a_check_that_rewrites_the_tree_is_refused() {
    let world = local_world();
    let (r, _) = scenario(&world, "seven", "echo changed >a");
    let before = r.main_at();
    let l = land(&world, &r, "seven", &["--route", "local"], None);
    assert!(
        l.rc == 1 && l.said(&["changed the tree it checked"]),
        "rc={} {}",
        l.rc,
        l.all()
    );
    assert_eq!(r.main_at(), before, "main moved");
}

/// 8. a landing waits for the repository's lock another lander holds, says so, then lands.
pub fn the_lock_is_waited_for() {
    let world = local_world();
    let (r, _) = scenario(&world, "eight", "true");
    let common = git(
        &r.w,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    );
    // another lander holds the lock before land starts, and lets go 3 s later
    let held = crate::world::hold(&Path::new(&common).join("land.lock"));
    let holder = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(3));
        drop(held);
    });
    let l = land(&world, &r, "eight", &["--route", "local"], None);
    holder.join().expect("the holder ends");
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert!(
        l.said(&["waiting for this repository's landing lock"]),
        "the wait is not said: {}",
        l.all()
    );
}

/// 9. `git config land.route local` chooses the route; with none, GitHub's route (gh pr merge) as before.
pub fn the_route_comes_from_git_config() {
    let world = local_world();
    let (r, _) = scenario(&world, "nine", "true");
    git(&r.w, &["config", "land.route", "local"]);
    let l = land(&world, &r, "nine", &[], None);
    assert!(
        l.rc == 0 && r.fake_lines("merge").is_empty() && !trailer(&r, "Checked-tree").is_empty(),
        "land.route local was not followed: rc={} {}",
        l.rc,
        l.all()
    );
    let (r, _) = scenario(&world, "nine-github", "true");
    let l = land(&world, &r, "nine-github", &[], None);
    assert!(
        l.rc == 0 && !r.fake_lines("merge").is_empty(),
        "without a route, GitHub's merge was not used: rc={} {}",
        l.rc,
        l.all()
    );
}

/// 10. with a rust-toolchain.toml the installed rustc meets, Checked-with names it.
pub fn the_pinned_toolchain_is_named() {
    let world = local_world();
    let (r, _) = scenario(&world, "ten", "true");
    commit_file(
        &r.w,
        "rust-toolchain.toml",
        "[toolchain]\nchannel = \"9.9.9\"\n",
        "build: pin",
    );
    let l = land(&world, &r, "ten", &["--route", "local"], None);
    assert!(
        trailer(&r, "Checked-with").contains("rustc 9.9.9 (land-local test), the pin"),
        "Checked-with does not name the toolchain: '{}' {}",
        trailer(&r, "Checked-with"),
        l.all()
    );
}

/// 11. a branch that changes nothing on main is refused, not landed as an empty commit.
pub fn an_empty_change_is_refused() {
    let world = local_world();
    let (r, _) = scenario(&world, "eleven", "true");
    git(&r.w, &["rm", "-q", "a"]);
    git(&r.w, &["commit", "-q", "-m", "fix: take a back"]);
    let before = r.main_at();
    let l = land(&world, &r, "eleven", &["--route", "local"], None);
    assert!(
        l.rc == 1 && l.said(&["changes nothing on origin/main"]),
        "rc={} {}",
        l.rc,
        l.all()
    );
    assert_eq!(r.main_at(), before, "main moved");
}

/// 12. --tag goes on the very commit main was moved to.
pub fn the_tag_goes_on_mains_commit() {
    let world = local_world();
    let (r, _) = scenario(&world, "twelve", "true");
    let l = land(
        &world,
        &r,
        "twelve",
        &["--route", "local", "--tag", "v9.9.9"],
        None,
    );
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert_eq!(
        git(
            &r.bare,
            &["rev-parse", "-q", "--verify", "refs/tags/v9.9.9^{commit}"]
        ),
        r.main_at(),
        "the tag is not on main's commit"
    );
}

/// A package laid out as Rust's are (components, NAME/manifest.in, its file bin/NAME printing "NAME VERSION
/// (fetched)"), its tarball under DIST/dist/; its sha256.
fn dist_package(dist: &Path, name: &str, version: &str) -> String {
    use sha2::Digest;
    let base = format!("{name}-{version}-x86_64-test-linux");
    let pk = dist.join("src").join(&base);
    write(&pk.join("components"), &format!("{name}\n"));
    write(
        &pk.join(name).join("manifest.in"),
        &format!("file:bin/{name}\n"),
    );
    crate::world::executable(
        &pk.join(name).join("bin").join(name),
        &format!("#!/bin/sh\necho \"{name} {version} (fetched)\"\n"),
    );
    std::fs::create_dir_all(dist.join("dist")).expect("dist");
    let tarball = dist.join("dist").join(format!("{base}.tar.xz"));
    run(
        dist,
        "tar",
        &[
            "-cJf",
            &tarball.to_string_lossy(),
            "-C",
            &dist.join("src").to_string_lossy(),
            &base,
        ],
    );
    let bytes = std::fs::read(&tarball).expect("the tarball");
    sha2::Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A dist server for Rust `version` with rustc, cargo and rust-std, its manifest in the shape of
/// tests/land/channel-rust-1.88.0.cut.toml (captured); `bad` gives rustc a wrong sha256. Its URL.
fn dist(world: &World, version: &str, bad: bool) -> String {
    let d = world.at(&format!("dist-{version}{}", if bad { "-bad" } else { "" }));
    let mut manifest = String::new();
    for p in ["rustc", "cargo", "rust-std"] {
        let mut h = dist_package(&d, p, version);
        if p == "rustc" && bad {
            h = "0".repeat(64);
        }
        manifest.push_str(&format!(
            "[pkg.{p}]\nversion = \"{version} (fetched)\"\n\n[pkg.{p}.target.x86_64-test-linux]\navailable = true\nxz_url = \"file://{}/dist/{p}-{version}-x86_64-test-linux.tar.xz\"\nxz_hash = \"{h}\"\n\n",
            d.display()
        ));
    }
    write(
        &d.join(format!("dist/channel-rust-{version}.toml")),
        &manifest,
    );
    format!("file://{}", d.display())
}

fn pinned(r: &Repo, channel: &str) {
    commit_file(
        &r.w,
        "rust-toolchain.toml",
        &format!("[toolchain]\nchannel = \"{channel}\"\nprofile = \"minimal\"\n"),
        &format!("build: pin {channel}"),
    );
}

fn toolchains(world: &World) -> Vec<String> {
    std::fs::read_dir(world.cache.join("land/toolchains"))
        .map(|d| {
            d.flatten()
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// Case 13, a pin the installed rustc is not is fetched from the dist server, checked against the manifest's
/// sha256, installed into land's cache, and the check runs with it; Checked-with says so.
pub fn a_pin_is_fetched_checked_and_installed() {
    let world = local_world();
    // and it is held meanwhile: another landing's pruning takes no toolchain a check runs with
    let check = "test \"$$(rustc --version)\" = \"rustc 8.8.8 (fetched)\" && test \"$$(cargo)\" = \"cargo 8.8.8 (fetched)\" && ! flock -n -x $$XDG_CACHE_HOME/land/toolchains/.8.8.8-*.lock true";
    let (r, _) = scenario(&world, "thirteen", check);
    pinned(&r, "8.8.8");
    let url = dist(&world, "8.8.8", false);
    let l = land(&world, &r, "thirteen", &["--route", "local"], Some(&url));
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
    assert!(
        trailer(&r, "Checked-with").contains(
            "rustc 8.8.8 (fetched), the pin, fetched (installed: rustc 9.9.9 (land-local test))"
        ),
        "Checked-with: '{}'",
        trailer(&r, "Checked-with")
    );
    assert!(
        toolchains(&world)
            .iter()
            .any(|t| t.starts_with("8.8.8-x86_64-test-linux-")
                && world
                    .cache
                    .join("land/toolchains")
                    .join(t)
                    .join("bin/rustc")
                    .is_file()),
        "the toolchain is not in land's cache: {:?}",
        toolchains(&world)
    );
}

/// Case 14, once installed a pin is used again, the dist server not asked.
pub fn an_installed_pin_is_used_again() {
    let world = local_world();
    let (r, _) = scenario(&world, "fourteen-first", "true");
    pinned(&r, "8.8.8");
    let url = dist(&world, "8.8.8", false);
    let l = land(
        &world,
        &r,
        "fourteen-first",
        &["--route", "local"],
        Some(&url),
    );
    assert_eq!(l.rc, 0, "the first landing: {}", l.all());
    let (r, _) = scenario(
        &world,
        "fourteen",
        "test \"$$(rustc --version)\" = \"rustc 8.8.8 (fetched)\"",
    );
    pinned(&r, "8.8.8");
    let nowhere = format!("file://{}", world.at("nowhere").display());
    let l = land(
        &world,
        &r,
        "fourteen",
        &["--route", "local"],
        Some(&nowhere),
    );
    assert_eq!(l.rc, 0, "land exited {}: {}", l.rc, l.all());
}

/// 15. a package whose sha256 is not the manifest's refuses, nothing is installed, and main does not move.
pub fn a_wrong_sha256_refuses() {
    let world = local_world();
    let (r, _) = scenario(&world, "fifteen", "true");
    pinned(&r, "7.7.7");
    let before = r.main_at();
    let url = dist(&world, "7.7.7", true);
    let l = land(&world, &r, "fifteen", &["--route", "local"], Some(&url));
    assert!(
        l.rc == 1 && l.said(&["the manifest says 0000"]),
        "rc={} {}",
        l.rc,
        l.all()
    );
    assert_eq!(r.main_at(), before, "main moved");
    assert!(
        !toolchains(&world)
            .iter()
            .any(|t| t.starts_with("7.7.7") || (t.starts_with(".7.7.7") && t.contains("part"))),
        "a toolchain that failed its hash was installed: {:?}",
        toolchains(&world)
    );
}

/// 16. a pin that cannot be fetched refuses, saying where it looked.
pub fn an_unreachable_pin_refuses() {
    let world = local_world();
    let (r, _) = scenario(&world, "sixteen", "true");
    pinned(&r, "6.6.6");
    let nowhere = format!("file://{}", world.at("nowhere").display());
    let l = land(&world, &r, "sixteen", &["--route", "local"], Some(&nowhere));
    assert!(
        l.rc == 1 && l.said(&["could not fetch file://", "channel-rust-6.6.6.toml"]),
        "rc={} {}",
        l.rc,
        l.all()
    );
}

/// 17. a moving channel is no pin: refused, nothing fetched.
pub fn a_moving_channel_refuses() {
    let world = local_world();
    let (r, _) = scenario(&world, "seventeen", "true");
    pinned(&r, "stable");
    let nowhere = format!("file://{}", world.at("nowhere").display());
    let l = land(
        &world,
        &r,
        "seventeen",
        &["--route", "local"],
        Some(&nowhere),
    );
    assert!(
        l.rc == 1 && l.said(&["not one toolchain"]),
        "rc={} {}",
        l.rc,
        l.all()
    );
}
