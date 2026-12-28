//! A repository released here (decision 2026-12-09-releases-made-locally; research github-as-a-mirror): one that
//! keeps a release-plz config and no release-plz workflow. GitHub's bot no longer releases it; land does, after a
//! landing or on `land --release`:
//!
//! 1. `release-plz release-pr` in a clone of origin's main kept in land's cache, with the GitHub token land holds -
//!    so the release PR is the token owner's, and its checks run with no approval held;
//! 2. that PR landed by the repository's route, like any change (the local route posts land/check on it);
//! 3. `release-plz release` on the main it landed: the tags, the GitHub release, and `cargo publish` with the
//!    crates.io token the author placed (`cargo login` writes it to cargo's credentials.toml, mode 600).
//!
//! Steps 1 and 2 run under the repository's landing lock (local::Lock): a release waits for a land that is checking,
//! and main never moves under its check.
//!
//! Before the release PR lands, the crates.io token must be there, so that main never holds a version that cannot
//! be published; land asks only whether it is there, and never reads it. Its large outputs (release-plz's copies
//! of the project, cargo's target) stay on disk under land's cache, never in the temporary folder.
use super::github;
use super::local::{self, Fresh};
use super::proc::{self, git, git_says, oneline, run_env, Out};
use super::{Options, Route, Stop};
use std::path::{Path, PathBuf};

crate::realises!(
    crate::ideas::D_2026_12_09_RELEASES_MADE_LOCALLY,
    "a227a9da3a136559"
);

/// Whether the repository here is released here: a release-plz config (release-plz's own places for it) and no
/// workflow that runs release-plz.
pub fn here(dir: &Path) -> bool {
    let config = [
        "release-plz.toml",
        ".release-plz.toml",
        ".config/release-plz.toml",
    ]
    .iter()
    .any(|c| dir.join(c).is_file());
    config && !github::has_workflow_with(dir, &["release-plz"], true)
}

/// The release, read top to bottom: the release PR, landed by the route, then released from main.
pub fn release(dir: &Path, o: &Options, route: Route) -> Result<(), Stop> {
    if !o.release_only && !o.release {
        println!(
            "land: no release made (LAND_RELEASE={}); land --release makes it",
            o.release_said
        );
        return Ok(());
    }
    if std::env::var("GH_TOKEN").unwrap_or_default().is_empty() {
        return Err(Stop::refuse("land: no GitHub token (GH_TOKEN, else ~/.config/ideal-agent/token) - release-plz needs it to open the release PR and the GitHub release; nothing released"));
    }
    let place = local::place(dir)?;
    // held from here until the release PR has landed; the PR is made only once it is, so from a main that holds what
    // the land waited for brought
    let lock = local::Lock::take(dir)?;
    let pr = match release_pr(dir, &place)? {
        Some(pr) => pr,
        None if o.release_only => {
            drop(lock); // publishing moves no branch
            println!("land: no release PR - releasing what main holds, if it is not yet released");
            return publish(dir, &place, o);
        }
        None => {
            println!("land: no release PR (nothing to release)");
            return Ok(());
        }
    };
    println!(
        "land: release PR {} ({}) made here by release-plz",
        pr.number, pr.branch
    );
    if !o.registry_token {
        return Err(Stop::refuse(format!(
            "land: no crates.io token here - release PR {} is left open, not landed, so main never holds a version that cannot be published. The author places it, once: `cargo login` (it asks for the token and writes {} with mode 600); then `land --release`",
            pr.number,
            o.cargo_home.join("credentials.toml").display()
        )));
    }
    land_pr(&lock, dir, &pr, o, route)?;
    drop(lock);
    publish(dir, &place, o).map_err(|stop| Stop {
        said: format!(
            "{}\nland: release PR {} is landed, so main holds a version not yet published - `land --release` publishes it",
            stop.said, pr.number
        ),
        ..stop
    })
}

/// The release PR release-plz opened or updated.
struct ReleasePr {
    number: String,
    branch: String,
}

/// A clone of origin's main in land's cache, on the branch `main` (release-plz release-pr refuses a detached HEAD,
/// and opens its PR against the branch it is on), pushing to the clone's origin; removed when dropped.
struct MainClone {
    at: PathBuf,
}

