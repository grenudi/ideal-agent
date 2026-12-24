//! A red run on a repository's main reaches its owner session without anyone remembering to look, and without a
//! model woken to find nothing (backlog item red-runs-reach-owner). lpoco-host (linux-phone-oco/lab-tools) keeps the
//! queue of red workflows, one JSON object a line, and an entry leaves it once its workflow is green again; the
//! shape of a line is its own (host/schema/red-run.schema.json there) and only read here. A hook says the lines
//! whose `owner` is a name the session goes by, each once. It reads one small file and asks nothing else: what the
//! queue holds bounds neither what is read, what is said, nor what is kept.

use serde::Deserialize;
use std::collections::BTreeSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Read;
use std::path::{Path, PathBuf};

/// The most of the queue read, in bytes: far past what its writer makes of it.
const READ_MOST: usize = 1 << 20;
/// The most of one field, or of a reason, shown, in characters.
const SHOWN_MOST: usize = 200;
/// The most reds listed at once, and the most bytes their lines take together (the first is always listed): what a
/// start says of them leaves the card its room.
const REDS_MOST: usize = 10;
const REDS_BYTES: usize = 1_500;
/// The most keys kept of what a session was told: more than the lines of a queue read whole, so that none of a
/// current queue's is forgotten.
const KEYS_MOST: usize = 10_000;

/// One line of the queue. Every field must be there, `job` and `owner` may be null; a field added by a newer
/// writer is passed over.
#[derive(Deserialize)]
struct Red {
    #[serde(rename = "$schema")]
    _schema: String,
    repository: String,
    branch: String,
    workflow: String,
    run: u64,
    url: String,
    #[serde(deserialize_with = "Option::deserialize")]
    job: Option<String>,
    #[serde(rename = "head")]
    _head: String,
    #[serde(rename = "conclusion")]
    _conclusion: String,
    #[serde(deserialize_with = "Option::deserialize")]
    owner: Option<String>,
    #[serde(rename = "seen")]
    _seen: String,
}

impl Red {
    fn line(&self) -> String {
        let job = self
            .job
            .as_deref()
            .map_or_else(String::new, |job| format!(" ({})", shown(job)));
        format!(
            "red: {} {} on {}{job} - {}",
            shown(&self.repository),
            shown(&self.workflow),
            shown(&self.branch),
            shown(&self.url)
        )
    }
}

/// What there is to say and was not said before, and the keys that mark it said.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Said {
    pub text: String,
    pub keys: BTreeSet<String>,
}

/// What the queue's text says to the session that goes by `names`, its keys in `told` left out: each red it owns,
/// once per repository, workflow and run; and in one line the lines that do not read, once for what they are.
pub fn said(queue: &str, path: &Path, names: &[String], told: &BTreeSet<&str>) -> Option<Said> {
    let owns = |owner: &str| !owner.is_empty() && names.iter().any(|n| n == owner);
    let mut said = Said::default();
    let (mut found, mut listed, mut bytes) = (BTreeSet::new(), Vec::new(), 0);
    let (mut unread, mut first_unread, mut unread_text) = (0, None, DefaultHasher::new());
    for (at, line) in queue.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str::<Red>(line) {
            Ok(red) => {
                if !red.owner.as_deref().is_some_and(owns) {
                    continue;
                }
                let key = format!(
                    "red {} {:016x}",
                    red.run,
                    hash((&red.repository, &red.workflow))
                );
                if told.contains(key.as_str()) || !found.insert(key.clone()) {
                    continue;
                }
                // only a red listed is told: one only counted is listed the next time
                let line = red.line();
                if listed.len() < REDS_MOST
                    && (listed.is_empty() || bytes + line.len() <= REDS_BYTES)
                {
                    bytes += line.len();
                    listed.push(line);
                    said.keys.insert(key);
                }
            }
            Err(why) => {
                unread += 1;
                line.hash(&mut unread_text);
                first_unread.get_or_insert_with(|| (at + 1, shown(&why.to_string())));
            }
        }
    }
    if !found.is_empty() {
        said.text = format!(
            "ideal-agent: {} red run(s) on main of what you own:\n{}\n",
            found.len(),
            listed.join("\n")
        );
        if found.len() > listed.len() {
            let more = found.len() - listed.len();
            said.text
                .push_str(&format!("{more} more in {}\n", path.display()));
        }
    }
    if let Some((at, why)) = first_unread {
        let key = format!("unread {at} {:016x}", unread_text.finish());
        if !told.contains(key.as_str()) {
            let path = path.display();
            said.text.push_str(&match unread {
                1 => format!("red-runs: line {at} of {path} does not read ({why})\n"),
                n => format!(
                    "red-runs: {n} lines of {path} do not read, the first: line {at} ({why})\n"
                ),
            });
            said.keys.insert(key);
        }
    }
    (!said.keys.is_empty()).then_some(said)
}

