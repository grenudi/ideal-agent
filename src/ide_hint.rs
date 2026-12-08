//! The IDE named at the moment a session reaches past it (decision 2026-12-08-the-ide-at-the-moment): after a
//! tool call, the PostToolUse hook reads it as `ide_use` counts it. A text search on Rust, while the session has
//! called no IDE tool yet, gets a note saying which IDE call answers it and how to load the tools, which Claude
//! Code defers - whole the first time, one line after; a .rs file changed by shell gets one every time. The note
//! is added context, never a refusal: a text search stays right for strings and comments. The transcripts showed
//! the rule read at the start and gone by the time of the search (research ide-skipped-why).

use crate::ide_use::{self, BRIDGE};
use serde_json::Value;

crate::realises!(
    crate::ideas::D_2026_12_08_THE_IDE_AT_THE_MOMENT,
    "1f4d1b701081e009"
);
crate::realises!(
    crate::ideas::D_2026_12_08_RUST_THROUGH_THE_IDE,
    "3198e64a0687a5ba"
);

/// The IDE tools a session loads before its first Rust step, in the order the cards name them.
const TOOLS: [&str; 3] = ["references", "diagnostics", "rename_symbol"];

/// The ToolSearch query that loads the IDE tools: the cards carry it word for word (a test holds them to it).
pub fn load_query() -> String {
    let bridge: Vec<String> = TOOLS.iter().map(|t| format!("{BRIDGE}rust__{t}")).collect();
    format!("select:LSP,{}", bridge.join(","))
}

/// A text search on Rust, the first time in a session that has not called the IDE.
pub fn search_note() -> String {
    format!(
        "ideal-agent: that was a text search on Rust; the IDE answers it (decision 2026-12-08-rust-through-the-ide). \
         The tools are deferred: load them once by ToolSearch \"{}\". Then: a file's outline - LSP documentSymbol; \
         a name in the workspace - LSP workspaceSymbol, or the bridge's references; a dependency's API \
         (~/.cargo/registry, a git checkout) - LSP goToDefinition or hover at a use site in your crate (the bridge's \
         definition by name reaches only the workspace); callers - LSP incomingCalls; a file's errors - the bridge's \
         diagnostics. A text search stays right for strings, comments and non-Rust text. This note stops once the \
         session has called the IDE.",
        load_query()
    )
}

/// A text search on Rust again, the session still past the IDE.
pub fn search_again_note() -> String {
    format!(
        "ideal-agent: a text search on Rust again - ToolSearch \"{}\", then LSP documentSymbol, workspaceSymbol, or goToDefinition at a use site.",
        load_query()
    )
}

/// A .rs file changed by shell.
pub fn shell_edit_note() -> String {
    format!(
        "ideal-agent: that changed a .rs file by shell (decision 2026-12-08-rust-through-the-ide): change Rust with \
         Edit or Write, and rename with the bridge's rename_symbol - load it once by ToolSearch \"select:{BRIDGE}rust__rename_symbol\"."
    )
}

/// What the hook has seen of this session (or subagent) before this call.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Seen {
    /// It has called the IDE.
    pub ide: bool,
    /// It has had the search note whole.
    pub noted: bool,
}

/// What the hook makes of one PostToolUse event.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// The call was to the IDE: searches go without a note from now on.
    pub used_ide: bool,
    /// The search note was given whole: later ones are one line.
    pub noted: bool,
    /// The note to add to the session's context, if any.
    pub note: Option<String>,
}

/// The outcome of one PostToolUse event, given what was seen before it.
pub fn outcome(event: &Value, seen: Seen) -> Outcome {
    let c = ide_use::call(
        event["tool_name"].as_str().unwrap_or(""),
        &event["tool_input"],
    );
    let searched = c.rust_searches > 0 && !seen.ide;
    let note = match () {
        _ if c.rust_shell_edits > 0 => Some(shell_edit_note()),
        _ if searched && !seen.noted => Some(search_note()),
        _ if searched => Some(search_again_note()),
        _ => None,
    };
    Outcome {
        used_ide: c.ide > 0,
        noted: searched && !seen.noted,
        note,
    }
}

/// Whose marks these are: the session, and the subagent within it where the event names one - each its own
/// tools to load. None when an id is missing or is not plain (letters, digits, `-`, `_`), so it never names a
/// path outside the marks' folder.
pub fn key(event: &Value) -> Option<String> {
    let plain = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    };
    let session = event["session_id"].as_str().filter(|s| plain(s))?;
    match event["agent_id"].as_str() {
        None => Some(session.to_string()),
        Some(agent) if plain(agent) => Some(format!("{session}--{agent}")),
        Some(_) => None,
    }
}

