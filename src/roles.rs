//! Roles: a session's role is a card in the plugin's agents/ (Claude Code's own agent definition - purpose,
//! owns, never, loads, model and effort, hand-over, reports to - and a `Practices:` line). A brief names its
//! role on a line of its own (`Role: keeper`, or `Role: ideal-agent:keeper`), optionally with `Also
//! practices: 42` for a domain's own; a session started with `claude --agent ideal-agent:keeper` carries it
//! in the hook's event. The role's card and only its practices are what the session reads at its start,
//! instead of every practice (decision 2026-11-17-roles-as-agent-cards).

use crate::{hook_output, practices};
use std::path::{Path, PathBuf};

crate::realises!(
    crate::ideas::D_2026_11_17_ROLES_AS_AGENT_CARDS,
    "03c67db4579d8a0e"
);
// the name a brief gives is read in its form ABBR--ROLE--DOMAIN--PURPOSE, and in older ones (name_in)
crate::realises!(
    crate::ideas::D_2026_12_07_ABBR_ROLE_DOMAIN_PURPOSE,
    "002ce9a32c97ee5d"
);

/// How many lines at a prompt's head may name the role, the name and the domain's practices.
const HEAD: usize = 8;

/// A role named in a prompt or an event: its name without the plugin's prefix, and the practices a domain
/// adds to it.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Named {
    pub role: String,
    pub also: Vec<String>,
    /// the name the work is signed with (`Name: surya-keeper-5`), read by scripts/agent-env as AGENT_NAME
    pub name: Option<String>,
    /// the domain's brief for this role (`Brief: ~/path/to/brief.md`), printed after the card so a start holds only
    /// the head and the path
    pub brief: Option<String>,
}

fn bare(name: &str) -> String {
    name.trim()
        .trim_start_matches("ideal-agent:")
        .trim_matches(|c: char| c == '*' || c == '`')
        .to_string()
}

fn numbers(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_ascii_digit())
        .filter(|n| !n.is_empty())
        .map(|n| format!("{:02}", n.parse::<u32>().unwrap_or(0)))
        .collect()
}

/// The role a brief names: the first line that begins `Role:` (markdown emphasis allowed), and an `Also
/// practices:` line anywhere.
/// Where the brief begins in a first prompt: past the reminders the app puts in front of it (`<system-reminder>`
/// blocks, such as the linked sessions), past a scheduled run's `<scheduled-task ...>` opening, and past the background a starting session gives (`Background (from the
/// session that started this one):` ... `Task:`). A prompt that then begins with another tag - a message from
/// another session - names no role.
pub fn brief_of(prompt: &str) -> Option<&str> {
    let mut s = prompt.trim_start();
    while let Some(rest) = s.strip_prefix("<system-reminder>") {
        s = rest.split_once("</system-reminder>")?.1.trim_start();
    }
    // a scheduled run: its prompt is wrapped in <scheduled-task ...>, with one line of the harness's own first
    if s.starts_with("<scheduled-task") {
        s = s.split_once('\n')?.1.trim_start();
    }
    if s.starts_with('<') {
        return None;
    }
    if s.starts_with("Background (from the session that started this one):") {
        s = s.split_once("\nTask:\n")?.1.trim_start();
    }
    Some(s)
}

/// Only the head of a prompt is read - a brief names its role in its first lines - and never a message another
/// session sent, which arrives wrapped in a tag and may quote a role as an example.
pub fn named_in(prompt: &str) -> Option<Named> {
    let prompt = brief_of(prompt)?;
    let head: String = prompt.lines().take(HEAD).collect::<Vec<_>>().join("\n");
    let prompt = head.as_str();
    let clean = |l: &str| {
        l.trim()
            .trim_start_matches(['*', '#', '>', '-', ' '])
            .to_string()
    };
    let mut role = None;
    let mut also = Vec::new();
    for line in prompt.lines().map(clean) {
        if role.is_none() {
            if let Some(r) = line
                .strip_prefix("Role:")
                .or_else(|| line.strip_prefix("Role**:"))
            {
                let r = bare(
                    r.trim_start_matches(['*', ' '])
                        .split_whitespace()
                        .next()
                        .unwrap_or(""),
                );
                if !r.is_empty() && r.chars().all(|c| c.is_ascii_lowercase() || c == '-') {
                    role = Some(r);
                }
            }
        }
        if let Some(a) = line.strip_prefix("Also practices:") {
            also.extend(numbers(a));
        }
    }
    role.map(|role| Named {
        role,
        also,
        name: name_in(prompt),
        brief: brief_in(prompt),
    })
}

