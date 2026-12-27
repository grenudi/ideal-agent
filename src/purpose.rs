//! A session's purpose, in its own words, renewed at natural pauses (decision 2026-12-24-purpose-before-rules): the
//! file is the session's to write (roles::purpose_file); the start gives it back first after a compaction, and after
//! a landing - a natural pause - a note asks for it while it is missing, or once a day holds the queue against it. A
//! help, never a refusal.

crate::realises!(
    crate::ideas::D_2026_12_24_PURPOSE_BEFORE_RULES,
    "5672fe427ad2b907"
);

use std::time::Duration;

/// How old a purpose may be at a natural pause before it is named.
pub const STALE: Duration = Duration::from_secs(3600);

/// How often a session is asked to hold its queue against its purpose.
pub const ASKED_EVERY: Duration = Duration::from_secs(24 * 3600);

/// A purpose's opening within `max` bytes: cut at a line, or - when that would keep less than half the room (one long
/// line under a heading) - at a word, so that the words, not only the heading, come back.
pub fn opening(text: &str, max: usize) -> &str {
    let by_line = crate::hook_output::head(text, max);
    if text.len() <= max || by_line.len() * 2 >= max {
        return by_line;
    }
    let mut end = max.min(text.len());
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let cut = &text[..end];
    cut.rfind(' ').map_or(cut, |i| &cut[..i])
}

/// Whether a Bash command ran land - `land`, a path to it, or `ideal-agent land` - past the shell's keywords (`!`,
/// `if ...; then`, `do`), and not only to ask its help: a natural pause.
pub fn lands(command: &str) -> bool {
    const KEYWORDS: &[&str] = &[
        "!", "if", "then", "else", "elif", "do", "while", "until", "{", "(", "time",
    ];
    crate::shell::simple_commands(command).iter().any(|w| {
        let w = crate::shell::unwrapped(w);
        let mut words = w
            .iter()
            .skip_while(|x| KEYWORDS.contains(&x.as_str()))
            .map(String::as_str);
        let is_land = |p: &str| p == "land" || p.ends_with("/land");
        let first = words.next();
        let ran = match first {
            Some(p) if is_land(p) => true,
            Some(p) if p == "ideal-agent" || p.ends_with("/ideal-agent") => {
                words.next() == Some("land")
            }
            _ => false,
        };
        ran && !w.iter().any(|x| x == "--help" || x == "-h")
    })
}

/// The note after a natural pause: the purpose file missing (`age` None), or - once it is older than STALE, and not
/// more often than ASKED_EVERY (`asked`: how long ago it was) - the queue held against it; else none. An agent works
/// by its queue, so asking about the purpose alone showed nothing: a coordinator asked 14 times in a day had its
/// first aim ranked behind nearer work in its queue.
pub fn note(
    file: &std::path::Path,
    age: Option<Duration>,
    asked: Option<Duration>,
) -> Option<String> {
    crate::realises!(
        crate::ideas::D_2026_12_27_THE_PURPOSE_IS_HELD_AGAINST_THE_QUEUE,
        "290af6645c65c7a7"
    );
    match age {
        Some(a) if a < STALE || asked.is_some_and(|ago| ago < ASKED_EVERY) => None,
        Some(_) => Some(format!(
            "ideal-agent: a natural pause - does the first open item of your queue serve the first thing your purpose names ({})? If not, move one of the two before you take the next: the item's rank, or the purpose where your understanding has moved.",
            file.display()
        )),
        None => Some(format!(
            "ideal-agent: a natural pause - write your purpose in your own words in {}: what this work is for and for whom, what best looks like, what you have understood on the way. It is given back first after a compaction.",
            file.display()
        )),
    }
}

/// The note before a session asks the author a question (AskUserQuestion): for a session with a role other than a
/// coordinator's, and for a subagent - never for the Top (the coordinator; a lane's coordinator goes through it like
/// any lane session), nor for a session given no role (a talk he leads, where asking him is the work). It never
/// refuses: the question is the session's to ask.
pub fn ask_note(role: Option<&str>, subagent: bool) -> Option<String> {
    let led_by_him_or_coordinating = matches!(role, None | Some("coordinator"));
    if led_by_him_or_coordinating && !subagent {
        return None;
    }
    Some("ideal-agent: before this goes to the author - is it his? Find it out first, then ask the agent who knows (the owner, the lane's coordinator, the Top); only his hands, money, a post in his name, a word on direction or his word on a bound reach him, through the Top, as a finished matter.".into())
}

/// The PreToolUse answer that adds a note to the model's context and decides nothing.
pub fn pre_tool_note(note: &str) -> String {
    serde_json::json!({
        "hookSpecificOutput": {"hookEventName": "PreToolUse", "additionalContext": note}
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_to_him_is_noted_only_where_it_is_not_the_work() {
        assert!(ask_note(Some("builder"), false).is_some());
        assert!(ask_note(Some("keeper"), false).is_some());
        assert!(ask_note(None, true).is_some());
        assert!(ask_note(Some("coordinator"), false).is_none());
        assert!(ask_note(Some("lane-coordinator"), false).is_some());
        // a session given no role: a talk he leads
        assert!(ask_note(None, false).is_none());
        let v: serde_json::Value = serde_json::from_str(&pre_tool_note("n")).unwrap();
        assert_eq!(v["hookSpecificOutput"]["additionalContext"], "n");
        assert!(
            v["hookSpecificOutput"].get("permissionDecision").is_none(),
            "it decides nothing"
        );
    }

    use std::path::Path;

    #[test]
    fn a_landing_is_a_pause_and_a_fresh_purpose_says_nothing() {
        assert!(lands("land"));
        assert!(lands("cd x && land 2>&1 | tail -2"));
        assert!(lands("~/.local/bin/land --no-manual ."));
        assert!(!lands("git log --grep land"));
        assert!(!lands("echo land"));
        assert!(lands("ideal-agent land"));
        assert!(lands("if true; then land; fi"));
        assert!(lands("! land"));
        assert!(!lands("land --help"));
        assert!(!lands("git commit -m \"land it\""));
        assert!(!lands("make land-check"));
        // one long line under a heading keeps its words, not only the heading
        let long = format!("# Purpose\n{}", "word ".repeat(200));
        assert!(opening(&long, 400).len() > 300, "cut to its heading");
        assert!(opening("short", 400) == "short");
        let f = Path::new("/s/purposes/x.md");
        let old = Some(Duration::from_secs(7200));
        let day = |hours: u64| Some(Duration::from_secs(hours * 3600));
        assert!(note(f, Some(Duration::from_secs(60)), None).is_none());
        assert!(note(f, old, None).is_some_and(|n| n.contains("first open item of your queue")));
        assert!(note(f, old, day(3)).is_none());
        assert!(note(f, old, day(25)).is_some());
        assert!(note(f, None, day(3)).is_some_and(|n| n.contains("write your purpose")));
    }
}
