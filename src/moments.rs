//! The ways bound to their moments (decision 2026-12-08-ways-bound-to-moments, backlog item
//! ways-at-their-moment): each row of data/moments.json says which way is said at which event, for which act -
//! the tool, the command a Bash line runs, the path a file tool names - and whether once per session or at
//! every such act. `ideal-agent moment` reads the rows at each tool call, so a row added there reaches its
//! event without a change to the program; a row whose condition needs code names it (`built_in`: ide-hint).
//! The rows are read from the installed plugin (never the network: a tool call's hook answers at once), else
//! the copy built into the program.

use crate::{practices, shell};
use serde::Deserialize;
use serde_json::Value;
use std::path::Path;

crate::realises!(
    crate::ideas::D_2026_12_08_WAYS_BOUND_TO_MOMENTS,
    "6714d77c8012b2ea"
);

pub const BUILT_IN: &str = include_str!("../data/moments.json");

/// One way bound to its moment: a row of data/moments.json.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Moment {
    pub id: String,
    pub event: Event,
    pub tools: String,
    pub command: Option<String>,
    pub path: Option<String>,
    pub says: Option<String>,
    pub practice: Option<String>,
    pub once: Once,
    pub built_in: Option<BuiltIn>,
}

/// When a moment is said (tables.toml moments.event).
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Event {
    AfterTool,
}

/// How often (tables.toml moments.once).
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Once {
    /// Once per session, and per subagent within it.
    Session,
    /// At every such act.
    Every,
}

/// A moment whose condition is in the program (tables.toml moments.built_in).
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum BuiltIn {
    IdeHint,
}

/// The moments: the installed plugin's data/moments.json, else the built-in copy. A line that is not a row is
/// skipped, and said on standard error.
pub fn read(root: Option<&Path>) -> Vec<Moment> {
    let text = root
        .and_then(|r| std::fs::read_to_string(r.join("data/moments.json")).ok())
        .unwrap_or_else(|| BUILT_IN.to_string());
    let (rows, skipped) = parse(&text);
    for (line, why) in skipped {
        eprintln!("ideal-agent moment: data/moments.json line {line} skipped: {why}");
    }
    rows
}

/// The rows of a moments text, and the lines skipped (their number, why).
pub fn parse(text: &str) -> (Vec<Moment>, Vec<(usize, String)>) {
    let mut rows = Vec::new();
    let mut skipped = Vec::new();
    for (i, line) in text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
    {
        match serde_json::from_str::<Moment>(line) {
            Ok(m) => rows.push(m),
            Err(e) => skipped.push((i + 1, e.to_string())),
        }
    }
    (rows, skipped)
}

impl Moment {
    /// Whether a tool call's event is this moment's act: its tool among `tools` (a name ending in `*` a
    /// prefix), a simple command of its Bash line beginning with `command`, the path its file tool names
    /// holding `path` (`|`-separated alternatives, as `tools` takes: `.toml|.json`).
    pub fn is_for(&self, event: &Value) -> bool {
        let tool = event["tool_name"].as_str().unwrap_or("");
        let named = self
            .tools
            .split('|')
            .map(str::trim)
            .any(|t| match t.strip_suffix('*') {
                Some(prefix) => tool.starts_with(prefix),
                None => tool == t,
            });
        let input = &event["tool_input"];
        named
            && self
                .command
                .as_deref()
                .is_none_or(|c| runs(input["command"].as_str().unwrap_or(""), c))
            && self.path.as_deref().is_none_or(|p| {
                ["file_path", "notebook_path", "path"]
                    .iter()
                    .filter_map(|k| input[k].as_str())
                    .any(|f| p.split('|').map(str::trim).any(|alt| f.contains(alt)))
            })
    }

    /// What is said: its words, then its practice's first sentence, numbered as the start numbers it.
    pub fn said(&self, practices_text: &str) -> String {
        let practice = self.practice.as_deref().and_then(|id| {
            practices_text
                .lines()
                .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                .find(|v| v["id"] == id)
                .map(|v| {
                    let n = id.split('-').next().unwrap_or(id).trim_start_matches('0');
                    format!(
                        "(practice {n}: {})",
                        practices::first_sentence(v["practice"].as_str().unwrap_or(""))
                    )
                })
        });
        let words = [self.says.clone(), practice]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
        format!("ideal-agent ({}): {}", self.id, words.join(" "))
    }
}