/// The name a prompt gives the session to sign its work with: a line `Name: NAME` (lowercase, digits, dashes).
pub fn name_in(prompt: &str) -> Option<String> {
    prompt.lines().take(HEAD).find_map(|l| {
        let n = l
            .trim()
            .trim_start_matches(['*', '-', ' '])
            .strip_prefix("Name:")?;
        let n = n
            .trim()
            .trim_matches(|c: char| c == '*' || c == '`' || c == ' ');
        (!n.is_empty()
            && n.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'))
        .then(|| n.to_string())
    })
}

/// The brief a prompt's head names: a line `Brief: PATH` (a path, `~` for home).
pub fn brief_in(prompt: &str) -> Option<String> {
    prompt.lines().take(HEAD).find_map(|l| {
        let p = l
            .trim()
            .trim_start_matches(['*', '-', ' '])
            .strip_prefix("Brief:")?;
        let p = p
            .trim()
            .trim_matches(|c: char| c == '`' || c == '*' || c == ' ');
        (!p.is_empty() && !p.contains(char::is_whitespace)).then(|| p.to_string())
    })
}

/// A brief as its repository's main has it - fetched, then read from origin/main - so that a shared clone left on
/// a branch or an old commit never gives a stale brief; else the file on disk, said so (no clone, no network,
/// or a brief not on main yet). The second value says where it came from, naming main's commit.
fn read_brief(path: &Path) -> Option<(String, String)> {
    use std::process::Command;
    let dir = path.parent()?;
    let git = |args: &[&str]| {
        Command::new("timeout")
            .arg("8")
            .arg("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
    };
    if let Some(top) = git(&["rev-parse", "--show-toplevel"]) {
        let top = PathBuf::from(top.trim());
        if let Ok(rel) = path
            .canonicalize()
            .unwrap_or_else(|_| path.to_path_buf())
            .strip_prefix(&top)
        {
            let _ = git(&["fetch", "-q", "origin", "main"]);
            if let Some(t) = git(&["show", &format!("origin/main:{}", rel.display())]) {
                let commit = git(&["rev-parse", "--short", "origin/main"]).unwrap_or_default();
                return Some((
                    t,
                    format!("from its repository's main at {}", commit.trim()),
                ));
            }
        }
    }
    std::fs::read_to_string(path).ok().map(|t| {
        (
            t,
            "from the file on disk - not on its repository's main".to_string(),
        )
    })
}

/// The most of a brief's first paragraph a start says.
pub const FIRST_PARAGRAPH_MOST: usize = 1_500;

/// A brief's first paragraph - its title and its head (`Role:`, `Name:`, `Also`, `Brief:` lines) passed over - at
/// most about 1,500 characters, cut at a line.
pub fn first_paragraph(text: &str) -> String {
    first_paragraph_within(text, FIRST_PARAGRAPH_MOST)
}

/// A brief's first paragraph within `most` bytes, cut at a line.
pub fn first_paragraph_within(text: &str, most: usize) -> String {
    let head = |l: &str| {
        ["Role:", "Name:", "Also", "Brief:"]
            .iter()
            .any(|k| l.starts_with(k))
    };
    let mut out = String::new();
    for para in text.split("\n\n").map(str::trim) {
        if para.is_empty() || para.lines().all(|l| l.starts_with('#') || head(l)) {
            continue;
        }
        for line in para.lines().filter(|l| !l.starts_with('#')) {
            if out.len() + line.len() > most {
                // a first line longer than the room: its head, not nothing
                if out.is_empty() {
                    out.push_str(crate::hook_output::head(line, most.saturating_sub(1)));
                    out.push('\n');
                }
                break;
            }
            out.push_str(line);
            out.push('\n');
        }
        break;
    }
    out
}

/// Where a session's brief is written whole, so that a start's output stays under the app's hook-output cap
/// (10,000 characters; past it only a preview arrives) and the brief still arrives as main has it.
pub fn brief_file(session: &str) -> Option<PathBuf> {
    state_dir()
        .filter(|_| safe(session))
        .map(|d| d.join(format!("{session}.brief.md")))
}

/// The brief section of a start: the brief written whole to the session's file, a pointer to it and its first
/// paragraph printed, within `most` bytes; without a session to name the file by, the brief inline.
fn brief_section(root: Option<&Path>, into: Option<PathBuf>, p: &str, most: usize) -> String {
    let Some((t, from)) = read_brief(&expand(p)) else {
        return format!("\n## Your brief ({p})\n\nIt could not be read: tell whoever started you, and work from the card alone.\n");
    };
    let retired = root.map(|r| retired_named(r, &t)).unwrap_or_default();
    let retired = hook_output::head(&retired, RETIRED_MOST);
    let written = into.filter(|f| {
        f.parent()
            .is_some_and(|d| std::fs::create_dir_all(d).is_ok())
            && std::fs::write(f, format!("<!-- {p}, {from} -->\n\n{}\n", t.trim())).is_ok()
    });
    match written {
        Some(f) => format!(
            "\n## Your brief ({p}, {from})\n\nWhole in {} - its first paragraph below; the rest from that file when a step needs \
             it, never from the copy at {p}, which may be behind main:\n\n{}{retired}",
            f.display(),
            first_paragraph_within(&t, most)
        ),
        None if t.trim().len() <= BRIEF_INLINE_MOST.min(most) => {
            format!("\n## Your brief ({p}, {from})\n\n{}\n{retired}", t.trim())
        }
        // no file to keep it whole in, and too long to say whole: its first paragraph, the rest at its path
        None => format!(
            "\n## Your brief ({p}, {from})\n\nIts first paragraph below; the rest from {p} when a step needs it:\n\n{}{retired}",
            first_paragraph_within(&t, most)
        ),
    }
}

/// The most of a brief said inline, when there is no session file to keep it whole in.
const BRIEF_INLINE_MOST: usize = 3_000;
/// The most the retired routes a brief names take of a start.
const RETIRED_MOST: usize = 1_000;

crate::realises!(
    crate::ideas::D_2026_11_18_INSTRUCTIONS_NAME_INTENTS,
    "092203be7e394fe8"
);
/// The retired routes a text still names - each with what does its work now - as a section to print after it,
/// so a start sees the replacement where it would have followed the old route (decision
/// 2026-11-18-instructions-name-intents). A line that says the route is retired or forbids it is not counted.
pub fn retired_named(root: &Path, text: &str) -> String {
    let Ok(routes) = std::fs::read_to_string(root.join("data/routes.json")) else {
        return String::new();
    };
    let quiet = ["retired", "never", "nothing of", "no longer"];
    let forbids = |low: &str| {
        quiet.iter().any(|q| low.contains(q))
            || low
                .split(|c: char| !c.is_alphanumeric())
                .any(|w| w == "no" || w == "not")
    };
    let mut out = String::new();
    for r in routes
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
    {
        let (Some(id), Some(instead)) = (r["id"].as_str(), r["instead"].as_str()) else {
            continue;
        };
        let named = text.lines().any(|l| {
            let low = l.to_lowercase();
            l.split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_'))
                .any(|w| w == id)
                && !forbids(&low)
        });
        if named {
            out.push_str(&format!("- `{id}` is retired - instead: {instead}\n"));
        }
    }
    if out.is_empty() {
        out
    } else {
        format!("\n## Retired routes your brief still names (follow the instead; tell its owner)\n\n{out}")
    }
}

fn expand(path: &str) -> PathBuf {
    match path.strip_prefix("~/") {
        Some(rest) => std::env::var_os("HOME")
            .map_or_else(|| PathBuf::from(path), |h| PathBuf::from(h).join(rest)),
        None => PathBuf::from(path),
    }
}

/// A role card: its body (the frontmatter left to Claude Code) and the practice numbers it carries.
pub struct Card {
    pub body: String,
    pub practices: Vec<String>,
}

pub fn card_path(root: &Path, role: &str) -> PathBuf {
    root.join("agents").join(format!("{role}.md"))
}

pub fn parse_card(text: &str) -> Card {
    let body = match text
        .strip_prefix("---\n")
        .and_then(|t| t.find("\n---\n").map(|i| &t[i + 5..]))
    {
        Some(b) => b,
        None => text,
    };
    let mut kept = Vec::new();
    let mut practices = Vec::new();
    for line in body.lines() {
        // the core's markers are for the adapter, not the reader
        if line.starts_with("<!-- core") || line.starts_with("<!-- /core") {
            continue;
        }
        match line.strip_prefix("Practices:") {
            Some(p) => practices.extend(numbers(p)),
            None => kept.push(line),
        }
    }
    Card {
        body: kept.join("\n").trim().to_string(),
        practices,
    }
}

/// What a session reads when its role is known: the card, then only its practices (the card's and the
/// domain's), each its first sentence; or, without a card of that name, every practice and a word why.
/// A role's start: `before` first (the session's purpose, in its own words), then the card, the brief and the
/// practices, all within the hook's budget - what gives way is the practices, then the brief's paragraph, never
/// `before` or the brief's pointer. `after` follows the practices, its room kept: nothing in it pushes the card out.
pub fn render(
    root: Option<&Path>,
    session: &str,
    named: &Named,
    text: &str,
    source: &str,
    before: &str,
    after: &str,
) -> String {
    let card = root
        .map(|r| card_path(r, &named.role))
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| parse_card(&t));
    let Some(card) = card else {
        return format!(
            "No role card '{}' in ideal-agent's agents/ - every practice instead.\n\n## The practices (ideal-agent)\n\n{}{after}",
            named.role,
            practices::render_short(text, source, None)
        );
    };
    let mut keep = card.practices.clone();
    keep.extend(named.also.iter().cloned());
    // the brief's first paragraph takes what the card leaves, keeping room for the practices and the pointers;
    // the whole brief is in its file either way
    let left = hook_output::BUDGET.saturating_sub(
        before.len()
            + card.body.len()
            + after.len()
            + CLOSING.len()
            + PRACTICES_LEAST
            + BRIEF_POINTERS,
    );
    let most = left.clamp(BRIEF_LEAST, FIRST_PARAGRAPH_MOST);
    // the card and the brief come first; the practices come last and take the room left under the cut, with
    // some kept for the line a start adds after them - so that what gives way is practices, one command away,
    // never the brief's pointer to its whole
    let head_with = |most: usize| {
        let brief = named.brief.as_deref().map_or_else(String::new, |p| {
            brief_section(root, brief_file(session), p, most)
        });
        format!(
            "{before}## Your role: {} (ideal-agent)\n\n{}\n{brief}\n## The practices of this role (ideal-agent)\n\n",
            named.role, card.body
        )
    };
    let mut head = head_with(most);
    // what the estimate left out (retired routes the brief names, long paths) is taken from the paragraph
    let tail = after.len() + CLOSING.len();
    let over = (head.len() + tail + practices::LEAST).saturating_sub(hook_output::BUDGET);
    if over > 0 && named.brief.is_some() {
        head = head_with(most.saturating_sub(over));
    }
    let room = hook_output::BUDGET.saturating_sub(head.len() + tail);
    format!(
        "{head}{}{after}",
        practices::render_within(text, source, Some(&keep), room)
    )
}

/// The room kept for a role's practices, shortened, when the brief's first paragraph is sized.
const PRACTICES_LEAST: usize = 1_400;
/// The brief section's heading and pointer to its whole, its paths included.
const BRIEF_POINTERS: usize = 700;
/// The least of a brief's first paragraph said, however long the card.
const BRIEF_LEAST: usize = 300;

/// The line a session start ends with; its room is kept below the budget wherever a role is rendered.
pub const CLOSING: &str = "\nThe ideal agent's hooks refuse git push to main and python/pip, and bring a clean shared clone to its origin/main before a read there, refusing one they cannot (ideal-agent guard); its skills say how to start, land, record and change shared hardware.\n";

/// Where a hook's whole output for a session is written when it would pass the cut: one file per hook, so that
/// one never overwrites another's.
pub fn whole_file(session: &str, hook: &str) -> Option<PathBuf> {
    session_file(session, &format!("{hook}.md"))
}

/// A file of one session's beside its state: SESSION.SUFFIX.
pub fn session_file(session: &str, suffix: &str) -> Option<PathBuf> {
    state_dir()
        .filter(|_| safe(session))
        .map(|d| d.join(format!("{session}.{suffix}")))
}

crate::realises!(
    crate::ideas::D_2026_12_24_PURPOSE_BEFORE_RULES,
    "5672fe427ad2b907"
);
/// Where a session keeps its purpose in its own words: by the name it signs with, so that a renewal under that name
/// finds it, else by the session (decision 2026-12-24-purpose-before-rules).
pub fn purpose_file(session: &str, name: Option<&str>) -> Option<PathBuf> {
    let key = name.filter(|n| safe(n)).unwrap_or(session);
    (safe(key))
        .then(|| state_home().map(|h| h.join("purposes").join(format!("{key}.md"))))
        .flatten()
}

/// How much of a purpose a start gives back; the rest is in its file.
const PURPOSE_MOST: usize = 1500;

/// What a start says of the session's purpose: its own words first, when it has written them; else where to write
/// them. A help, not a form.
pub fn purpose_section(session: &str, name: Option<&str>) -> String {
    let Some(f) = purpose_file(session, name) else {
        return String::new();
    };
    match std::fs::read_to_string(&f)
        .ok()
        .filter(|t| !t.trim().is_empty())
    {
        Some(t) => {
            let head = crate::purpose::opening(t.trim(), PURPOSE_MOST);
            let more = if head.len() < t.trim().len() {
                format!("\n\n(the rest in {})", f.display())
            } else {
                String::new()
            };
            format!(
                "## Your purpose, in your own words ({})\n\n{head}{more}\n\n",
                f.display()
            )
        }
        None => format!(
            "Your purpose, in your own words: {} (given back first).\n\n",
            f.display()
        ),
    }
}

/// The user's state folder: ~/.local/state (XDG_STATE_HOME when given).
pub fn state_base() -> Option<PathBuf> {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))
}

