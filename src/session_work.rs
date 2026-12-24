//! Where a session worked and what it has not landed there, read from its Claude Code transcript and git. The
//! folders come from its Edit, Write and NotebookEdit calls (written) and from its Bash lines' `cd DIR` and
//! `git -C DIR` (visited), relative ones against the folder the line ran in. Each is taken to its git working
//! tree, where the changes not committed and the commits whose content is not on origin/main are counted. A
//! squash-landed branch has its content there, so it counts as landed. A count git cannot give is unknown, never
//! 0. The PreCompact hook reads every place, so that the summary keeps where the work is. The Stop hook reads
//! the written ones, so that a turn does not end with work unlanded and unsaid (backlog items
//! precompact-keeps-task, guard-stop-unlanded).

use crate::shell;
use serde_json::Value;
use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The most folders read from one transcript: a hook must answer in a moment.
const MOST_FOLDERS: usize = 40;

/// One place a session worked in and what is not landed there; a count git could not give is None.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// The working tree's top.
    pub top: PathBuf,
    /// Its branch, when it is on one.
    pub branch: Option<String>,
    /// Paths changed and not committed (untracked ones included).
    pub uncommitted: Option<usize>,
    /// Commits on its branch whose content is not on origin/main.
    pub unlanded_commits: Option<usize>,
}

impl Place {
    /// Whether anything is known not to be landed here.
    pub fn unlanded(&self) -> bool {
        self.uncommitted.unwrap_or(0) + self.unlanded_commits.unwrap_or(0) > 0
    }

    /// One line: the place, its branch and what is not landed.
    pub fn render(&self) -> String {
        let n = |c: Option<usize>| c.map_or_else(|| "unknown".to_string(), |c| c.to_string());
        format!(
            "{} (branch {}): {} uncommitted, {} commit(s) not on origin/main",
            self.top.display(),
            self.branch.as_deref().unwrap_or("detached"),
            n(self.uncommitted),
            n(self.unlanded_commits)
        )
    }
}

/// A folder a transcript names, and whether a file was written in it (else only moved to).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folder {
    pub path: PathBuf,
    pub written: bool,
}

/// Which folders a reader wants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Touched {
    /// Written in or moved to.
    Any,
    /// Written in.
    Written,
}

/// The title the app gave the session whose transcript this is (SESSION/custom-title.json beside it), where it
/// gave one.
pub fn title(transcript: &Path) -> Option<String> {
    let kept = transcript.with_extension("").join("custom-title.json");
    let value: Value = serde_json::from_str(&std::fs::read_to_string(kept).ok()?).ok()?;
    value["customTitle"].as_str().map(str::to_string)
}

