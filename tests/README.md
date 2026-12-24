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
`ideas.rs` (in `crates/idea-pins/`) named by `ideal-agent ideas --check`, and Claude's adapter generated fresh - ignored until items
idea-pins and claude-adapter-generated land (decision 2026-12-08-the-idea-pinned-in-the-code).
`data_schemas.rs`: a data file names the schema generated from its types - refused without it or off it,
allowed with it, a URL into its own repository read from the working tree, and the moment said for every
data-file extension - ignored until items data-schema-check and moment-path-alternatives land (decision
2026-12-08-a-data-file-names-its-generated-schema); `cargo test --test data_schemas -- --ignored` shows where they stand.
`land/` (one program, `harness = false`) holds land to what the shell land of grenudi/lab-machine guaranteed - its
tests/land-*.sh carried over case by case into Rust (trace, guard, check, regen, title, push, approve, stuck) - and
to the local route (main moved only to the checked squash, its trailers, the status, the lock, the route chosen,
the pinned toolchain fetched; decision 2026-12-09-land-is-ideal-agents-verb) and the cache's end (cache.rs). Each
case lands in bare repositories through `scripts/land`, the shim the lab machine installs; the fakes in front of
PATH (`gh`, `git`, `sleep`, `rustc`) are the same program called by their names (fakes.rs). One case:
`cargo test --test land local::the_lock`; KEEP=1 keeps its folders.
