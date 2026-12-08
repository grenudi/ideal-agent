//! `ideal-agent ide-hint` as Claude Code calls it after a tool call: the PostToolUse event on standard input
//! (its fields as Claude Code's hooks documentation gives them: session_id, hook_event_name, tool_name,
//! tool_input), the note as JSON on standard output, the marks under XDG_RUNTIME_DIR. It never fails the call.
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

// captured: session 356de790 (2026-12-08), its outline of a file read by grep
const GREP: &str = r#"{"session_id":"s1","hook_event_name":"PostToolUse","tool_name":"Bash","tool_input":{"command":"grep -n \"fn \\|exit\" crates/argenv-resolve/src/problems.rs | head"}}"#;
// captured: this session's own call (2026-12-08)
const LSP: &str = r#"{"session_id":"s1","hook_event_name":"PostToolUse","tool_name":"LSP","tool_input":{"operation":"documentSymbol","filePath":"src/ide_use.rs","line":1,"character":1}}"#;

fn runtime(what: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ia-ide-hint-{what}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The hook run on one event: its exit and its standard output.
fn hook(runtime: Option<&Path>, event: &str) -> (bool, String) {
    hook_as("ide-hint", runtime, event)
}

/// The hook run as `command` (ide-hint, or moment whose built-in row it is) on one event.
fn hook_as(command: &str, runtime: Option<&Path>, event: &str) -> (bool, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ideal-agent"));
    cmd.arg(command)
        .env("CLAUDE_PLUGIN_ROOT", env!("CARGO_MANIFEST_DIR"))
        .env_remove("XDG_RUNTIME_DIR")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    if let Some(r) = runtime {
        cmd.env("XDG_RUNTIME_DIR", r);
    }
    let mut child = cmd.spawn().unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(event.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    (out.status.success(), String::from_utf8(out.stdout).unwrap())
}

fn context(out: &str) -> String {
    let v: serde_json::Value = serde_json::from_str(out.trim()).unwrap();
    assert_eq!(v["hookSpecificOutput"]["hookEventName"], "PostToolUse");
    v["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn whole_then_one_line_then_silent_once_the_ide_is_called() {
    let r = runtime("sequence");
    let (ok, first) = hook(Some(&r), GREP);
    assert!(ok);
    assert!(context(&first).contains("documentSymbol") && context(&first).contains("deferred"));
    let (ok, again) = hook(Some(&r), GREP);
    assert!(ok);
    assert!(context(&again).contains("again") && context(&again).len() < context(&first).len());
    let (ok, ide) = hook(Some(&r), LSP);
    assert!(ok && ide.is_empty());
    assert!(r.join("ideal-agent/ide-hint/s1/ide").exists());
    let (ok, after) = hook(Some(&r), GREP);
    assert!(ok && after.is_empty(), "{after}");
    let _ = std::fs::remove_dir_all(&r);
}

#[test]
fn the_moment_hook_gives_ide_hint_as_its_built_in_row() {
    let (ide_hint, moment) = (runtime("as-ide-hint"), runtime("as-moment"));
    for event in [GREP, GREP, LSP, GREP] {
        let (ok, alone) = hook_as("ide-hint", Some(&ide_hint), event);
        let (ok2, through) = hook_as("moment", Some(&moment), event);
        assert!(ok && ok2);
        assert_eq!(alone.is_empty(), through.is_empty(), "{event}");
        if !alone.is_empty() {
            assert_eq!(context(&alone), context(&through));
        }
    }
    assert!(moment.join("ideal-agent/ide-hint/s1/ide").exists());
    let _ = std::fs::remove_dir_all(&ide_hint);
    let _ = std::fs::remove_dir_all(&moment);
}

#[test]
fn without_marks_the_note_comes_whole_and_the_call_goes_on() {
    for runtime in [None, Some(Path::new("/proc/no-such-dir"))] {
        for _ in 0..2 {
            let (ok, out) = hook(runtime, GREP);
            assert!(ok);
            assert!(context(&out).contains("deferred"));
        }
    }
    let r = runtime("badid");
    let (ok, out) = hook(Some(&r), &GREP.replace("\"s1\"", "\"..\""));
    assert!(ok && context(&out).contains("deferred"));
    assert!(!r.join("ideal-agent").exists());
    let _ = std::fs::remove_dir_all(&r);
}

#[test]
fn an_event_it_cannot_read_says_nothing() {
    let (ok, out) = hook(None, "not json");
    assert!(ok && out.is_empty());
}