/// The folders a transcript's tool calls wrote in or moved to, each once, in their order, at most
/// MOST_FOLDERS. A line that is not valid UTF-8 is read lossily.
pub fn folders_named(transcript: impl BufRead) -> Vec<Folder> {
    let mut out: Vec<Folder> = Vec::new();
    let mut add = |path: PathBuf, written: bool| {
        if let Some(f) = out.iter_mut().find(|f| f.path == path) {
            f.written |= written;
        } else if out.len() < MOST_FOLDERS {
            out.push(Folder { path, written });
        }
    };
    for line in transcript.split(b'\n').map_while(Result::ok) {
        let line = String::from_utf8_lossy(&line);
        if !line.contains("\"tool_use\"") {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let ran_in = v["cwd"].as_str().map(PathBuf::from);
        for tool in v["message"]["content"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|t| t["type"] == "tool_use")
        {
            let input = &tool["input"];
            match tool["name"].as_str().unwrap_or("") {
                "Edit" | "MultiEdit" | "Write" | "NotebookEdit" => {
                    let dir = ["file_path", "notebook_path"]
                        .iter()
                        .find_map(|k| input[k].as_str())
                        .and_then(|f| resolved(f, ran_in.as_deref()))
                        .and_then(|f| f.parent().map(Path::to_path_buf));
                    if let Some(dir) = dir {
                        add(dir, true);
                    }
                }
                "Bash" => {
                    for dir in moved_to(input["command"].as_str().unwrap_or("")) {
                        if let Some(dir) = resolved(&dir, ran_in.as_deref()) {
                            add(dir, false);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    out
}

/// A path as written in a tool call, made absolute: `~` and `$HOME` expanded, a relative one against the
/// folder the call ran in; None when it cannot be (a relative path with no folder, another variable).
fn resolved(path: &str, ran_in: Option<&Path>) -> Option<PathBuf> {
    let home = || std::env::var_os("HOME").map(PathBuf::from);
    let path = if let Some(rest) = path
        .strip_prefix("~/")
        .or_else(|| path.strip_prefix("$HOME/"))
    {
        home()?.join(rest)
    } else if path == "~" || path == "$HOME" {
        home()?
    } else if path.contains('$') {
        return None;
    } else {
        PathBuf::from(path)
    };
    if path.is_absolute() {
        Some(path)
    } else {
        ran_in.map(|d| d.join(path))
    }
}

/// The folders a shell line moves to or runs git in: `cd [-L|-P] DIR`, and `git -C DIR` among git's own options
/// before its command.
fn moved_to(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    for words in shell::simple_commands(line) {
        let words = shell::unwrapped(&words);
        let unquoted = |w: &String| w.trim_matches(['"', '\'']).to_string();
        match words.first().map(String::as_str) {
            Some("cd") => out.extend(
                words
                    .iter()
                    .skip(1)
                    .find(|w| !w.starts_with('-'))
                    .map(unquoted),
            ),
            Some("git") => {
                let mut options = words.iter().skip(1);
                while let Some(w) = options.next() {
                    match w.as_str() {
                        "-C" => out.extend(options.next().map(unquoted)),
                        "-c" => {
                            options.next();
                        }
                        o if o.starts_with('-') => {}
                        _ => break,
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// The places a session worked in - the folders its transcript names (`touched`) and, when given, the folder it
/// runs in - with what is not landed in each, each working tree once. A folder not made yet is taken by its
/// nearest existing parent.
pub fn worked_in(transcript: Option<&Path>, cwd: Option<&Path>, touched: Touched) -> Vec<Place> {
    let folders = transcript
        .and_then(|t| std::fs::File::open(t).ok())
        .map(|f| folders_named(std::io::BufReader::new(f)))
        .unwrap_or_default();
    let mut tops: Vec<PathBuf> = Vec::new();
    let named = folders
        .into_iter()
        .filter(|f| touched == Touched::Any || f.written)
        .map(|f| f.path);
    for dir in cwd.map(Path::to_path_buf).into_iter().chain(named) {
        let Some(existing) = dir.ancestors().find(|a| a.is_dir()) else {
            continue;
        };
        if let Some(top) = git(existing, &["rev-parse", "--show-toplevel"]).map(PathBuf::from) {
            if !tops.contains(&top) {
                tops.push(top);
            }
        }
    }
    tops.into_iter().map(|top| what_is_unlanded(&top)).collect()
}

crate::realises!(
    crate::ideas::D_2026_12_09_LAND_READS_THE_DEFAULT_BRANCH,
    "501a7077dde82bd9"
);
/// origin's default branch as a revision (origin/main, origin/master; main in the texts here means it), read
/// offline (decision 2026-12-09-land-reads-the-default-branch).
fn origin_main(top: &Path) -> String {
    format!("origin/{}", crate::land::proc::default_branch_here(top))
}

/// What is not landed in one working tree.
pub fn what_is_unlanded(top: &Path) -> Place {
    let branch = git(top, &["symbolic-ref", "--short", "-q", "HEAD"]);
    // one line per path in --porcelain, a rename included
    let uncommitted = git_out(top, &["status", "--porcelain"])
        .map(|s| s.lines().filter(|l| !l.is_empty()).count());
    let main = origin_main(top);
    let ahead = git(top, &["rev-list", "--count", &format!("{main}..HEAD")])
        .and_then(|n| n.parse::<usize>().ok());
    let unlanded_commits = match ahead {
        Some(n) if n > 0 && content_on_main(top) => Some(0),
        other => other,
    };
    Place {
        top: top.to_path_buf(),
        branch,
        uncommitted,
        unlanded_commits,
    }
}

/// Whether every file the branch changed since it left origin/main is on origin/main as the branch has it - a
/// branch landed by squash keeps its commits, but its content is there. Main changing one of those files after
/// the landing reads as not landed: said once, then answered.
fn content_on_main(top: &Path) -> bool {
    let main = origin_main(top);
    let range = format!("{main}...HEAD");
    let Some(changed) = git_out(top, &["diff", "-z", "--name-only", &range]) else {
        return false;
    };
    let files: Vec<&str> = changed.split('\0').filter(|f| !f.is_empty()).collect();
    if files.is_empty() {
        return true;
    }
    let mut args = vec![
        "--literal-pathspecs",
        "diff",
        "--quiet",
        main.as_str(),
        "HEAD",
        "--",
    ];
    args.extend(files);
    Command::new("git")
        .arg("-C")
        .arg(top)
        .args(&args)
        .status()
        .is_ok_and(|s| s.success())
}

/// A git command's standard output, trimmed and not empty, when it succeeds.
fn git(dir: &Path, args: &[&str]) -> Option<String> {
    git_out(dir, args)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// A git command's standard output as it is, when it succeeds.
fn git_out(dir: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(name: &str, input: Value) -> String {
        serde_json::json!({"type": "assistant", "cwd": "/w/r", "message": {"content": [
            {"type": "tool_use", "name": name, "input": input}
        ]}})
        .to_string()
    }

    #[test]
    fn the_folders_a_transcript_wrote_in_and_moved_to() {
        let t = [
            line("Edit", serde_json::json!({"file_path": "/w/a/src/x.rs"})),
            line(
                "Bash",
                serde_json::json!({"command": "cd -P /w/b && cargo test; git -C '/w/c' status; git commit -C HEAD"}),
            ),
            line("Write", serde_json::json!({"file_path": "notes/n.md"})),
            line("Bash", serde_json::json!({"command": "cd /w/b && git -c x=y -C ../d log; cd $X"})),
            line("Edit", serde_json::json!({"file_path": "/w/a/src/y.rs"})),
            line("Read", serde_json::json!({"file_path": "/w/e/z.rs"})),
        ]
        .join("\n");
        let got: Vec<(String, bool)> = folders_named(t.as_bytes())
            .into_iter()
            .map(|f| (f.path.display().to_string(), f.written))
            .collect();
        let want = [
            ("/w/a/src", true),
            ("/w/b", false),
            ("/w/c", false),
            ("/w/r/notes", true),
            ("/w/r/../d", false),
        ];
        assert_eq!(got, want.map(|(p, w)| (p.to_string(), w)));
    }

    /// A temp repository whose origin/main is its first commit.
    fn repo(name: &str) -> PathBuf {
        let r = std::env::temp_dir().join(format!("ia-sw-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&r);
        std::fs::create_dir_all(&r).unwrap();
        run(&r, &["init", "-q", "-b", "main"]);
        run(&r, &["commit", "-q", "--allow-empty", "-m", "first"]);
        run(&r, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        r
    }

    fn run(r: &Path, args: &[&str]) {
        let ok = Command::new("git")
            .arg("-C")
            .arg(r)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .status()
            .unwrap()
            .success();
        assert!(ok, "git {args:?}");
    }

    #[test]
    fn a_change_not_committed_and_a_commit_not_on_main_are_counted() {
        let r = repo("unlanded");
        std::fs::write(r.join("é new.md"), "x\n").unwrap();
        assert_eq!(what_is_unlanded(&r).uncommitted, Some(1));
        run(&r, &["checkout", "-q", "-b", "feat"]);
        run(&r, &["add", "-A"]);
        run(&r, &["commit", "-q", "-m", "feat"]);
        let p = what_is_unlanded(&r);
        assert_eq!((p.uncommitted, p.unlanded_commits), (Some(0), Some(1)));
        assert!(
            p.unlanded()
                && p.render()
                    .contains("(branch feat): 0 uncommitted, 1 commit")
        );
        let _ = std::fs::remove_dir_all(r);
    }

    #[test]
    fn a_branch_landed_by_squash_is_landed_and_no_origin_is_unknown() {
        let r = repo("squash");
        run(&r, &["checkout", "-q", "-b", "feat"]);
        std::fs::write(r.join("é a.md"), "a\n").unwrap();
        run(&r, &["add", "-A"]);
        run(&r, &["commit", "-q", "-m", "one"]);
        // main gets the same content in one other commit, as a squash merge gives it
        run(&r, &["checkout", "-q", "main"]);
        run(&r, &["checkout", "-q", "feat", "--", "é a.md"]);
        run(&r, &["commit", "-q", "-m", "squashed"]);
        run(&r, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        run(&r, &["checkout", "-q", "feat"]);
        let p = what_is_unlanded(&r);
        assert_eq!((p.uncommitted, p.unlanded_commits), (Some(0), Some(0)));
        run(&r, &["update-ref", "-d", "refs/remotes/origin/main"]);
        let p = what_is_unlanded(&r);
        assert_eq!(p.unlanded_commits, None);
        assert!(p.render().contains("unknown commit(s)"));
        let _ = std::fs::remove_dir_all(r);
    }
}