impl MainClone {
    fn make(dir: &Path, place: &Path) -> Result<MainClone, Stop> {
        let url = git_says(dir, &["remote", "get-url", "origin"]);
        if url.is_empty() {
            return Err(Stop::refuse(
                "land: this clone has no origin - nothing released",
            ));
        }
        let c = MainClone {
            at: place.join("release"),
        };
        let _ = std::fs::remove_dir_all(&c.at);
        let _ = std::fs::create_dir_all(place);
        let at = c.at.to_string_lossy().to_string();
        // the clone's objects come from this one, so only what main gained since is fetched
        let src = git_says(dir, &["rev-parse", "--show-toplevel"]);
        let main = super::proc::default_branch(dir);
        let steps: [(&Path, Vec<&str>); 4] = [
            (place, vec!["clone", "-q", "--no-checkout", &src, &at]),
            (&c.at, vec!["remote", "set-url", "origin", &url]),
            (&c.at, vec!["fetch", "-q", "origin", &main]),
            (&c.at, vec!["checkout", "-q", "-B", &main, "FETCH_HEAD"]),
        ];
        for (in_dir, args) in steps {
            let o = git(in_dir, &args);
            if !o.ok {
                return Err(Stop::refuse(format!(
                    "land: a clone of origin's main could not be made at {} (git {}: {}) - nothing released",
                    c.at.display(),
                    args[0],
                    oneline(&o.stderr)
                )));
            }
        }
        Ok(c)
    }
}

