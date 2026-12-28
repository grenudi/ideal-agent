//! What agents leave behind, pruned once a day by the session start (`ideal-agent prune now`). Agent worktrees: a
//! linked worktree of a clone under ~/Projects that nothing wrote to for three days is removed - its branch stays, so
//! no commit is lost - and one with uncommitted changes, or with files git ignores that cargo did not build, is kept
//! and named, for its owner (backlog stale-worktrees-pruned, prune-keeps-run-logs). A session that cds into an old
//! worktree reads very old state, and the guard's stale-clone check sees only a clone's main checkout.
use std::path::{Path, PathBuf};
use std::process::Command;

/// What became of one worktree.
#[derive(Debug, PartialEq, Eq)]
pub enum Fate {
    Removed,
    /// would be removed (show)
    Old,
    /// uncommitted changes: kept, for its owner
    Dirty,
    /// files git ignores that nothing can build again (a run's log): kept, for its owner, each named
    Holds(Vec<String>),
    /// the commit it stands on is on no branch: kept, for its owner
    Unreferenced(String),
    /// git, or the file system, refused to remove it: kept, with its word
    Refused(String),
}

/// A linked worktree, as `git worktree list --porcelain` gives it: its path, and whether it is locked or prunable.
#[derive(Debug, PartialEq, Eq)]
pub struct Linked {
    pub path: PathBuf,
    pub locked: bool,
    pub missing: bool,
}

/// The linked worktrees in `git worktree list --porcelain` - the first block is the main checkout.
pub fn linked(porcelain: &str) -> Vec<Linked> {
    porcelain
        .split("\n\n")
        .skip(1)
        .filter_map(|block| {
            let path = block.lines().find_map(|l| l.strip_prefix("worktree "))?;
            Some(Linked {
                path: PathBuf::from(path),
                locked: block
                    .lines()
                    .any(|l| l == "locked" || l.starts_with("locked ")),
                missing: block
                    .lines()
                    .any(|l| l == "prunable" || l.starts_with("prunable ")),
            })
        })
        .collect()
}

fn git(dir: &Path, args: &[&str]) -> Option<String> {
    Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
}

/// Whether anything under `dir` was written in the last `days` days - its first such file found ends the walk.
fn written_within(dir: &Path, days: u32) -> bool {
    Command::new("find")
        .arg(dir)
        .args(["-mtime", &format!("-{days}"), "-print", "-quit"])
        .output()
        .map_or(true, |o| !o.stdout.is_empty() || !o.status.success())
}

