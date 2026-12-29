//! The commands land runs - git, gh, make - and how it waits. Every one is found on PATH, so a test stands its own
//! `gh`, `git` or `sleep` in front of the real one (tests/land/*.sh).
use std::io::BufRead;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// What a command did: whether it succeeded, and what it printed (trailing newlines cut, as `$(...)` does).
pub struct Out {
    pub ok: bool,
    pub stdout: String,
    pub stderr: String,
}

impl Out {
    /// Both streams, as `2>&1` would give them.
    pub fn both(&self) -> String {
        match (self.stdout.is_empty(), self.stderr.is_empty()) {
            (_, true) => self.stdout.clone(),
            (true, false) => self.stderr.clone(),
            (false, false) => format!("{}\n{}", self.stdout, self.stderr),
        }
    }
}

fn cut(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes)
        .trim_end_matches('\n')
        .to_string()
}

/// Runs `prog args` in `dir` with `env` added, and waits for it.
pub fn run_env(prog: &str, args: &[&str], dir: &Path, env: &[(&str, &str)]) -> Out {
    let mut c = Command::new(prog);
    c.args(args).current_dir(dir).stdin(Stdio::null());
    for (k, v) in env {
        c.env(k, v);
    }
    match c.output() {
        Ok(o) => Out {
            ok: o.status.success(),
            stdout: cut(&o.stdout),
            stderr: cut(&o.stderr),
        },
        Err(e) => Out {
            ok: false,
            stdout: String::new(),
            stderr: format!("{prog} did not start: {e}"),
        },
    }
}

pub fn run(prog: &str, args: &[&str], dir: &Path) -> Out {
    run_env(prog, args, dir, &[])
}

/// git in `dir`.
pub fn git(dir: &Path, args: &[&str]) -> Out {
    run("git", args, dir)
}

/// git's answer, or nothing when it failed.
pub fn git_says(dir: &Path, args: &[&str]) -> String {
    let o = git(dir, args);
    if o.ok {
        o.stdout
    } else {
        String::new()
    }
}

crate::realises!(
    crate::ideas::D_2026_12_09_LAND_READS_THE_DEFAULT_BRANCH,
    "501a7077dde82bd9"
);

/// The repository's default branch - main, master, dev - as git's origin/HEAD names it (set at clone), taken only
/// when the branch it names is still here. A clone without it, or with one left pointing at a branch the remote
/// renamed, asks the remote once over git (`git remote set-head origin --auto`, no GitHub API request) and keeps
/// the answer. When the remote cannot answer either (offline), the first of main and master this clone has seen;
/// else main.
pub fn default_branch(dir: &Path) -> String {
    origin_head(dir)
        .or_else(|| {
            git(dir, &["remote", "set-head", "origin", "--auto"])
                .ok
                .then(|| origin_head(dir))
                .flatten()
        })
        .unwrap_or_else(|| default_seen(dir))
}

/// The default branch from what this clone already holds, never asking the remote - for a hook, which must answer
/// at once and offline: origin/HEAD's branch when it is still here, else the first of main and master this clone
/// has seen, else main.
pub fn default_branch_here(dir: &Path) -> String {
    origin_head(dir).unwrap_or_else(|| default_seen(dir))
}

/// The branch origin/HEAD names, when that branch is here.
fn origin_head(dir: &Path) -> Option<String> {
    git_says(dir, &["symbolic-ref", "-q", "refs/remotes/origin/HEAD"])
        .strip_prefix("refs/remotes/origin/")
        .map(str::to_string)
        .filter(|b| !b.is_empty() && seen(dir, b))
}

fn default_seen(dir: &Path) -> String {
    ["main", "master"]
        .into_iter()
        .find(|b| seen(dir, b))
        .unwrap_or("main")
        .to_string()
}

fn seen(dir: &Path, b: &str) -> bool {
    git(
        dir,
        &[
            "rev-parse",
            "-q",
            "--verify",
            &format!("refs/remotes/origin/{b}"),
        ],
    )
    .ok
}

/// gh in `dir` (the GitHub token is in the environment: land puts it there at its start).
pub fn gh(dir: &Path, args: &[&str]) -> Out {
    run("gh", args, dir)
}

