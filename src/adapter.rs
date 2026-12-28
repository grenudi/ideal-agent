//! Claude Code's adapter rendered from the program (decision 2026-12-08-the-idea-pinned-in-the-code, point 6):
//! hooks/hooks.json from the typed hook list here, .claude-plugin/plugin.json and marketplace.json with Cargo's
//! version. They are committed - a git marketplace is copied at install, with no build step - and
//! `ideal-agent adapter claude --check` fails when one is not what the program renders.
use crate::idea::Idea;
use crate::ideas;
use anyhow::Result;
use serde::ser::{SerializeMap, Serializer};
use serde::Serialize;
use std::path::Path;

crate::realises!(
    ideas::D_2026_12_08_THE_IDEA_PINNED_IN_THE_CODE,
    "2a396822aab992e3"
);
crate::realises!(ideas::D_2026_11_17_HOOKS_IN_THE_PLUGIN, "ac87d6461bf31191");
crate::realises!(ideas::D_2026_11_17_ROLES_AS_AGENT_CARDS, "03c67db4579d8a0e");
crate::realises!(
    ideas::D_2026_12_08_WAYS_BOUND_TO_MOMENTS,
    "6714d77c8012b2ea"
);
crate::realises!(ideas::P_07_LAND, "56aa9a62f8aecd8e");

/// One hook: the event Claude Code runs it at, which tools it matches, the subcommand it calls, how long it may
/// take, and the idea it realises.
#[derive(Clone, Copy, Debug)]
pub struct Hook {
    pub event: &'static str,
    pub matcher: Option<&'static str>,
    pub subcommand: &'static str,
    pub timeout: u32,
    pub realises: Idea,
}

/// Every hook of the plugin, in the order hooks.json holds them.
pub const HOOKS: &[Hook] = &[
    Hook {
        event: "SessionStart",
        matcher: None,
        subcommand: "start",
        timeout: 600,
        realises: ideas::D_2026_11_17_HOOKS_IN_THE_PLUGIN,
    },
    Hook {
        event: "UserPromptSubmit",
        matcher: None,
        subcommand: "role",
        timeout: 60,
        realises: ideas::D_2026_11_17_ROLES_AS_AGENT_CARDS,
    },
    Hook {
        event: "PreToolUse",
        matcher: Some(
            "Bash|Monitor|Read|Grep|Glob|Write|Edit|MultiEdit|NotebookEdit|mcp__ccd_session__start_session|mcp__ccd_session__hand_off_to_session|AskUserQuestion",
        ),
        subcommand: "guard",
        timeout: 10,
        realises: ideas::D_2026_11_17_HOOKS_IN_THE_PLUGIN,
    },
    Hook {
        event: "PostToolUse",
        matcher: None,
        subcommand: "moment",
        timeout: 10,
        realises: ideas::D_2026_12_08_WAYS_BOUND_TO_MOMENTS,
    },
    Hook {
        event: "PreCompact",
        matcher: None,
        subcommand: "precompact",
        timeout: 30,
        realises: ideas::D_2026_11_17_ROLES_AS_AGENT_CARDS,
    },
    Hook {
        event: "Stop",
        matcher: None,
        subcommand: "stop",
        timeout: 30,
        realises: ideas::P_07_LAND,
    },
];

const HOOKS_DESCRIPTION: &str = "The ways held when they are tried, and said at their moment after a tool (data/moments.json - the IDE named when a session searches Rust past it among them): no git push to main, no tad sql that writes, no Python, no reads in a shared clone behind its origin/main, a clean one brought to it first; the inbox at every session start; the red runs on main a session owns said at its start and its prompts, each once; at the first prompt the role its brief names - its card and only its practices - or every practice; before a compaction, the summary told to keep the role and the task; at a turn's end, work left unlanded where the session worked named once.";

/// Each file of Claude's adapter, relative to the root, with what the program renders into it.
pub fn claude(version: &str) -> Result<Vec<(&'static str, String)>> {
    Ok(vec![
        ("hooks/hooks.json", render(&HooksFile)?),
        (".claude-plugin/plugin.json", render(&plugin(version))?),
        (".claude-plugin/marketplace.json", render(&marketplace())?),
        ("scripts/land", land_shim(version)),
    ])
}

