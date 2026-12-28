//! land: the current branch to main, read back - the shell land of grenudi/lab-machine moved into Rust (decision
//! 2026-12-09-land-and-its-check-are-one-rust-program), with its second route (decision
//! 2026-12-09-land-merges-locally-github-a-mirror).
//!
//! Both routes refuse what cannot land before anything is pushed, push the branch and open (or reuse) its pull
//! request. Then the route: `github` (the shell land's, until the local one is proven) waits for GitHub's checks
//! and squash-merges there; `local` checks the squash on origin's default branch (main below: whatever
//! origin/HEAD names, proc::default_branch) here, in a fresh worktree under the
//! repository's lock, and moves GitHub's main to that same commit (local.rs). `--route`, else the clone's
//! `git config land.route`, else `github`, says which. Then the release: a repository released here (a release-plz
//! config, no release-plz workflow) gets its release PR made here, landed by its route, and released from main
//! (release.rs, decision 2026-12-09-releases-made-locally); a repository whose workflow releases it has the bot's
//! release PR landed by GitHub's route, as before.
//!
//! A crate of its own, had without the rest of ideal-agent (decision 2026-12-23-land-is-a-tool-alone): the
//! program's `land` command calls it, and its guard and hooks ask it the default branch.
pub mod builds;
pub mod cache;
pub mod cli;
mod contract;
pub mod github;
pub mod guards;
pub mod local;
pub mod proc;
pub mod producers;
pub mod regen;
pub mod release;
pub mod running;
pub mod schemas;
mod stamps;
pub mod toolchain;
mod workflows;

pub use idea_pins::{ideas, realises};
use std::path::{Path, PathBuf};

crate::realises!(crate::ideas::P_07_LAND, "56aa9a62f8aecd8e");
crate::realises!(
    crate::ideas::D_2026_12_23_LAND_IS_A_TOOL_ALONE,
    "8507024b63c74675"
);
crate::realises!(
    crate::ideas::D_2026_12_09_LAND_IS_IDEAL_AGENTS_VERB,
    "49a2d651a2a93a7c"
);
crate::realises!(
    crate::ideas::D_2026_12_09_RELEASES_MADE_LOCALLY,
    "a227a9da3a136559"
);

/// Why land stopped: what it says, and its exit code (1 a refusal, 2 a wrong call).
#[derive(Debug)]
pub struct Stop {
    pub code: i32,
    pub said: String,
}

impl Stop {
    pub fn refuse(said: impl Into<String>) -> Stop {
        Stop {
            code: 1,
            said: said.into(),
        }
    }
}

/// Which way a change reaches main.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Route {
    /// GitHub's checks, then GitHub's squash merge.
    Github,
    /// Checked here on the merged tree, then GitHub's main moved to it.
    Local,
}

impl Route {
    pub fn parse(s: &str) -> Option<Route> {
        match s {
            "github" => Some(Route::Github),
            "local" => Some(Route::Local),
            _ => None,
        }
    }
}

/// What land was asked, and the environment it reads (declared in contract.rs).
pub struct Options {
    pub dir: PathBuf,
    pub release_only: bool,
    pub tag: Option<String>,
    pub move_tag: Option<String>,
    pub manual: Vec<String>,
    pub route: Option<Route>,
    pub landed_by: String,
    /// LAND_RELEASE: whether a release PR is landed after the change (true unless it is 0).
    pub release: bool,
    pub release_said: String,
    pub revert_ok: bool,
    pub revert_window: u32,
    /// LAND_SCHEMA_OK: a branch whose data files name no schema, or are off it, lands - deliberately.
    pub schema_ok: bool,
    /// LAND_LICENCE_MARK_OK: a change adding licence marks lands (others' code keeping its terms).
    pub licence_mark_ok: bool,
    pub regen: bool,
    pub waits: github::Waits,
    /// Rust's dist server, where a pinned toolchain the host lacks is fetched from (toolchain.rs).
    pub rust_dist: String,
    /// The cache's end: its limit and the days after which an unused entry goes (cache.rs).
    pub cache: cache::Rules,
    /// --cache: show land's cache, change nothing, land nothing.
    pub show_cache: bool,
    /// --version: say the version land runs, and land nothing.
    pub show_version: bool,
    /// --keep-commits: the branch's commits land each as it is, main fast-forwarded to them (the local route).
    pub keep_commits: bool,
    /// Cargo's home, where `cargo login` keeps the crates.io token (credentials.toml).
    pub cargo_home: PathBuf,
    /// Whether a crates.io token is here - CARGO_REGISTRY_TOKEN set, or cargo's credentials.toml there; its value is
    /// never read by land.
    pub registry_token: bool,
}

