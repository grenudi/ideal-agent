# Beyond Claude Code's config: the API's memory and context tools, the Agent SDK, and Anthropic's advice (read 2026-12-08)

Read by an ideal-agent researcher subagent from Anthropic's docs and engineering posts, 2026-12-08.

| What | What it does | Limits | Source |
|---|---|---|---|
| memory tool `memory_20250818` | the model asks for file operations (view, create, str_replace, insert, delete, rename) under `/memories`; the application stores them | the app guards paths, size, expiry; view cuts at 16,000 chars | platform.claude.com/docs/en/agents-and-tools/tool-use/memory-tool |
| context editing (beta `context-management-2025-06-27`) | `clear_tool_uses_20250919` drops the oldest tool results (trigger 100k, keep 3, exclude_tools); `clear_thinking_20251015` | each clear breaks the cache | platform.claude.com/docs/en/build-with-claude/context-editing |
| server-side compaction | `compact_20260112` at a threshold (150k default, `instructions` replace the summary prompt); on-demand `compaction` (beta `compact-2026-09-04`) keeps recent turns verbatim | client-side compaction deprecated | platform.claude.com/docs/en/build-with-claude/compaction |
| Managed Agents memory stores (beta) | workspace text stores mounted at `/mnt/memory/SLUG/`, versioned 30 days, with `instructions` into the system prompt | 100 kB a memory; read_only advised against injection | platform.claude.com/docs/en/managed-agents/memory |
| Agent SDK | `settingSources` (default user, project, local: the CLI's CLAUDE.md, skills, hooks); programmatic hooks; `claude_code` preset + `append`; `agents` with `memory` | TypeScript or Python | code.claude.com/docs/en/agent-sdk/claude-code-features |
| AGENTS.md | the cross-agent standard (agents.md, Linux Foundation's Agentic AI Foundation): Codex, Gemini CLI, Cursor, Copilot, Zed, Aider, Amp, Devin ... Claude Code reads it natively since 2.1.277 when no CLAUDE.md is above | never AGENTS.local.md | agents.md; code.claude.com/docs/en/memory |

## What Anthropic itself recommends
1. Context is a budget: "the smallest set of high-signal tokens"; a prompt at the right altitude. (Effective
   context engineering for AI agents, 2025-09-29, anthropic.com/engineering/effective-context-engineering-for-ai-agents)
2. Just in time: keep light references (paths, stored queries) and fetch when needed. (same)
3. Structured notes outside the window, reloaded later. (same; memory tool docs)
4. Compact for recall, then trim; clearing old tool results is the lightest form. (same)
5. Subagents explore and return 1,000-2,000 tokens. (same)
6. Across sessions compaction was not enough: a progress file, a JSON feature list, init.sh and git; each
   session reads them, tests end to end, does one feature, commits. (Effective harnesses for long-running
   agents, 2025-11-26, anthropic.com/engineering/effective-harnesses-for-long-running-agents)
7. Skills by progressive disclosure; capture successful approaches and mistakes into reusable context.
   (Equipping agents for the real world with Agent Skills, 2025-10-16)
8. CLAUDE.md under 200 lines, narrow rules path-scoped in `.claude/rules/`; **what must hold is a hook, not
   an instruction**. (code.claude.com/docs/en/memory)

Our base already has a knowledge base where Anthropic advises notes: ideal-agent's tad base is the
"structured notes outside the window", and `tad q` the "stored queries". The API's memory tool and stores
need our own tool loop or Anthropic's hosting; nothing of them is needed while the agents run Claude Code.