crate::realises!(
    ideas::D_2026_12_24_SCRIPTS_LAND_INSTALLS_THE_LAND_PACKAGE_BY_NAME,
    "f009889503e793cc"
);

/// `land` as the lab machine installs it - one file copied at a rev (lab-machine's lab.toml, `[tools.land]`): it
/// runs this version's `land`, its package installed alone from the tag. Never traced: the token is the program's
/// to read.
fn land_shim(version: &str) -> String {
    format!(
        r#"#!/bin/sh
# land - land the current branch: the `land` program of grenudi/ideal-agent (crates/land), this version's,
# installed alone from its tag. Rendered by `ideal-agent adapter claude --write`; never edited. `land --help`
# says what it does and reads.
# Never run traced (sh -x): a trace of the shell land printed the GitHub token once.
case $- in *x*) echo "land: refusing to run with tracing on (sh -x, set -x): the trace would print the GitHub token - run it untraced" >&2; exit 2 ;; esac
v={version}
bin=${{LAND_BIN:-${{XDG_DATA_HOME:-$HOME/.local/share}}/land/$v/bin/land}}
[ -x "$bin" ] || PATH="$HOME/.cargo/bin:$PATH" cargo install --quiet --locked --git {repo} --tag "v$v" --root "${{bin%/bin/land}}" land >&2 || {{ echo "land: land $v could not be built (cargo install from ideal-agent's tag v$v)" >&2; exit 1; }}
exec "$bin" "$@"
"#,
        repo = env!("CARGO_PKG_REPOSITORY")
    )
}

/// The core every role carries (purpose before rules), held once here and rendered at the top of every card, so that
/// a role started as a session and one run as a subagent read the same words first (decision
/// 2026-12-24-purpose-before-rules).
pub const CORE: &str = include_str!("core.md");
const CORE_OPEN: &str = "<!-- core: src/core.md, rendered -->";
const CORE_CLOSE: &str = "<!-- /core -->";

/// A card with the core at the top of its body, under its frontmatter; an older copy of the core is replaced.
pub fn with_core(card: &str) -> String {
    crate::realises!(
        crate::ideas::D_2026_12_24_PURPOSE_BEFORE_RULES,
        "5672fe427ad2b907"
    );
    let (front, body) = match card
        .strip_prefix("---\n")
        .and_then(|t| t.find("\n---\n").map(|i| t.split_at(i + 5)))
    {
        Some((f, b)) => (format!("---\n{f}"), b),
        None => (String::new(), card),
    };
    let body = match (body.find(CORE_OPEN), body.find(CORE_CLOSE)) {
        (Some(a), Some(b)) if a < b => format!("{}{}", &body[..a], &body[b + CORE_CLOSE.len()..]),
        _ => body.to_string(),
    };
    format!(
        "{front}\n{CORE_OPEN}\n{}\n{CORE_CLOSE}\n\n{}\n",
        CORE.trim_end(),
        body.trim()
    )
}

/// Every card of the plugin (agents/*.md), as the program renders it: with the core.
fn cards(root: &Path) -> Result<Vec<(String, String)>> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(root.join("agents"))?.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if name.ends_with(".md") {
            let text = std::fs::read_to_string(e.path())?;
            out.push((format!("agents/{name}"), with_core(&text)));
        }
    }
    out.sort();
    Ok(out)
}

/// Write Claude's adapter at ROOT, the cards' core included.
pub fn write(root: &Path, version: &str) -> Result<()> {
    for (file, text) in claude(version)? {
        std::fs::write(root.join(file), text)?;
    }
    for (file, text) in cards(root)? {
        std::fs::write(root.join(file), text)?;
    }
    Ok(())
}

