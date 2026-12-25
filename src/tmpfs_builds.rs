//! A cargo build into a tmpfs - the machine's memory - is refused (backlog item builds-never-on-tmpfs): which
//! cargo commands build, where each would put what it builds, and whether that is on a tmpfs. Where
//! `cargo install` puts its binaries (`--root`) is not judged: they fill little, and are not where it builds.
//!
//! What the guard sees: its own hook's environment is the session's program's, not the shell's - what
//! CLAUDE_ENV_FILE sets before each command (agent-env's AGENT_BUILD and TMPDIR) never reaches it. So it reads
//! what the line itself sets and what every command inherits; a place only the shell knows is let by.

use crate::guard::expand_path;
use crate::shell::is_assignment;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// The names a command's environment can give a build's place by. TMPDIR is exported by every session's start,
/// so a line that assigns it changes what the command finds.
const PLACES: [&str; 3] = ["CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "TMPDIR"];

/// A shell's variables as a line sets them, and which of them a command it runs finds in its environment.
#[derive(Debug, Clone, Default)]
pub struct Vars {
    values: HashMap<String, String>,
    exported: HashSet<String>,
}

impl Vars {
    /// What the guard's own environment holds, and so every command of the session: cargo's places alone, as
    /// the shell's TMPDIR is not the hook's.
    pub fn inherited(env: impl IntoIterator<Item = (String, String)>) -> Self {
        let mut vars = Vars {
            values: env
                .into_iter()
                .filter(|(name, _)| name != "TMPDIR" && PLACES.contains(&name.as_str()))
                .collect(),
            ..Vars::default()
        };
        vars.exported
            .extend(PLACES.iter().map(|name| (*name).to_string()));
        vars
    }

    /// `NAME=value`, the value taken as far as the variables before it tell it.
    pub fn assign(&mut self, word: &str) {
        if let Some((name, value)) = word.split_once('=') {
            let value = self.expand(value);
            self.values.insert(name.to_string(), value);
        }
    }

    /// The words of an `export`.
    pub fn export(&mut self, words: &[String]) {
        for word in words {
            if is_assignment(word) {
                self.assign(word);
            }
            let name = word.split('=').next().unwrap_or(word);
            self.exported.insert(name.to_string());
        }
    }

    /// The words of an `unset`.
    pub fn unset(&mut self, names: &[String]) {
        for name in names {
            self.values.remove(name);
        }
    }

    /// What a command finds that has these words before its program: the shell's, and its own assignments.
    pub fn of_command(&self, before: &[String]) -> Vars {
        let mut vars = self.clone();
        vars.export(
            &before
                .iter()
                .filter(|w| is_assignment(w))
                .cloned()
                .collect::<Vec<_>>(),
        );
        vars
    }

    fn env(&self, name: &str) -> Option<&str> {
        self.exported
            .contains(name)
            .then(|| self.values.get(name))
            .flatten()
            .map(String::as_str)
            .filter(|v| !v.is_empty())
    }

    /// `$NAME` and `${NAME}` of the variables known; any other stays as written.
    fn expand(&self, word: &str) -> String {
        let mut out = String::new();
        let mut rest = word;
        while let Some(at) = rest.find('$') {
            out.push_str(&rest[..at]);
            let after = &rest[at + 1..];
            let braced = after.starts_with('{');
            let name: String = after[usize::from(braced)..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            let length = name.len() + 2 * usize::from(braced);
            let closed = !braced || after[1 + name.len()..].starts_with('}');
            match self.values.get(&name).filter(|_| closed) {
                Some(value) => {
                    out.push_str(value);
                    rest = &after[length..];
                }
                None => {
                    out.push('$');
                    rest = after;
                }
            }
        }
        out.push_str(rest);
        out
    }

    /// The path a word names, run from `here`, as far as it is known: up to the first thing only the shell can
    /// tell (a variable set elsewhere, a substitution), and none if it begins with one or `here` is where a
    /// `cd -` went back to.
    fn path(&self, word: &str, here: &Path) -> Option<PathBuf> {
        if here.components().any(|c| c.as_os_str() == "-") {
            return None;
        }
        let here = self.expand(&here.to_string_lossy());
        let word = self.expand(
            &word
                .replace("${PWD}", &here)
                .replace("$PWD", &here)
                .replace("$(pwd)", &here),
        );
        if word.starts_with('`') {
            return None;
        }
        let path = expand_path(&word, Path::new(&here))
            .to_string_lossy()
            .into_owned();
        let known = path.split(['$', '`']).next().unwrap_or_default();
        // through its components, which leave no `.` in what a refusal names
        (!known.is_empty()).then(|| Path::new(known).components().collect())
    }
}

/// A cargo command that builds, as its words name its places.
#[derive(Debug, Default)]
struct Build<'a> {
    verb: &'a str,
    /// Where `-C` moves it.
    moved: Option<&'a str>,
    target_dir: Option<&'a str>,
    manifest: Option<&'a str>,
    /// `cargo install`'s own.
    path: Option<&'a str>,
}

/// The build that cargo's arguments ask for, if they ask for one.
fn build(args: &[String]) -> Option<Build<'_>> {
    let mut found = Build::default();
    let mut words = args.iter().map(String::as_str);
    found.verb = loop {
        match words.next()? {
            "-C" => found.moved = words.next(),
            "--color" | "--config" | "-Z" => {
                words.next();
            }
            "--version" | "-V" | "--help" | "-h" | "--list" => return None,
            word if word.starts_with(['-', '+']) => {}
            verb => break verb,
        }
    };
    let builds = matches!(
        found.verb,
        "build"
            | "b"
            | "test"
            | "t"
            | "run"
            | "r"
            | "check"
            | "c"
            | "clippy"
            | "install"
            | "bench"
            | "doc"
            | "d"
            | "nextest"
    );
    if !builds {
        return None;
    }
    // what follows `--` is the program's or the compiler's
    while let Some(word) = words.next().filter(|w| *w != "--") {
        let (flag, joined) = match word.split_once('=') {
            Some((flag, value)) => (flag, Some(value)),
            None => (word, None),
        };
        let place = match flag {
            "--help" | "-h" => return None,
            // of `install`, a version of what is installed
            "--version" | "-V" if found.verb != "install" => return None,
            "--list" if found.verb == "install" => return None,
            "--target-dir" => &mut found.target_dir,
            "--manifest-path" => &mut found.manifest,
            "--path" => &mut found.path,
            _ => continue,
        };
        *place = joined.or_else(|| words.next());
    }
    Some(found)
}

