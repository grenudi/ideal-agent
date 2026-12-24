# tests/ - land's tests

`cli.rs`: the `land` binary's own surface - its version, its help, a variable of the shim's let be.

`land/` (one program, `harness = false`) holds land to what the shell land of grenudi/lab-machine guaranteed - its
tests/land-*.sh carried over case by case into Rust (trace, guard, check, regen, title, push, approve, stuck) - and
to the local route (main moved only to the checked squash, its trailers, the status, the lock, the route chosen,
the pinned toolchain fetched; decision 2026-12-09-land-is-ideal-agents-verb) and the cache's end (cache.rs). Each
case lands in bare repositories through `scripts/land`, the shim the lab machine installs, on the `land` binary
cargo built (LAND_BIN); the fakes in front of PATH (`gh`, `git`, `sleep`, `rustc`, `cargo`) are the same program
called by their names (fakes.rs). One case: `cargo test -p land --test land local::the_lock`; KEEP=1 keeps its
folders.
