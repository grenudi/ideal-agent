# What a Claude Code session loads, when, and what survives compaction (docs read 2026-12-08)

From Anthropic's docs at code.claude.com, read 2026-12-08 by a claude-code-guide subagent; each line names
its page. "Not documented" is said where the docs are silent. Claude Code on this machine: see measured.md.

## Loaded at start, and after

| What | When it loads | Limit | After compaction | Page |
|---|---|---|---|---|
| system prompt (and output style) | every request | - | still applies | context-window, output-styles |
| `~/.claude/CLAUDE.md`, project `CLAUDE.md` / `.claude/CLAUDE.md` up the parents, `CLAUDE.local.md` | launch, as a user message after the system prompt | 200-line target; 4 MiB skipped | project-root CLAUDE.md re-injected from disk; user and managed not named | memory, context-window |
| child-directory CLAUDE.md | when a file there is read, written or edited | 40,000 chars at 200K | reloads on demand only | memory |
| `@path` imports | with the importing file | four hops | travel with it | memory |
| `.claude/rules/*.md` without `paths` | launch | as CLAUDE.md | re-injected from disk | memory, context-window |
| `.claude/rules/*.md` with `paths:` | when a matching file is touched | as CLAUDE.md | summarised away; reload when a match is touched again | memory |
| AGENTS.md | natively since 2.1.277, only when no CLAUDE.md is above the working directory (`pluginConfigs` setting `claude-md-and-agents-md` loads both) | - | not documented | memory |
| auto memory `MEMORY.md` | launch; topic files on demand | first 200 lines or 25 KB | re-injected from disk | memory |
| skill listing (names, descriptions) | every turn | 1% of the window; 1,536 chars a skill | rebuilt and re-injected (2.1.304+) | skills, context-window |
| an invoked skill's body | once, when invoked; never re-read | - | re-injected, 5,000 tokens a skill, 25,000 in all, oldest dropped | skills, context-window |
| MCP tool names, server instructions | launch; tool schemas deferred to ToolSearch | 4,096 chars upfront | - | mcp |
| hook-injected context (SessionStart, UserPromptSubmit, PostToolUse notes) | when the hook fires | - | **summarised with the rest of the conversation** | context-window |
| SessionStart hook with matcher `compact` | after a compaction | - | its output is added to the compacted context | hooks, hooks-guide |
| files read or edited | - | - | up to five re-read, newest first; over 5,000 tokens a path only | context-window |
| plan from plan mode, git status | - | - | re-injected / fresh | context-window |

## Compaction
- Autocompact: at the context limit on 200K models; on native-1M models (Opus 4.7+, Sonnet 5+, Haiku 5.5,
  Fable) at about 400K by default (`/autocompact`, `autoCompactWindow`, `CLAUDE_CODE_AUTO_COMPACT_WINDOW`,
  `CLAUDE_AUTOCOMPACT_PCT_OVERRIDE`). model-config.
- The summary "keeps your requests and key code snippets, but detailed instructions from early in the
  conversation may be lost". how-claude-code-works. Its own prompt is not published.
- Steering it: `/compact INSTRUCTIONS`; a `# Compact instructions` section in CLAUDE.md; a **PreCompact
  hook's stdout becomes the summary instructions** (10,000 chars; exit 2 blocks the compaction). hooks.
- PostCompact: gets `compact_summary`; side effects only.
- `idleCompaction` setting; tool-result clearing named in costs but not described.

## Memory
- Auto memory: `~/.claude/projects/PROJECT/memory/`, shared by a repo's worktrees; written by the model
  (types user, feedback, project, reference); on/off `autoMemoryEnabled`, `CLAUDE_CODE_DISABLE_AUTO_MEMORY`;
  `autoMemoryDirectory` moves it. Staleness: a `modified` timestamp per memory, `/memory`, and
  `/doctor prompt-audit` (proposes edits to CLAUDE.md, AGENTS.md and `.claude/`). No automatic check. memory.
- Subagents do not get the main memory; an agent with `memory: user|project|local` gets its own directory
  (`.claude/agent-memory/NAME/` for project), its MEMORY.md head in its prompt, and Read/Write/Edit. sub-agents.
- CLAUDE.md and memory are "context, not enforced configuration": enforce with hooks. memory.

## System prompt and caching
- Output styles replace the coding section of the system prompt (`keep-coding-instructions`); main
  conversation only. `--append-system-prompt` adds; the prompt is fixed at the first request until compaction.
- Prompt cache layers: system prompt, project context (CLAUDE.md, memory, rules - rebuilt at start, /clear,
  /compact), conversation. Editing CLAUDE.md mid-session takes effect only after /clear, /compact or restart.
  Breaking the cache: model or effort switch, MCP connect, compaction. prompt-caching.
- Windows: 1M on Opus 4.6+, Sonnet 4.6+, Haiku 5.5, Fable; others 200K. `/context` shows the grid.

Pages: https://code.claude.com/docs/en/memory, /context-window, /model-config, /how-claude-code-works,
/hooks, /hooks-guide, /skills, /sub-agents, /output-styles, /cli-reference, /prompt-caching, /costs, /mcp.