/// The start's state home: ~/.local/state/ideal-agent (XDG_STATE_HOME when given).
pub fn state_home() -> Option<PathBuf> {
    Some(state_base()?.join("ideal-agent"))
}

/// Where the role a session read is kept, so that a resume or a compaction reads the same again.
pub fn state_dir() -> Option<PathBuf> {
    Some(state_home()?.join("sessions"))
}

fn safe(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// What a session was given: `Some(Some(named))` a role, `Some(None)` every practice, `None` nothing yet.
/// The state is one line per key - `role R` (or `role -`), `also N...`, `name N`, `signs S` - so that
/// scripts/agent-env reads the name, or else what the title signs, with sed.
/// The Name and Brief a session's state keeps, whatever its role - a session given every practice (no role, or a
/// Role line naming no card) still signs with its name and keeps its brief.
pub fn kept_name_and_brief(session: &str) -> (Option<String>, Option<String>) {
    let t = state_dir()
        .filter(|_| safe(session))
        .and_then(|d| std::fs::read_to_string(d.join(session)).ok())
        .unwrap_or_default();
    let value = |key: &str| {
        t.lines()
            .find_map(|l| l.strip_prefix(key).map(|v| v.trim().to_string()))
            .filter(|v| !v.is_empty())
    };
    (value("name "), value("brief "))
}

pub fn recall(session: &str) -> Option<Option<Named>> {
    if !safe(session) {
        return None;
    }
    let t = std::fs::read_to_string(state_dir()?.join(session)).ok()?;
    // only a state written under the first-prompt rule is trusted: one from before it may hold a role read off a
    // later message (0.3.0 and 0.3.1 read any prompt)
    if !t.lines().any(|l| l == KEPT) {
        return None;
    }
    let value = |key: &str| {
        t.lines()
            .find_map(|l| l.strip_prefix(key).map(|v| v.trim().to_string()))
    };
    let role = value("role ")?;
    if role == "?" {
        return None;
    }
    let role = Some(role).filter(|r| r != "-" && !r.is_empty());
    Some(role.map(|role| {
        Named {
            role,
            also: value("also ")
                .map(|a| a.split_whitespace().map(String::from).collect())
                .unwrap_or_default(),
            name: value("name ").filter(|n| !n.is_empty()),
            brief: value("brief ").filter(|b| !b.is_empty()),
        }
    }))
}

/// A session that started now waits for its first prompt to name its role: only that prompt is read for one, so
/// that neither a later message nor a session started before roles is given a role in mid-run.
/// The line that marks a state as written under the first-prompt rule (0.3.2 on).
pub const KEPT: &str = "kept first-prompt";

pub fn await_first(session: &str) {
    if let Some(dir) = state_dir().filter(|_| safe(session)) {
        let _ = std::fs::create_dir_all(&dir)
            .and_then(|_| std::fs::write(dir.join(session), format!("role ?\n{KEPT}\n")));
    }
}

pub fn awaiting(session: &str) -> bool {
    state_dir()
        .filter(|_| safe(session))
        .and_then(|d| std::fs::read_to_string(d.join(session)).ok())
        .is_some_and(|t| t.lines().any(|l| l == "role ?"))
}

pub fn remember(session: &str, named: Option<&Named>) {
    let Some(dir) = state_dir().filter(|_| safe(session)) else {
        return;
    };
    let mut text = match named {
        Some(n) => {
            let mut t = format!("role {}\nalso {}\n{KEPT}\n", n.role, n.also.join(" "));
            if let Some(name) = &n.name {
                t.push_str(&format!("name {name}\n"));
            }
            if let Some(brief) = &n.brief {
                t.push_str(&format!("brief {brief}\n"));
            }
            t
        }
        None => format!("role -\n{KEPT}\n"),
    };
    let file = dir.join(session);
    // what its title signs outlives a state written anew, unless a Name now signs
    if named.is_none_or(|n| n.name.is_none()) {
        let before = std::fs::read_to_string(&file).unwrap_or_default();
        if let Some(line) = before.lines().find(|l| l.starts_with("signs ")) {
            text.push_str(line);
            text.push('\n');
        }
    }
    let _ = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(file, text));
}

