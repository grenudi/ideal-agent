//! ideal-agent: the general ways of an agent in the open commons, held by Claude Code's hooks - what is
//! refused when it is tried (guard), and the practices read at the start of every session (practices).
pub mod adapter;
pub mod bounded;
pub mod checks_declared;
pub mod forward;
pub mod guard;
pub mod hook_output;
pub mod idea;
pub use idea_pins::{ideas, realises};
pub mod ide_hint;
pub mod ide_use;
pub use land::{self, producers, schemas};
pub mod layout;
pub mod moments;
pub mod practices;
pub mod precompact;
pub mod prune;
pub mod purpose;
pub mod red_runs;
pub mod roles;
pub mod session_work;
pub mod shell;
pub mod shell_logic;
pub mod start_env;
pub mod stop;
pub mod tmpfs_builds;
pub mod watch;
pub mod way_back;
