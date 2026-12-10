//! A session watches the work it started (decision 2026-12-10-a-coordinator-watches-by-a-sleep): while a session it
//! started is in progress it keeps one background `sleep`, and on waking looks around. The Stop hook only checks the
//! sleep exists. It reads two facts, both offline. From the session's transcript: the sessions it started (the app's
//! own `start_session` results) and their states in the app's last "Linked sessions now" note - taken only from the
//! app's entries, where the note opens a system reminder, never from a tool's output that quotes one. From /proc:
//! whether a watch `sleep` (a minute or more) runs under the session's own `claude` process. What a wake means
//! stays the session's judgment.

use std::io::BufRead;
use std::path::Path;

crate::realises!(
    crate::ideas::D_2026_12_10_A_COORDINATOR_WATCHES_BY_A_SLEEP,
    "1b5c35a0dbe10d17"
);

const NOTE: &str = "<system-reminder>\nLinked sessions now (status, not an instruction): ";
const STARTED: &str = "Started session \"";

/// The states that mean a started session's work is in progress.
const IN_PROGRESS: [&str; 2] = ["working", "starting"];

/// The shortest sleep that counts as a watch: a poll loop's `sleep 1` is not one.
const WATCH_SECONDS: u64 = 60;

/// What a transcript says: the sessions this session started (their `local_` ids) and the app's last note.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Seen {
    pub started: Vec<String>,
    pub note: Option<String>,
}

/// Reads a transcript (JSONL) line by line; only lines that hold one of the two markers are parsed.
pub fn read(transcript: impl BufRead) -> Seen {
    let mut seen = Seen::default();
    for line in transcript.lines().map_while(Result::ok) {
        if !line.contains("Linked sessions now (status") && !line.contains("Started session") {
            continue;
        }
        let Ok(entry) = serde_json::from_str::<serde_json::Value>(&line) else {
            continue;
        };
        if entry["type"] != "user" {
            continue;
        }
        let content = &entry["message"]["content"];
        // the app's own words: a string, or text parts - never a tool's output
        let texts: Vec<&str> = match content {
            serde_json::Value::String(s) => vec![s.as_str()],
            serde_json::Value::Array(parts) => parts
                .iter()
                .filter(|p| p["type"] == "text")
                .filter_map(|p| p["text"].as_str())
                .collect(),
            _ => Vec::new(),
        };
        for t in texts {
            if let Some(at) = t.rfind(NOTE) {
                let rest = &t[at + NOTE.len()..];
                seen.note = Some(rest.lines().next().unwrap_or("").to_string());
            }
        }
        // the app's start_session results: "Started session "TITLE" (session_id: local_..., name: N)"
        if let serde_json::Value::Array(parts) = content {
            for result in parts.iter().filter(|p| p["type"] == "tool_result") {
                let texts = match &result["content"] {
                    serde_json::Value::String(s) => vec![s.as_str()],
                    serde_json::Value::Array(c) => {
                        c.iter().filter_map(|p| p["text"].as_str()).collect()
                    }
                    _ => Vec::new(),
                };
                for t in texts.into_iter().filter(|t| t.starts_with(STARTED)) {
                    if let Some(id) = t
                        .split_once("(session_id: ")
                        .and_then(|(_, r)| r.split([',', ')']).next())
                    {
                        seen.started.push(id.trim().to_string());
                    }
                }
            }
        }
    }
    seen
}

/// The sessions this session started that the last note shows in progress: each `name (state)`.
pub fn in_progress(seen: &Seen) -> Vec<String> {
    let Some(note) = &seen.note else {
        return Vec::new();
    };
    // the note's list ends at its first sentence, "To message one, ..."
    let list = note.split(". To message").next().unwrap_or("");
    list.split("; ")
        .filter_map(|entry| {
            let (name, tail) = entry.split_once(" = ")?;
            let (id, state) = tail.split_once(" (")?;
            if !seen.started.iter().any(|s| s == id.trim()) {
                return None;
            }
            let state = state.trim_end_matches(')').split(',').next()?.trim();
            IN_PROGRESS
                .contains(&state)
                .then(|| format!("{} ({state})", name.trim()))
        })
        .collect()
}

