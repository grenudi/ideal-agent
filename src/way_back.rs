//! The way back when the guard itself crashes. The guard holds Bash, Read, Write and Edit, so one that only
//! refused would lock every session out of repairing it: the newest other version installed beside this one
//! judges the call in its place, on the same event.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Set for the version standing in, which asks no further: two that crash would ask each other without end.
const STANDING_IN: &str = "IDEAL_AGENT_GUARD_STANDING_IN";

/// The exit of a `guard` run that crashed: the stand-in's verdict, or else a refusal that says the way back.
pub fn judge(event: &str) -> i32 {
    stood_in(event).unwrap_or_else(|| {
        eprintln!(
            "ideal-agent guard: the guard itself crashed - a fault in ideal-agent {}, not in your command - and \
             no other installed version could judge in its place. The way back: the author runs `claude plugin \
             update ideal-agent@ideal-agent` (or installs an earlier version) from a terminal.",
            env!("CARGO_PKG_VERSION")
        );
        2
    })
}

/// The other version's verdict, what it prints going straight through; none when there is none to ask or it gives
/// none (0 lets by, 2 refuses).
fn stood_in(event: &str) -> Option<i32> {
    if std::env::var_os(STANDING_IN).is_some() {
        return None;
    }
    let other = other_version(&std::env::current_exe().ok()?)?;
    eprintln!(
        "ideal-agent guard: version {} crashed; the call is judged by {}",
        env!("CARGO_PKG_VERSION"),
        other.display()
    );
    let mut guard = Command::new(other)
        .arg("guard")
        .env(STANDING_IN, "1")
        .stdin(Stdio::piped())
        .spawn()
        .ok()?;
    // one that does not read it all has still its exit to say
    let _ = guard.stdin.take()?.write_all(event.as_bytes());
    guard
        .wait()
        .ok()?
        .code()
        .filter(|code| matches!(code, 0 | 2))
}

/// The newest `<version>/bin/ideal-agent` beside the one `exe` is (`<data>/<version>/bin/ideal-agent`), its own
/// apart.
fn other_version(exe: &Path) -> Option<PathBuf> {
    let own = exe.parent()?.parent()?;
    std::fs::read_dir(own.parent()?)
        .ok()?
        .flatten()
        .filter(|folder| folder.path() != own)
        .filter_map(|folder| {
            let numbers: Option<Vec<u64>> = folder
                .file_name()
                .to_str()?
                .split('.')
                .map(|n| n.parse().ok())
                .collect();
            let program = folder.path().join("bin/ideal-agent");
            program.is_file().then_some((numbers?, program))
        })
        .max()
        .map(|(_, program)| program)
}