/// What a session titled ABBR--ROLE--DOMAIN--PURPOSE signs its work with when no Name was given it: an owner
/// DOMAIN-ROLE (`ideal-agent-builder`), the form an AGENTS.md names its owner by; any other its purpose too, so that
/// it is never counted as the owner. None for a title of another form.
pub fn signer(title: &str) -> Option<String> {
    crate::realises!(
        crate::ideas::D_2026_11_18_A_RUN_SIGNS_AS_ROLE_AND_RUN,
        "0caadd5525e47f77"
    );
    if !crate::guard::agreed_title(title) {
        return None;
    }
    let mut parts = title.split("--").skip(1);
    let (role, domain, purpose) = (parts.next()?, parts.next()?, parts.next()?);
    Some(match purpose {
        "owner" => format!("{domain}-{role}"),
        _ => format!("{domain}-{role}-{purpose}"),
    })
}

/// Keeps what the session signs with by its title, on a line of its own (`signs S`): never as its Name, which its
/// purpose is found by. A Name given is left alone, and so is a session that has not had its first prompt; a title
/// changed later is followed.
pub fn sign_by(session: &str, title: Option<&str>) {
    let (Some(signer), Some(dir)) = (
        title.and_then(signer),
        state_dir().filter(|_| safe(session)),
    ) else {
        return;
    };
    let file = dir.join(session);
    let Ok(kept) = std::fs::read_to_string(&file) else {
        return;
    };
    // judged on the one copy that is written back
    let has = |key: &str| kept.lines().any(|l| l.starts_with(key));
    if kept.lines().any(|l| l == "role ?") || has("name ") {
        return;
    }
    let line = format!("signs {signer}");
    if kept.lines().any(|l| l == line) {
        return;
    }
    let mut text: String = kept
        .lines()
        .filter(|l| !l.starts_with("signs "))
        .flat_map(|l| [l, "\n"])
        .collect();
    text.push_str(&line);
    text.push('\n');
    let _ = std::fs::write(file, text);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_brief_names_its_role_on_a_line_of_its_own() {
        let n = named_in(
            "# Keeper of surya\n\nRole: ideal-agent:keeper\nAlso practices: 42, 10\nThe rest.",
        )
        .expect("named");
        assert_eq!(n.role, "keeper");
        assert_eq!(n.also, vec!["42", "10"]);
        assert_eq!(
            named_in("**Role:** `coordinator`")
                .map(|n| n.role)
                .as_deref(),
            Some("coordinator")
        );
        assert_eq!(
            named_in("- Role: patrol").map(|n| n.role).as_deref(),
            Some("patrol")
        );
        assert!(named_in("The role: of this session is to keep").is_none());
        assert!(
            named_in("Role: Keeper of all things").is_none(),
            "a name, not prose"
        );
    }

    #[test]
    fn a_prompt_names_who_signs() {
        let p = "Role: keeper (ideal-agent)\nName: surya-keeper-6\n";
        assert_eq!(
            named_in(p).and_then(|n| n.name).as_deref(),
            Some("surya-keeper-6")
        );
        assert_eq!(
            name_in("**Name:** `walleye-lane`").as_deref(),
            Some("walleye-lane")
        );
        // a name of the older form ROLE--PURPOSE is still read (ABBR--ROLE--DOMAIN--PURPOSE now, decision
        // 2026-12-07-abbr-role-domain-purpose)
        assert_eq!(
            name_in("Name: lane-coordinator--walleye").as_deref(),
            Some("lane-coordinator--walleye")
        );
        assert!(name_in("Name: Some Prose here").is_none());
        assert!(name_in("no name").is_none());
    }

    #[test]
    fn a_role_is_read_only_at_the_head_and_never_from_a_message() {
        let msg = "<cross-session-message from=\"x\">\nRole: keeper (ideal-agent)\n</cross-session-message>";
        assert!(named_in(msg).is_none(), "a message may quote a role");
        let deep = format!("{}Role: keeper", "line\n".repeat(HEAD));
        assert!(named_in(&deep).is_none(), "only the head names it");
        assert!(name_in(&format!("{}Name: x", "line\n".repeat(HEAD))).is_none());
    }

    #[test]
    fn a_started_session_names_its_role_past_the_apps_reminders_and_the_background() {
        let p = "<system-reminder>\nLinked sessions now: x = local_1 (idle).\n</system-reminder>\n\nBackground (from the session that started this one):\nYou are surya's keeper.\n\nRole: patrol in the background is not the brief.\n\nTask:\nRole: keeper (ideal-agent)\nName: surya-keeper-8\nAlso practices: 42\n\nThe work.";
        let n = named_in(p).expect("named past the reminder and the background");
        assert_eq!(
            (n.role.as_str(), n.name.as_deref(), n.also.clone()),
            ("keeper", Some("surya-keeper-8"), vec!["42".to_string()])
        );
        let msg = "<system-reminder>\nx\n</system-reminder>\n<cross-session-message from=\"y\">\nRole: keeper\n</cross-session-message>";
        assert!(
            named_in(msg).is_none(),
            "a message behind a reminder names none"
        );
        assert!(named_in("<system-reminder>\nunclosed\nRole: keeper").is_none());
    }

    #[test]
    fn a_scheduled_run_names_its_role_past_the_task_wrapper() {
        let p = "<scheduled-task name=\"surya-keeper\" file=\"/x/SKILL.md\">\nThis is an automated run of a scheduled task. The user is not present.\n\nRole: keeper (ideal-agent)\nName: surya-keeper\nAlso practices: 42\n\nThe work.\n</scheduled-task>";
        let n = named_in(p).expect("named past the wrapper");
        assert_eq!(
            (n.role.as_str(), n.name.as_deref()),
            ("keeper", Some("surya-keeper"))
        );
    }

    #[test]
    fn a_state_from_before_the_first_prompt_rule_is_not_trusted() {
        let dir = std::env::temp_dir().join(format!("ia-state-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("ideal-agent/sessions")).unwrap();
        std::fs::write(
            dir.join("ideal-agent/sessions/old"),
            "role keeper\nalso 42\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("ideal-agent/sessions/new"),
            format!("role keeper\nalso 42\n{KEPT}\n"),
        )
        .unwrap();
        let read = |s: &str| {
            let t = std::fs::read_to_string(dir.join("ideal-agent/sessions").join(s)).unwrap();
            t.lines().any(|l| l == KEPT)
        };
        assert!(!read("old"), "0.3.1's state carries no mark");
        assert!(read("new"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_brief_named_in_the_head_is_read_after_the_card() {
        let dir = std::env::temp_dir().join(format!("ia-brief-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("patrol.md");
        std::fs::write(&f, "# The patrol of linux-phone\nMeasure the lanes.\n").unwrap();
        let p = format!(
            "Role: patrol (ideal-agent)\nName: linux-phone-patrol\nBrief: {}\n",
            f.display()
        );
        let n = named_in(&p).expect("named");
        assert_eq!(n.brief.as_deref(), Some(f.to_str().unwrap()));
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let r = render(Some(root), "", &n, practices::BUILT_IN, "t", "", "");
        assert!(r.contains("## Your brief") && r.contains("Measure the lanes."));
        let missing = Named {
            brief: Some("/no/such/brief.md".into()),
            ..n
        };
        assert!(
            render(Some(root), "", &missing, practices::BUILT_IN, "t", "", "")
                .contains("could not be read")
        );
        // a long brief: written whole to the session's file, the start short and pointing to it
        let long = format!(
            "# A long brief\nThe first paragraph.\n\n{}",
            "More of the brief.\n".repeat(1100)
        );
        std::fs::write(&f, &long).unwrap();
        let into = dir.join("s.brief.md");
        let r = brief_section(
            Some(root),
            Some(into.clone()),
            f.to_str().unwrap(),
            FIRST_PARAGRAPH_MOST,
        );
        assert!(long.len() > 20_000 && r.len() < 2_000, "{}", r.len());
        assert!(
            r.contains(into.to_str().unwrap())
                && r.contains("The first paragraph.")
                && !r.contains("More of")
        );
        let kept = std::fs::read_to_string(&into).unwrap();
        assert!(kept.contains(long.trim()) && kept.starts_with("<!-- "));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_roles_that_meet_incidents_ask_the_class_question() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let skill =
            std::fs::read_to_string(root.join("skills/look-around-first/SKILL.md")).unwrap();
        assert!(
            skill.contains("## After a fix - the class question"),
            "the method has its section"
        );
        for c in ["keeper", "lane-coordinator", "orchestrator", "patrol"] {
            let card = std::fs::read_to_string(card_path(root, c)).unwrap();
            assert!(
                card.contains("\"After a fix\""),
                "{c} names the class question"
            );
        }
    }

    #[test]
    fn a_brief_naming_a_retired_route_is_warned_at_the_start() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let w = retired_named(
            root,
            "Run the tty reader through oco-work.\nNothing of ocoeco here.\n",
        );
        assert!(w.contains("`oco-work` is retired - instead:"), "{w}");
        assert!(
            !w.contains("`ocoeco`"),
            "a line that forbids it is not counted"
        );
        assert!(retired_named(root, "Use land.\n").is_empty());
    }

    #[test]
    fn no_card_or_skill_names_a_retired_route() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let out = std::process::Command::new(root.join("scripts/route-check"))
            .arg(root.join("agents"))
            .arg(root.join("skills"))
            .output()
            .expect("route-check runs");
        assert!(
            out.status.success(),
            "a card or skill names a retired route:\n{}",
            String::from_utf8_lossy(&out.stdout)
        );
    }

    /// What agent-env signs with - "AGENT_NAME GIT_AUTHOR_EMAIL" - for a session whose kept state is `state`.
    fn signs_as(what: &str, state: &str) -> String {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let home = std::env::temp_dir().join(format!("ia-env-{what}-{}", std::process::id()));
        let sessions = home.join(".local/state/ideal-agent/sessions");
        std::fs::create_dir_all(&sessions).unwrap();
        std::fs::write(
            home.join(".gitconfig"),
            "[user]\n\temail = owner@example.org\n",
        )
        .unwrap();
        let id = "3f9a2c11-0000-4000-8000-000000000000";
        std::fs::write(sessions.join(id), state).unwrap();
        let out = std::process::Command::new("sh")
            .arg("-c")
            .arg(format!(
                ". {}/scripts/agent-env; echo \"$AGENT_NAME $GIT_AUTHOR_EMAIL\"",
                root.display()
            ))
            .env_clear()
            .env("HOME", &home)
            .env("PATH", "/usr/bin:/bin")
            .env("CLAUDE_CODE_SESSION_ID", id)
            .output()
            .unwrap();
        let _ = std::fs::remove_dir_all(home);
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    #[test]
    fn a_run_signs_as_its_role_and_run_with_the_owners_mailbox() {
        assert_eq!(
            signs_as(
                "named",
                &format!("role keeper\nname surya-keeper\n{KEPT}\n")
            ),
            "surya-keeper.3f9a2c owner+surya-keeper.3f9a2c@example.org"
        );
    }

    #[test]
    fn a_run_without_a_role_signs_as_agent_and_run() {
        // what remember keeps for a session given no role (`role -`), as this builder's state read on 2026-12-02
        assert_eq!(
            signs_as("no-role", &format!("role -\n{KEPT}\n")),
            "agent.3f9a2c owner+agent.3f9a2c@example.org"
        );
    }

    #[test]
    fn who_lands_reads_landed_by_then_co_authors() {
        use std::process::Command;
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo = std::env::temp_dir().join(format!("ia-who-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&repo);
        std::fs::create_dir_all(&repo).unwrap();
        let git = |args: &[&str]| {
            let ok = Command::new("git")
                .arg("-C")
                .arg(&repo)
                .args(args)
                .env("GIT_AUTHOR_NAME", "owner")
                .env("GIT_AUTHOR_EMAIL", "o@x")
                .env("GIT_COMMITTER_NAME", "owner")
                .env("GIT_COMMITTER_EMAIL", "o@x")
                .status()
                .unwrap()
                .success();
            assert!(ok, "git {args:?}");
        };
        git(&["init", "-q"]);
        std::fs::write(
            repo.join("AGENTS.md"),
            "# x\n\n**Owner**: `ideal-agent-builder` - the role.\n",
        )
        .unwrap();
        git(&["add", "."]);
        git(&[
            "commit",
            "-q",
            "-m",
            "one\n\nCo-authored-by: ideal-agent-builder.3f9a2c <o+a@x>",
        ]);
        git(&[
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "two\n\nCo-authored-by: someone.ab12cd <o+b@x>\nLanded-by: another-role.c0ffee",
        ]);
        git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        let out = Command::new(root.join("scripts/who-lands"))
            .arg(&repo)
            .arg("1 day ago")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout);
        assert!(said.contains("1\tideal-agent-builder\towner"), "{said}");
        assert!(
            said.contains("1\tanother-role\tother"),
            "Landed-by wins over the co-author: {said}"
        );
        assert!(!said.contains("someone"), "{said}");
        assert_eq!(out.status.code(), Some(1), "another role landed");
        // a known job's landings, the run after its dot whatever its shape, are a job's - not another role's
        let jobs = std::env::temp_dir().join(format!("ia-who-jobs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&jobs);
        std::fs::create_dir_all(&jobs).unwrap();
        let jgit = |args: &[&str]| {
            assert!(Command::new("git")
                .arg("-C")
                .arg(&jobs)
                .args(args)
                .env("GIT_AUTHOR_NAME", "owner")
                .env("GIT_AUTHOR_EMAIL", "o@x")
                .env("GIT_COMMITTER_NAME", "owner")
                .env("GIT_COMMITTER_EMAIL", "o@x")
                .status()
                .unwrap()
                .success());
        };
        jgit(&["init", "-q"]);
        std::fs::write(
            jobs.join("AGENTS.md"),
            "**Owner**: `ideal-agent-builder` - the role.\n",
        )
        .unwrap();
        jgit(&["add", "."]);
        jgit(&[
            "commit",
            "-q",
            "-m",
            "one\n\nLanded-by: ikb-pin-job.20261224T0900",
        ]);
        jgit(&[
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "two\n\nLanded-by: rhizoid-bump.20261224T1000",
        ]);
        jgit(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        let out = Command::new(root.join("scripts/who-lands"))
            .arg(&jobs)
            .arg("1 day ago")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout);
        assert!(
            said.contains("1\tikb-pin-job\tjob") && said.contains("1\trhizoid-bump\tjob"),
            "{said}"
        );
        assert_eq!(
            out.status.code(),
            Some(0),
            "a job's landing is no other role's: {said}"
        );
        let _ = std::fs::remove_dir_all(jobs);
        let _ = std::fs::remove_dir_all(repo);
    }

    #[test]
    fn workarounds_finds_each_marker_with_its_item() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let dir = std::env::temp_dir().join(format!("ia-wa-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("a.sh"),
            "# WORKAROUND(sxmo-autosuspend-loop): suspends in a loop\n",
        )
        .unwrap();
        let out = std::process::Command::new(root.join("scripts/workarounds"))
            .arg(&dir)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout);
        assert!(said.contains("a.sh:1: sxmo-autosuspend-loop"), "{said}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn overlay_check_against_a_base_flags_a_restated_text() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let dir = std::env::temp_dir().join(format!("ia-oc-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("briefs")).unwrap();
        std::fs::write(
            dir.join("base.txt"),
            "a tool run again with nothing changed changes nothing and asks nothing\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("briefs/copied.md"),
            "A tool run again with nothing changed changes nothing and asks nothing.\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("briefs/named.md"),
            "Follow the canon principle converge-and-ask-only-on-change.\n",
        )
        .unwrap();
        let out = std::process::Command::new(root.join("scripts/overlay-check"))
            .arg("--against")
            .arg(dir.join("base.txt"))
            .arg(dir.join("briefs"))
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout);
        assert!(
            said.contains("copied.md") && said.contains("100% restated"),
            "{said}"
        );
        assert!(
            said.contains("named.md") && said.contains("0% restated"),
            "{said}"
        );
        assert_eq!(out.status.code(), Some(1), "a copy fails");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_first_paragraph_of_one_long_line_gives_its_head() {
        let text = format!("# T\n\nRole: x\n\n{}\n", "word ".repeat(200));
        let p = first_paragraph_within(&text, 300);
        assert!(!p.trim().is_empty() && p.len() <= 300, "{}", p.len());
    }

    #[test]
    fn a_card_gives_its_body_and_its_practices() {
        let c = parse_card(
            "---\nname: keeper\nmodel: sonnet\n---\n\nYou keep it.\n\nPractices: 01 4 44\n",
        );
        assert_eq!(c.body, "You keep it.");
        assert_eq!(c.practices, vec!["01", "04", "44"]);
    }

    #[test]
    fn every_card_in_the_plugin_names_only_practices_that_exist() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let ids: Vec<String> = practices::BUILT_IN
            .lines()
            .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
            .filter_map(|v| v["id"].as_str().map(|s| s[..2].to_string()))
            .collect();
        let mut cards = 0;
        for e in std::fs::read_dir(root.join("agents")).unwrap() {
            let p = e.unwrap().path();
            let c = parse_card(&std::fs::read_to_string(&p).unwrap());
            for n in &c.practices {
                assert!(
                    ids.contains(n),
                    "{} names practice {n}, which is not",
                    p.display()
                );
            }
            cards += usize::from(!c.practices.is_empty());
        }
        assert!(cards >= 7, "the roles carry their practices");
    }

    #[test]
    fn a_role_reads_its_card_and_only_its_practices() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let n = Named {
            role: "keeper".into(),
            also: vec!["42".into()],
            name: None,
            brief: None,
        };
        let r = render(Some(root), "", &n, practices::BUILT_IN, "test", "", "");
        assert!(r.starts_with("## Your role: keeper"));
        assert!(r.contains("44. "), "the card's own");
        assert!(r.contains("42. "), "the domain's");
        assert!(!r.contains("\n41. "), "not another role's");
        assert!(
            !r.contains("model: sonnet"),
            "the frontmatter is Claude Code's"
        );
        let none = Named {
            role: "nobody".into(),
            also: vec![],
            name: None,
            brief: None,
        };
        assert!(
            render(Some(root), "", &none, practices::BUILT_IN, "t", "", "")
                .contains("every practice instead")
        );
    }
}
