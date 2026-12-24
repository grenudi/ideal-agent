//! A landing says it runs, and only one runs per branch (backlog land-says-it-runs). From lab-tools' owner,
//! 2026-12-23: a land in the background printed nothing until its land-check ended - `land 2>&1 | tail -2` shows
//! nothing before its end - and was taken for dead; a second one raced it in the same worktree. So a landing says
//! its first line before anything slow, and holds an exclusive lock on its branch's file in the repository's common
//! git folder for as long as it runs: the kernel lets it go when the run ends, however it ends (practice 48), so a
//! killed land leaves nothing that blocks; the file's text - pid and time - is only for the refusal's words.
crate::realises!(
    crate::ideas::P_48_EVERY_LIMIT_HAS_AN_OWNER,
    "a44ecadd70937dc6"
);

use super::proc::git_says;
use super::Stop;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

/// A branch held by this landing; the lock goes when the landing ends.
pub struct Running(#[allow(dead_code)] File);

/// The lock's file: one per branch, in the repository's common git folder, so that two worktrees of one clone see
/// each other's.
fn claim_file(dir: &Path, branch: &str) -> Option<PathBuf> {
    let common = git_says(
        dir,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    );
    if common.is_empty() {
        return None;
    }
    let key: String = branch
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect();
    Some(
        PathBuf::from(common)
            .join("land-running")
            .join(format!("{key}.lock")),
    )
}

/// Holds the branch for this landing, and says the landing's first line. Refused while another land holds it.
pub fn claim(dir: &Path, branch: &str) -> Result<Option<Running>, Stop> {
    hold_named(
        dir,
        branch,
        &format!("on {branch}"),
        &format!("landing {branch}"),
        false,
    )
}

/// Holds the repository's release for this landing: one release at a time, whichever branch the landing came from -
/// after its merge a worktree is on main or detached, so its branch's hold no longer tells two releases apart
/// (backlog land-release-one-at-a-time). The key starts with a dot, which no branch's name can. `wait`: a landing
/// that has merged waits for a release running here, said; else (`land --release`) it is refused beside one.
pub fn claim_release(dir: &Path, wait: bool) -> Result<Option<Running>, Stop> {
    hold_named(dir, ".release", "a release here", "releasing", wait)
}

/// Holds the lock named `key`; `what` names what another land holds, `doing` this one's first line; `wait`: wait
/// for it, saying so, rather than refuse.
fn hold_named(
    dir: &Path,
    key: &str,
    what: &str,
    doing: &str,
    wait: bool,
) -> Result<Option<Running>, Stop> {
    let Some(f) = claim_file(dir, key) else {
        return Ok(None);
    };
    // a lock file that cannot be made is not another land: said, and the landing goes on unclaimed
    let _ = f.parent().map(std::fs::create_dir_all);
    if let Err(e) = File::options().create(true).append(true).open(&f) {
        println!(
            "land: {doing} - it could not be held ({}: {e}), so a second land is not refused",
            f.display()
        );
        return Ok(None);
    }
    let who = || {
        let w = std::fs::read_to_string(&f).unwrap_or_default();
        let w = w.trim().to_string();
        if w.is_empty() {
            String::new()
        } else {
            format!(" ({w})")
        }
    };
    let held = match super::cache::hold(&f, false, false) {
        Some(h) => Some(h),
        None if wait => {
            println!(
                "land: another land is running {what}{} - waiting for it to end",
                who()
            );
            super::cache::hold(&f, false, true)
        }
        None => None,
    };
    let Some(mut held) = held else {
        return Err(Stop::refuse(format!(
            "land: another land is running {what}{} - wait for it to end; nothing done",
            who()
        )));
    };
    let now = std::process::Command::new("date")
        .arg("-Is")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let _ = held.set_len(0);
    let _ = writeln!(held, "pid {}, since {now}", std::process::id());
    println!(
        "land: {doing} (pid {}) - each step is said as it goes; a check can take minutes",
        std::process::id()
    );
    Ok(Some(Running(held)))
}
