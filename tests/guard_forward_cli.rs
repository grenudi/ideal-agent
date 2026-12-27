//! A shared clone behind main is brought to it by the guard where that loses nothing, and the call goes on (decision
//! 2026-12-27-the-guard-brings-a-clean-clone-to-main): the guard as Claude Code calls it, on clones of its own.
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// A home with a clone under ~/Projects one commit behind its origin, as another session's landing leaves it.
struct World(PathBuf);

impl World {
    fn new(what: &str) -> World {
        let home = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("guard-forward")
            .join(what);
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(home.join("Projects")).unwrap();
        let w = World(home);
        w.git(&w.0, &["init", "-q", "-b", "main", "origin"]);
        std::fs::write(w.origin().join("a"), "one\n").unwrap();
        w.commit("one");
        w.git(&w.0, &["clone", "-q", "origin", "Projects/tool"]);
        std::fs::write(w.origin().join("a"), "two\n").unwrap();
        w.commit("two");
        w.git(&w.clone(), &["fetch", "-q"]);
        w
    }

    fn origin(&self) -> PathBuf {
        self.0.join("origin")
    }

    fn clone(&self) -> PathBuf {
        self.0.join("Projects/tool")
    }

    fn git(&self, dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .current_dir(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.org"])
            .args(args)
            .env("HOME", &self.0)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    fn commit(&self, message: &str) {
        self.git(&self.origin(), &["add", "."]);
        self.git(&self.origin(), &["commit", "-qm", message]);
    }

    fn start(&self, event: &serde_json::Value, deliberate: bool) -> std::process::Child {
        let mut guard = Command::new(env!("CARGO_BIN_EXE_ideal-agent"));
        guard
            .arg("guard")
            .env("HOME", &self.0)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env_remove("SHARED_CLONE_OK")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if deliberate {
            guard.env("SHARED_CLONE_OK", "1");
        }
        let mut child = guard.spawn().unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(event.to_string().as_bytes())
            .unwrap();
        child
    }

    fn bash(&self, command: &str) -> serde_json::Value {
        serde_json::json!({
            "tool_name": "Bash", "tool_input": { "command": command }, "cwd": self.clone(),
        })
    }

    /// Whether the guard let the event go on, what it said to the model, and why it refused.
    fn guard(&self, event: &serde_json::Value) -> (bool, String, String) {
        let out = self.start(event, false).wait_with_output().unwrap();
        (
            out.status.success(),
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8(out.stderr).unwrap(),
        )
    }

    fn at_main(&self) -> bool {
        let clone = self.clone();
        self.git(&clone, &["rev-parse", "main"]) == self.git(&clone, &["rev-parse", "origin/main"])
    }

    /// The guard refuses, says why it could not bring the clone forward, and leaves its commit as it was.
    fn refused_for(&self, why: &str) {
        let before = self.git(&self.clone(), &["rev-parse", "HEAD"]);
        let (went, _, said) = self.guard(&self.bash("cat a"));
        assert!(!went, "went on");
        assert!(said.contains(why), "{said}");
        assert!(said.contains("branch --read"), "{said}");
        assert_eq!(before, self.git(&self.clone(), &["rev-parse", "HEAD"]));
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_clean_clone_is_brought_to_main_and_the_call_goes_on() {
    let w = World::new("clean");
    let (went, said, why) = w.guard(&w.bash("cat a"));
    assert!(went, "{why}");
    assert!(w.at_main());
    assert_eq!(
        std::fs::read_to_string(w.clone().join("a")).unwrap(),
        "two\n"
    );
    // the model is told that files there changed, in the hook's own form, and only when they did
    let note: serde_json::Value = serde_json::from_str(&said).expect(&said);
    let note = note["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert!(note.contains("Projects/tool"), "{note}");
    assert!(note.contains("1 commit"), "{note}");
    let (went, said, _) = w.guard(&w.bash("cat a"));
    assert!(went && said.is_empty(), "{said}");
}

#[test]
fn a_read_from_elsewhere_brings_it_forward_too() {
    let w = World::new("read");
    let event = serde_json::json!({
        "tool_name": "Read", "tool_input": { "file_path": w.clone().join("a") }, "cwd": "/",
    });
    let (went, said, why) = w.guard(&event);
    assert!(went, "{why}");
    assert!(w.at_main() && said.contains("1 commit"), "{said}");
}

#[test]
fn an_untracked_file_that_is_not_in_the_way_is_kept() {
    let w = World::new("untracked");
    std::fs::write(w.clone().join("notes"), "mine\n").unwrap();
    assert!(w.guard(&w.bash("cat a")).0);
    assert!(w.at_main());
    assert_eq!(
        std::fs::read_to_string(w.clone().join("notes")).unwrap(),
        "mine\n"
    );
}

#[test]
fn somebodys_uncommitted_work_is_never_touched() {
    let w = World::new("dirty");
    std::fs::write(w.clone().join("a"), "mine\n").unwrap();
    w.refused_for("not committed");
    w.git(&w.clone(), &["add", "a"]);
    w.refused_for("not committed");
    assert_eq!(
        std::fs::read_to_string(w.clone().join("a")).unwrap(),
        "mine\n"
    );
}

#[test]
fn an_untracked_file_in_the_way_is_never_overwritten() {
    let w = World::new("in-the-way");
    std::fs::write(w.origin().join("b"), "theirs\n").unwrap();
    w.commit("three");
    w.git(&w.clone(), &["fetch", "-q"]);
    std::fs::write(w.clone().join("b"), "mine\n").unwrap();
    w.refused_for("git merge --ff-only");
    assert_eq!(
        std::fs::read_to_string(w.clone().join("b")).unwrap(),
        "mine\n"
    );
}

#[test]
fn a_clone_on_another_branch_or_on_none_stays_there() {
    let w = World::new("branch");
    w.git(&w.clone(), &["checkout", "-qb", "work"]);
    w.refused_for("on branch work");
    w.git(&w.clone(), &["checkout", "-q", "--detach"]);
    w.refused_for("on no branch");
}

#[test]
fn a_clone_with_commits_of_its_own_stays_as_it_is() {
    let w = World::new("diverged");
    std::fs::write(w.clone().join("c"), "mine\n").unwrap();
    w.git(&w.clone(), &["add", "."]);
    w.git(&w.clone(), &["commit", "-qm", "mine"]);
    w.refused_for("commits of its own");
}

#[test]
fn a_change_too_large_for_a_hook_is_left_to_a_pull() {
    let w = World::new("large");
    for i in 0..600 {
        std::fs::write(w.origin().join(format!("f{i}")), "x\n").unwrap();
    }
    w.commit("many");
    w.git(&w.clone(), &["fetch", "-q"]);
    w.refused_for("601 files");
}

#[test]
fn a_clone_git_is_at_work_in_is_left_alone() {
    let w = World::new("locked");
    let lock = w.clone().join(".git/index.lock");
    std::fs::write(&lock, "").unwrap();
    w.refused_for("at work in it");
    assert!(lock.exists());
}

#[test]
fn many_calls_at_once_all_go_on() {
    let w = World::new("at-once");
    let calls: Vec<_> = (0..8).map(|_| w.start(&w.bash("cat a"), false)).collect();
    for call in calls {
        let out = call.wait_with_output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    assert!(w.at_main());
    assert_eq!(
        w.git(&w.clone(), &["status", "--porcelain"]),
        "",
        "left unclean"
    );
}

#[test]
fn what_reads_nothing_there_moves_nothing() {
    let w = World::new("unmoved");
    // git is how main is reached, and a deliberate read wants the tree as it stands
    assert!(w.guard(&w.bash("git log -1")).0);
    assert!(w.guard(&w.bash("SHARED_CLONE_OK=1 cat a")).0);
    let out = w.start(&w.bash("cat a"), true).wait_with_output().unwrap();
    assert!(out.status.success());
    assert!(!w.at_main());
}

/// An ignored file is somebody's too - a secret, a build - and git's merge would overwrite it by default.
#[test]
fn an_ignored_file_that_main_now_tracks_is_never_overwritten() {
    let w = World::new("ignored");
    std::fs::write(w.origin().join("secret.env"), "theirs\n").unwrap();
    std::fs::write(w.origin().join("d"), "a file\n").unwrap();
    w.commit("three");
    w.git(&w.clone(), &["fetch", "-q"]);
    std::fs::write(w.clone().join(".git/info/exclude"), "secret.env\nd/\n").unwrap();
    std::fs::write(w.clone().join("secret.env"), "mine\n").unwrap();
    std::fs::create_dir(w.clone().join("d")).unwrap();
    std::fs::write(w.clone().join("d/data"), "mine\n").unwrap();
    w.refused_for("git merge --ff-only");
    for kept in ["secret.env", "d/data"] {
        assert_eq!(
            std::fs::read_to_string(w.clone().join(kept)).unwrap(),
            "mine\n",
            "{kept}"
        );
    }
}

/// Two slow clones named in one command share the guard's time: what could not be done is said, not cut off.
#[test]
fn two_slow_clones_in_one_command_are_both_told_of() {
    let w = World::new("two-slow");
    let clone = w.clone();
    std::fs::write(clone.join(".git/info/attributes"), "a filter=slow\n").unwrap();
    w.git(&clone, &["config", "filter.slow.smudge", "sleep 4; cat"]);
    w.git(&clone, &["config", "filter.slow.clean", "cat"]);
    let other = w.0.join("Projects/other");
    let copied = Command::new("cp")
        .arg("-a")
        .args([&clone, &other])
        .status()
        .unwrap();
    assert!(copied.success());
    let both = format!("cat a; cat {}/a", other.display());
    let (went, _, said) = w.guard(&w.bash(&both));
    assert!(!went && w.at_main(), "{said}");
    assert!(said.contains("is brought to it"), "{said}");
    assert!(said.contains("still bringing it"), "{said}");
    // the second ends by itself too
    for _ in 0..100 {
        if w.git(&other, &["rev-parse", "HEAD"]) == w.git(&other, &["rev-parse", "origin/main"]) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    panic!("the second merge did not end");
}

/// A clone may keep its git folder elsewhere, `.git` being a file that names it: locks and steps are looked for there.
#[test]
fn a_git_folder_kept_elsewhere_is_looked_into() {
    let w = World::new("elsewhere");
    let kept = w.0.join("kept.git");
    let folder = kept.display().to_string();
    w.git(&w.clone(), &["init", "-q", "--separate-git-dir", &folder]);
    assert!(w.clone().join(".git").is_file());
    std::fs::write(kept.join("BISECT_LOG"), "").unwrap();
    w.refused_for("under way in it");
    std::fs::remove_file(kept.join("BISECT_LOG")).unwrap();
    std::fs::write(kept.join("refs/heads/main.lock"), "").unwrap();
    // the lock is named, so that a stale one can be found
    w.refused_for("kept.git/refs/heads/main.lock");
    std::fs::remove_file(kept.join("refs/heads/main.lock")).unwrap();
    assert!(w.guard(&w.bash("cat a")).0 && w.at_main());
}

/// A checkout that outlasts the guard ends by itself: never a clone left between two commits.
#[test]
fn a_slow_checkout_is_never_cut_in_half() {
    let w = World::new("slow");
    let clone = w.clone();
    std::fs::write(clone.join(".git/info/attributes"), "a filter=slow\n").unwrap();
    w.git(&clone, &["config", "filter.slow.smudge", "sleep 9; cat"]);
    w.git(&clone, &["config", "filter.slow.clean", "cat"]);
    let (went, _, said) = w.guard(&w.bash("cat a"));
    assert!(!went && said.contains("still bringing it"), "{said}");
    for _ in 0..100 {
        if w.at_main() && !clone.join(".git/index.lock").exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    assert!(w.at_main(), "the merge did not end");
    assert_eq!(w.git(&clone, &["status", "--porcelain"]), "");
    assert_eq!(std::fs::read_to_string(clone.join("a")).unwrap(), "two\n");
}

#[test]
fn a_clone_moved_by_a_call_refused_for_another_reason_is_told_too() {
    let w = World::new("told");
    let (went, _, said) = w.guard(&w.bash("cat a; python3 x.py"));
    assert!(!went && w.at_main());
    assert!(
        said.contains("ython") && said.contains("is brought to it"),
        "{said}"
    );
}

#[test]
fn a_git_step_under_way_is_left_alone() {
    for mark in [
        "rebase-apply",
        "rebase-merge",
        "MERGE_HEAD",
        "CHERRY_PICK_HEAD",
        "REVERT_HEAD",
        "BISECT_LOG",
        "sequencer",
    ] {
        let w = World::new(&format!("under-way-{mark}"));
        std::fs::write(w.clone().join(".git").join(mark), "").unwrap();
        w.refused_for("under way in it");
    }
}

/// With main's own lock left behind, git would write the new files and then fail to move main.
#[test]
fn a_locked_main_moves_no_file() {
    let w = World::new("ref-locked");
    std::fs::write(w.clone().join(".git/refs/heads/main.lock"), "").unwrap();
    w.refused_for("at work in it");
    assert_eq!(w.git(&w.clone(), &["status", "--porcelain"]), "");
}

#[test]
fn a_clone_whose_submodule_would_move_is_left_to_a_person() {
    let w = World::new("submodule");
    let at = w.git(&w.origin(), &["rev-parse", "HEAD"]);
    let link = format!("160000,{at},lib");
    w.git(
        &w.origin(),
        &["update-index", "--add", "--cacheinfo", &link],
    );
    w.git(&w.origin(), &["commit", "-qm", "three"]);
    w.git(&w.clone(), &["fetch", "-q"]);
    w.refused_for("submodule");
}

#[test]
fn a_clone_git_cannot_read_is_not_taken_for_clean() {
    let w = World::new("unreadable");
    std::fs::write(w.clone().join(".git/index"), "broken").unwrap();
    w.refused_for("git status failed");
}
