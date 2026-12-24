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
    let Some(f) = claim_file(dir, branch) else {
        return Ok(None);
    };
    // a lock file that cannot be made is not another land: said, and the landing goes on unclaimed
    let _ = f.parent().map(std::fs::create_dir_all);
    if let Err(e) = File::options().create(true).append(true).open(&f) {
        println!("land: landing {branch} - its branch could not be claimed ({}: {e}), so a second land is not refused", f.display());
        return Ok(None);
    }
    let Some(mut held) = super::cache::hold(&f, false, false) else {
        let who = std::fs::read_to_string(&f).unwrap_or_default();
        let who = who.trim();
        return Err(Stop::refuse(format!(
            "land: another land is running on {branch}{} - wait for it to end; nothing done",
            if who.is_empty() {
                String::new()
            } else {
                format!(" ({who})")
            }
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
        "land: landing {branch} (pid {}) - each step is said as it goes; a land-check can take minutes",
        std::process::id()
    );
    Ok(Some(Running(held)))
}
