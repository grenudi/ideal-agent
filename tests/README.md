# tests/ - tests of how agents work, beside the program's own

Cargo integration tests that ask a tool agents work through, the way an agent asks it. `ide_rename.rs`: the
composed Rust IDE's rename, through the language-server bridge the composition declares, checked by cargo -
ignored until the composition exists (decision 2026-12-02-one-rust-ide-zed-base-agents-through-its-language-server).
`ide-use/captured.jsonl`: eight tool calls captured from session transcripts, cut to the call, that
`src/ide_use.rs` counts (`ideal-agent ide-use`; decision 2026-12-08-rust-through-the-ide).
`claude_adapter.rs`: what the Claude Code adapter must hold - every role's first prompt under the ~10 KB cut on
hook output, and a compaction told to keep the task - ignored until their items land (research use-claude-fully,
decision 2026-12-08-ways-bound-to-moments); `cargo test --test claude_adapter -- --ignored` shows where they stand.
`ide_hint_cli.rs`: the ide-hint PostToolUse hook run on captured events - its note, its marks, and that it never
fails the call (decision 2026-12-08-the-ide-at-the-moment).
`idea_pins.rs`: an idea pinned in the code by its stamp - a moved pin, a superseded citation and a stale
`src/ideas.rs` named by `ideal-agent ideas --check`, and Claude's adapter generated fresh - ignored until items
idea-pins and claude-adapter-generated land (decision 2026-12-08-the-idea-pinned-in-the-code).
`data_schemas.rs`: a data file names the schema generated from its types - refused without it or off it,
allowed with it, a URL into its own repository read from the working tree, and the moment said for every
data-file extension - ignored until items data-schema-check and moment-path-alternatives land (decision
2026-12-08-a-data-file-names-its-generated-schema); `cargo test --test data_schemas -- --ignored` shows where they stand.
`land.rs` runs `land/*.sh` against the program cargo built, through `scripts/land`: the shell land's own tests
carried over from grenudi/lab-machine (trace-guard, guard, check, regen, title, push, approve, stuck - fake `gh`,
`git` and `sleep` on PATH, bare repositories as origin), holding the Rust land to what the shell land did, and
`local.sh`, the local route's: main moved only to the checked squash, its trailers, the status, the lock, the
route chosen (decision 2026-12-09-land-is-ideal-agents-verb). Each runs alone too: `IDEAL_AGENT_BIN=target/debug/ideal-agent sh tests/land/local.sh`.
