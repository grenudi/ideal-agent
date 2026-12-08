# Measured on the lab machine, 2026-12-08 (read only; nothing changed)

From the transcripts under ~/.claude/projects (14 days: 2,565 files, 522 of them subagents), read with jq,
grep and wc by an ideal-agent researcher subagent; the role sizes by this session, running the installed
plugin's `ideal-agent start` and `role` on a made event.

## Claude Code
2.1.335, the newest version in the transcripts (2.1.321, .333, .334 before it).

## What a session loads before its first answer
About 77-84k tokens (first assistant message: input + cache_creation + cache_read), five fresh grenudi
sessions, all started by another session. Of it, in bytes:

| record | bytes |
|---|---|
| skill listing | 17,578 |
| deferred tools (names) | 10,451 |
| UserPromptSubmit `ideal-agent role` (card + its practices) | 5,242-8,715 |
| AGENTS.md (`instructions`) | 7,944 here; 15-18 K one-research |
| agent listing | about 7,200 |
| MCP server instructions | 1,166 |
| session context, environment, model | about 1.8 K |
| SessionStart `ideal-agent start` | 469 |

The rest is the system prompt and tool schemas.

## A hook's output over about 10 KB is cut
Above about 10,000 characters Claude Code saves a hook's stdout to `tool-results/hook-*-stdout.txt` and gives
the session a 2 KB `<persisted-output>` preview. The largest kept whole: 9,889 B; the smallest cut: 10.6 K.
In 14 days **258 UserPromptSubmit role outputs and 2 SessionStart:compact outputs were cut** (2026-11-17 to
2026-12-06) - those sessions never had their practices whole. Today (plugin 0.3.99, practices from
data/practices.json):

| role | first-prompt output, B |
|---|---|
| patrol | **10,871** (over) |
| builder | 8,965 |
| coordinator | 7,876 |
| lane-coordinator | 6,831 |
| orchestrator | 6,800 |
| keeper | 6,562 |
| research-lead | 5,937 |
| steward | 4,903 |
| no role (every practice) | 9,211 |

## Hooks that fired (attachment records, 14 days)
SessionStart:startup 2,037; UserPromptSubmit 2,011; SessionStart:compact 75; SessionStart:resume 54;
PreToolUse:Bash with output 35 (a hook that prints nothing leaves no record - not confirmed);
PostToolUse additionalContext 4, all `ideal-agent ide-hint`, 2026-12-08 (the first day it existed), one of
them in this session. The PostToolUse note reaches the session at the moment: this session saw it after its
own grep on a .rs file, and then loaded the IDE tools.

## Compaction
75 compactions, all automatic; before them median 366,751 tokens (203,669 - 969,131): the author's settings
set `autoCompactWindow` 1,000,000 for Opus 5.5. After: 13-19 k tokens. In three cases read whole, the summary
(10-22 KB) never held "## Your role:"; the card came back only from `ideal-agent start` on SessionStart:compact
(75 of 75 compactions: practices 38, lane-coordinator 14, orchestrator 10, builder 6, research-lead 2,
steward 2, cut 3). AGENTS.md and the skill listing came back too. The brief's own words (Role, Name, Brief
path) are in the summary only as far as the summariser kept them - nothing asks it to.

## Memory and settings
- 18 project memory folders, 2 with files: `-home-mll` (28 files, MEMORY.md 3,638 B, loaded as instructions
  in 2,549 records; 575 B on 2026-11-17) and rhizoid (1 line). The grenudi projects' memory is empty.
- `~/.claude/settings.json`: hooks (devlab guard on Bash), enabledPlugins (ideal-agent, rust-ide-one),
  skillOverrides (33 name-only), modelSettings (autoCompactWindow only), extraKnownMarketplaces. No env,
  model or effort. Project settings only enable rust-ide-one.
- No CLAUDE.md above the repositories; each grenudi repository's CLAUDE.md points to its AGENTS.md.