/// The hook's answer on standard output: the note as added context for the model.
pub fn render(note: &str) -> String {
    serde_json::json!({
        "hookSpecificOutput": {"hookEventName": "PostToolUse", "additionalContext": note}
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn event(tool: &str, input: Value) -> Value {
        json!({"session_id": "s", "hook_event_name": "PostToolUse", "tool_name": tool, "tool_input": input})
    }

    // captured: session 356de790 (argenv EDN builder, 2026-12-08), its outline read by grep after loading rust-ide
    const CAPTURED_GREP: &str = "cd ~/.local/share/agent-worktrees/argenv/builder/argenv-edn-contract && sed -n 1,60p crates/argenv-cli/tests/cli.rs; grep -n \"fn \\|exit\" crates/argenv-resolve/src/problems.rs | head; grep -n \"check_unique\" -r crates --include=*.rs | head";

    fn grep() -> Value {
        event("Bash", json!({"command": CAPTURED_GREP}))
    }

    #[test]
    fn a_first_search_gets_the_note_whole_then_one_line() {
        let first = outcome(&grep(), Seen::default());
        assert_eq!(first.note, Some(search_note()));
        assert!(first.noted && !first.used_ide);
        let again = outcome(
            &grep(),
            Seen {
                ide: false,
                noted: true,
            },
        );
        assert_eq!(again.note, Some(search_again_note()));
        assert!(!again.noted);
    }

    #[test]
    fn after_an_ide_call_a_search_goes_without_one() {
        let seen = Seen {
            ide: true,
            noted: true,
        };
        assert_eq!(outcome(&grep(), seen), Outcome::default());
    }

    #[test]
    fn an_ide_call_is_marked_and_says_nothing() {
        // captured: this session's own call, 2026-12-08
        let lsp = json!({"operation": "documentSymbol", "filePath": "/home/mll/Projects/grenudi/ideal-agent/src/ide_use.rs", "line": 1, "character": 1});
        let o = outcome(&event("LSP", lsp), Seen::default());
        assert!(o.used_ide && o.note.is_none());
        let bridge = json!({"symbolName": "session_count"});
        let name = format!("{BRIDGE}rust__references");
        assert!(outcome(&event(&name, bridge), Seen::default()).used_ide);
    }

    #[test]
    fn a_shell_edit_of_rust_gets_its_note_even_after_the_ide() {
        let sed = json!({"command": "sed -i 's/Foo/Bar/' src/lib.rs"});
        let seen = Seen {
            ide: true,
            noted: true,
        };
        assert_eq!(
            outcome(&event("Bash", sed), seen).note,
            Some(shell_edit_note())
        );
    }

    #[test]
    fn the_grep_tool_on_rust_and_nothing_else() {
        let rust = json!({"pattern": "fn main", "type": "rust"});
        assert_eq!(
            outcome(&event("Grep", rust), Seen::default()).note,
            Some(search_note())
        );
        let md = json!({"pattern": "IDE", "glob": "*.md"});
        assert_eq!(
            outcome(&event("Grep", md), Seen::default()),
            Outcome::default()
        );
        let read = json!({"file_path": "/x/src/lib.rs"});
        assert_eq!(
            outcome(&event("Read", read), Seen::default()),
            Outcome::default()
        );
    }

    #[test]
    fn a_key_is_the_session_and_its_subagent_and_never_a_path() {
        assert_eq!(key(&json!({"session_id": "ab-12"})), Some("ab-12".into()));
        assert_eq!(
            key(&json!({"session_id": "ab", "agent_id": "a3d6"})),
            Some("ab--a3d6".into())
        );
        for bad in [
            json!({}),
            json!({"session_id": ".."}),
            json!({"session_id": "a/b"}),
            json!({"session_id": "ab", "agent_id": "../x"}),
        ] {
            assert_eq!(key(&bad), None, "{bad}");
        }
    }

    #[test]
    fn the_answer_is_post_tool_use_context() {
        let v: Value = serde_json::from_str(&render("n")).unwrap();
        assert_eq!(v["hookSpecificOutput"]["hookEventName"], "PostToolUse");
        assert_eq!(v["hookSpecificOutput"]["additionalContext"], "n");
    }

    #[test]
    fn the_cards_carry_the_load_query_word_for_word() {
        let root = env!("CARGO_MANIFEST_DIR");
        for card in ["builder", "programmer", "research-lead"] {
            let text = std::fs::read_to_string(format!("{root}/agents/{card}.md")).unwrap();
            assert!(text.contains(&load_query()), "agents/{card}.md");
        }
    }
}
