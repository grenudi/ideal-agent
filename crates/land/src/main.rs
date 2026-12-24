//! land: the current branch to main, read back - the land crate's program, had without the rest of ideal-agent.
//! What it is asked is in cli.rs; one landing, read top to bottom, is in lib.rs.

fn main() {
    land::cli::run(std::env::args().skip(1).collect());
}
