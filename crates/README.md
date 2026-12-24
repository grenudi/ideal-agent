# Crates

The parts of this program that others take by themselves, one crate a folder; the program depends on each by
its path.

- `shell-reader/` - a shell line read as the commands it runs, with their words and redirections, on
  brush-parser's grammar; `fish` reads fish's own text by its statements. `read` says why it cannot read a line
  (`Unread`: the grammar does not take it, it nests too deep or takes too long, the reader failed); a caller that
  refuses by what a line does refuses that one.
