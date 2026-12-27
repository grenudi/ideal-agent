//! After a landing a session is asked once a day whether its queue still serves its purpose (decision
//! 2026-12-27-the-purpose-is-held-against-the-queue): the hook as Claude Code calls it.
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

struct Home(PathBuf);

impl Home {
    fn new(what: &str) -> Home {
        let dir = std::env::temp_dir().join(format!("ia-purpose-{what}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".local/state/ideal-agent/sessions")).unwrap();
        std::fs::create_dir_all(dir.join(".local/state/ideal-agent/purposes")).unwrap();
        std::fs::create_dir_all(dir.join("run")).unwrap();
        Home(dir)
    }

    fn purpose(&self) -> PathBuf {
        self.0.join(".local/state/ideal-agent/purposes/s1.md")
    }

    fn asked(&self) -> PathBuf {
        self.0
            .join(".local/state/ideal-agent/sessions/s1.purpose-asked")
    }

    /// What the hook says after the session s1 landed.
    fn landed(&self) -> String {
        let event = serde_json::json!({
            "session_id": "s1", "hook_event_name": "PostToolUse", "tool_name": "Bash",
            "tool_input": { "command": "land" }, "cwd": "/",
        });
        let mut child = Command::new(env!("CARGO_BIN_EXE_ideal-agent"))
            .arg("moment")
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", &self.0)
            .env("XDG_RUNTIME_DIR", self.0.join("run"))
            .env("CLAUDE_PLUGIN_ROOT", env!("CARGO_MANIFEST_DIR"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(event.to_string().as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stdout).unwrap()
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn aged(file: &PathBuf, hours: u64) {
    let then = SystemTime::now() - Duration::from_secs(hours * 3600);
    std::fs::File::options()
        .write(true)
        .open(file)
        .unwrap()
        .set_modified(then)
        .unwrap();
}

#[test]
fn a_landing_asks_for_the_queue_against_the_purpose_once_a_day() {
    let home = Home::new("daily");
    std::fs::write(home.purpose(), "The phone starts by itself.\n").unwrap();
    aged(&home.purpose(), 5);
    let said = home.landed();
    assert!(
        said.contains("first thing your purpose names") && said.contains("s1.md"),
        "{said}"
    );
    assert!(said.contains("queue"), "{said}");
    let again = home.landed();
    assert!(!again.contains("purpose"), "{again}");
    aged(&home.asked(), 25);
    assert!(home.landed().contains("first thing your purpose names"));
    assert!(!home.landed().contains("purpose"));
}

#[test]
fn a_purpose_just_renewed_is_not_asked_about() {
    let home = Home::new("fresh");
    std::fs::write(home.purpose(), "The phone starts by itself.\n").unwrap();
    assert!(!home.landed().contains("purpose"));
    assert!(!home.asked().exists());
}

#[test]
fn a_purpose_not_written_is_asked_for_at_every_landing() {
    let home = Home::new("missing");
    for _ in 0..2 {
        assert!(home.landed().contains("write your purpose"));
    }
}
