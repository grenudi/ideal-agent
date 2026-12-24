# Crates

The parts of this program that stand by themselves - taken by others, or shared between its crates - one crate
a folder; the program depends on each by its path.

- `idea-pins/` - each idea's stamp, generated from the base (`ideal-agent ideas --write`), and `realises!`,
  which pins an idea in code; any crate of the workspace pins one without depending on the program.
- `land/` - the current branch to main, read back: the `land` binary, which `ideal-agent land` calls too.
  `lib.rs` is one landing read top to bottom, `cli.rs` what it is asked, its inputs declared in `contract.rs`; its guards in `guards.rs` and `regen.rs`, GitHub's route in `github.rs`, the local route - lock, the
  squash checked in a fresh worktree, trailers, status, main moved - in `local.rs`, the commands it runs and the
  default branch in `proc.rs`; `schemas.rs` and `producers.rs` are the check that a data file names its schema.
  Installed alone by package (`cargo install ... land`, `scripts/land`); its cases are in `land/tests/`.
- `shell-reader/` - a shell line read as the commands it runs, with their words and redirections, on
  brush-parser's grammar; `fish` reads fish's own text by its statements. `read` says why it cannot read a line
  (`Unread`: the grammar does not take it, it nests too deep or takes too long, the reader failed); a caller that
  refuses by what a line does refuses that one.
