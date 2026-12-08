# use-claude-fully: every lever Claude Code gives to teach agents and renew what they know (2026-12-08)

The material behind research `use-claude-fully` (the author asked for "fully-utilize-anthropic-claude or
something"; a purpose's name is cut at 24 characters). Its question: a rule read at a session's start had
faded by the moment it mattered (research ide-skipped-why) - what does Claude Code offer beyond text briefs to
put the right knowledge in front of an agent at the moment it decides, and to renew it when its context is
rebuilt; and how does ideal-agent, agent-agnostic, hold its ways as ports with Claude's levers as one adapter.
The answer: **bind each way to its moment**. A text read at the start only orients; what must be present when
an act happens is said, or held, by the event of that act - and Claude Code has an event for nearly every
moment that matters.

| file | what it holds |
|---|---|
| [loading-and-survival.md](loading-and-survival.md) | what a session loads, when, at what limit, and what survives a compaction (Anthropic's docs) |
| [levers-at-the-moment.md](levers-at-the-moment.md) | hooks (every event, what it can refuse or add), skills, subagents, MCP and deferred tools, plugins, settings (Anthropic's docs) |
| [api-memory-and-context.md](api-memory-and-context.md) | the API's memory tool, context editing, server compaction, the Agent SDK, AGENTS.md, and what Anthropic itself advises |
| [measured.md](measured.md) | this machine: what a start loads, the 10 KB cut on hook output, which hooks fire, what 75 compactions kept |

## The ports and Claude's adapter

A port is one of ideal-agent's ways, said for any agent; the adapter is the lever Claude Code gives for it.

| port (ideal-agent, any agent) | its moment | Claude's adapter today | lever there and unused, or the gap |
|---|---|---|---|
| orient: a session knows its role and its practices | the start, the first prompt | SessionStart `start`, UserPromptSubmit `role`; AGENTS.md through a one-line CLAUDE.md | AGENTS.md is read natively since 2.1.277 when no CLAUDE.md is above - the pointer files could go |
| speak within the harness's limit | every hook | - | **gap**: output over ~10 KB is cut to a 2 KB preview; patrol's start is 10,871 B today, 258 starts were cut in 14 days |
| renew what a rebuild lost | a compaction, a resume | SessionStart `compact`/`resume` gives the role and practices again (75 of 75) | **gap**: PreCompact's stdout becomes the summary's instructions - nothing asks it to keep the task (Name, Brief path, branch, open item) |
| name the way at the act that needs it | before or after a tool call | PostToolUse `ide-hint` (one case: Rust searched by text) | the same event for other ways, declared once as data; PreToolUse additionalContext; a skill's `paths`; LSP diagnostics after edits |
| hold what must hold | before a tool call | PreToolUse `guard` refuses | - |
| end a turn right: landed, reported | the turn's end | - | Stop hook: `decision: block` + reason keeps the turn going (8 in a row at most); item guard-stop-unlanded |
| the tool a way names is at hand | the first use | deferred: a ToolSearch step first | `alwaysLoad` on a plugin's MCP server loads its tools upfront: rust-ide-one's bridge |
| facts are asked of the base, never remembered | any | `tad q`, `ikb` | Claude's auto memory is a second store the model writes unreviewed; agent `memory:` one more |
| a role delegates with a card | a subagent | `agents/*.md`, skills preloaded | a plugin's agents cannot carry hooks or MCP servers |
| measure what a start costs | after sessions | start-weight, read-weight, ide-use | `/context`, PostCompact's `compact_summary`, InstructionsLoaded |

```mermaid
flowchart LR
  subgraph ports["ideal-agent: ways, by moment (any agent)"]
    O[orient at start]
    R[renew after a rebuild]
    N[name the way at the act]
    H[hold what must hold]
    E[end a turn right]
  end
  subgraph claude["Claude Code adapter: events"]
    SS[SessionStart / UserPromptSubmit]
    PC[PreCompact + SessionStart compact]
    PT[PostToolUse / PreToolUse context]
    PD[PreToolUse deny]
    ST[Stop block + reason]
  end
  O --> SS
  R --> PC
  N --> PT
  H --> PD
  E --> ST
```

## What this rests on
- The summary of a compaction "keeps your requests and key code snippets, but detailed instructions from early
  in the conversation may be lost"; context a hook added earlier is summarised with the rest; a SessionStart
  `compact` hook's output is added after (loading-and-survival.md).
- CLAUDE.md and memory are "context, not enforced configuration" - Anthropic's own docs say to use hooks for
  what must hold (api-memory-and-context.md).
- The ide-hint note reached this session at the moment it grepped a .rs file, and it loaded the IDE tools on
  the next step (measured.md) - one case of a way bound to its moment, working.