/// The route asked: --route, else the clone's `land.route`, else github.
fn route_of(dir: &Path, asked: Option<Route>) -> Result<Route, Stop> {
    if let Some(r) = asked {
        return Ok(r);
    }
    let set = proc::git_says(dir, &["config", "--get", "land.route"]);
    if set.is_empty() {
        return Ok(Route::Github);
    }
    Route::parse(&set).ok_or_else(|| Stop {
        code: 2,
        said: format!("land: git config land.route is '{set}' - github or local"),
    })
}

/// One landing, read top to bottom.
pub fn land(o: &Options) -> Result<(), Stop> {
    if o.show_version {
        // what a pin check asks (backlog land-says-its-version)
        println!("land {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if o.show_cache {
        print!("{}", cache::show(&cache::root(), &o.cache));
        return Ok(());
    }
    let dir = o.dir.as_path();
    if !dir.is_dir() {
        return Err(Stop {
            code: 2,
            said: format!("land: {} is no folder", dir.display()),
        });
    }
    let b = proc::git_says(dir, &["rev-parse", "--abbrev-ref", "HEAD"]);
    // said before anything slow, and one landing per branch while it runs - its release included
    let _running = running::claim(dir, &b)?;
    // a landing nobody named is signed `unknown` and counted by no one (backlog pin-job-signs, runs-land-unnamed):
    // said at its start, so the run that started it - a job, a session with no role - shows the gap in its log
    if o.landed_by == "unknown" || o.landed_by.is_empty() {
        println!("land: no AGENT_NAME - this landing is signed Landed-by: unknown; a job or session that runs land names itself (AGENT_NAME=ROLE.RUN, as scripts/agent-env does)");
    }
    if !o.release_only {
        let main = proc::default_branch(dir);
        if b == main {
            return Err(Stop {
                code: 2,
                said: format!("land: on {main} - nothing to land"),
            });
        }
        let route = route_of(dir, o.route)?;
        if o.keep_commits && route == Route::Github {
            return Err(Stop::refuse("land: --keep-commits is the local route's for now (land --route local, or git config land.route local); GitHub's route squashes - nothing pushed"));
        }
        proc::git(dir, &["fetch", "-q", "origin", &main]);
        regen::rebase(dir, o.regen)?;
        guards::record_manual(dir, &b, &o.manual)?;
        guards::glimpses(dir)?;
        guards::puts_back(dir, o.revert_ok)?;
        guards::stale_tree(dir, o.revert_ok, o.revert_window)?;
        guards::licence_marks(dir, o.licence_mark_ok)?;
        guards::schemas(dir, o.schema_ok)?;
        // every refusal that needs no build, before the check that does
        guards::workflows_and_titles(dir)?;
        match route {
            Route::Github => check_in_place(dir)?,
            Route::Local if !local::declares_check(dir) => {
                return Err(Stop::refuse("land: this repository declares no land-check (a Makefile target running its checks) - the local route has nothing to check; nothing pushed"));
            }
            Route::Local => {}
        }
        github::push_branch(dir, &b)?;
        let pr = github::pull_request(dir, &b)?;
        let (landed, used) = match route {
            Route::Github => {
                proc::pause(8); // let the checks register
                                // the PR's head must be the commit checked here: a push by another during the wait is not landed
                let here = proc::git_says(dir, &["rev-parse", "HEAD"]);
                let checked = github::checks(dir, &pr, &o.waits, Some(&here))?;
                github::merge(dir, &pr, &o.landed_by, &checked)?;
                (None, None)
            }
            Route::Local => {
                // let go before the release, which takes it again after its own hold (local::Lock)
                let lock = local::Lock::take(dir)?;
                let (landed, used) = local::land(
                    &lock,
                    dir,
                    &b,
                    &pr,
                    &o.landed_by,
                    &o.rust_dist,
                    o.cache.limit,
                    o.regen,
                    o.keep_commits,
                    &o.waits,
                )?;
                (Some(landed), Some(used))
            }
        };
        github::back_at_main(dir)?;
        println!("land: merged into {}", github::name_with_owner(dir));
        for line in builds::after_landing(dir) {
            println!("{line}");
        }
        if let Some(used) = used {
            // the cache's end (cache.rs): only the local route writes the cache
            for line in cache::prune(&cache::root(), &o.cache, &used) {
                println!("{line}");
            }
        }
        move_tags(dir, &b, &pr, landed.as_deref(), o)?;
    }
    land_release(dir, o)
}

/// The shell land's check on the branch, in place: a repository that declares `make land-check` has it run here,
/// with this host's tools. Its failure stops the landing; it is never skipped (tests/land/check.sh). The local
/// route runs it on the merged tree in a fresh worktree instead.
fn check_in_place(dir: &Path) -> Result<(), Stop> {
    if !dir.join("Makefile").is_file() || !proc::run("make", &["-n", "land-check"], dir).ok {
        return Ok(());
    }
    let out = proc::run("make", &["-s", "land-check"], dir);
    if !out.ok {
        return Err(Stop::refuse(format!(
            "land: make land-check failed - nothing pushed:\n{}",
            out.both()
        )));
    }
    println!("land: make land-check passed");
    said_tail(&out.both());
    Ok(())
}

/// The last lines a passing check said (three at most, each cut to 300 characters), so what it ran - which crates,
/// and why - stays in the landing's output beside Checked-with (backlog land-check-tail-shown).
pub(crate) fn said_tail(output: &str) {
    let lines: Vec<&str> = output
        .lines()
        .map(str::trim_end)
        .filter(|l| !l.trim().is_empty())
        .collect();
    for line in &lines[lines.len().saturating_sub(3)..] {
        let cut: String = line.chars().take(300).collect();
        println!("land: land-check said: {cut}");
    }
}

/// A tag moves only through land, only onto what has landed: by GitHub's route the pull request must show merged;
/// by the local route the tag goes on the very commit main was moved to (`landed`), whatever GitHub shows yet.
fn move_tags(dir: &Path, b: &str, pr: &str, landed: Option<&str>, o: &Options) -> Result<(), Stop> {
    let Some(tag) = &o.tag else { return Ok(()) };
    if landed.is_none() && github::state(dir, pr) != "MERGED" {
        return Err(Stop::refuse(format!(
            "land: {b} is not merged - no tag moved"
        )));
    }
    let at = landed.unwrap_or("HEAD");
    for (t, word) in [(Some(tag), "tagged"), (o.move_tag.as_ref(), "moved")] {
        let Some(t) = t else { continue };
        if proc::git(dir, &["tag", "-f", t, at]).ok
            && proc::git(
                dir,
                &["push", "-q", "-f", "origin", &format!("refs/tags/{t}")],
            )
            .ok
        {
            let short = proc::git_says(dir, &["rev-parse", "--short", at]);
            if word == "tagged" {
                println!("land: tagged {t} on {short}");
            } else {
                println!("land: moved {t} to {short}");
            }
        }
    }
    Ok(())
}

/// The release after a landing: made here for a repository released here (release.rs); else a repository whose
/// release-plz or release-please workflow opens a release PR for what just landed gets it landed too, once its
/// checks pass, with this token, so the release workflow runs on the merge.
fn land_release(dir: &Path, o: &Options) -> Result<(), Stop> {
    // one release at a time in a repository, whichever landing brings it - held only once a release is made; a
    // landing that has merged waits for a release running here, `land --release` is refused beside one
    let wait = !o.release_only;
    if release::here(dir) {
        let _releasing = running::claim_release(dir, wait)?;
        return release::release(dir, o, route_of(dir, o.route)?);
    }
    let rp = github::has_workflow_with(dir, &["release-plz", "release-please"], false);
    if o.release_only && !rp {
        return Err(Stop::refuse("land: no release-plz or release-please workflow in this repository - no release PR to land"));
    }
    if rp && !o.release_only && !o.release {
        println!(
            "land: a release PR, if any, is left (LAND_RELEASE={}); land --release lands it",
            o.release_said
        );
    }
    if !rp || !(o.release_only || o.release) {
        return Ok(());
    }
    let _releasing = running::claim_release(dir, wait)?;
    let last = proc::git_says(dir, &["log", "-1", "--format=%s"]);
    // with the commits kept, any of them may be the one release-plz releases, not only the last: wait for its PR
    let tries = if !o.release_only
        && (o.keep_commits
            || last.starts_with("feat")
            || last.starts_with("fix")
            || last.contains("!:"))
    {
        18
    } else {
        1
    };
    let mut n = String::new();
    for _ in 0..tries {
        n = github::release_pr(dir)?;
        if !n.is_empty() {
            break;
        }
        proc::pause(10);
    }
    if n.is_empty() {
        println!("land: no release PR (nothing to release)");
        return Ok(());
    }
    // main moves only under the landing lock, never under another land's check
    let _lock = local::Lock::take(dir)?;
    if github::state(dir, &n) == "MERGED" {
        println!("land: release PR {n} is merged already - by another, meanwhile");
        return Ok(());
    }
    proc::pause(20); // release-plz may still be updating it
    let checked = github::checks(dir, &n, &o.waits, None)?;
    github::merge(dir, &n, &o.landed_by, &checked)?;
    github::back_at_main(dir)?;
    println!(
        "land: released - {}",
        proc::git_says(dir, &["log", "-1", "--format=%s"])
    );
    Ok(())
}
