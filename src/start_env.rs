//! The neutral start named in a session's environment file: one line sourcing agent-env, through a link that
//! outlives the plugin's versions (decisions 2026-11-17-a-neutral-start, 2026-12-02-agent-env-through-a-stable-link).
use std::path::{Path, PathBuf};

crate::realises!(
    crate::ideas::D_2026_11_17_A_NEUTRAL_START,
    "c2e6c1996e8d268f"
);
crate::realises!(
    crate::ideas::D_2026_12_02_AGENT_ENV_THROUGH_A_STABLE_LINK,
    "d29a589d2eb151d9"
);

/// The start's name: the script in the plugin (scripts/agent-env), and the link in the state home.
pub const NAME: &str = "agent-env";

/// What the env file's line names: the link `STATE_HOME/agent-env`, set to `root`'s script when `root` is an
/// installed version (under a plugin cache) no older than the one the link names now; the version's own script
/// when the link cannot be made or `root` is not an installed version (a `--plugin-dir` worktree, a test).
pub fn named(root: &Path, state_home: Option<&Path>) -> PathBuf {
    let script = root.join("scripts").join(NAME);
    let Some(home) = state_home.filter(|_| installed(root)) else {
        return script;
    };
    let link = home.join(NAME);
    match std::fs::read_link(&link) {
        Ok(now) if now == script => return link,
        Ok(now) if now.is_file() && version_of(&now) > version_of(&script) => return link,
        _ => {}
    }
    match link_to(&link, &script) {
        Ok(()) => link,
        Err(e) => {
            eprintln!(
                "ideal-agent start: {} not linked ({e}); naming {}",
                link.display(),
                script.display()
            );
            script
        }
    }
}

/// An installed version: under a `plugins/cache/` folder Claude Code keeps.
fn installed(root: &Path) -> bool {
    let parts: Vec<_> = root.components().map(|c| c.as_os_str()).collect();
    parts
        .windows(2)
        .any(|w| w[0] == "plugins" && w[1] == "cache")
}

/// The version a script belongs to, from its version folder (`.../0.3.83/scripts/agent-env`); none when the
/// folder is not a version.
fn version_of(script: &Path) -> Option<Vec<u64>> {
    let folder = script.parent()?.parent()?.file_name()?.to_str()?;
    folder.split('.').map(|n| n.parse().ok()).collect()
}

/// Point `link` at `target`, replaced in one step (a rename) so another session's start never sees it missing.
fn link_to(link: &Path, target: &Path) -> std::io::Result<()> {
    if let Some(dir) = link.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let fresh = link.with_extension(format!("new-{}", std::process::id()));
    let _ = std::fs::remove_file(&fresh);
    std::os::unix::fs::symlink(target, &fresh)?;
    std::fs::rename(&fresh, link).inspect_err(|_| {
        let _ = std::fs::remove_file(&fresh);
    })
}

/// The line that sources a script, its path single-quoted for the shell.
pub fn source_line(script: &Path) -> String {
    format!(
        ". '{}'",
        script.display().to_string().replace('\'', "'\\''")
    )
}

/// A line one of our starts wrote: `. '<plugin root>/scripts/agent-env'` or `. '<state home>/agent-env'`,
/// both under a folder named ideal-agent.
fn ours(line: &str) -> bool {
    line.starts_with(". '")
        && line.contains("/ideal-agent/")
        && line.ends_with(&format!("/{NAME}'"))
}

/// The environment file's text with exactly one of our lines - `line` - where the first of ours stood (at the
/// end when there was none); the lines others wrote are kept, in their order.
pub fn with_one_start(held: &str, line: &str) -> String {
    let mut kept: Vec<&str> = Vec::new();
    let mut placed = false;
    for l in held.lines() {
        if !ours(l) {
            kept.push(l);
        } else if !placed {
            kept.push(line);
            placed = true;
        }
    }
    if !placed {
        kept.push(line);
    }
    kept.join("\n") + "\n"
}

