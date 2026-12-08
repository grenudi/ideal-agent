//! A turn does not end with work unlanded and unsaid (backlog item guard-stop-unlanded, decision
//! 2026-12-08-ways-bound-to-moments): Claude Code's Stop hook may answer `{"decision": "block", "reason": ...}`,
//! and the session goes on with the reason as its next instruction. So when a place the session wrote in
//! holds changes not committed or commits not on origin/main, the turn is kept going once, naming them: the
//! session lands them, or says why they stay and on whom they wait. The same unlanded state is named once (a
//! session waiting on a review is not kept going at every turn), forgotten when all is landed, and never
//! named while Claude Code is already continuing from a Stop hook (`stop_hook_active`), so it cannot loop.
//! Where it wrote is read from the session's own transcript, by its Edit, Write and NotebookEdit calls: a
//! folder only visited may be another session's, and a subagent's writes, in its own transcript, are not
//! read yet.

use crate::session_work::Place;

crate::realises!(
    crate::ideas::D_2026_12_08_WAYS_BOUND_TO_MOMENTS,
    "6714d77c8012b2ea"
);

/// What the Stop hook answers: the block with its reason, or nothing.
pub fn answer(places: &[Place], already_named: Option<&str>) -> Option<Said> {
    let unlanded: Vec<String> = places
        .iter()
        .filter(|p| p.unlanded())
        .map(|p| format!("- {}", p.render()))
        .collect();
    if unlanded.is_empty() {
        return None;
    }
    let state = unlanded.join("\n");
    if already_named == Some(state.as_str()) {
        return None;
    }
    let reason = format!(
        "Before this turn ends: work is not landed in a place this session worked in.\n{state}\n\
         Land it (its own branch, then `land`), or say in your reply why it stays and on whom or what it waits; \
         a report owed to the session that started you is sent before you stop. This is said once for this state."
    );
    Some(Said { state, reason })
}

/// A block said: the state it names, kept so that it is not named again, and its reason.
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn place(uncommitted: usize, unlanded_commits: usize) -> Place {
        Place {
            top: PathBuf::from("/w/x"),
            branch: Some("feat".into()),
            uncommitted: Some(uncommitted),
            unlanded_commits: Some(unlanded_commits),
        }
    }

    #[test]
    fn unlanded_work_keeps_the_turn_going_once_per_state() {
        let said = answer(&[place(1, 0), place(0, 0)], None).expect("named");
        assert!(said.reason.contains("/w/x (branch feat): 1 uncommitted"));
        assert!(said.render().contains("\"decision\":\"block\""));
        assert_eq!(answer(&[place(1, 0)], Some(&said.state)), None);
        assert!(
            answer(&[place(2, 0)], Some(&said.state)).is_some(),
            "a new state is named"
        );
    }

    #[test]
    fn nothing_unlanded_ends_the_turn() {
        assert_eq!(answer(&[place(0, 0)], None), None);
    }
}
