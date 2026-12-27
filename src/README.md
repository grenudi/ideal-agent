# src/ - the program

`ideal-agent`, in Rust, built per version into the plugin's data folder by `scripts/ideal-agent`. Its
commands and inputs are declared once in `contract.rs` (argenv); `main.rs` reads as the procedure and `cli.rs`
holds each command: guard (`guard.rs`, shell words by `shell.rs`; `forward.rs`: a clean shared clone behind main brought to it; `tmpfs_builds.rs`: a cargo build into a tmpfs refused; `way_back.rs`: when the guard itself crashes, the
other installed version judges), start and role (`roles.rs`), practices
(`practices.rs`), prune (`prune.rs`), layout-check (`layout.rs`), shell-logic (`shell_logic.rs`: logic in shell measured, practice 21), ide-use (`ide_use.rs`: whether sessions
work on Rust through the IDE, from their transcripts; decision 2026-12-08-rust-through-the-ide), ide-hint (`ide_hint.rs`: the IDE named at the moment a session searches Rust past it; decision 2026-12-08-the-ide-at-the-moment),
ideas (`idea.rs`: every idea of the base stamped, `ideas.rs` generated from data/, `realises!` pins checked;
decision 2026-12-08-the-idea-pinned-in-the-code) and adapter (`adapter.rs`: Claude's hooks.json, plugin.json and
marketplace.json rendered from the typed hook list, and `scripts/land` with the version), schemas (each data
file against the schema it names) and land - both the `land` crate's (`crates/land/`), which these call
(decision 2026-12-09-land-is-ideal-agents-verb).
