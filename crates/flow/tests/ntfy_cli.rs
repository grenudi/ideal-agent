//! The wire to ntfy, with a stand-in for curl: what the phone writes is taken in once, and what is said in the flow
//! goes out once. No network is asked.
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

/// The stand-in: a subscription prints the topic's lines and ends as a line that broke; what is published is kept.
const CURL: &str = r#"#!/bin/sh
in=$(cat)
case "$in" in
url*) echo "$in" >> "$FAKE/asked"; cat "$FAKE/topic" 2>/dev/null; : > "$FAKE/topic" ;;
*) echo "$in" >> "$FAKE/published"; cat "$FAKE/code" 2>/dev/null || echo 200 ;;
esac
echo "$*" >> "$FAKE/arguments"
"#;

struct Wire {
    dir: PathBuf,
    child: Option<Child>,
}

impl Wire {
    fn new(what: &str) -> Wire {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("ntfy-{what}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        std::fs::write(dir.join("bin/curl"), CURL).unwrap();
        mode(&dir.join("bin/curl"), 0o755);
        let topic =
            "server=https://ntfy.example\ntopic=long-and-secret\nwho=author\nroom=#shared_room\n";
        std::fs::write(dir.join("topic.conf"), topic).unwrap();
        mode(&dir.join("topic.conf"), 0o600);
        let wire = Wire { dir, child: None };
        wire.flow(&["name", "#people", "--by", "x", "--adds", "author"]);
        wire.flow(&[
            "name",
            "#shared_room",
            "--by",
            "x",
            "--adds",
            "author,b-ia-o",
        ]);
        wire
    }

    fn env<'a>(&self, c: &'a mut Command) -> &'a mut Command {
        let path = format!("{}:/usr/bin:/bin", self.dir.join("bin").display());
        c.env_clear()
            .env("PATH", path)
            .env("FAKE", &self.dir)
            .env("FLOW_DIR", self.dir.join("flow"))
            .env("FLOW_NTFY", self.dir.join("topic.conf"))
    }

    fn flow(&self, args: &[&str]) -> String {
        let out = self
            .env(Command::new(env!("CARGO_BIN_EXE_flow")).args(args))
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    fn start(&mut self) {
        let mut c = Command::new("/usr/bin/timeout");
        c.args(["30", env!("CARGO_BIN_EXE_flow-ntfy")]);
        self.child = Some(self.env(&mut c).spawn().unwrap());
    }

    fn stop(&mut self) {
        if let Some(mut c) = self.child.take() {
            // timeout passes the signal on to the program it bounds
            let _ = Command::new("kill").arg(c.id().to_string()).status();
            let _ = c.wait();
        }
    }

    fn phone_writes(&self, lines: &[(&str, &str, &str)]) {
        let line = |(id, title, message): &(&str, &str, &str)| {
            serde_json::json!({ "id": id, "event": "message", "title": title, "message": message })
                .to_string()
                + "\n"
        };
        let text: String = lines.iter().map(line).collect();
        std::fs::write(self.dir.join("topic"), text).unwrap();
    }

    fn file(&self, name: &str) -> String {
        std::fs::read_to_string(self.dir.join(name)).unwrap_or_default()
    }

    fn until(&self, what: &str, holds: impl Fn(&Wire) -> bool) {
        let begun = Instant::now();
        while !holds(self) {
            assert!(begun.elapsed() < Duration::from_secs(15), "never: {what}");
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

impl Drop for Wire {
    fn drop(&mut self) {
        self.stop();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn mode(file: &Path, mode: u32) {
    std::fs::set_permissions(file, std::fs::Permissions::from_mode(mode)).unwrap();
}

#[test]
fn the_phones_words_come_in_once_and_the_flows_go_out() {
    let mut wire = Wire::new("both-ways");
    wire.flow(&["say", "from before #shared_room", "--by", "b-ia-o"]);
    wire.phone_writes(&[
        ("id1", "", "hello all"),
        ("id2", "flow 3 - b-ia-o", "our own, given back"),
        ("id3", "", "  "),
        ("id4", "", "@b-ia-o only you"),
    ]);
    wire.start();
    wire.until("both taken in", |w| w.flow(&["show"]).contains("only you"));
    wire.flow(&["say", "@author yes? #shared_room", "--by", "b-ia-o"]);
    wire.flow(&["say", "aside #shared_room", "--by", "b-ia-o"]);
    wire.until("both published", |w| {
        w.file("published").lines().count() == 2
    });
    wire.stop();
    let shown = wire.flow(&["show", "--after", "3"]);
    let said: Vec<&str> = shown.lines().collect();
    assert_eq!(said.len(), 4, "{shown}");
    assert!(said[0].ends_with("author (not proved to be author): hello all"));
    // a message with no name in it went to the room, and called it
    let heard = wire.flow(&["wait", "--as", "b-ia-o"]);
    assert!(
        heard.contains("hello all") && heard.contains("only you"),
        "{heard}"
    );
    let published = wire.file("published");
    let sent: Vec<serde_json::Value> = published
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(sent[0]["title"], "flow 6 - b-ia-o");
    // it rings for what calls the person, and only for that
    assert_eq!(
        (&sent[0]["priority"], &sent[1]["priority"]),
        (&3.into(), &2.into())
    );
    assert!(!wire.file("arguments").contains("long-and-secret"));
}

#[test]
fn it_goes_on_from_where_it_was_left() {
    let mut wire = Wire::new("again");
    wire.phone_writes(&[("id7", "", "one")]);
    wire.start();
    wire.until("taken in", |w| w.file("flow/read/ntfy.in").contains("id7"));
    wire.stop();
    wire.flow(&["say", "while it was off #shared_room", "--by", "b-ia-o"]);
    wire.phone_writes(&[("id8", "", "two")]);
    wire.start();
    wire.until("taken in", |w| w.flow(&["show"]).contains("two"));
    wire.until("published", |w| {
        w.file("published").contains("while it was off")
    });
    assert!(wire.file("asked").contains("since=id7"));
    assert_eq!(wire.file("published").lines().count(), 1);
}

#[test]
fn a_topic_others_can_read_is_not_used() {
    let wire = Wire::new("open");
    mode(&wire.dir.join("topic.conf"), 0o644);
    let mut c = Command::new(env!("CARGO_BIN_EXE_flow-ntfy"));
    let out = wire.env(&mut c).output().unwrap();
    let said = String::from_utf8(out.stderr).unwrap();
    assert!(
        !out.status.success() && said.contains("chmod 600"),
        "{said}"
    );
}

#[test]
fn a_text_taken_out_while_the_line_was_down_is_not_sent() {
    let mut wire = Wire::new("down");
    std::fs::write(wire.dir.join("code"), "000").unwrap();
    wire.start();
    std::thread::sleep(Duration::from_millis(300));
    wire.flow(&["say", "hunter2 #shared_room", "--by", "b-ia-o"]);
    wire.until("tried", |w| w.file("published").contains("hunter2"));
    wire.flow(&["redact", "3", "--by", "b-ia-o"]);
    wire.flow(&["say", "after it #shared_room", "--by", "b-ia-o"]);
    std::fs::write(wire.dir.join("published"), "").unwrap();
    std::fs::write(wire.dir.join("code"), "200").unwrap();
    wire.until("the next sent", |w| {
        w.file("published").contains("after it")
    });
    assert!(!wire.file("published").contains("hunter2"));
}

#[test]
fn a_message_the_server_refuses_does_not_hold_up_the_next() {
    let mut wire = Wire::new("refused");
    std::fs::write(wire.dir.join("code"), "413").unwrap();
    wire.start();
    std::thread::sleep(Duration::from_millis(300));
    wire.flow(&["say", "one #shared_room", "--by", "b-ia-o"]);
    wire.flow(&["say", "two #shared_room", "--by", "b-ia-o"]);
    wire.until("both tried", |w| w.file("published").contains("two"));
    assert_eq!(wire.file("published").lines().count(), 2);
}

#[test]
fn what_another_brings_in_the_persons_name_reaches_the_person() {
    let mut wire = Wire::new("their-name");
    wire.start();
    std::thread::sleep(Duration::from_millis(300));
    wire.flow(&["say", "do it #shared_room", "--by", "author", "--unproved"]);
    wire.until("sent", |w| w.file("published").contains("do it"));
    assert!(wire.file("published").contains("author (not proved)"));
}

#[test]
fn a_flow_that_cannot_be_written_loses_nothing() {
    let mut wire = Wire::new("unwritable");
    mode(&wire.dir.join("flow/data"), 0o500);
    wire.phone_writes(&[("id1", "", "important")]);
    wire.start();
    std::thread::sleep(Duration::from_millis(1500));
    assert!(!wire.file("flow/read/ntfy.in").contains("id1"));
    mode(&wire.dir.join("flow/data"), 0o700);
    // the topic gives again what was not marked as taken in
    wire.phone_writes(&[("id1", "", "important")]);
    wire.until("taken in", |w| w.flow(&["show"]).contains("important"));
}

/// Killed after a message was taken in and before that was marked: it comes again, and is not taken in again.
#[test]
fn a_message_taken_in_before_a_kill_is_not_taken_in_twice() {
    let mut wire = Wire::new("killed");
    wire.phone_writes(&[("id5", "", "once")]);
    wire.start();
    wire.until("marked", |w| w.file("flow/read/ntfy.in").contains("id5"));
    wire.stop();
    // as the kill would have left it
    std::fs::write(wire.dir.join("flow/read/ntfy.in"), "id4\n").unwrap();
    wire.phone_writes(&[("id5", "", "once"), ("id6", "", "once")]);
    wire.start();
    wire.until("the next", |w| w.file("flow/read/ntfy.in").contains("id6"));
    // the same words written again are another message
    assert_eq!(wire.flow(&["show"]).matches(": once").count(), 2);
}
