//! What ideal-agent's Claude Code adapter must hold, from research use-claude-fully (2026-12-08): what a hook
//! says reaches the session whole, and a compaction keeps the task as well as the role. Both fail today and are
//! ignored until their backlog items land: `cargo test --test claude_adapter -- --ignored` shows where they stand.
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Claude Code keeps a hook's output whole up to about 10,000 characters; above, the session gets a 2 KB
/// preview and a file path (measured 2026-12-08 in 14 days of transcripts: 9,889 B was the largest kept whole,
/// 10.6 KB the smallest cut; 258 role outputs cut). The budget leaves room below it.
const HOOK_OUTPUT_BUDGET: usize = ideal_agent::hook_output::BUDGET;

const ROLES: &[&str] = &[
    "coordinator",
    "lane-coordinator",
    "orchestrator",
    "keeper",
    "research-lead",
    "builder",
    "patrol",
    "steward",
];

fn state(what: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ia-adapter-{what}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// One hook run as Claude Code runs it: the event on standard input, the plugin's root and practices from this
/// checkout, its own state. Its exit and its standard output.
fn hook(command: &str, state: &PathBuf, event: &str) -> (bool, String) {
    let root = env!("CARGO_MANIFEST_DIR");
    let from = format!("{root}/data/practices.json");
    let reads_practices = ["start", "role"].contains(&command);
    let mut child = Command::new(env!("CARGO_BIN_EXE_ideal-agent"))
        .arg(command)
        .args(
            reads_practices
                .then_some(["--from", from.as_str()])
                .into_iter()
                .flatten(),
        )
        .env("CLAUDE_PLUGIN_ROOT", root)
        .env("XDG_RUNTIME_DIR", state)
        .env("XDG_STATE_HOME", state)
        .env_remove("CLAUDE_ENV_FILE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(event.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    (out.status.success(), String::from_utf8(out.stdout).unwrap())
}

fn first_prompt(state: &PathBuf, session: &str, prompt: &str) -> String {
    let start = format!(
        r#"{{"session_id":"{session}","source":"startup","hook_event_name":"SessionStart","cwd":"/tmp"}}"#
    );
    assert!(hook("start", state, &start).0);
    let event = serde_json::json!({
        "session_id": session, "hook_event_name": "UserPromptSubmit", "cwd": "/tmp", "prompt": prompt
    });
    let (ok, out) = hook("role", state, &event.to_string());
    assert!(ok);
    out
}

#[test]
fn every_roles_first_prompt_fits_under_the_cut() {
    let s = state("cut");
    let mut over = Vec::new();
    for role in ROLES {
        let out = first_prompt(
            &s,
            &format!("cut-{role}"),
            &format!("Role: {role}\nName: x"),
        );
        assert!(
            out.contains(&format!("## Your role: {role}")),
            "{role}: no card"
        );
        if out.len() > HOOK_OUTPUT_BUDGET {
            over.push(format!("{role} {} B", out.len()));
        }
    }
    // the largest role with a brief whose first paragraph is as long as a start keeps (1,500 B)
    let brief = s.join("brief.md");
    std::fs::write(
        &brief,
        format!("# A brief\n\nRole: patrol\n\n{}\n", "word ".repeat(400)),
    )
    .unwrap();
    let out = first_prompt(
        &s,
        "cut-brief",
        &format!("Role: patrol\nName: x\nBrief: {}", brief.display()),
    );
    assert!(
        out.contains("## Your brief"),
        "patrol with a brief: no brief"
    );
    if out.len() > HOOK_OUTPUT_BUDGET {
        over.push(format!("patrol with a brief {} B", out.len()));
    }
    let none = first_prompt(&s, "cut-none", "no role named");
    if none.len() > HOOK_OUTPUT_BUDGET {
        over.push(format!("no role {} B", none.len()));
    }
    assert!(
        over.is_empty(),
        "over {HOOK_OUTPUT_BUDGET} B: {}",
        over.join(", ")
    );
}

#[test]
fn a_compaction_is_told_to_keep_the_role_and_the_task() {
    let s = state("precompact");
    first_prompt(
        &s,
        "pc",
        "Role: builder\nName: b--x--y\nBrief: /notes/b--x--y.md",
    );
    let event = serde_json::json!({
        "session_id": "pc", "hook_event_name": "PreCompact", "trigger": "auto", "custom_instructions": ""
    });
    let (ok, out) = hook("precompact", &s, &event.to_string());
    assert!(ok, "the precompact command ran");
    // a PreCompact hook's standard output becomes the summary's instructions (code.claude.com/docs/en/hooks)
    for kept in ["builder", "b--x--y", "/notes/b--x--y.md"] {
        assert!(out.contains(kept), "the summary is told to keep {kept}");
    }
    let hooks: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/hooks/hooks.json")).unwrap(),
    )
    .unwrap();
    assert!(
        hooks["hooks"]["PreCompact"].is_array(),
        "hooks.json declares PreCompact"
    );
}

/// A git repository with a commit on main as its origin/main, and a file written after it, not committed.
fn repo_with_a_change(s: &std::path::Path) -> PathBuf {
    let repo = s.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let git = |args: &[&str]| {
        assert!(Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .output()
            .unwrap()
            .status
            .success());
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["commit", "-q", "--allow-empty", "-m", "first"]);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    std::fs::write(repo.join("new.md"), "unlanded\n").unwrap();
    repo
}

#[test]
fn a_turn_ending_with_unlanded_work_is_kept_going_once() {
    let s = state("stop");
    let repo = repo_with_a_change(&s);
    let transcript = s.join("t.jsonl");
    let write = serde_json::json!({"type": "assistant", "message": {"content": [
        {"type": "tool_use", "name": "Write", "input": {"file_path": repo.join("new.md")}}
    ]}});
    std::fs::write(&transcript, format!("{write}\n")).unwrap();
    let event = |active: bool| {
        serde_json::json!({
            "session_id": "st", "hook_event_name": "Stop", "stop_hook_active": active,
            "transcript_path": transcript, "cwd": "/tmp"
        })
        .to_string()
    };
    let (ok, out) = hook("stop", &s, &event(false));
    assert!(ok);
    let said: serde_json::Value = serde_json::from_str(&out).expect("a decision block");
    assert_eq!(said["decision"], "block");
    let reason = said["reason"].as_str().unwrap();
    assert!(
        reason.contains(&repo.display().to_string()) && reason.contains("1 uncommitted"),
        "{reason}"
    );
    assert_eq!(
        hook("stop", &s, &event(false)).1,
        "",
        "the same state is named once"
    );
    assert_eq!(
        hook("stop", &s, &event(true)).1,
        "",
        "never while continuing"
    );
    // landed: forgotten; the same counts later are named again
    std::fs::remove_file(repo.join("new.md")).unwrap();
    assert_eq!(hook("stop", &s, &event(false)).1, "", "all landed");
    std::fs::write(repo.join("other.md"), "again\n").unwrap();
    assert!(
        hook("stop", &s, &event(false)).1.contains("1 uncommitted"),
        "the same counts after a landing are named again"
    );
    let hooks: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/hooks/hooks.json")).unwrap(),
    )
    .unwrap();
    assert!(
        hooks["hooks"]["Stop"].is_array(),
        "hooks.json declares Stop"
    );
}
