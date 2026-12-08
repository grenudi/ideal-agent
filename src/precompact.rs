//! What a compaction's summary is told to keep (backlog item precompact-keeps-task, decision
//! 2026-12-08-ways-bound-to-moments): Claude Code makes the PreCompact hook's standard output the summary's
//! instructions. The role comes back on its own after the compaction (the SessionStart hook reads what the
//! session was given), but the task does not: in 75 compactions nothing asked the summary to keep it. So the
//! summary is told the role, the brief's Name and Brief path word for word, where the work is and what is not
//! landed there, and to keep the step in hand and what is owed to whom.

use crate::roles::Named;
use crate::session_work::Place;
use std::path::Path;

crate::realises!(
    crate::ideas::D_2026_12_08_WAYS_BOUND_TO_MOMENTS,
    "6714d77c8012b2ea"
);

/// What a session was given at its start, as the start kept it.
#[derive(Debug, Clone, Copy)]
pub enum Given<'a> {
    /// A role, with its name and brief.
    Role(&'a Named),
    /// Every practice: no role was named.
    EveryPractice,
    /// Nothing was kept for this session.
    NotKept,
}

impl<'a> Given<'a> {
    /// From what roles::recall gives.
    pub fn from_recall(kept: &'a Option<Option<Named>>) -> Self {
        match kept {
            Some(Some(n)) => Given::Role(n),
            Some(None) => Given::EveryPractice,
            None => Given::NotKept,
        }
    }
}

/// The summary's instructions, from what the session was given, where its brief is whole, and the places it
/// worked in.
pub fn instructions(given: Given, brief_whole: Option<&Path>, places: &[Place]) -> String {
    let mut out = String::from(
        "Keep in the summary, word for word, what this session is and where its work stands, so that it resumes its task after the compaction:\n\n",
    );
    match given {
        Given::Role(n) => {
            out.push_str(&format!(
                "- Role: {} (ideal-agent's card for it comes again after the compaction)\n",
                n.role
            ));
            if let Some(name) = &n.name {
                out.push_str(&format!("- Name: {name} (the work is signed with it)\n"));
            }
            if let Some(brief) = &n.brief {
                out.push_str(&format!("- Brief: {brief}"));
                if let Some(f) = brief_whole.filter(|f| f.is_file()) {
                    out.push_str(&format!(" (whole, as main has it, in {})", f.display()));
                }
                out.push('\n');
            }
        }
        Given::EveryPractice => out.push_str("- No role was named: every practice holds.\n"),
        Given::NotKept => {}
    }
    for p in places {
        out.push_str(&format!("- Worked in {}\n", p.render()));
    }
    out.push_str(
        "- The task as it stands: the backlog item or request in hand, the step in progress and the next one, what was decided and why, and what was tried and failed.\n\
         - What is not landed yet and what is owed to whom: a report to the session that started this one, a message to answer, a review awaited.\n\
         - Who asked for the work and whom it reports to, by session id.\n",
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn the_summary_keeps_the_role_name_brief_and_places() {
        let named = Named {
            role: "builder".into(),
            also: vec![],
            name: Some("b--x--y".into()),
            brief: Some("/notes/b--x--y.md".into()),
        };
        let place = Place {
            top: PathBuf::from("/w/x"),
            branch: Some("feat".into()),
            uncommitted: Some(2),
            unlanded_commits: Some(1),
        };
        let out = instructions(Given::Role(&named), None, &[place]);
        for kept in [
            "Role: builder",
            "Name: b--x--y",
            "Brief: /notes/b--x--y.md",
            "/w/x (branch feat): 2 uncommitted, 1 commit",
        ] {
            assert!(out.contains(kept), "{kept} in\n{out}");
        }
    }
}
