//! A red run on main reaches its owner session through the hooks as Claude Code calls them (backlog item
//! red-runs-reach-owner): SessionStart and UserPromptSubmit say it once, Stop never keeps a turn going for it.
//! The queue is a fake of lab-tools' (host/schema/red-run.schema.json there), named by IDEAL_AGENT_RED_RUNS.
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const OWNER: &str = "b-x-o--builder--x--owner";

/// A home of its own: the session states under it, the queue beside them.
struct Home(PathBuf);

impl Home {
    fn new(what: &str) -> Home {
        let dir = std::env::temp_dir().join(format!("ia-red-{what}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".local/state/ideal-agent/sessions")).unwrap();
        Home(dir)
    }

    fn queue(&self) -> PathBuf {
        self.0.join(".local/state/lpoco/red-runs.jsonl")
    }

    fn write_queue(&self, lines: &[String]) {
        std::fs::create_dir_all(self.queue().parent().unwrap()).unwrap();
        std::fs::write(self.queue(), lines.join("\n") + "\n").unwrap();
    }

    /// The state a session given a Name keeps, as the role hook writes it.
    fn named(&self, session: &str, name: &str) {
        std::fs::write(
            self.0
                .join(".local/state/ideal-agent/sessions")
                .join(session),
            format!("role builder\nalso \nkept first-prompt\nname {name}\n"),
        )
        .unwrap();
    }

    /// One hook run on one event: its standard output; it must end well. `queue` overrides where the queue is.
    fn hook(&self, command: &str, queue: Option<&Path>, event: serde_json::Value) -> String {
        let root = env!("CARGO_MANIFEST_DIR");
        // a hook that waits on a queue fails here, never hangs the tests
        let mut cmd = Command::new("/usr/bin/timeout");
        cmd.args(["20", env!("CARGO_BIN_EXE_ideal-agent"), command]);
        if command != "stop" {
            // the practices from the tree, never the network
            cmd.args(["--from", &format!("{root}/data/practices.json")]);
        }
        cmd.env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", &self.0)
            .env("XDG_RUNTIME_DIR", self.0.join("run"))
            .env("CLAUDE_PLUGIN_ROOT", root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        if let Some(q) = queue {
            cmd.env("IDEAL_AGENT_RED_RUNS", q);
        }
        let mut child = cmd.spawn().unwrap();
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
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn red(repository: &str, run: u64, owner: Option<&str>) -> String {
    serde_json::json!({
        "$schema": "https://raw.githubusercontent.com/x/y/v1/host/schema/red-run.schema.json",
        "repository": repository, "branch": "main", "workflow": "ci", "run": run,
        "url": format!("https://github.com/{repository}/actions/runs/{run}"),
        "job": "test", "head": "0123abc", "conclusion": "failure", "owner": owner,
        "seen": "2026-12-24T10:00:00Z",
    })
    .to_string()
}

fn start(session: &str, title: Option<&str>) -> serde_json::Value {
    let mut event = serde_json::json!({
        "session_id": session, "hook_event_name": "SessionStart", "source": "resume",
    });
    if let Some(t) = title {
        event["session_title"] = t.into();
    }
    event
}

fn prompt(session: &str) -> serde_json::Value {
    serde_json::json!({ "session_id": session, "hook_event_name": "UserPromptSubmit", "prompt": "go on" })
}

const LINE: &str = "red: a/mine ci on main (test) - https://github.com/a/mine/actions/runs/7";

#[test]
fn a_red_of_the_sessions_name_is_said_once_at_the_start_and_no_other() {
    let home = Home::new("name");
    home.named("s1", OWNER);
    home.write_queue(&[
        red("a/mine", 7, Some(OWNER)),
        red("a/theirs", 8, Some("someone-else")),
        red("a/nobodys", 9, None),
    ]);
    let out = home.hook("start", None, start("s1", None));
    assert!(
        out.contains("1 red run(s) on main of what you own"),
        "{out}"
    );
    assert!(out.contains(LINE), "{out}");
    assert!(
        !out.contains("a/theirs") && !out.contains("a/nobodys"),
        "{out}"
    );
    // once: not at the turn's end, not at the next prompt, not at the next start
    let stop = serde_json::json!({ "session_id": "s1", "hook_event_name": "Stop" });
    assert_eq!(home.hook("stop", None, stop), "");
    assert_eq!(home.hook("role", None, prompt("s1")), "");
    assert!(!home.hook("start", None, start("s1", None)).contains("red:"));
    // a new run of the same workflow is a new red, said at the next prompt
    home.write_queue(&[red("a/mine", 10, Some(OWNER))]);
    let said = home.hook("role", None, prompt("s1"));
    assert!(said.contains("actions/runs/10"), "{said}");
    assert_eq!(home.hook("role", None, prompt("s1")), "");
}

#[test]
fn the_first_prompt_that_names_the_session_hears_its_reds() {
    let home = Home::new("first");
    home.write_queue(&[red("a/mine", 7, Some("x-builder"))]);
    let out = home.hook(
        "start",
        None,
        serde_json::json!({ "session_id": "s2", "source": "startup" }),
    );
    assert!(!out.contains("red:"), "no name yet: {out}");
    let brief = serde_json::json!({
        "session_id": "s2", "prompt": "Role: builder\nName: x-builder\n\nThe work.",
    });
    let out = home.hook("role", None, brief);
    assert!(
        out.contains(LINE) && out.contains("## Your role: builder"),
        "{out}"
    );
}

#[test]
fn a_session_with_no_name_is_known_by_the_title_the_app_gave_it() {
    let home = Home::new("title");
    home.write_queue(&[red("a/mine", 7, Some(OWNER))]);
    // the title on the event
    assert!(home
        .hook("start", None, start("s3", Some(OWNER)))
        .contains(LINE));
    // or beside the transcript, where the app keeps it
    let transcript = home.0.join("t/s4.jsonl");
    std::fs::create_dir_all(home.0.join("t/s4")).unwrap();
    std::fs::write(
        home.0.join("t/s4/custom-title.json"),
        format!(r#"{{"customTitle":"{OWNER}","by":"host"}}"#),
    )
    .unwrap();
    let mut event = prompt("s4");
    event["transcript_path"] = transcript.to_str().unwrap().into();
    assert!(home.hook("role", None, event).contains(LINE));
}

#[test]
fn nothing_for_no_name_no_reds_of_its_own_or_no_queue_and_never_a_subagent() {
    let home = Home::new("quiet");
    home.named("s5", OWNER);
    assert_eq!(home.hook("role", None, prompt("s5")), "", "no queue");
    home.write_queue(&[red("a/mine", 7, Some(OWNER))]);
    assert_eq!(home.hook("role", None, prompt("unnamed")), "", "no name");
    let mut sub = prompt("s5");
    sub["agent_id"] = "a1".into();
    assert_eq!(home.hook("role", None, sub), "", "a subagent");
    let mut sub = start("s5", None);
    sub["agent_id"] = "a1".into();
    assert!(!home.hook("start", None, sub).contains("red:"));
    home.write_queue(&[red("a/theirs", 8, Some("someone-else"))]);
    assert_eq!(home.hook("role", None, prompt("s5")), "", "none of its own");
}

#[test]
fn a_line_that_does_not_read_is_said_once_and_the_queue_can_be_elsewhere() {
    let home = Home::new("broken");
    home.named("s6", OWNER);
    let elsewhere = home.0.join("queue.jsonl");
    // a line that is no JSON, and one lacking a field that may be null but must be there
    let lacking = red("a/mine", 7, Some(OWNER)).replace(r#""job":"test","#, "");
    std::fs::write(
        &elsewhere,
        format!("not json\n{lacking}\n{}\n", red("a/mine", 8, Some(OWNER))),
    )
    .unwrap();
    let out = home.hook("role", Some(&elsewhere), prompt("s6"));
    let at = elsewhere.display();
    // one line for all of them, naming the first
    assert!(
        out.contains(&format!(
            "red-runs: 2 lines of {at} do not read, the first: line 1 ("
        )),
        "{out}"
    );
    assert!(out.contains("actions/runs/8"), "the rest is read: {out}");
    assert_eq!(home.hook("role", Some(&elsewhere), prompt("s6")), "");
}

/// The numbers of the practices a start names: a line each, or where there is no room for words, one line of them.
fn practices_named(out: &str) -> Vec<&str> {
    let number = |n: &&str| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
    let numbers = out
        .lines()
        .find_map(|l| l.strip_prefix("Practices ")?.split_once(" (").map(|p| p.0));
    match numbers {
        Some(numbers) => numbers.split(", ").filter(number).collect(),
        None => out
            .lines()
            .filter_map(|l| l.split_once(". ").map(|(n, _)| n))
            .filter(number)
            .collect(),
    }
}

/// A start of a session in `role` pushes nothing of its card or practices out, whatever the queue holds.
fn leaves_the_card_whole(home: &Home, role: &str, queue: &str) -> String {
    let session = format!("card-{role}");
    std::fs::write(
        home.0
            .join(".local/state/ideal-agent/sessions")
            .join(&session),
        format!("role {role}\nalso \nkept first-prompt\nname {OWNER}\n"),
    )
    .unwrap();
    let _ = std::fs::remove_file(home.queue());
    let bare = home.hook("start", None, start(&session, None));
    std::fs::create_dir_all(home.queue().parent().unwrap()).unwrap();
    std::fs::write(home.queue(), queue).unwrap();
    let out = home.hook("start", None, start(&session, None));
    let card = std::fs::read_to_string(format!("{}/agents/{role}.md", env!("CARGO_MANIFEST_DIR")))
        .unwrap();
    let card = ideal_agent::roles::parse_card(&card).body;
    assert!(out.contains(&card), "{role}: the card: {out}");
    assert_eq!(
        practices_named(&out),
        practices_named(&bare),
        "{role}: {out}"
    );
    out
}

#[test]
fn a_huge_field_many_reds_or_a_queue_of_garbage_push_nothing_of_the_card_out() {
    let home = Home::new("size");
    let long = red("a/mine", 7, Some(OWNER)).replace(
        r#""job":"test""#,
        &format!(r#""job":"{}""#, "x".repeat(20_000)),
    );
    let out = leaves_the_card_whole(&home, "builder", &format!("{long}\n"));
    assert!(out.len() <= 9_500 && !out.contains("[cut here"), "{out}");
    assert!(
        out.contains("red: a/mine ci on main (xxx") && out.contains("actions/runs/7"),
        "{out}"
    );
    assert!(!out.contains(&"x".repeat(201)), "{out}");

    let garbage = "not a line of the queue\n".repeat(45_000);
    assert!(garbage.len() > 1_000_000);
    let out = leaves_the_card_whole(&home, "keeper", &garbage);
    assert!(out.len() <= 9_500 && !out.contains("[cut here"), "{out}");
    assert_eq!(
        out.matches("red-runs:").count(),
        2,
        "one for the lines, one for the cut: {out}"
    );
    assert!(
        out.contains(" lines of ") && out.contains(" do not read, the first: line 1 ("),
        "{out}"
    );
    assert!(out.contains("is longer than 1 MiB"), "{out}");
    let told = home
        .0
        .join(".local/state/ideal-agent/sessions/card-keeper.red-runs");
    assert!(std::fs::metadata(told).unwrap().len() < 1_000);

    // thirty reds of long names: at most ten, and the rest counted; the biggest card stays whole
    let many: String = (0..30)
        .map(|n| red(&format!("a/{}{n}", "r".repeat(300)), n, Some(OWNER)) + "\n")
        .collect();
    let out = leaves_the_card_whole(&home, "patrol", &many);
    assert!(out.contains("30 red run(s)"), "{out}");
    let shown = out.lines().filter(|l| l.starts_with("red: ")).count();
    assert!((1..=10).contains(&shown), "{shown}");
    let more = format!("{} more in {}", 30 - shown, home.queue().display());
    let whole = std::fs::read_to_string(
        home.0
            .join(".local/state/ideal-agent/sessions/card-patrol.start.md"),
    )
    .unwrap_or(out);
    assert!(whole.contains(&more), "{whole}");
}

#[test]
fn a_compaction_or_a_clear_says_the_current_reds_again() {
    let home = Home::new("again");
    home.named("s7", OWNER);
    home.write_queue(&[red("a/mine", 7, Some(OWNER))]);
    assert!(home.hook("role", None, prompt("s7")).contains(LINE));
    for source in ["compact", "clear", "compact"] {
        let mut event = start("s7", None);
        event["source"] = source.into();
        assert!(home.hook("start", None, event).contains(LINE), "{source}");
    }
    assert!(
        !home.hook("start", None, start("s7", None)).contains("red:"),
        "a resume"
    );
    assert_eq!(home.hook("role", None, prompt("s7")), "");
    let told = home.0.join(".local/state/ideal-agent/sessions/s7.red-runs");
    assert_eq!(std::fs::read_to_string(told).unwrap().lines().count(), 1);
}

/// The runs a saying lists, by the number at the end of each red's url.
fn runs_listed(out: &str) -> Vec<u64> {
    out.lines()
        .filter(|l| l.starts_with("red: "))
        .filter_map(|l| l.rsplit('/').next()?.parse().ok())
        .collect()
}

#[test]
fn only_the_reds_listed_are_told_so_the_rest_follow_ten_at_a_time() {
    let home = Home::new("more");
    home.named("s11", OWNER);
    let lines: Vec<String> = (10..25).map(|n| red("a/mine", n, Some(OWNER))).collect();
    home.write_queue(&lines);
    let first = home.hook("role", None, prompt("s11"));
    assert_eq!(runs_listed(&first), (10..20).collect::<Vec<_>>(), "{first}");
    assert!(first.contains("5 more in "), "{first}");
    let second = home.hook("role", None, prompt("s11"));
    assert_eq!(
        runs_listed(&second),
        (20..25).collect::<Vec<_>>(),
        "{second}"
    );
    assert!(!second.contains(" more in "), "{second}");
    assert_eq!(home.hook("role", None, prompt("s11")), "");
    // after a compaction none is held any more: the same again, the rest at the next prompt
    let mut compact = start("s11", None);
    compact["source"] = "compact".into();
    let again = home.hook("start", None, compact);
    assert_eq!(runs_listed(&again), (10..20).collect::<Vec<_>>(), "{again}");
    let rest = home.hook("role", None, prompt("s11"));
    assert_eq!(runs_listed(&rest), (20..25).collect::<Vec<_>>(), "{rest}");
}

#[test]
fn a_queue_that_is_no_regular_file_is_never_opened() {
    let home = Home::new("special");
    let fifo = home.0.join("fifo");
    assert!(Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .unwrap()
        .success());
    let zero = home.0.join("zero");
    std::os::unix::fs::symlink("/dev/zero", &zero).unwrap();
    for (n, path) in [&fifo, &zero].into_iter().enumerate() {
        let session = format!("s8-{n}");
        home.named(&session, OWNER);
        let out = home.hook("start", Some(path), start(&session, None));
        let said = format!(
            "red-runs: {} does not read (not a regular file)",
            path.display()
        );
        assert!(
            out.contains(&said) && out.contains("## Your role: builder"),
            "{out}"
        );
        assert_eq!(home.hook("role", Some(path), prompt(&session)), "");
    }
}

#[test]
fn an_empty_owner_or_title_matches_nothing_and_hides_nothing() {
    let home = Home::new("empty");
    home.write_queue(&[red("a/nobodys", 9, Some(""))]);
    assert_eq!(
        home.hook("role", None, {
            let mut e = prompt("s9");
            e["session_title"] = "".into();
            e
        }),
        ""
    );
    // an empty title on the event: the one beside the transcript still counts
    home.write_queue(&[red("a/mine", 7, Some(OWNER))]);
    std::fs::create_dir_all(home.0.join("t/s10")).unwrap();
    std::fs::write(
        home.0.join("t/s10/custom-title.json"),
        format!(r#"{{"customTitle":"{OWNER}"}}"#),
    )
    .unwrap();
    let mut event = prompt("s10");
    event["session_title"] = "".into();
    event["transcript_path"] = home.0.join("t/s10.jsonl").to_str().unwrap().into();
    assert!(home.hook("role", None, event).contains(LINE));
}