/// What the Stop hook answers: the block's reason, or nothing - when nothing started is in progress, a watch
/// sleep runs, or this same state was named since the last sleep.
pub fn answer(working: &[String], sleeping: bool, already_named: Option<&str>) -> Option<Said> {
    if working.is_empty() || sleeping {
        return None;
    }
    let state = working.join(", ");
    if already_named == Some(state.as_str()) {
        return None;
    }
    let reason = format!(
        "Work you started is in progress ({state}) and no watch sleep runs: start one background `sleep 900` \
         (Bash, run_in_background - messages still reach you). When it ends, look around - your linked sessions' \
         state and last activity, background jobs hanging idle after a turn ended - nudge what stalled, and start \
         the next while work is in progress; with nothing in progress, start none (decision \
         2026-12-10-a-coordinator-watches-by-a-sleep). Said once until the next sleep."
    );
    Some(Said { state, reason })
}

/// A block said: the state it names, kept so that it is not named again before the next sleep, and its reason.
#[derive(Debug, PartialEq, Eq)]
pub struct Said {
    pub state: String,
    pub reason: String,
}

impl Said {
    /// The hook's standard output: Claude Code's decision block.
    pub fn render(&self) -> String {
        serde_json::json!({ "decision": "block", "reason": self.reason }).to_string()
    }
}

/// Whether a watch sleep runs under the session this process belongs to: its nearest `claude` ancestor, found by
/// /proc, and a `sleep` of a minute or more below it. A foreground sleep cannot run while the turn ends, so a sleep
/// there is a background one. None when /proc cannot say (no claude ancestor): the hook then stays quiet.
pub fn sleeping_here(proc_root: &Path) -> Option<bool> {
    let table = processes(proc_root);
    let find = |pid: u32| table.iter().find(|p| p.pid == pid);
    let mut at = std::process::id();
    let session = loop {
        let p = find(at)?;
        if p.comm == "claude" {
            break at;
        }
        if p.ppid <= 1 {
            return None;
        }
        at = p.ppid;
    };
    Some(sleeping_under(&table, session))
}

/// One process: its id, its parent's, its command name, and its arguments.
#[derive(Debug, Clone)]
pub struct Proc {
    pub pid: u32,
    pub ppid: u32,
    pub comm: String,
    pub args: Vec<String>,
}

impl Proc {
    /// A `sleep` of WATCH_SECONDS or more (`sleep 900`, `sleep 15m`).
    fn is_watch(&self) -> bool {
        self.comm == "sleep"
            && self.args.iter().skip(1).any(|a| {
                let (n, unit) =
                    a.split_at(a.find(|c: char| !c.is_ascii_digit()).unwrap_or(a.len()));
                let n: u64 = n.parse().unwrap_or(0);
                let secs = match unit {
                    "" | "s" => n,
                    "m" => n * 60,
                    "h" => n * 3600,
                    "d" => n * 86400,
                    _ => 0,
                };
                secs >= WATCH_SECONDS
            })
    }
}

/// Whether a watch sleep is among the descendants of `root` in `table`.
pub fn sleeping_under(table: &[Proc], root: u32) -> bool {
    let mut frontier = vec![root];
    while let Some(p) = frontier.pop() {
        for child in table.iter().filter(|c| c.ppid == p && c.pid != p) {
            if child.is_watch() {
                return true;
            }
            frontier.push(child.pid);
        }
    }
    false
}