/// The files at ROOT that are not what the program renders, each named with the command that writes it.
pub fn check(root: &Path, version: &str) -> Result<Vec<String>> {
    let owned: Vec<(String, String)> = claude(version)?
        .into_iter()
        .map(|(f, t)| (f.to_string(), t))
        .collect();
    Ok(owned
        .into_iter()
        .chain(cards(root)?)
        .filter(|(file, text)| std::fs::read_to_string(root.join(file)).ok().as_ref() != Some(text))
        .map(|(file, _)| {
            format!(
                "{file} is not what the program renders: run `ideal-agent adapter claude --write`"
            )
        })
        .collect())
}

fn render<T: Serialize>(value: &T) -> Result<String> {
    Ok(serde_json::to_string_pretty(value)? + "\n")
}

struct HooksFile;

impl Serialize for HooksFile {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_map(Some(2))?;
        m.serialize_entry("description", HOOKS_DESCRIPTION)?;
        m.serialize_entry("hooks", &Events)?;
        m.end()
    }
}

/// The hooks by event, each event once, in the order of HOOKS.
struct Events;

impl Serialize for Events {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        // each event once, where it is first met
        let mut events: Vec<&str> = Vec::new();
        for hook in HOOKS {
            if !events.contains(&hook.event) {
                events.push(hook.event);
            }
        }
        let mut m = s.serialize_map(Some(events.len()))?;
        for event in events {
            let entries: Vec<Entry> = HOOKS
                .iter()
                .filter(|h| h.event == event)
                .map(Entry::of)
                .collect();
            m.serialize_entry(event, &entries)?;
        }
        m.end()
    }
}

#[derive(Serialize)]
struct Entry {
    #[serde(skip_serializing_if = "Option::is_none")]
    matcher: Option<&'static str>,
    hooks: [Run; 1],
}

#[derive(Serialize)]
struct Run {
    #[serde(rename = "type")]
    kind: &'static str,
    command: String,
    timeout: u32,
}

impl Entry {
    fn of(hook: &Hook) -> Entry {
        Entry {
            matcher: hook.matcher,
            hooks: [Run {
                kind: "command",
                command: format!(
                    "\"${{CLAUDE_PLUGIN_ROOT}}/scripts/ideal-agent\" {}",
                    hook.subcommand
                ),
                timeout: hook.timeout,
            }],
        }
    }
}

#[derive(Serialize)]
struct Person {
    name: &'static str,
    url: &'static str,
}

const OWNER: Person = Person {
    name: "grenudi",
    url: "https://github.com/grenudi",
};

#[derive(Serialize)]
struct Plugin<'a> {
    name: &'static str,
    version: &'a str,
    description: &'static str,
    author: Person,
    homepage: &'static str,
    repository: &'static str,
    license: &'static str,
    keywords: &'static [&'static str],
}

fn plugin(version: &str) -> Plugin<'_> {
    Plugin {
        name: "ideal-agent",
        version,
        description: "How an agent works in the open commons, written once: the practices at every session start, the ways held by hooks (no push to main, no Python), the shared procedures and role methods as skills, and a read-only researcher.",
        author: OWNER,
        homepage: env!("CARGO_PKG_REPOSITORY"),
        repository: env!("CARGO_PKG_REPOSITORY"),
        license: env!("CARGO_PKG_LICENSE"),
        keywords: &["open-commons", "practices", "agents", "hooks", "skills"],
    }
}

#[derive(Serialize)]
struct Marketplace {
    name: &'static str,
    owner: Person,
    metadata: Metadata,
    plugins: [Listed; 1],
}

#[derive(Serialize)]
struct Metadata {
    description: &'static str,
}

#[derive(Serialize)]
struct Listed {
    name: &'static str,
    source: &'static str,
    description: &'static str,
}

fn marketplace() -> Marketplace {
    Marketplace {
        name: "ideal-agent",
        owner: OWNER,
        metadata: Metadata {
            description: "The ideal agent of the open commons: one plugin for every machine, project and cloud session.",
        },
        plugins: [Listed {
            name: "ideal-agent",
            source: "./",
            description: "The practices at every session start, the ways held by hooks, the shared procedures and role methods as skills.",
        }],
    }
}