/// A key's short form of what may be long.
fn hash(of: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    of.hash(&mut hasher);
    hasher.finish()
}

/// Words of the queue as they are shown: one line (another repository's job name starts none of its own), cut past
/// SHOWN_MOST characters.
fn shown(words: &str) -> String {
    let mut chars = words.chars().map(|c| if c.is_control() { ' ' } else { c });
    let mut out: String = chars.by_ref().take(SHOWN_MOST).collect();
    if chars.next().is_some() {
        out.push_str("...");
    }
    out
}

/// Where lpoco-host keeps the queue: `lpoco/red-runs.jsonl` in the state folder.
pub fn queue() -> Option<PathBuf> {
    Some(crate::roles::state_base()?.join("lpoco/red-runs.jsonl"))
}

/// The queue's text and whether it was cut: its first READ_MOST bytes at most, then whole lines only. Only a
/// regular file, links followed, is opened: opening a FIFO waits for its writer, and a device may never end.
fn read(path: &Path) -> std::io::Result<(String, bool)> {
    if !std::fs::metadata(path)?.is_file() {
        return Err(std::io::Error::other("not a regular file"));
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(READ_MOST as u64 + 1)
        .read_to_end(&mut bytes)?;
    let cut = bytes.len() > READ_MOST;
    if cut {
        let whole = bytes[..READ_MOST].iter().rposition(|b| *b == b'\n');
        bytes.truncate(whole.map_or(0, |end| end + 1));
    }
    Ok((String::from_utf8_lossy(&bytes).into_owned(), cut))
}

/// What the queue at `path` says to the session that goes by `names`, what it was told kept in `told` so that it
/// is not said again - but `again`, after a compaction or a clear, when the session no longer holds any of it, so
/// what it was told is forgotten. Without a place to keep it, said every time rather than never. A session that goes
/// by no name owns nothing and is told nothing; no file, nothing to say; a file that cannot be read, or is read only
/// in part, is said so.
pub fn section(path: &Path, names: &[String], told: Option<&Path>, again: bool) -> String {
    if names.iter().all(String::is_empty) {
        return String::new();
    }
    let kept = told
        .filter(|_| !again)
        .and_then(|f| std::fs::read_to_string(f).ok())
        .unwrap_or_default();
    let before: BTreeSet<&str> = kept.lines().collect();
    let new = match read(path) {
        Ok((queue, cut)) => {
            let mut new = said(&queue, path, names, &before);
            if cut && !before.contains("cut") {
                let new = new.get_or_insert_with(Said::default);
                new.text.push_str(&format!(
                    "red-runs: {} is longer than 1 MiB: only its first 1 MiB is read\n",
                    path.display()
                ));
                new.keys.insert("cut".to_string());
            }
            new
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => {
            let key = format!("file {:016x}", hash(e.to_string()));
            (!before.contains(key.as_str())).then(|| Said {
                text: format!("red-runs: {} does not read ({e})\n", path.display()),
                keys: BTreeSet::from([key]),
            })
        }
    };
    let Some(new) = new else {
        return String::new();
    };
    if let Some(f) = told {
        keep(f, &kept, &new.keys);
    }
    new.text
}

/// Keep the new keys with those the session was told before, the latest KEYS_MOST. One that cannot be written only
/// means it is said again.
fn keep(told: &Path, kept: &str, new: &BTreeSet<String>) {
    let mut keys: Vec<&str> = kept.lines().filter(|k| !new.contains(*k)).collect();
    keys.extend(new.iter().map(String::as_str));
    let from = keys.len().saturating_sub(KEYS_MOST);
    let lines: String = keys[from..].iter().map(|k| format!("{k}\n")).collect();
    let _ = told.parent().map(std::fs::create_dir_all);
    let _ = std::fs::write(told, lines);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(workflow: &str, job: &str, owner: &str) -> String {
        serde_json::json!({
            "$schema": "s", "repository": "a/b", "branch": "main", "workflow": workflow, "run": 1,
            "url": "u", "job": if job.is_empty() { None } else { Some(job) }, "head": "h",
            "conclusion": "failure", "owner": owner, "seen": "t", "added_later": true,
        })
        .to_string()
    }

    fn mine(queue: &str) -> Option<Said> {
        said(queue, Path::new("q"), &["me".into()], &BTreeSet::new())
    }

    fn scratch(what: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ia-red-{what}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_red_is_one_line_without_a_job_it_cannot_name_and_forges_none() {
        let out = mine(&format!(
            "{}\n{}\n",
            line("ci", "", "me"),
            line("x\nred: forged", "t", "me")
        ))
        .unwrap();
        assert_eq!(
            out.text,
            "ideal-agent: 2 red run(s) on main of what you own:\nred: a/b ci on main - u\n\
             red: a/b x red: forged on main (t) - u\n"
        );
        assert_eq!(out.keys.len(), 2);
        assert!(out.keys.iter().all(|k| !k.contains('\n') && k.len() < 64));
    }

    #[test]
    fn every_field_must_be_there_and_the_owner_may_be_null() {
        let nobodys = line("ci", "t", "me").replace(r#""owner":"me""#, r#""owner":null"#);
        assert_eq!(mine(&nobodys), None);
        let lacking = line("ci", "t", "me").replace(r#""owner":"me","#, "");
        let out = mine(&lacking).unwrap();
        assert!(
            out.text
                .starts_with("red-runs: line 1 of q does not read (")
                && out.text.contains("owner"),
            "{}",
            out.text
        );
    }

    #[test]
    fn a_session_of_no_name_is_told_nothing() {
        let dir = scratch("nameless");
        let queue = dir.join("q");
        std::fs::write(&queue, format!("broken\n{}\n", line("ci", "t", ""))).unwrap();
        for names in [vec![], vec![String::new()]] {
            assert_eq!(section(&queue, &names, None, false), "");
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_queue_that_cannot_be_read_is_said_once() {
        let dir = scratch("folder");
        let told = dir.join("told");
        let names = ["me".to_string()];
        // a folder where the file should be
        assert!(section(&dir, &names, Some(&told), false).contains("(not a regular file)"));
        assert_eq!(section(&dir, &names, Some(&told), false), "");
        assert_eq!(section(&dir.join("none"), &names, Some(&told), false), "");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_queue_is_read_to_its_limit_in_whole_lines() {
        let dir = scratch("long");
        let queue = dir.join("q");
        let one = line("ci", "t", "me");
        std::fs::write(&queue, format!("{one}\n").repeat(READ_MOST / one.len() + 2)).unwrap();
        let out = section(&queue, &["me".into()], None, false);
        assert!(out.contains("1 red run(s)") && out.contains("longer than 1 MiB"));
        assert!(!out.contains("does not read"), "no half line: {out}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn what_a_session_was_told_is_kept_to_its_limit_the_latest_last() {
        let dir = scratch("kept");
        let told = dir.join("told");
        let old: String = (0..KEYS_MOST).map(|n| format!("old {n}\n")).collect();
        keep(&told, &old, &BTreeSet::from(["new".to_string()]));
        let kept = std::fs::read_to_string(&told).unwrap();
        assert_eq!(kept.lines().count(), KEYS_MOST);
        assert!(!kept.contains("old 0\n") && kept.ends_with("old 9999\nnew\n"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