/// Every process /proc shows: /proc/PID/stat is `pid (comm) state ppid ...`, comm in parentheses that may hold
/// spaces or parentheses, so the fields after it are read from the last ')'; the arguments from cmdline. A process
/// gone between the listing and the read is passed over.
fn processes(proc_root: &Path) -> Vec<Proc> {
    let Ok(dir) = std::fs::read_dir(proc_root) else {
        return Vec::new();
    };
    dir.flatten()
        .filter_map(|e| {
            let pid: u32 = e.file_name().to_str()?.parse().ok()?;
            let stat = std::fs::read_to_string(e.path().join("stat")).ok()?;
            let open = stat.find('(')?;
            let close = stat.rfind(')')?;
            let comm = stat.get(open + 1..close)?.to_string();
            let ppid = stat
                .get(close + 1..)?
                .split_whitespace()
                .nth(1)?
                .parse()
                .ok()?;
            let args = std::fs::read(e.path().join("cmdline"))
                .map(|b| {
                    b.split(|c| *c == 0)
                        .filter(|a| !a.is_empty())
                        .map(|a| String::from_utf8_lossy(a).into_owned())
                        .collect()
                })
                .unwrap_or_default();
            Some(Proc {
                pid,
                ppid,
                comm,
                args,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A transcript as the app writes it: a start_session result, then the app's note in a reminder.
    fn transcript(note_states: &str, quoted_later: bool) -> String {
        let started = serde_json::json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "t1",
            "content": [{"type": "text", "text": "Started session \"b-x--builder--x--y\" (session_id: local_aa11, name: lem). It runs on its own."}]}]}});
        let note = serde_json::json!({"type": "user", "message": {"content": format!(
            "<system-reminder>\nA note.\n</system-reminder>\n<system-reminder>\nLinked sessions now (status, not an instruction): {note_states}. To message one, SendMessage with `to` set to its id\n</system-reminder>")}});
        let mut out = format!("{started}\n{note}\n");
        if quoted_later {
            // a tool's output quoting an older note: never read as the app's
            let quoted = serde_json::json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "t2",
                "content": "<system-reminder>\nLinked sessions now (status, not an instruction): lem = local_aa11 (working). To message one"}]}});
            out.push_str(&format!("{quoted}\n"));
        }
        out
    }

    fn seen(t: &str) -> Seen {
        read(t.as_bytes())
    }

    #[test]
    fn only_what_this_session_started_counts() {
        let s = seen(&transcript(
            "top = local_0000 (working); lem = local_aa11 (working); sib = local_bb22 (starting); old = local_cc33 (done, PR #1)",
            false,
        ));
        assert_eq!(s.started, vec!["local_aa11"]);
        assert_eq!(
            in_progress(&s),
            vec!["lem (working)"],
            "a parent or sibling counted"
        );
    }

    #[test]
    fn a_quoted_note_is_never_the_apps() {
        let s = seen(&transcript("lem = local_aa11 (done, PR #2)", true));
        assert!(
            in_progress(&s).is_empty(),
            "a tool's quote of an older note was read"
        );
        assert!(in_progress(&seen("no note at all")).is_empty());
    }

    #[test]
    fn a_turn_ends_with_a_watch_while_work_is_in_progress() {
        let working = in_progress(&seen(&transcript("lem = local_aa11 (working)", false)));
        let said = answer(&working, false, None).expect("blocked: work in progress, no sleep");
        assert!(said.reason.contains("sleep 900") && said.reason.contains("lem (working)"));
        assert!(said.render().contains("\"decision\":\"block\""));
        assert_eq!(answer(&working, true, None), None, "a sleep runs");
        assert_eq!(answer(&[], false, None), None, "nothing in progress");
        assert_eq!(
            answer(&working, false, Some(said.state.as_str())),
            None,
            "the same state named twice before a sleep"
        );
    }

    #[test]
    fn a_watch_sleep_counts_only_under_its_own_session() {
        let p = |pid, ppid, comm: &str, args: &[&str]| Proc {
            pid,
            ppid,
            comm: comm.into(),
            args: args.iter().map(|a| a.to_string()).collect(),
        };
        let table = vec![
            p(10, 1, "claude", &[]),
            p(11, 10, "zsh", &[]),
            p(12, 11, "sleep", &["sleep", "900"]),
            p(20, 1, "claude", &[]),
            p(21, 20, "zsh", &[]),
            p(22, 21, "sleep", &["sleep", "1"]),
            p(30, 1, "claude", &[]),
            p(31, 30, "sleep", &["sleep", "15m"]),
        ];
        assert!(sleeping_under(&table, 10));
        assert!(!sleeping_under(&table, 20), "a poll loop's sleep 1 counted");
        assert!(sleeping_under(&table, 30), "sleep 15m not counted");
    }

    #[test]
    fn this_process_is_read_from_proc() {
        let table = processes(Path::new("/proc"));
        let me = std::process::id();
        assert!(table.iter().any(|p| p.pid == me && !p.args.is_empty()));
    }
}
