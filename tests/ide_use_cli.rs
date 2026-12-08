//! `ideal-agent ide-use` as the patrol runs it, over a transcripts folder laid out as Claude Code lays it out:
//! PROJECT/SESSION.jsonl, its subagents in PROJECT/SESSION/subagents/*.jsonl and its title in
//! PROJECT/SESSION/custom-title.json (seen in ~/.claude/projects on 2026-12-08).
use std::path::PathBuf;
use std::process::Command;

const SED_ON_RUST: &str = r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"Bash","input":{"command":"sed -i 's/a/b/' src/lib.rs"}}]}}"#;
const DIAGNOSTICS: &str = r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"mcp__plugin_rust-ide-one_rust__diagnostics","input":{"filePath":"src/lib.rs"}}]}}"#;
const NOT_RUST: &str = r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"Bash","input":{"command":"ls"}}]}}"#;

fn projects(what: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("ia-ide-use-{what}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let project = root.join("-home-x-Projects-y");
    let session = project.join("11111111-aaaa");
    std::fs::create_dir_all(session.join("subagents")).unwrap();
    std::fs::write(
        project.join("11111111-aaaa.jsonl"),
        format!("{DIAGNOSTICS}\n"),
    )
    .unwrap();
    std::fs::write(
        session.join("subagents/agent-1.jsonl"),
        format!("{SED_ON_RUST}\n"),
    )
    .unwrap();
    std::fs::write(
        session.join("custom-title.json"),
        r#"{"customTitle":"b-x--builder--y--z","by":"host"}"#,
    )
    .unwrap();
    std::fs::write(project.join("22222222-bbbb.jsonl"), format!("{NOT_RUST}\n")).unwrap();
    root
}

fn run(root: &PathBuf, extra: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_ideal-agent"))
        .arg("ide-use")
        .arg("--projects")
        .arg(root)
        .args(extra)
        .output()
        .unwrap()
}

#[test]
fn a_session_and_its_subagents_counted_and_checked() {
    let root = projects("check");
    let out = run(&root, &["--check"]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("11111111-aaaa b-x--builder--y--z ide=1 rename=0 rust-edits=0 rust-shell-edits=1 in-place=1 rust-searches=0"),
        "{text}"
    );
    assert!(!text.contains("22222222"), "{text}");
    assert!(
        text.contains("ide-use: 2 sessions read, 1 worked on Rust: 1 through the IDE, 1 changed Rust by shell"),
        "{text}"
    );
    assert_eq!(out.status.code(), Some(1));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn one_session_by_its_id_and_no_check_no_failure() {
    let root = projects("one");
    let out = run(&root, &["--session", "2222"]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("ide-use: 1 sessions read, 0 worked on Rust"),
        "{text}"
    );
    assert_eq!(out.status.code(), Some(0));
    let _ = std::fs::remove_dir_all(&root);
}