/// The clones under ~/Projects: each `.git` directory four levels down at most.
fn clones(projects: &Path) -> Vec<PathBuf> {
    let out = Command::new("find")
        .arg(projects)
        .args(["-maxdepth", "4", "-name", ".git", "-type", "d", "-prune"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    out.lines()
        .filter_map(|l| Path::new(l).parent().map(Path::to_path_buf))
        .collect()
}

/// Whether a file is in `at`, or is it: links not followed, and what cargo built (`built`) left out.
fn holds_a_file(at: &Path, built: &[PathBuf]) -> std::io::Result<bool> {
    if built.iter().any(|b| b == at) {
        return Ok(false);
    }
    let kind = std::fs::symlink_metadata(at)?.file_type();
    if !kind.is_dir() {
        return Ok(kind.is_file());
    }
    for e in std::fs::read_dir(at)? {
        if holds_a_file(&e?.path(), built)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// What `git worktree remove` would take without a word: the files git ignores in the worktree at `top`, a folder of
/// them by its name - but for what cargo built, which it builds again, and links, whose files are elsewhere. A run
/// writes its log there (surya-lab's attended-*.log, 2026-12-28). None when it cannot be read.
fn ignored(top: &Path) -> Option<Vec<String>> {
    let list = git(
        top,
        &[
            "ls-files",
            "-z",
            "--others",
            "--ignored",
            "--exclude-standard",
            "--directory",
        ],
    )?;
    // a submodule never fetched is an empty folder to git, which says nothing of what is written in it
    let tracked = git(top, &["ls-files", "-z", "--stage"])?;
    let submodules = tracked
        .split('\0')
        .filter(|l| l.starts_with("160000 "))
        .filter_map(|l| l.split_once('\t'))
        .map(|(_, path)| format!("{path}/"))
        .filter(|path| top.join(path).is_dir());
    let built = crate::land::builds::in_worktree(top);
    let mut held: Vec<String> = Vec::new();
    for name in list
        .split('\0')
        .filter(|n| !n.is_empty())
        .map(String::from)
        .chain(submodules)
    {
        // git names a folder, and may name what is in it as well
        if held
            .iter()
            .any(|h| h.ends_with('/') && name.starts_with(h.as_str()))
        {
            continue;
        }
        if holds_a_file(&top.join(name.trim_end_matches('/')), &built).ok()? {
            held.push(name);
        }
    }
    Some(held)
}

/// The first few of `files`, and how many more: a tree a kernel was built in ignores thousands.
fn named(files: &[String]) -> String {
    const SHOWN: usize = 5;
    let first = files[..files.len().min(SHOWN)].join(", ");
    match files.len().saturating_sub(SHOWN) {
        0 => first,
        more => format!("{first} and {more} more"),
    }
}

/// Why the worktree at `top`, its work committed, must stay all the same: its commit is on no branch or tag, or it
/// holds files git ignores - or neither could be read. None when nothing would be lost with it.
fn only_copy(top: &Path) -> Option<Fate> {
    let unread = |what: &str| Some(Fate::Refused(format!("{what} could not be read")));
    let head = git(top, &["rev-parse", "--short", "HEAD"]);
    let holds = git(top, &["for-each-ref", "--count=1", "--contains", "HEAD"]);
    let (Some(head), Some(holds)) = (head, holds) else {
        return unread("the commit it stands on");
    };
    if holds.trim().is_empty() {
        return Some(Fate::Unreferenced(head.trim().to_string()));
    }
    match ignored(top) {
        None => unread("what git ignores in it"),
        Some(held) if held.is_empty() => None,
        Some(held) => Some(Fate::Holds(held)),
    }
}

/// Each worktree of the clones under `projects` that nothing wrote to for `days` days, and what became of it;
/// `now` removes, else only shows. Kept is one that would take the only copy of something with it: work not committed,
/// a commit on no branch, files git ignores. A locked one is never touched; one whose folder is gone is pruned by git.
pub fn sweep(projects: &Path, days: u32, now: bool) -> Vec<(PathBuf, Fate)> {
    let mut out = Vec::new();
    for clone in clones(projects) {
        let Some(list) = git(&clone, &["worktree", "list", "--porcelain"]) else {
            continue;
        };
        for w in linked(&list) {
            if w.locked || w.missing || written_within(&w.path, days) {
                continue;
            }
            let dirty = git(
                &w.path,
                &["status", "--porcelain", "--untracked-files=normal"],
            )
            .is_none_or(|s| !s.trim().is_empty());
            let fate = if dirty {
                Fate::Dirty
            } else if let Some(kept) = only_copy(&w.path) {
                kept
            } else if !now {
                Fate::Old
            } else {
                let o = Command::new("git")
                    .arg("-C")
                    .arg(&clone)
                    .args(["worktree", "remove"])
                    .arg(&w.path)
                    .output();
                match o {
                    Ok(o) if o.status.success() => Fate::Removed,
                    Ok(o) => Fate::Refused(String::from_utf8_lossy(&o.stderr).trim().to_string()),
                    Err(e) => Fate::Refused(e.to_string()),
                }
            };
            out.push((w.path, fate));
        }
        if now {
            let _ = git(&clone, &["worktree", "prune"]);
        }
    }
    out
}

/// What cargo built in the linked worktrees that stay, nothing written to it for `days` days: removed with `now`, else
/// shown. The worktree itself - a branch that waits, work not committed - is kept as it is: only what cargo can build
/// again goes (land::builds; lab-tools' owner, 2026-12-28: 17 GB and 4 GB in two branches waiting to land). A locked
/// worktree is never touched.
pub fn sweep_builds(projects: &Path, days: u32, now: bool) -> Vec<(PathBuf, Fate)> {
    let mut out = Vec::new();
    for clone in clones(projects) {
        let Some(list) = git(&clone, &["worktree", "list", "--porcelain"]) else {
            continue;
        };
        for w in linked(&list) {
            if w.locked || w.missing {
                continue;
            }
            for at in crate::land::builds::in_worktree(&w.path) {
                if written_within(&at, days) || crate::land::builds::in_use(&at, &w.path) {
                    continue;
                }
                let fate = if !now {
                    Fate::Old
                } else {
                    match crate::land::builds::remove(&at) {
                        Ok(()) => Fate::Removed,
                        Err(e) => Fate::Refused(e.to_string()),
                    }
                };
                out.push((at, fate));
            }
        }
    }
    out
}

/// Build run folders (AGENT_BUILD's parent, one folder per run) nothing wrote to for `days` days: removed with
/// `now`, else shown. A run's session ended; its large outputs would fill the disk in place of /tmp.
pub fn sweep_runs(builds: &Path, days: u32, now: bool) -> Vec<(PathBuf, Fate)> {
    let Ok(entries) = std::fs::read_dir(builds) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for e in entries.flatten() {
        let path = e.path();
        if !path.is_dir() || written_within(&path, days) {
            continue;
        }
        let fate = if !now {
            Fate::Old
        } else {
            match std::fs::remove_dir_all(&path) {
                Ok(()) => Fate::Removed,
                Err(e) => Fate::Refused(e.to_string()),
            }
        };
        out.push((path, fate));
    }
    out
}

/// One line per worktree or run: what became of it.
pub fn report(fates: &[(PathBuf, Fate)]) -> String {
    fates
        .iter()
        .map(|(p, f)| {
            let p = p.display();
            match f {
                Fate::Removed => format!("removed {p}\n"),
                Fate::Old => format!("old {p}: nothing written for the days given - `now` removes it\n"),
                Fate::Dirty => format!("kept {p}: uncommitted changes, nothing written for the days given - its owner commits or drops them\n"),
                Fate::Holds(files) => format!("kept {p}: nothing written for the days given, but it holds files git ignores, which would go with it: {} - its owner takes out what is worth keeping, then `git worktree remove`\n", named(files)),
                Fate::Unreferenced(commit) => format!("kept {p}: nothing written for the days given, but its commit {commit} is on no branch and would be lost with it - its owner names a branch for it, then `git worktree remove`\n"),
                Fate::Refused(why) => format!("kept {p}: it could not be removed - {why}\n"),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_linked_worktrees_are_read_off_the_porcelain() {
        let p = "worktree /p/docs\nHEAD a\nbranch refs/heads/main\n\nworktree /p/wt-a\nHEAD b\ndetached\n\nworktree /p/wt-b\nHEAD c\nbranch refs/heads/x\nlocked busy\n\nworktree /p/wt-c\nHEAD d\ndetached\nprunable gitdir file points to non-existent location\n";
        let l = linked(p);
        assert_eq!(l.len(), 3);
        assert_eq!(
            l[0],
            Linked {
                path: "/p/wt-a".into(),
                locked: false,
                missing: false
            }
        );
        assert!(l[1].locked && !l[1].missing);
        assert!(l[2].missing);
    }

    /// Live: a clone with an old clean worktree, an old dirty one and a fresh one - `show` names them, `now` removes
    /// only the clean old one and keeps its branch.
    #[test]
    fn an_old_clean_worktree_is_removed_and_a_dirty_one_kept() {
        let base = std::env::temp_dir().join(format!("ia-prune-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let projects = base.join("Projects");
        let clone = projects.join("lab");
        std::fs::create_dir_all(&clone).unwrap();
        let g = |dir: &Path, args: &[&str]| {
            let ok = Command::new("git")
                .arg("-C")
                .arg(dir)
                .args(["-c", "user.email=t@t", "-c", "user.name=t"])
                .args(args)
                .status()
                .unwrap()
                .success();
            assert!(ok, "git {args:?}");
        };
        g(&clone, &["init", "-q", "-b", "main"]);
        g(&clone, &["commit", "-q", "--allow-empty", "-m", "one"]);
        for (name, branch) in [("wt-old", "old"), ("wt-dirty", "dirty"), ("wt-new", "new")] {
            let path = projects.join(name);
            g(
                &clone,
                &[
                    "worktree",
                    "add",
                    "-q",
                    "-b",
                    branch,
                    path.to_str().unwrap(),
                ],
            );
        }
        std::fs::write(projects.join("wt-dirty/x"), "x").unwrap();
        // the two old ones: every file four days old
        for name in ["wt-old", "wt-dirty"] {
            let ok = Command::new("find")
                .arg(projects.join(name))
                .args(["-exec", "touch", "-h", "-d", "4 days ago", "{}", "+"])
                .status()
                .unwrap()
                .success();
            assert!(ok);
        }
        let shown = sweep(&projects, 3, false);
        assert_eq!(shown.len(), 2, "{shown:?}");
        assert!(shown.contains(&(projects.join("wt-old"), Fate::Old)));
        assert!(shown.contains(&(projects.join("wt-dirty"), Fate::Dirty)));
        assert!(projects.join("wt-old").is_dir(), "show removes nothing");
        let done = sweep(&projects, 3, true);
        assert!(
            done.contains(&(projects.join("wt-old"), Fate::Removed)),
            "{done:?}"
        );
        assert!(!projects.join("wt-old").exists());
        assert!(projects.join("wt-dirty/x").is_file() && projects.join("wt-new").is_dir());
        g(&clone, &["rev-parse", "-q", "--verify", "refs/heads/old"]);
        assert!(report(&done).contains("kept") && report(&done).contains("removed"));
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Live: old clean worktrees whose ignored files are a run's log, one in an ignored folder, a cargo target, and a
    /// folder of links - the two with a log stay and the logs are named, shown or done; the others go.
    #[test]
    fn an_old_worktree_that_holds_a_run_log_is_kept_and_named() {
        let base = std::env::temp_dir().join(format!("ia-prune-logs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let projects = base.join("Projects");
        let clone = projects.join("lab");
        std::fs::create_dir_all(&clone).unwrap();
        let g = |dir: &Path, args: &[&str]| {
            let ok = Command::new("git")
                .arg("-C")
                .arg(dir)
                .args(["-c", "user.email=t@t", "-c", "user.name=t"])
                .args(args)
                .status()
                .unwrap()
                .success();
            assert!(ok, "git {args:?}");
        };
        g(&clone, &["init", "-q", "-b", "main"]);
        std::fs::write(clone.join(".gitignore"), "*.log\ntarget\nbuild/\nout/\n").unwrap();
        g(&clone, &["add", "."]);
        g(&clone, &["commit", "-q", "-m", "one"]);
        let old = |name: &str, fill: &dyn Fn(&Path)| {
            let path = projects.join(name);
            g(
                &clone,
                &["worktree", "add", "-q", "-b", name, path.to_str().unwrap()],
            );
            fill(&path);
            let ok = Command::new("find")
                .arg(&path)
                .args(["-exec", "touch", "-h", "-d", "4 days ago", "{}", "+"])
                .status()
                .unwrap()
                .success();
            assert!(ok);
            path
        };
        let logged = old("wt-logged", &|w| {
            std::fs::write(w.join("attended-run.log"), "x").unwrap();
        });
        let nested = old("wt-nested", &|w| {
            std::fs::create_dir_all(w.join("out/run-1")).unwrap();
            std::fs::write(w.join("out/run-1/serial"), "x").unwrap();
        });
        let built = old("wt-built", &|w| {
            std::fs::create_dir_all(w.join("target/debug")).unwrap();
            std::fs::write(w.join("target/.rustc_info.json"), "{}").unwrap();
            std::fs::write(w.join("target/debug/bin"), "x").unwrap();
            std::fs::create_dir_all(w.join("build")).unwrap();
            std::os::unix::fs::symlink(&base, w.join("build/images")).unwrap();
        });
        // offload's builds lie one folder down
        let offload = |w: &Path| {
            std::fs::create_dir_all(w.join("target/offload/debug")).unwrap();
            std::fs::write(w.join("target/offload/.rustc_info.json"), "{}").unwrap();
            std::fs::write(w.join("target/offload/debug/bin"), "x").unwrap();
        };
        let offloaded = old("wt-offloaded", &offload);
        let many = old("wt-many", &|w| {
            offload(w);
            for n in 0..7 {
                std::fs::write(w.join(format!("{n}.log")), "x").unwrap();
            }
        });
        // a submodule never fetched: git lists nothing written there
        let module = old("wt-module", &|w| {
            let link = "160000,1111111111111111111111111111111111111111,sm";
            g(w, &["update-index", "--add", "--cacheinfo", link]);
            g(w, &["commit", "-q", "-m", "a module"]);
            std::fs::create_dir_all(w.join("sm")).unwrap();
            std::fs::write(w.join("sm/run.txt"), "x").unwrap();
        });
        // a commit no branch holds, and a detached worktree whose commit main holds
        let loose = old("wt-loose", &|w| {
            g(w, &["checkout", "-q", "--detach"]);
            g(w, &["commit", "-q", "--allow-empty", "-m", "loose"]);
        });
        let reading = old("wt-reading", &|w| {
            g(w, &["checkout", "-q", "--detach", "main"]);
        });
        for now in [false, true] {
            let fates = sweep(&projects, 3, now);
            let of = |p: &Path| &fates.iter().find(|(at, _)| at == p).expect("a fate").1;
            assert_eq!(*of(&logged), Fate::Holds(vec!["attended-run.log".into()]));
            assert_eq!(*of(&nested), Fate::Holds(vec!["out/".into()]));
            assert_eq!(*of(&module), Fate::Holds(vec!["sm/".into()]));
            assert!(matches!(of(&many), Fate::Holds(l) if l.len() == 7));
            assert!(matches!(of(&loose), Fate::Unreferenced(_)));
            for gone in [&built, &offloaded, &reading] {
                assert_eq!(*of(gone), if now { Fate::Removed } else { Fate::Old });
            }
            let said = report(&fates);
            assert!(
                said.contains("wt-logged") && said.contains("attended-run.log"),
                "{said}"
            );
            assert!(said.contains("4.log and 2 more"), "{said}");
        }
        assert!(logged.join("attended-run.log").is_file());
        assert!(nested.join("out/run-1/serial").is_file());
        assert!(module.join("sm/run.txt").is_file() && loose.is_dir());
        assert!(!built.exists() && !offloaded.exists() && !reading.exists());
        // the one that stays loses what offload built, and keeps its logs
        let builds = sweep_builds(&projects, 1, true);
        assert_eq!(builds, vec![(many.join("target/offload"), Fate::Removed)]);
        assert!(many.join("0.log").is_file());
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Live: a worktree with work not committed keeps it and loses its two-day-old cargo target, one nested in a
    /// tool's folder too; a fresh target, an ignored folder that is not cargo's, a link to a target and the main
    /// checkout's target stay, and the worktree is as old after as before.
    #[test]
    fn an_old_build_goes_and_the_worktree_stays() {
        let base = std::env::temp_dir().join(format!("ia-prune-builds-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let projects = base.join("Projects");
        let clone = projects.join("lab");
        std::fs::create_dir_all(clone.join("tool/src")).unwrap();
        let g = |dir: &Path, args: &[&str]| {
            let ok = Command::new("git")
                .arg("-C")
                .arg(dir)
                .args(["-c", "user.email=t@t", "-c", "user.name=t"])
                .args(args)
                .status()
                .unwrap()
                .success();
            assert!(ok, "git {args:?}");
        };
        g(&clone, &["init", "-q", "-b", "main"]);
        std::fs::write(clone.join(".gitignore"), "target\nkept/\n").unwrap();
        std::fs::write(clone.join("tool/src/x"), "x").unwrap();
        g(&clone, &["add", "."]);
        g(&clone, &["commit", "-q", "-m", "one"]);
        let built = |at: &Path| {
            std::fs::create_dir_all(at.join("debug")).unwrap();
            std::fs::write(at.join(".rustc_info.json"), "{}").unwrap();
            std::fs::write(at.join("debug/bin"), "x").unwrap();
        };
        let (wait, busy) = (projects.join("wt-wait"), projects.join("wt-busy"));
        for (path, branch) in [(&wait, "wait"), (&busy, "busy")] {
            g(
                &clone,
                &[
                    "worktree",
                    "add",
                    "-q",
                    "-b",
                    branch,
                    path.to_str().unwrap(),
                ],
            );
        }
        built(&clone.join("target"));
        built(&wait.join("target"));
        built(&wait.join("tool/target"));
        built(&busy.join("target"));
        std::fs::create_dir_all(wait.join("kept")).unwrap();
        std::fs::write(wait.join("kept/notes"), "x").unwrap();
        std::fs::write(wait.join("work"), "not committed").unwrap();
        std::os::unix::fs::symlink(clone.join("target"), busy.join("tool/target")).unwrap();
        for old in [&wait, &clone.join("target")] {
            let ok = Command::new("find")
                .arg(old)
                .args(["-exec", "touch", "-h", "-d", "2 days ago", "{}", "+"])
                .status()
                .unwrap()
                .success();
            assert!(ok);
        }
        let when = std::fs::metadata(&wait).unwrap().modified().unwrap();
        // a program at work in it, writing nothing: it stays
        let mut at_work = Command::new("sleep")
            .arg("30")
            .current_dir(wait.join("target/debug"))
            .spawn()
            .unwrap();
        let during = sweep_builds(&projects, 1, false);
        at_work.kill().unwrap();
        at_work.wait().unwrap();
        assert_eq!(during, [(wait.join("tool/target"), Fate::Old)]);
        let mut shown = sweep_builds(&projects, 1, false);
        shown.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(
            shown,
            [
                (wait.join("target"), Fate::Old),
                (wait.join("tool/target"), Fate::Old)
            ]
        );
        assert!(wait.join("target").is_dir(), "show removes nothing");
        let done = sweep_builds(&projects, 1, true);
        assert!(done.iter().all(|(_, f)| *f == Fate::Removed) && done.len() == 2);
        assert!(!wait.join("target").exists() && !wait.join("tool/target").exists());
        assert!(wait.join("work").is_file() && wait.join("kept/notes").is_file());
        assert!(busy.join("target/debug/bin").is_file(), "a fresh one went");
        assert!(clone.join("target/debug/bin").is_file(), "through a link");
        assert_eq!(
            std::fs::metadata(&wait).unwrap().modified().unwrap(),
            when,
            "the worktree looks written to"
        );
        let _ = std::fs::remove_dir_all(&base);
    }
}
