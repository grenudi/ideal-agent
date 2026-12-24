//! The way back from a guard that crashes: the guard holds Bash, Read, Write and Edit, so one that only refused
//! would lock every session out of repairing it. The newest other version installed beside it judges the call.

use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// A plugin's data folder holding this build as version 0.3.900, and the stand-ins given: (version, what its
/// guard does once it has read the event).
fn data(name: &str, others: &[(&str, &str)]) -> PathBuf {
    let data = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("way-back")
        .join(name);
    let _ = std::fs::remove_dir_all(&data);
    let own = data.join("0.3.900/bin");
    std::fs::create_dir_all(&own).expect("own folder");
    std::fs::hard_link(env!("CARGO_BIN_EXE_ideal-agent"), own.join("ideal-agent"))
        .expect("this build");
    for (version, does) in others {
        let bin = data.join(version).join("bin");
        std::fs::create_dir_all(&bin).expect("stand-in folder");
        let bin = bin.join("ideal-agent");
        std::fs::write(&bin, format!("#!/bin/sh\n{does}\n")).expect("stand-in");
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).expect("runs");
    }
    data
}

/// This build's guard made to crash on an `ls`: its exit and what it says.
fn crashed(data: &Path) -> (Option<i32>, String) {
    let mut guard = Command::new(data.join("0.3.900/bin/ideal-agent"))
        .arg("guard")
        .env("IDEAL_AGENT_GUARD_PANIC", "1")
        .env_remove("IDEAL_AGENT_GUARD_STANDING_IN")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("guard runs");
    let event = br#"{"tool_name":"Bash","tool_input":{"command":"ls"},"cwd":"/tmp"}"#;
    guard
        .stdin
        .take()
        .expect("stdin")
        .write_all(event)
        .expect("event");
    let out = guard.wait_with_output().expect("guard ends");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

const WAY_BACK: &str = "claude plugin update ideal-agent@ideal-agent";

// one test, as a program written here and run while another is written would be "text file busy"
#[test]
fn a_crashed_guard_is_stood_in_for_by_the_newest_other_version() {
    // the newest by its numbers, not by its letters; it is given the event, and its refusal is the verdict
    let both = data(
        "refuses",
        &[
            ("0.3.899", "echo stand-in 899 >&2; cat >&2; exit 2"),
            ("0.3.99", "exit 0"),
        ],
    );
    let (code, said) = crashed(&both);
    assert_eq!(code, Some(2), "{said}");
    assert!(
        said.contains("stand-in 899") && said.contains(r#""command":"ls""#),
        "{said}"
    );
    assert!(said.contains("crashed"), "{said}");

    let lets = data("lets", &[("0.3.899", "cat >/dev/null; exit 0")]);
    let (code, said) = crashed(&lets);
    assert_eq!(code, Some(0), "{said}");
    assert!(said.contains("crashed"), "{said}");

    // none beside it, or one that gives no verdict: refused, saying the way back
    for none in [
        data("alone", &[]),
        data("broken", &[("0.3.899", "exit 101")]),
    ] {
        let (code, said) = crashed(&none);
        assert_eq!(code, Some(2), "{said}");
        assert!(said.contains(WAY_BACK), "{said}");
    }
}
