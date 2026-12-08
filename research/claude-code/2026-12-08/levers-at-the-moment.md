# The levers that act at the moment a decision is made (docs read 2026-12-08)

From code.claude.com/docs/en/hooks, /skills, /sub-agents, /mcp, /plugins-reference, /settings,
/settings-reference, read 2026-12-08 by a claude-code-guide subagent. A lever here acts when something
happens - a tool is about to run, has run, a turn ends, a compaction comes - not only at the start.

## Hooks: what each event can do

| Event | Matcher | Refuse | Add context to the model |
|---|---|---|---|
| SessionStart | startup, resume, clear, compact, fork | no | yes (stdout, additionalContext) |
| UserPromptSubmit | - | yes | yes, as a system reminder |
| PreToolUse | tool name | yes: permissionDecision deny/ask/allow; updatedInput rewrites the call | yes, with the result |
| PostToolUse | tool name | after the fact (decision block + reason) | yes, with the result |
| PostToolUseFailure | tool name | no | yes, with the error |
| PostToolBatch | - | exit 2 stops the loop | yes, once before the next model call |
| Stop | - | yes: block + reason keeps the turn going (cap 8 in a row, `stop_hook_active`) | yes |
| SubagentStart / SubagentStop | agent type | Stop: yes | yes |
| PreCompact | manual, auto | yes | its stdout becomes the summary's instructions |
| PostCompact | manual, auto | no | no (gets compact_summary) |
| InstructionsLoaded | load reason | no | no (says which CLAUDE.md/rule loaded, why) |
| TaskCreated / TaskCompleted | - | yes | - |
| PermissionRequest / PermissionDenied | tool | answers the prompt / retry | - |
| PreModelSwitch / PostModelSwitch, ConfigChange, CwdChanged, FileChanged, WorktreeCreate/Remove, Notification, SessionEnd, Setup, Elicitation | various | some | no |

Handler types: `command`, `http`, `mcp_tool`, `prompt` (one model call judges, returns JSON), `agent`
(a subagent with Read/Grep/Glob verifies; experimental). `/goal` is a session-scoped prompt Stop hook.
Hooks may be defined in settings, in a plugin's hooks.json, in a **skill's frontmatter** (live while the
skill is in use; `once`), and in a subagent's frontmatter - but **not in a plugin's agents** (ignored, as are
their mcpServers and permissionMode). Hooks from settings and plugins fire inside subagents too.

## Skills
- Listing: name + description (+ when_to_use) every turn, budget 1% of the window, 1,536 chars a skill;
  `skillOverrides` (on, name-only, user-invocable-only, off - not for plugin skills),
  `skillListingBudgetFraction`, `skillListingMaxDescChars`.
- Invoked: SKILL.md enters once and stays; files beside it only when read. Re-attached after compaction
  (5,000 tokens each, 25,000 in all).
- Frontmatter: description, when_to_use, allowed-tools, disallowed-tools, model, effort, `context: fork` +
  `agent`, hooks, **`paths`** (globs that make the skill active), disable-model-invocation, user-invocable.

## Subagents
- Frontmatter: tools, disallowedTools, model, effort, skills (preloaded whole), **memory** (user, project,
  local: its own MEMORY.md), hooks, mcpServers, permissionMode, isolation: worktree, maxTurns,
  autoCompactWindow, omitClaudeMd, initialPrompt.
- Inherit: tools, CLAUDE.md (not Explore, Plan, web-fetch), settings and plugin hooks. Not: auto memory,
  output style.

## MCP and deferred tools
- Only tool names and server instructions at start; schemas through ToolSearch. `ENABLE_TOOL_SEARCH`
  (unset/true deferred; `auto:N` upfront under N% of the window; false upfront). **`"alwaysLoad": true`** on
  a server in `.mcp.json` loads its tools upfront; a tool's `_meta` `anthropic/alwaysLoad` too (honoured
  when the server comes from a plugin). Searchable words first in a description.
- Plugins may ship `lspServers` (diagnostics pushed into context after edits).

## Plugins
Components: skills, commands, agents, hooks, mcpServers, lspServers, outputStyles, workflows,
experimental monitors (`when: always | on-skill-invoke:SKILL`), channels, `bin/` (on the Bash PATH),
userConfig. A plugin's root CLAUDE.md is **not** loaded. `${CLAUDE_PLUGIN_DATA}` survives updates.

## Settings
Precedence: managed, `--settings`, `.claude/settings.local.json`, `.claude/settings.json`,
`~/.claude/settings.json`; lists merge. Keys that shape a session: permissions, env, model, effortLevel,
hooks, enabledPlugins, outputStyle, autoMemoryEnabled, autoMemoryDirectory, skillOverrides,
skillListingBudgetFraction, autoCompactWindow, idleCompaction, alwaysThinkingEnabled, statusLine.
Hooks and permissions reload live; a CLAUDE.md edit waits for /clear, /compact or restart.
