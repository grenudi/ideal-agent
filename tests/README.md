# tests/ - tests of how agents work, beside the program's own

Cargo integration tests that ask a tool agents work through, the way an agent asks it. `ide_rename.rs`: the
composed Rust IDE's rename, through the language-server bridge the composition declares, checked by cargo -
ignored until the composition exists (decision 2026-12-02-one-rust-ide-zed-base-agents-through-its-language-server).
`ide-use/captured.jsonl`: eight tool calls captured from session transcripts, cut to the call, that
`src/ide_use.rs` counts (`ideal-agent ide-use`; decision 2026-12-08-rust-through-the-ide).
`ide_hint_cli.rs`: the ide-hint PostToolUse hook run on captured events - its note, its marks, and that it never
fails the call (decision 2026-12-08-the-ide-at-the-moment).
