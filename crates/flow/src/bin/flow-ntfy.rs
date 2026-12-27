//! flow-ntfy: one person's phone as a way into the flow and out of it, over an ntfy topic. What they write in the
//! topic is taken in under their name, as not proved to be theirs - whoever knows the topic can write there; what
//! others say in the flow is published to it, quietly unless it calls them. It is an adapter: the flow knows nothing
//! of it, and another could stand in its place.
//!
//! It reads ~/.config/flow/ntfy (mode 600; FLOW_NTFY names another), one `key=value` a line: server, topic, who (the
//! person's name in the flow) and room (where a message goes that names none). The topic is as good as a password:
//! it is given to curl on its standard input, never as an argument.
use anyhow::{bail, Context, Result};
use flow::store::Store;
use flow::written::{named_in, what};
use flow_core::{called, Entry, Kind, Message, Refused};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn main() {
    if let Err(e) = run() {
        eprintln!("flow-ntfy: {e:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let var = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
    let dir = Store::home(var("FLOW_DIR"), var("XDG_DATA_HOME"), var("HOME"))?;
    let wire = Wire {
        topic: Topic::read(var("FLOW_NTFY"), var("HOME"))?,
        store: Store::open(&dir)?,
        taking_in: Mutex::new(()),
    };
    let wire = Arc::new(wire);
    let out = wire.clone();
    // out on a thread of its own; when either stops for good, so does the program
    std::thread::spawn(move || {
        if let Err(e) = out.publish_what_is_said() {
            eprintln!("flow-ntfy: {e:#}");
        }
        std::process::exit(1);
    });
    wire.take_in()
}

/// The topic, as its file declares it.
struct Topic {
    server: String,
    topic: String,
    who: String,
    room: String,
}

impl Topic {
    fn read(given: Option<String>, home: Option<String>) -> Result<Topic> {
        let file = match given {
            Some(f) => PathBuf::from(f),
            None => PathBuf::from(home.context("HOME is not set")?).join(".config/flow/ntfy"),
        };
        let shown = file.display();
        let text = std::fs::read_to_string(&file).with_context(|| shown.to_string())?;
        if std::fs::metadata(&file)?.permissions().mode() & 0o077 != 0 {
            bail!("{shown} is readable by others: chmod 600 {shown}");
        }
        let get = |key: &str| {
            text.lines()
                .filter_map(|l| l.split_once('='))
                .find(|(k, _)| k.trim() == key)
                .map(|(_, v)| v.trim().to_string())
                .filter(|v| !v.is_empty() && !v.contains(['"', '\\']))
                .with_context(|| format!("{shown} has no usable {key}"))
        };
        Ok(Topic {
            server: get("server")?.trim_end_matches('/').to_string(),
            topic: get("topic")?,
            who: get("who")?,
            room: get("room")?,
        })
    }
}

/// How the titles of what we publish begin: by it our own messages are known when the topic gives them back.
const OURS: &str = "flow ";

/// The last message of the topic taken in, the last entry published, and the entries this wire brought in, which the
/// phone has already.
const IN: &str = "ntfy.in";
const OUT: &str = "ntfy.out";
const BROUGHT: &str = "ntfy.brought";
/// The message being taken in, and the number it will have at the least.
const TAKING: &str = "ntfy.taking";

const NEXT_LOOK: Duration = Duration::from_secs(1);
const LINE_BROKE: Duration = Duration::from_secs(5);

struct Wire {
    topic: Topic,
    store: Store,
    /// Held while a message is taken in and marked as brought, so that it is not sent back to the phone between.
    taking_in: Mutex<()>,
}

impl Wire {
    /// Takes in what is written in the topic, from where it was left, and goes on when the line breaks.
    fn take_in(&self) -> Result<()> {
        if self.store.read_up_to(IN).is_none() {
            // what was there before the first start is not for the flow
            let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
            self.store.mark_read(IN, &now.to_string())?;
        }
        loop {
            if let Err(e) = self.follow() {
                // the message it stopped at is not marked: it comes again
                eprintln!("flow-ntfy: {e:#}");
            }
            std::thread::sleep(LINE_BROKE);
        }
    }

    /// The topic's messages until the line breaks, or the flow cannot be written.
    fn follow(&self) -> Result<()> {
        let Topic { server, topic, .. } = &self.topic;
        let since = self.store.read_up_to(IN).unwrap_or_default();
        let url = format!("url = \"{server}/{topic}/json?since={since}\"\n");
        let mut line = Line(curl(&["--no-buffer", "-K", "-"], &url)?);
        let lines = BufReader::new(line.0.stdout.take().context("curl's output")?).lines();
        for text in lines.map_while(|l| l.ok()) {
            let event: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
            let field = |key: &str| event[key].as_str().unwrap_or_default();
            if field("event") != "message" {
                continue;
            }
            if !field("title").starts_with(OURS) {
                self.said_by_phone(field("id"), field("message"))?;
            }
            self.store.mark_read(IN, field("id"))?;
        }
        Ok(())
    }

    /// The entry message `id` became, when the program was stopped between taking it in and marking it so: it was noted
    /// before that it would be, at this number or a later one.
    fn taken_before_a_stop(&self, id: &str, text: &str) -> Result<Option<u64>> {
        let noted = self.store.read_up_to(TAKING).unwrap_or_default();
        let Some((_, from)) = noted.split_once(' ').filter(|(noted, _)| *noted == id) else {
            return Ok(None);
        };
        let from: u64 = from.parse().unwrap_or(u64::MAX);
        let flow = self.store.flow()?;
        let mut since = flow.entries().iter().filter(|e| e.n >= from);
        Ok(since
            .find(|e| {
                let theirs = e.by == self.topic.who && e.unproved.is_some();
                // one whose text was taken out since is it as well: it must not come back
                theirs && (e.text == text || e.redacted.is_some())
            })
            .map(|e| e.n))
    }

    /// One message of the phone's. One the flow refuses is said and left out; a flow that cannot be written stops.
    fn said_by_phone(&self, id: &str, text: &str) -> Result<()> {
        let (to, mut tags) = named_in(text);
        if tags.is_empty() {
            tags.push(self.topic.room.clone());
        }
        let message = Message {
            by: self.topic.who.clone(),
            proved: false,
            to,
            tags,
            reply_to: None,
            text: text.trim().into(),
        };
        let _held = self.taking_in.lock();
        let taken = match self.taken_before_a_stop(id, &message.text)? {
            Some(n) => Ok(n),
            None => {
                let next = self.store.flow()?.entries().len() + 1;
                self.store.mark_read(TAKING, &format!("{id} {next}"))?;
                self.store
                    .change(|flow, now| Ok(flow.say(message, now).map(|e| e.n)?))
            }
        };
        match taken {
            Ok(n) => {
                let brought = self.store.read_up_to(BROUGHT).unwrap_or_default();
                let sent: u64 = self.sent().unwrap_or(0);
                let waiting = brought.split_whitespace();
                let waiting = waiting.filter(|b| b.parse().is_ok_and(|b: u64| b > sent));
                let all: Vec<String> = waiting.map(String::from).chain([n.to_string()]).collect();
                self.store.mark_read(BROUGHT, &all.join(" "))
            }
            Err(e) if e.is::<Refused>() => {
                eprintln!("flow-ntfy: not taken in: {e:#}");
                Ok(())
            }
            Err(e) => Err(e),
        }
    }

    fn sent(&self) -> Option<u64> {
        self.store.read_up_to(OUT).and_then(|n| n.parse().ok())
    }

    /// Publishes what is said, each message once and in order, from where it was left. The flow is read again before
    /// every one, so that a text taken out meanwhile is not sent.
    fn publish_what_is_said(&self) -> Result<()> {
        if self.sent().is_none() {
            let now = self.store.flow()?.entries().len();
            self.store.mark_read(OUT, &now.to_string())?;
        }
        let mut again = LINE_BROKE;
        loop {
            let mark = self.store.mark();
            let next = {
                let _held = self.taking_in.lock();
                self.next()?
            };
            let Some((n, body)) = next else {
                while self.store.mark() == mark {
                    std::thread::sleep(NEXT_LOOK);
                }
                continue;
            };
            let done = match body {
                None => true,
                Some(body) => self.publish(n, &body)?,
            };
            if done {
                self.store.mark_read(OUT, &n.to_string())?;
                again = LINE_BROKE;
            } else {
                std::thread::sleep(again);
                again = (again * 2).min(Duration::from_secs(600));
            }
        }
    }

    /// The next entry, and what is to be published of it, if anything.
    fn next(&self) -> Result<Option<(u64, Option<String>)>> {
        let flow = self.store.flow()?;
        let sent = self.sent().context("where publishing was left")?;
        let Some(entry) = flow.entries().iter().find(|e| e.n > sent) else {
            return Ok(None);
        };
        let brought = self.store.read_up_to(BROUGHT).unwrap_or_default();
        let has_it = brought.split_whitespace().any(|b| b == entry.n.to_string());
        let silent = has_it || entry.kind != Kind::Message || entry.redacted.is_some();
        let body = (!silent).then(|| {
            let calls = called(flow.entries(), entry).contains(self.topic.who.as_str());
            self.body(entry, calls)
        });
        Ok(Some((entry.n, body)))
    }

    /// A message to the phone: it rings only when it calls them.
    fn body(&self, entry: &Entry, calls: bool) -> String {
        let doubt = match entry.unproved {
            Some(_) => " (not proved)",
            None => "",
        };
        serde_json::json!({
            "topic": self.topic.topic,
            "title": format!("{OURS}{} - {}{doubt}", entry.n, entry.by),
            "message": cut(&what(entry)),
            "priority": if calls { 3 } else { 2 },
        })
        .to_string()
    }

    /// Whether this entry is done with: published, or refused for good, which is said and must not hold up the next.
    /// A line that is down, or a server that asks to wait, is not.
    fn publish(&self, n: u64, body: &str) -> Result<bool> {
        let args = ["--max-time", "20", "-o", "/dev/null", "-w", "%{http_code}"];
        let args = [&args[..], &["-d", "@-", &self.topic.server]].concat();
        let mut line = Line(curl(&args, body)?);
        let mut code = String::new();
        if let Some(mut out) = line.0.stdout.take() {
            out.read_to_string(&mut code)?;
        }
        let ended = line.0.wait()?;
        match code.trim().parse().unwrap_or(0) {
            200..=299 if ended.success() => Ok(true),
            // malformed or too large: it will never be taken. A topic refused or a server that asks to wait may change
            code @ (400 | 413) => {
                eprintln!("flow-ntfy: entry {n} not published: the server answers {code}");
                Ok(true)
            }
            _ => Ok(false),
        }
    }
}

/// A curl that is ended when it is done with.
struct Line(Child);

impl Drop for Line {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// ntfy makes a file of a message over 4096 bytes: a longer one is cut, and says so.
fn cut(text: &str) -> String {
    const MOST: usize = 3500;
    if text.len() <= MOST {
        return text.into();
    }
    let end = (0..=MOST)
        .rev()
        .find(|i| text.is_char_boundary(*i))
        .unwrap_or(0);
    format!("{} ... (cut here; the whole is in the flow)", &text[..end])
}

/// curl with these arguments and `input` on its standard input.
fn curl(args: &[&str], input: &str) -> Result<Child> {
    let mut child = Command::new("curl")
        .args(["--silent", "--show-error"])
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .context("curl")?;
    let mut stdin = child.stdin.take().context("curl's input")?;
    stdin.write_all(input.as_bytes())?;
    Ok(child)
}
