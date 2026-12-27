//! A session given no Name signs by the title the app gave it (backlog item runs-land-unnamed): the title's
//! domain and role, as `ideal-agent-builder.RUN`, kept by the hooks and read by scripts/agent-env - the whole way,
//! from the hook's event to AGENT_NAME.
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

const TITLE: &str = "b-x-o--builder--some-tool--owner";

struct Home(PathBuf);

impl Home {
    fn new(what: &str) -> Home {
        let dir = std::env::temp_dir().join(format!("ia-sign-{what}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".local/state/ideal-agent/sessions")).unwrap();
        Home(dir)
    }

    fn state(&self) -> PathBuf {
        self.0.join(".local/state/ideal-agent/sessions/abc123")
    }

    /// One hook on one event of the session abc123, titled `title` by the app.
    fn hook(&self, command: &str, title: Option<&str>, more: serde_json::Value) -> String {
        let root = env!("CARGO_MANIFEST_DIR");
        let mut event = serde_json::json!({ "session_id": "abc123" });
        if let Some(t) = title {
            event["session_title"] = t.into();
        }
        for (k, v) in more.as_object().unwrap() {
            event[k] = v.clone();
        }
        let mut child = Command::new("/usr/bin/timeout")
            .args(["20", env!("CARGO_BIN_EXE_ideal-agent"), command])
            .args(["--from", &format!("{root}/data/practices.json")])
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", &self.0)
            .env("XDG_RUNTIME_DIR", self.0.join("run"))
            .env("CLAUDE_PLUGIN_ROOT", root)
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
        assert!(out.status.success(), "{command} failed");
        String::from_utf8(out.stdout).unwrap()
    }

    fn prompt(&self, title: Option<&str>, prompt: &str) -> String {
        self.hook("role", title, serde_json::json!({ "prompt": prompt }))
    }

    /// What a shell of the session signs with.
    fn signs(&self) -> String {
        let script = format!("{}/scripts/agent-env", env!("CARGO_MANIFEST_DIR"));
        let out = Command::new("sh")
            .args(["-c", &format!(". {script}; echo \"$AGENT_NAME\"")])
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", &self.0)
            .env("CLAUDE_CODE_SESSION_ID", "abc123")
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_session_with_no_name_signs_by_its_title() {
    let home = Home::new("title");
    home.hook("start", None, serde_json::json!({ "source": "startup" }));
    home.prompt(Some(TITLE), "Please mend the thing.");
    assert_eq!(home.signs(), "some-tool-builder.abc123");
}

#[test]
fn a_session_already_running_signs_by_its_title_from_its_next_prompt_or_start() {
    for (command, more) in [
        ("role", serde_json::json!({ "prompt": "go on" })),
        ("start", serde_json::json!({ "source": "compact" })),
    ] {
        let home = Home::new(&format!("running-{command}"));
        std::fs::write(home.state(), "role -\nkept first-prompt\n").unwrap();
        home.hook(command, Some(TITLE), more);
        assert_eq!(home.signs(), "some-tool-builder.abc123", "{command}");
    }
}

#[test]
fn a_role_with_no_name_signs_with_its_place_too() {
    let home = Home::new("role");
    home.hook("start", None, serde_json::json!({ "source": "startup" }));
    home.prompt(Some(TITLE), "Role: builder\nMend it.");
    assert_eq!(home.signs(), "some-tool-builder.abc123");
}

#[test]
fn a_name_that_was_given_is_kept() {
    let home = Home::new("name");
    home.hook("start", None, serde_json::json!({ "source": "startup" }));
    home.prompt(Some(TITLE), "Role: builder\nName: my-own-name\nMend it.");
    home.prompt(Some(TITLE), "go on");
    assert_eq!(home.signs(), "my-own-name.abc123");
}

#[test]
fn a_title_that_is_no_agreed_name_signs_nothing() {
    for title in [
        "Drift round",
        "a--b",
        "B--builder--x--owner",
        "",
        "b--$(id)--x--o",
    ] {
        let home = Home::new("other");
        home.hook("start", None, serde_json::json!({ "source": "startup" }));
        home.prompt(Some(title), "Please mend the thing.");
        assert_eq!(home.signs(), "agent.abc123", "{title:?}");
    }
}

/// Only the owner signs as the owner: who-lands looks for exactly the others.
#[test]
fn a_builder_of_one_purpose_never_signs_as_the_owner() {
    let home = Home::new("purpose-of-one");
    home.hook("start", None, serde_json::json!({ "source": "startup" }));
    home.prompt(
        Some("b-x-f--builder--some-tool--one-fix"),
        "Role: builder\nMend it.",
    );
    assert_eq!(home.signs(), "some-tool-builder-one-fix.abc123");
}

/// A session started as a role writes its state anew at a resume, and that event may carry no title.
#[test]
fn a_state_written_anew_keeps_what_the_title_signs() {
    let home = Home::new("anew");
    std::fs::write(home.state(), "role -\nkept first-prompt\n").unwrap();
    home.prompt(Some(TITLE), "go on");
    let resumed = serde_json::json!({ "source": "resume", "agent_type": "ideal-agent:builder" });
    home.hook("start", None, resumed);
    let state = std::fs::read_to_string(home.state()).unwrap();
    assert!(state.starts_with("role builder\n"), "{state}");
    assert_eq!(home.signs(), "some-tool-builder.abc123");
}

#[test]
fn a_new_title_is_followed_and_a_missing_one_changes_nothing() {
    let home = Home::new("renamed");
    home.hook("start", None, serde_json::json!({ "source": "startup" }));
    home.prompt(Some(TITLE), "Please mend the thing.");
    home.prompt(None, "go on");
    assert_eq!(home.signs(), "some-tool-builder.abc123");
    home.prompt(Some("k-y-o--keeper--walleye--owner"), "go on");
    assert_eq!(home.signs(), "walleye-keeper.abc123");
    let state = std::fs::read_to_string(home.state()).unwrap();
    assert_eq!(state.matches("signs ").count(), 1, "{state}");
}

/// The purpose is found by the Name or the session: signing by the title must not move it.
#[test]
fn the_purpose_a_session_wrote_is_still_its_own() {
    let home = Home::new("purpose");
    std::fs::write(home.state(), "role -\nkept first-prompt\n").unwrap();
    let purposes = home.0.join(".local/state/ideal-agent/purposes");
    std::fs::create_dir_all(&purposes).unwrap();
    std::fs::write(purposes.join("abc123.md"), "For: keeping the tool true.\n").unwrap();
    home.prompt(Some(TITLE), "go on");
    let out = home.hook(
        "start",
        Some(TITLE),
        serde_json::json!({ "source": "compact" }),
    );
    assert!(out.contains("For: keeping the tool true."), "{out}");
}

/// A subagent's event carries its parent's session and no title of its own: it changes nothing kept.
#[test]
fn a_subagents_event_changes_nothing() {
    let home = Home::new("subagent");
    std::fs::write(home.state(), "role -\nkept first-prompt\n").unwrap();
    let of = serde_json::json!({ "prompt": "go on", "agent_id": "a1" });
    home.hook("role", Some(TITLE), of);
    assert_eq!(home.signs(), "agent.abc123");
}
