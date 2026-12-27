//! A shared clone that is behind its origin's main, brought to it by the guard (decision
//! 2026-12-27-the-guard-brings-a-clean-clone-to-main): what an agent refused there always did next by hand. Only
//! where it loses nothing and ends soon: the clone stands on main, with nothing uncommitted, no commit of its own
//! and no step of git under way, git is not at work in it, and few files change. Then `git merge --ff-only` to the
//! origin/main it already has - no fetch - which itself refuses to overwrite an untracked file, and here an
//! ignored one too. Anything else is left as it is, and why is said.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

crate::realises!(
    crate::ideas::D_2026_12_27_THE_GUARD_BRINGS_A_CLEAN_CLONE_TO_MAIN,
    "dbd7fbbfb46e4c0f"
);

/// A shared clone behind main that stays there.
#[derive(Debug)]
pub struct Stale {
    pub top: PathBuf,
    /// How many commits its HEAD is behind.
    pub behind: u32,
    /// Why the guard did not bring it forward.
    pub why: String,
}

/// How many changed files a hook takes on: a checkout of more (a kernel tree's) may outlast the hook.
const MOST_FILES: usize = 500;

/// How often, and how far apart, another git at work in the clone is waited for: most often another guard doing
/// the same.
const TRIES: u32 = 10;
const APART: Duration = Duration::from_millis(100);

/// How many looks running must find the same reason. A git that brings the clone forward writes its files, then its
/// index, then its HEAD: a look between two of them sees changes nobody made.
const SETTLED: u32 = 4;

/// How long one call of the guard may spend bringing clones forward, however many it names: less than the guard's
/// own patience, so that what could not be done is said.
pub const PATIENCE: Duration = Duration::from_secs(6);

/// A merge is not begun with less than this left.
const LEAST_FOR_A_MERGE: Duration = Duration::from_secs(1);

/// What git keeps in its folder while a step of several is under way: moving main under it would spoil its way back.
const UNDER_WAY: [&str; 7] = [
    "rebase-apply",
    "rebase-merge",
    "MERGE_HEAD",
    "CHERRY_PICK_HEAD",
    "REVERT_HEAD",
    "BISECT_LOG",
    "sequencer",
];

/// Brings the clone at `top`, `behind` commits behind `origin/BRANCH`, to it: what to tell the model, or None where
/// another git did it meanwhile.
pub fn to_main(
    top: &Path,
    branch: &str,
    behind: u32,
    until: Instant,
) -> Result<Option<String>, Stale> {
    let main = format!("refs/remotes/origin/{branch}");
    let stale = |why: String| Stale {
        top: top.to_path_buf(),
        behind,
        why,
    };
    let mut why = String::new();
    let mut merge_said: Option<String> = None;
    let mut settled = 0;
    for attempt in 0..TRIES {
        if attempt > 0 {
            std::thread::sleep(APART);
        }
        if git(top, &["merge-base", "--is-ancestor", &main, "HEAD"]).is_ok() {
            return Ok(None);
        }
        let reason = match hindered(top, branch, &main) {
            Some(Hindrance::GitAtWork(lock)) => {
                why = format!(
                    "another git is at work in it, or left its lock behind ({})",
                    lock.display()
                );
                settled = 0;
                continue;
            }
            Some(Hindrance::Stays(reason)) => reason,
            None if Instant::now() + LEAST_FOR_A_MERGE > until => {
                return Err(stale(
                    "no time was left in this hook; make the call again".into(),
                ))
            }
            None => match merge(top, &main, until) {
                Merged::Done => {
                    let commits = if behind == 1 { "commit" } else { "commits" };
                    return Ok(Some(format!(
                        "ideal-agent guard: {} was {behind} {commits} behind main and is brought to it; what you \
                         read there before may have changed.",
                        top.display()
                    )));
                }
                Merged::StillAtIt => {
                    return Err(stale(
                        "git is still bringing it there; make the call again in a moment".into(),
                    ))
                }
                Merged::Locked => {
                    why = "another git is at work in it".into();
                    continue;
                }
                Merged::Refused(said) => {
                    let reason = format!("git merge --ff-only refused: {said}");
                    merge_said.get_or_insert_with(|| reason.clone());
                    reason
                }
            },
        };
        settled = if reason == why { settled + 1 } else { 1 };
        why = reason;
        if settled == SETTLED {
            break;
        }
    }
    // the merge's own words, before what a later look makes of the state it left
    Err(stale(merge_said.unwrap_or(why)))
}

enum Merged {
    Done,
    /// It outlasts the hook, and ends by itself.
    StillAtIt,
    /// Another git took the index first.
    Locked,
    Refused(String),
}