/// Whether a shell line runs a simple command beginning with these words: its program (past what `unwrapped`
/// takes off - env assignments, sudo, env and their kin), then the rest past the program's own options before
/// its subcommand (`git -C DIR -c K=V commit`).
fn runs(line: &str, command: &str) -> bool {
    let want: Vec<&str> = command.split_whitespace().collect();
    let Some((program, rest)) = want.split_first() else {
        return false;
    };
    shell::simple_commands(line).iter().any(|words| {
        let words = shell::unwrapped(words);
        let Some((first, after)) = words.split_first() else {
            return false;
        };
        // the program by its name, wherever it lies (/usr/bin/git is git)
        let first = first.rsplit('/').next().unwrap_or(first);
        let mut after = after.iter().map(String::as_str).peekable();
        while let Some(w) = after.peek().copied().filter(|w| w.starts_with('-')) {
            after.next();
            if w == "-C" || w == "-c" {
                after.next();
            }
        }
        let after: Vec<&str> = after.collect();
        first == *program
            && after.len() >= rest.len()
            && after.iter().zip(rest).all(|(w, c)| w == c)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn event(tool: &str, input: Value) -> Value {
        json!({"session_id": "s", "hook_event_name": "PostToolUse", "tool_name": tool, "tool_input": input})
    }

    #[test]
    fn the_rows_in_the_base_parse_and_ide_hint_is_one() {
        let (all, skipped) = parse(BUILT_IN);
        assert!(skipped.is_empty(), "{skipped:?}");
        assert!(all.len() >= 3, "{all:?}");
        assert!(all.iter().any(|m| m.built_in == Some(BuiltIn::IdeHint)));
    }

    #[test]
    fn a_row_that_does_not_parse_is_named() {
        let (rows, skipped) = parse(
            "{\"id\":\"x\",\"event\":\"after-tool\",\"tools\":\"Bash\",\"once\":\"sometimes\"}\n",
        );
        assert!(rows.is_empty());
        assert_eq!(skipped.len(), 1);
        assert_eq!(skipped[0].0, 1);
    }

    #[test]
    fn a_moment_is_for_its_tool_command_and_path() {
        let (all, _) = parse(BUILT_IN);
        let row = |id: &str| all.iter().find(|m| m.id == id).unwrap().clone();
        let commit = row("committed-then-land");
        assert!(commit.is_for(&event(
            "Bash",
            json!({"command": "cd /w && git add -A && git commit -m x"})
        )));
        assert!(!commit.is_for(&event("Bash", json!({"command": "git log --grep commit"}))));
        for line in [
            "git -C /w/x -c user.name=a commit -q -m y",
            "GIT_EDITOR=true sudo git commit --amend",
            "/usr/bin/git --no-pager commit",
        ] {
            assert!(
                commit.is_for(&event("Bash", json!({ "command": line }))),
                "{line}"
            );
        }
        assert!(!commit.is_for(&event("Grep", json!({"pattern": "git commit"}))));
        let data = row("data-by-record");
        assert!(data.is_for(&event("Edit", json!({"file_path": "/r/data/backlog.json"}))));
        assert!(!data.is_for(&event("Edit", json!({"file_path": "/r/src/x.rs"}))));
        let ide = row("ide-hint");
        assert!(ide.is_for(&event(
            "mcp__plugin_rust-ide-one_rust__references",
            json!({})
        )));
        assert!(!ide.is_for(&event("Read", json!({}))));
    }

    #[test]
    fn a_moment_says_its_words_and_its_practice() {
        let (all, _) = parse(BUILT_IN);
        let commit = all.iter().find(|m| m.id == "committed-then-land").unwrap();
        let said = commit.said(practices::BUILT_IN);
        assert!(
            said.starts_with("ideal-agent (committed-then-land): Committed, not landed"),
            "{said}"
        );
        assert!(
            said.contains("(practice 7: Every change gets its own branch"),
            "{said}"
        );
    }
}