/// Leave one line sourcing `named` in the session's environment file. Written in place: Claude Code may source
/// every file of the session's env folder, and a session's starts run one after another. A file that cannot be
/// read (other than missing) is left as it is.
pub fn write(file: &Path, named: &Path) {
    let held = match std::fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => {
            eprintln!("ideal-agent start: {} left as it is ({e})", file.display());
            return;
        }
    };
    let kept = with_one_start(&held, &source_line(named));
    if kept != held {
        if let Err(e) = std::fs::write(file, kept) {
            eprintln!("ideal-agent start: {} not written ({e})", file.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // this builder's own environment file of 2026-12-02, one line per version its starts ran under
    const HELD: &str = "\
. '/home/mll/.claude/plugins/cache/ideal-agent/ideal-agent/0.3.23/scripts/agent-env'
. '/home/mll/.claude/plugins/cache/ideal-agent/ideal-agent/0.3.49/scripts/agent-env'
. '/home/mll/.claude/plugins/cache/ideal-agent/ideal-agent/0.3.82/scripts/agent-env'
";
    const LINK: &str = ". '/home/mll/.local/state/ideal-agent/agent-env'";

    fn scratch(what: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ia-start-env-{what}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn version(base: &Path, v: &str) -> PathBuf {
        let root = base.join("plugins/cache/ideal-agent/ideal-agent").join(v);
        std::fs::create_dir_all(root.join("scripts")).unwrap();
        std::fs::write(root.join("scripts").join(NAME), "").unwrap();
        root
    }

    #[test]
    fn earlier_starts_give_way_to_one_line() {
        assert_eq!(with_one_start(HELD, LINK), format!("{LINK}\n"));
    }

    #[test]
    fn others_lines_are_kept_in_their_place() {
        let held = format!("export A=1\n{HELD}. '/home/u/dotfiles/agent-env'\nexport B=2\n");
        assert_eq!(
            with_one_start(&held, LINK),
            format!("export A=1\n{LINK}\n. '/home/u/dotfiles/agent-env'\nexport B=2\n")
        );
    }

    #[test]
    fn the_same_start_twice_changes_nothing() {
        let once = with_one_start("", LINK);
        assert_eq!(with_one_start(&once, LINK), once);
    }

    #[test]
    fn a_quoted_path_round_trips() {
        let line = source_line(Path::new("/s/ideal-agent/a'b/agent-env"));
        assert_eq!(line, ". '/s/ideal-agent/a'\\''b/agent-env'");
        assert!(ours(&line));
    }

    #[test]
    fn an_installed_version_is_linked_and_a_newer_one_moves_it() {
        let d = scratch("newer");
        let home = d.join("state/ideal-agent");
        let old = version(&d, "0.3.82");
        assert_eq!(named(&old, Some(&home)), home.join(NAME));
        let new = version(&d, "0.3.83");
        assert_eq!(named(&new, Some(&home)), home.join(NAME));
        assert_eq!(
            std::fs::read_link(home.join(NAME)).unwrap(),
            new.join("scripts").join(NAME)
        );
        assert_eq!(
            std::fs::read_dir(&home).unwrap().count(),
            1,
            "no fresh link left behind"
        );
        // an older version's start (a session begun before the update) leaves the newer link alone
        assert_eq!(named(&old, Some(&home)), home.join(NAME));
        assert_eq!(
            std::fs::read_link(home.join(NAME)).unwrap(),
            new.join("scripts").join(NAME)
        );
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_link_to_a_removed_version_is_replaced() {
        let d = scratch("removed");
        let home = d.join("state/ideal-agent");
        let new = version(&d, "0.3.90");
        named(&new, Some(&home));
        std::fs::remove_dir_all(&new).unwrap();
        let old = version(&d, "0.3.83");
        named(&old, Some(&home));
        assert_eq!(
            std::fs::read_link(home.join(NAME)).unwrap(),
            old.join("scripts").join(NAME)
        );
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_root_outside_the_cache_is_named_not_linked() {
        let d = scratch("worktree");
        let home = d.join("state/ideal-agent");
        let root = d.join("worktrees/ideal-agent/builder/x");
        assert_eq!(named(&root, Some(&home)), root.join("scripts").join(NAME));
        assert!(!home.join(NAME).exists());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_link_that_cannot_be_made_names_the_script() {
        let d = scratch("blocked");
        let home = d.join("state/ideal-agent");
        std::fs::create_dir_all(home.join(NAME).join("x")).unwrap();
        let root = version(&d, "0.3.83");
        assert_eq!(named(&root, Some(&home)), root.join("scripts").join(NAME));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_env_file_is_written_once() {
        let d = scratch("file");
        let file = d.join("sessionstart-hook-0.sh");
        std::fs::write(&file, HELD).unwrap();
        let link = d.join("state/ideal-agent").join(NAME);
        write(&file, &link);
        let once = std::fs::read_to_string(&file).unwrap();
        assert_eq!(once, format!("{}\n", source_line(&link)));
        write(&file, &link);
        assert_eq!(std::fs::read_to_string(&file).unwrap(), once);
        std::fs::remove_dir_all(&d).unwrap();
    }
}