/// The merge, in a process group of its own and with no pipe to the guard: one the guard gives up on runs to its
/// end, where a closed pipe would stop it between two commits.
fn merge(top: &Path, main: &str, until: Instant) -> Merged {
    use std::os::unix::process::CommandExt;
    let said = std::env::temp_dir().join(format!("ideal-agent-forward-{}", std::process::id()));
    let refused = |e: std::io::Error| Merged::Refused(e.to_string());
    let file = match std::fs::File::create(&said) {
        Ok(f) => f,
        Err(e) => return refused(e),
    };
    let started = command(top)
        .args([
            "merge",
            "--ff-only",
            "--no-overwrite-ignore",
            "--quiet",
            main,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(file)
        .process_group(0)
        .spawn();
    let ended = started.and_then(|mut child| loop {
        match child.try_wait()? {
            None if Instant::now() < until => {
                std::thread::sleep(Duration::from_millis(10));
            }
            ended => return Ok(ended),
        }
    });
    let words = std::fs::read_to_string(&said).unwrap_or_default();
    let _ = std::fs::remove_file(&said);
    match ended {
        Err(e) => refused(e),
        Ok(None) => Merged::StillAtIt,
        Ok(Some(status)) if status.success() => Merged::Done,
        Ok(Some(_)) if words.contains("index.lock") => Merged::Locked,
        Ok(Some(_)) => Merged::Refused(words.split_whitespace().collect::<Vec<_>>().join(" ")),
    }
}

enum Hindrance {
    /// It holds this lock.
    GitAtWork(PathBuf),
    Stays(String),
}

fn hindered(top: &Path, branch: &str, main: &str) -> Option<Hindrance> {
    let stays = |why: String| Some(Hindrance::Stays(why));
    // a worktree's `.git` may be a file that names the folder (--separate-git-dir, a submodule)
    let own = match git(top, &["rev-parse", "--absolute-git-dir"]) {
        Ok(dir) => PathBuf::from(dir),
        Err(e) => return stays(format!("git rev-parse failed: {e}")),
    };
    // main's own lock among them: left behind, git would write the files and then fail to move main
    let main_lock = format!("refs/heads/{branch}.lock");
    let held = ["index.lock", "HEAD.lock", &main_lock]
        .into_iter()
        .map(|lock| own.join(lock))
        .find(|lock| lock.exists());
    if let Some(lock) = held {
        return Some(Hindrance::GitAtWork(lock));
    }
    if let Some(step) = UNDER_WAY.iter().find(|s| own.join(s).exists()) {
        return stays(format!("a step of git is under way in it ({step})"));
    }
    match git(top, &["symbolic-ref", "--short", "-q", "HEAD"]) {
        Ok(on) if on == branch => {}
        Ok(on) => return stays(format!("it is on branch {on}, not {branch}")),
        Err(_) => return stays("it is on no branch".into()),
    }
    // the index is only read: no lock taken that would hinder another git
    let status = [
        "--no-optional-locks",
        "status",
        "--porcelain",
        "--untracked-files=no",
    ];
    match git(top, &status) {
        Ok(changes) if changes.is_empty() => {}
        Ok(_) => return stays("it holds changes not committed".into()),
        Err(e) => return stays(format!("git status failed: {e}")),
    }
    if git(top, &["merge-base", "--is-ancestor", "HEAD", main]).is_err() {
        return stays("it has commits of its own".into());
    }
    let changed = match git(top, &["diff", "--raw", "--no-renames", "HEAD", main]) {
        Ok(changed) => changed,
        Err(e) => return stays(format!("git diff failed: {e}")),
    };
    // `:OLDMODE NEWMODE ...`; a submodule's mode is 160000, and its own checkout would stay behind
    let submodule = |line: &str| line.split(' ').take(2).any(|m| m.ends_with("160000"));
    if changed.lines().any(submodule) {
        return stays("a submodule of it would move".into());
    }
    let files = changed.lines().count();
    if files > MOST_FILES {
        return stays(format!("{files} files would change, too many for a hook"));
    }
    None
}

/// Git in the clone, never asking the network for an object a partial clone lacks.
fn command(dir: &Path) -> Command {
    let mut git = Command::new("git");
    git.arg("-C").arg(dir).env("GIT_NO_LAZY_FETCH", "1");
    git
}

/// What git printed, or what it said when it failed.
fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).trim().to_string();
    match command(dir).args(args).output() {
        Ok(o) if o.status.success() => Ok(text(&o.stdout)),
        Ok(o) => Err(text(&o.stderr)),
        Err(e) => Err(e.to_string()),
    }
}
