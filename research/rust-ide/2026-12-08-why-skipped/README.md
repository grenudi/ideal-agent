# Why sessions told to use the IDE did not

What the transcripts of the sessions started after ideal-agent 0.3.98 show, read 2026-12-08 about 19:00 UTC
(~/.claude/projects, each session's .jsonl and its subagents'). Every one named ideal-agent/0.3.98 and carried
the card line "Rust through the IDE" in its first prompt.

## Who loaded what

| session | role | rust-ide skill | ToolSearch for IDE tools | IDE calls | Rust text searches |
|---|---|---|---|---|---|
| ed748891 graph-in-lowering-chain | research-lead (+ researcher subagent) | no | no | 0 | 60 |
| e72f129e rustc-graphs-held | research-lead | no | no | 0 | 22 |
| 241bc27d name-is-not-identity | research-lead (+ 2 researchers) | no | no | 0 | 6 |
| 356de790 argenv EDN contract | builder (+ programmer subagent) | yes, at its 20th call, after 6 Rust reads | no | 0 | 24 |
| 2c391f74 ra-fork-submodule | builder | yes | yes, then the calls | 17 | 9 |
| 2776a72a ra cutting build | builder | yes | yes, then the calls | 11 | 8 |

Every session that called the IDE fetched the tools by ToolSearch first; none that did not, did. The IDE tools
are deferred in Claude Code: their schemas are not loaded until a ToolSearch names them, so the first call costs
a step grep does not. Neither the card nor rust-ide-one's skill named that step or the tools' full names. The two
that used it had a brief whose deliverable was the IDE itself ("Zed goes to definition across both").

None of the four said the word IDE, bridge or rust-analyzer as a tool to use in its reasoning (assistant text and
thinking searched): the rule was read at the first prompt and absent at the moment of searching, sometimes hours
later. The bridge's readiness gap did not come into it: they made no call to be answered "No references found".

## What the text searches asked (rust-text-searches.tsv, 32 command lines)

- 14 read a dependency's API in ~/.cargo/registry, a git checkout or a scratch clone (cargo, salsa, ra_ap_*,
  rust-analyzer's crates): "where is pub fn create_bcx, what does it take". The bridge's `definition` by name does
  not reach dependencies - measured here: `serde_json::from_str not found`, `from_str not found` - while the LSP
  tool's goToDefinition at the use site answered serde_json-1.0.154/src/de.rs:2709.
- 8 were a file's outline (`grep -n "fn \|struct"`): answered by LSP documentSymbol, which no card or skill named.
- the rest a name across the workspace: workspaceSymbol or references.

The researcher subagent, which did 34 of graph-in-lowering-chain's Rust reads, had no IDE tool in its list.