/// The top of the workspace a directory is in, where cargo puts its target: the first ancestor whose manifest
/// declares one, else the nearest with a manifest, else the directory.
fn workspace_root(dir: &Path) -> PathBuf {
    let manifest = |d: &Path| std::fs::read_to_string(d.join("Cargo.toml")).ok();
    dir.ancestors()
        .find(|d| manifest(d).is_some_and(|m| m.lines().any(|l| l.starts_with("[workspace"))))
        .or_else(|| dir.ancestors().find(|d| manifest(d).is_some()))
        .unwrap_or(dir)
        .to_path_buf()
}

/// Whether a path is on a tmpfs, by the filesystem of its nearest ancestor that is there; what cannot be told
/// is not.
#[cfg(target_os = "linux")]
pub fn on_tmpfs(path: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Some(there) = path.ancestors().find(|a| a.exists()) else {
        return false;
    };
    let Ok(there) = std::ffi::CString::new(there.as_os_str().as_bytes()) else {
        return false;
    };
    let mut told = std::mem::MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: a path ended by a nul, and room for the one answer, read only when the call says it is there
    unsafe {
        libc::statfs(there.as_ptr(), told.as_mut_ptr()) == 0
            && told.assume_init().f_type == libc::TMPFS_MAGIC
    }
}

#[cfg(not(target_os = "linux"))]
pub fn on_tmpfs(_: &Path) -> bool {
    false
}

/// What the guard asks to judge a build.
pub struct Builds<'a> {
    pub tmpfs: &'a dyn Fn(&Path) -> bool,
    /// What every command of the session finds in its environment.
    pub inherited: Vars,
}

impl Builds<'_> {
    /// Why cargo with these arguments, run from `here` with these variables, is refused, if it is.
    pub fn refused(&self, args: &[String], vars: &Vars, here: &Path) -> Option<String> {
        let build = build(args)?;
        let here = match build.moved {
            Some(dir) => vars.path(dir, here)?,
            None => here.to_path_buf(),
        };
        let at = |word: &str| vars.path(word, &here);
        let on_tmpfs = |dir: PathBuf| (self.tmpfs)(&dir).then_some(dir);
        let installs = build.verb == "install";
        let named = build
            .target_dir
            .or_else(|| vars.env("CARGO_TARGET_DIR"))
            .or_else(|| vars.env("CARGO_BUILD_TARGET_DIR"));
        let target = match named {
            Some(dir) => at(dir),
            // from a registry or git it is built in TMPDIR, which is told only where the line sets it
            None if installs && build.path.is_none() => vars.env("TMPDIR").and_then(at),
            None => {
                let project = match (build.manifest, build.path) {
                    (Some(manifest), _) => at(manifest)?.parent()?.to_path_buf(),
                    (None, path) => at(path.unwrap_or("."))?,
                };
                Some(workspace_root(&project).join("target"))
            }
        };
        let dir = target.and_then(on_tmpfs)?;
        let verb = build.verb;
        Some(format!(
            "`cargo {verb}` is refused: it would build into {}, on a tmpfs - the machine's memory, which builds \
             fill. Build on disk: `CARGO_TARGET_DIR=$AGENT_BUILD/target cargo {verb} ...` (agent-env sets \
             $AGENT_BUILD), or work in a worktree of your own (`branch ROLE/WHAT`), whose target is on disk.",
            dir.display()
        ))
    }
}
