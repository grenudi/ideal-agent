---
what: how an agent works in the open commons - its practices, roles and skills, and the plugin that holds them
kept by: ideal-agent-builder (another session sends it the change)
records in: this repository's tad base (data/, through ikb)
branches: ROLE/WHAT, one change each, deleted when it lands; main the only lasting one
---

# Ideal agent

How an agent works in the open commons, written once: an open, transparent database of the practices every
session reads at its start, the decisions and research they rest on, and how others organise agents - and
the same know-how as one Claude Code plugin, so that any machine, project or cloud session gets the same
agent. What is one project's domain (a device, its records, how its hard parts stand) stays in that
project's own data; this place keeps only what is general.

## Map

- `agents/` - the role cards, one per role, which Claude Code also offers as subagents (no README: every .md there loads as an agent)
- `skills/` - the methods, one folder per skill (`NAME/SKILL.md`)
- `hooks/` - `hooks.json`: which of the program's commands each Claude Code hook runs, rendered by the program
- `src/` - the program (Rust): guard, start and role, red runs to their owner, practices, prune, layout-check, shell-logic, ide-use, ide-hint, ideas (the ideas pinned in the code), adapter (Claude's manifests rendered)
- `crates/` - `flow-core`: one flow of numbered messages, what its names mean and whom a message concerns, knowing nothing around it; `flow`: its file, its commands and the wire to ntfy (a trial, `flow --help`); `shell-reader`: a shell line read as the commands it runs, a crate a guard outside this program takes by itself; `idea-pins`: the ideas' stamps and `realises!`, which its crates pin them by; `land`: the current branch to main and the data files' schema check, a binary of its own with its tests
- `tests/` - tests of how agents work: a tool agents work through, asked as an agent asks it (the composed IDE's rename)
- `scripts/` - `agent-env`, the shell every session starts from, and the checks run by hand or by patrol
- `bin/` - idealkb's generic tools for a base (`install-ikb.sh`)
- `data/` - the base: one JSON object per line per table, the source of every record
- `records/` - the named records `ikb` writes through, one SQL file each
- `queries/` - the named queries `tad q` answers, one SQL file each
- `docs/` - pages for people, never an answer for an agent (that asks a query); the generated ones are composed pages (`ikb compose`) and never edited by hand
- `research/` - research material, one folder per subject and date, named by its research row
- `upstream/` - what is headed to another project, one folder per upstream and item, named by its upstream-item row

Never at the top: worktrees, build output, logs or notes - they live in the worktree home,
`$AGENT_BUILD` and the research folders.

## Install

```
/plugin marketplace add grenudi/ideal-agent
/plugin install ideal-agent@ideal-agent
```

or from a shell: `claude plugin marketplace add grenudi/ideal-agent && claude plugin install ideal-agent@ideal-agent`.
The first session start builds the hooks' program from this repository's source (Rust, with `cargo`; a few
seconds) into the plugin's data folder; until then nothing is refused.

`land` alone, without the plugin or the rest of the program:
`cargo install --locked --git https://github.com/grenudi/ideal-agent --tag vVERSION land`. `scripts/land` does it
for the version it names, once, into `~/.local/share/land/VERSION` - the one file a machine that only lands
installs.

## What it gives an agent

| | |
|---|---|
| **SessionStart hook** | names `scripts/agent-env` in the session's environment file, so every Bash command has the token, the PATH, `branch`, `land` and the work signed as AGENT_NAME - nothing of ocoeco; where `lab-agent` is installed, the unread messages; on a resume or a compaction, the session's role and practices again |
| **UserPromptSubmit hook** | at a session's first prompt, the role it names (`Role: keeper`) - its card and only its practices, live from this repository's main (`data/practices.json`) - or every practice when it names none |
| **PreToolUse hook** (Bash) | refuses a `git push` that reaches main, `tad sql` that writes (`ikb set` and `ikb remove` instead), Python (`python`, `pip` and their kin; installing only the tools the author approved, by name: dtschema, yamllint; b4 and patatt run from the distribution), b4 that sends mail, and a cargo build whose target is on a tmpfs, the machine's memory - in every simple command of a line, `sh -c` and `$(...)` included - and says why |
| **PostToolUse hook** (every tool) | the ways bound to that act's moment (`data/moments.json`, recorded with `ikb moment`): after `git commit`, land; after a hand edit in a base's `data/`, record through ikb; after a text search on Rust, the IDE call that answers it |
| **SessionStart and UserPromptSubmit hooks** | the red runs on main whose `owner` is a name the session goes by (its Name, or the title the app gave it), one line each, once per run; read from lpoco-host's queue `~/.local/state/lpoco/red-runs.jsonl` (IDEAL_AGENT_RED_RUNS elsewhere; a regular file, its first 1 MiB). At most 10 listed and the rest counted, listed at the next start or prompt; the lines that do not read in one line; they follow the practices and push nothing of the card out; after a compaction or a clear the current ones are said again. Stop says nothing of them: a Stop hook reaches the session only by keeping it going |
| **PreCompact hook** | tells the summary to keep the role, the brief's Name and Brief path, each place worked in with what is not landed there, and the step in hand |
| **Stop hook** | when a place the session wrote in holds work not landed, keeps the turn going once, naming it: land it, or say why it stays |
| **every hook** | says at most 9,500 B, under the app's cut to a 2 KB preview; past it, the whole in a file it names |
| **skills/** | `lab-session-start`, `land-a-change`, `record-the-work`, `change-a-device`; the methods of the roles: `orchestrate-agents`, `research-a-feature`, `know-the-thing`, `bring-up-a-part`, `keep-a-shared-resource`; finding your way in a tad knowledge base: `ask-a-knowledge-base`; before acting on a proposal: `look-around-first`; keeping what a fresh agent reads light: `keep-the-start-light` (measured by `scripts/start-weight` and, from a transcript, `scripts/read-weight`) |
| **agents/** | the roles, one card each - `coordinator`, `lane-coordinator`, `orchestrator`, `keeper`, `research-lead`, `builder`, `patrol`, `steward`: purpose, what it owns and never does, what it loads, its model and effort, how it hands over, whom it reports to, and its practices; and `researcher`, a read-only subagent for one question |

A project keeps only its domain - what a role owns there, its device's tool, its places - in its agent folder
(`ideal-agent-PROJECT/`, or the folder its AGENTS.md names). Each brief names its role on a line under its
title - `Role: keeper (ideal-agent)`, and `Also practices: 42` for a domain's own - and the prompt that
starts a session begins with that line; the card is the role, the brief only what the project adds to it.
A `Name: surya-keeper-6` line names who signs the work (AGENT_NAME; else the role). A session can also be
started as the role itself: `claude --agent ideal-agent:keeper`.

## The database

Kept with [tad](https://github.com/creation-guidelines/tad-engine): tables declared in `tables.toml`, one
JSON object per line in `data/`, every row checked. Three pages for people are written from it into
[`docs/composed/`](docs/composed/README.md); everything is there by asking.

| table | what | read it |
|---|---|---|
| practices | how an agent works, why, and for whom - what every session reads first | [page](docs/composed/practices.md), `tad q practices` |
| decisions | each decision, with why and what was rejected (the page: those in force, a line each) | [page](docs/composed/decisions.md), `tad q decided`, `tad q row --id ID` |
| backlog, session_log | the work ahead, and how it went | [page](docs/composed/next.md), `tad q next`, `tad q recent` |
| research, sources | what was learned, and from where | `tad q find --text WORDS`, `tad q about --subject S` |
| landscape | how others organise agents, and what we take from it | `tad sql "FROM landscape"` |
| subjects | what each record is about | `tad sql "FROM subjects"`; `tad q about --subject S` gives a subject's whole knowledge |

The base follows [ideal-knowledge-base](https://github.com/grenudi/ideal-knowledge-base) (`idealkb.toml`
pins its release): ask it with `tad q about`, `next`, `find`, `row`, `recent` - see AGENTS.md.

```
make setup     # tad from its pinned release
tad q practices; tad q about --subject keeper; tad q next
tad r practice --id NN-a-name --practice ... --why ... --for agents   # tad statements lists every record
make verify    # what CI runs
```

Nothing here depends on ocoeco. The mark (`oco.toml`) and `.github/workflows/gather.yml` only let the
author's observatory read these tables, a passive feed.

## Where things were before

The practices were the observatory's (`open-commons-observatory.github.io`, `design/data/practices.json`);
the skills were `creation-guidelines/lab-agent`'s `oco-agent/skills/`, linked into the lab's
`~/.claude/skills`; the push and Python rules were in `linux-phone-oco/lab-tools`' `devlab guard`, which
keeps only its phone's rule; the role methods were briefs in `linux-phone-oco/docs` `prompts/`, whose
domain part is now its `ideal-agent-linux-phone-oco/` folder. Why it moved: `tad q row --id 2026-11-17-one-home-for-agent-know-how`.

## Licence

[0BSD](LICENSE).