impl Drop for MainClone {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

/// release-plz in `at`, with the GitHub token land holds as its git token, its copies and cargo's target on disk
/// under the cache folder `place`.
fn release_plz(at: &Path, place: &Path, args: &[&str]) -> Out {
    let tmp = place.join("release-tmp");
    let _ = std::fs::create_dir_all(&tmp);
    let tmp = tmp.to_string_lossy().to_string();
    let target = place.join("target-release").to_string_lossy().to_string();
    let token = std::env::var("GH_TOKEN").unwrap_or_default();
    let env = [
        ("GIT_TOKEN", token.as_str()),
        ("TMPDIR", tmp.as_str()),
        ("CARGO_TARGET_DIR", target.as_str()),
    ];
    run_env("release-plz", args, at, &env)
}

/// The last line of `out` that is a JSON object.
fn json(out: &str) -> Option<serde_json::Value> {
    out.lines()
        .rev()
        .find(|l| l.trim_start().starts_with('{'))
        .and_then(|l| serde_json::from_str(l).ok())
}

/// Step 1: `release-plz release-pr` on origin's main - the release PR it opened or updated, or none when every
/// package is up to date.
fn release_pr(dir: &Path, place: &Path) -> Result<Option<ReleasePr>, Stop> {
    let _held = hold(place)?;
    let main = MainClone::make(dir, place)?;
    println!("land: release-plz release-pr on origin's main");
    let o = release_plz(&main.at, place, &["release-pr", "--output", "json"]);
    if !o.ok {
        return Err(Stop::refuse(format!(
            "land: release-plz release-pr failed - nothing released:\n{}",
            o.both()
        )));
    }
    let Some(said) = json(&o.stdout) else {
        return Err(Stop::refuse(format!(
            "land: release-plz release-pr said no JSON - nothing released:\n{}",
            o.both()
        )));
    };
    let Some(pr) = said["prs"].as_array().and_then(|p| p.first()) else {
        return Ok(None);
    };
    let number = pr["number"].as_u64().map(|n| n.to_string());
    let branch = pr["head_branch"].as_str().map(String::from);
    match (number, branch) {
        (Some(number), Some(branch)) => Ok(Some(ReleasePr { number, branch })),
        _ => Err(Stop::refuse(format!(
            "land: release-plz release-pr named no PR number and branch - nothing released: {said}"
        ))),
    }
}

/// The cache folder `place` held for this landing's release, so that another landing's pruning leaves it.
fn hold(place: &Path) -> Result<std::fs::File, Stop> {
    let held =
        super::cache::hold(&super::cache::place_lock(place), false, true).ok_or_else(|| {
            Stop::refuse(format!(
                "land: the cache folder {} could not be locked - nothing released",
                place.display()
            ))
        })?;
    let _ = std::fs::create_dir_all(place);
    super::cache::mark_used(place);
    Ok(held)
}

/// Where the release PR is checked out to be landed: beside the clone's cache folder and never in it. land works
/// there while it waits for GitHub's checks and holds no lock on the folder then; the dot keeps it out of what
/// another landing prunes (cache::entries).
fn pr_worktree(place: &Path) -> std::path::PathBuf {
    let name = place.file_name().unwrap_or_default().to_string_lossy();
    place.with_file_name(format!(".{name}.release-pr"))
}

/// Step 2: the release PR landed by the repository's route, like any change.
fn land_pr(
    lock: &local::Lock,
    dir: &Path,
    pr: &ReleasePr,
    o: &Options,
    route: Route,
) -> Result<(), Stop> {
    match route {
        Route::Github => {
            proc::pause(8); // let the checks register, as for any change
            let checked = github::checks(dir, &pr.number, &o.waits, None)?;
            github::merge(dir, &pr.number, &o.landed_by, &checked)?;
        }
        Route::Local => {
            let fetched = git(
                dir,
                &[
                    "fetch",
                    "-q",
                    "origin",
                    &format!("+refs/heads/{0}:refs/remotes/origin/{0}", pr.branch),
                ],
            );
            if !fetched.ok {
                return Err(Stop::refuse(format!(
                    "land: the release PR's branch {} could not be fetched ({}) - not landed",
                    pr.branch,
                    oneline(&fetched.stderr)
                )));
            }
            let place = local::place(dir)?;
            // one folder: only the holder of the landing lock is here
            let wt = Fresh::add(dir, pr_worktree(&place), &format!("origin/{}", pr.branch))?;
            local::land(
                lock,
                &wt.at,
                &pr.branch,
                &pr.number,
                &o.landed_by,
                &o.rust_dist,
                &o.cache,
                false,
                false,
                &o.waits,
            )?;
        }
    }
    github::back_at_main(dir)?;
    println!(
        "land: release PR {} landed - {}",
        pr.number,
        git_says(
            dir,
            &[
                "log",
                "-1",
                "--format=%s",
                &format!("origin/{}", super::proc::default_branch(dir)),
            ],
        )
    );
    Ok(())
}

/// Step 3: `release-plz release` on origin's main: each package whose version is not yet published is tagged,
/// released on GitHub and published.
fn publish(dir: &Path, place: &Path, o: &Options) -> Result<(), Stop> {
    if !o.registry_token {
        return Err(Stop::refuse(format!(
            "land: no crates.io token here - nothing released. The author places it, once: `cargo login` (it writes {} with mode 600); then `land --release`",
            o.cargo_home.join("credentials.toml").display()
        )));
    }
    let _held = hold(place)?;
    let main = MainClone::make(dir, place)?;
    let at = git_says(&main.at, &["rev-parse", "--short", "HEAD"]);
    println!("land: release-plz release on origin's main ({at})");
    let out = release_plz(&main.at, place, &["release", "--output", "json"]);
    if !out.ok {
        return Err(Stop::refuse(format!(
            "land: release-plz release failed on {at}:\n{}",
            out.both()
        )));
    }
    let released: Vec<String> = json(&out.stdout)
        .and_then(|j| j["releases"].as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|r| {
            Some(format!(
                "{} {}",
                r["package_name"].as_str()?,
                r["version"].as_str()?
            ))
        })
        .collect();
    if released.is_empty() {
        println!("land: nothing to publish - every package of {at} is released already");
    } else {
        println!("land: released {} from {at}", released.join(", "));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_release_prs_worktree_is_no_entry_another_landing_could_prune() {
        let root = std::env::temp_dir().join(format!("land-release-wt-{}", std::process::id()));
        let place = root.join("w-0123456789ab");
        std::fs::create_dir_all(pr_worktree(&place)).unwrap();
        std::fs::create_dir_all(&place).unwrap();
        let entries = crate::cache::entries(&root);
        assert_eq!(entries.len(), 1, "{entries:?}");
        assert_eq!(entries[0].path, place);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