/// gh's answer, or nothing when it failed.
pub fn gh_says(dir: &Path, args: &[&str]) -> String {
    let o = gh(dir, args);
    if o.ok {
        o.stdout
    } else {
        String::new()
    }
}

/// Runs a command with its output thrown away, killing it after `limit` seconds: its exit code - 124 when it was
/// killed (as timeout(1) says it), 1 when it could not start - and the last line it said on stderr.
pub fn status_within(prog: &str, args: &[&str], dir: &Path, limit: Option<u64>) -> (i32, String) {
    let child = Command::new(prog)
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => return (1, format!("{prog} did not start: {e}")),
    };
    // read beside the wait, so that a full pipe never holds the command
    let (tell, said) = std::sync::mpsc::channel();
    if let Some(err) = child.stderr.take() {
        std::thread::spawn(move || {
            let lines = std::io::BufReader::new(err).split(b'\n');
            for l in lines.map_while(Result::ok) {
                let l = oneline(String::from_utf8_lossy(&l).trim());
                if !l.is_empty() && tell.send(l).is_err() {
                    break;
                }
            }
        });
    }
    let end = limit.map(|l| Instant::now() + Duration::from_secs(l));
    let rc = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s.code().unwrap_or(1),
            Ok(None) if end.is_some_and(|e| Instant::now() >= e) => {
                let _ = child.kill();
                let _ = child.wait();
                // what it started may still hold its stderr: a killed command's words are not waited for
                return (124, String::new());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
            Err(e) => return (1, format!("{prog} could not be waited for: {e}")),
        }
    };
    // its last line is there within a moment of its end; a process it left behind may hold the pipe open for good
    let until = Instant::now() + LAST_WORDS;
    let mut last = String::new();
    while let Ok(line) = said.recv_timeout(until.saturating_duration_since(Instant::now())) {
        last = line;
    }
    (rc, last)
}

/// How long a command that ended is waited for to have its last words read.
const LAST_WORDS: Duration = Duration::from_secs(1);

/// Waits `secs` seconds through sleep(1), so that a test stands in for the time as it did for the shell land.
pub fn pause(secs: u64) {
    let slept = Command::new("sleep")
        .arg(secs.to_string())
        .stdin(Stdio::null())
        .status();
    if slept.is_err() {
        std::thread::sleep(Duration::from_secs(secs));
    }
}

/// One line from what a command printed: a stop of land says why, never hides git's or gh's reason.
pub fn oneline(s: &str) -> String {
    s.replace('\n', " ").chars().take(300).collect()
}

/// The identity a commit land makes itself is signed with: the clone's, else land's own.
pub fn ident(dir: &Path) -> (String, String) {
    let email = git_says(dir, &["config", "user.email"]);
    let name = git_says(dir, &["config", "user.name"]);
    (
        if email.is_empty() {
            "agent@creation-guidelines".into()
        } else {
            email
        },
        if name.is_empty() { "land".into() } else { name },
    )
}

/// `git commit -qm MESSAGE` with land's identity when the clone has none.
pub fn commit_all(dir: &Path, message: &str) -> bool {
    let (email, name) = ident(dir);
    git(dir, &["add", "-A"]).ok
        && git(
            dir,
            &[
                "-c",
                &format!("user.email={email}"),
                "-c",
                &format!("user.name={name}"),
                "commit",
                "-qm",
                message,
            ],
        )
        .ok
}

#[cfg(test)]
mod tests {
    use super::{status_within, Instant};
    use std::path::Path;

    /// A process the command left behind holds its stderr: the command's end is still its end, its words are kept.
    #[test]
    fn a_process_left_behind_holds_nothing_up() {
        let at = Instant::now();
        let line = "sleep 20 >/dev/null & echo boom >&2; exit 3";
        let (rc, said) = status_within("sh", &["-c", line], Path::new("."), Some(10));
        assert_eq!((rc, said.as_str()), (3, "boom"));
        assert!(at.elapsed().as_secs() < 10, "held for {:?}", at.elapsed());
    }
}
