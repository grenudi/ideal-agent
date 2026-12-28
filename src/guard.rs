//! The ways, held when they are tried rather than remembered: Claude Code's PreToolUse hook gives each
//! Bash command to `ideal-agent guard`; a refused one exits 2 and says why on standard error (Claude Code
//! gives that to the agent and does not run the command).
//!
//! What is refused, in each simple command of a line (`sh -c` and `$(...)` included), and a line that cannot be
//! read as the shell reads it:
//!   - a file written where only clones live, under ~/Projects - by a redirection or by `tee`
//!   - `git push` that reaches main (or master): every change gets its own branch and lands through checks
//!   - `python`, `pip` and their kin: no Python of our own - shell to orchestrate, Rust for logic; installing a
//!     third-party tool a step requires, by name, in its own environment under ~/.local, is let through;
//!     so are the distro-packaged `b4` and `patatt`, the author's first named exception (2026-11-30)
//!   - `b4` that sends mail (`send`, `ty -S`, `pr -s`): sending is the author's
//!   - `git` that changes the checkout or its history (commit, add, reset, checkout, switch, clean, rebase,
//!     merge, stash, cherry-pick, revert, am, restore) in a shared clone's main checkout under ~/Projects:
//!     sessions write in a worktree of their own (`branch NAME`); `SHARED_CLONE_OK=1` lets a deliberate one through
//!   - reading in a shared clone's main checkout whose HEAD is behind its local origin/main - a command run there
//!     (or naming a path there) other than git, `branch` and a few that only look around, and Read, Grep and Glob
//!     of its paths: what a role acts on is origin/main, read in a worktree of its own or with `git show`
//!     (decision 2026-11-19-roles-act-on-origin-main); a clean clone on main is brought forward instead, and the
//!     call goes on (`forward`); `SHARED_CLONE_OK=1` lets a deliberate one through
//!   - a session started (start_session, hand_off_to_session) under a title that is not the agreed name,
//!     ABBR--ROLE--DOMAIN--PURPOSE (decision 2026-12-09-names-held-before-start)
//!   - a cargo command that builds into a tmpfs, the machine's memory (`tmpfs_builds`; backlog item
//!     builds-never-on-tmpfs)
//!
//! What only one place's device needs (devlab's phone, say) stays with that place's own guard.

use crate::forward::{self, Stale};
use crate::land::proc::default_branch_here;
use crate::shell::{fish, is_assignment, read, unwrapped, Simple, Unread};
use crate::tmpfs_builds::{on_tmpfs, Builds, Vars};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

crate::realises!(
    crate::ideas::D_2026_11_19_ROLES_ACT_ON_ORIGIN_MAIN,
    "d763f4e7e64b0eb1"
);
/// Reads the hook's event on standard input; refuses with exit 2, or lets the command run. `tell` takes what the
/// model should know of a call let through.
pub fn hook(input: &str, tell: &dyn Fn(String)) -> Option<String> {
    let event: serde_json::Value = serde_json::from_str(input).unwrap_or_default();
    let cwd = event["cwd"]
        .as_str()
        .map(PathBuf::from)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_default();
    let deliberate = std::env::var("SHARED_CLONE_OK").is_ok_and(|v| v == "1");
    // a clone behind main is brought to it where that loses nothing; what stays behind is refused
    let until = Instant::now() + forward::PATIENCE;
    let behind = |d: &Path| {
        let (top, n) = (!deliberate).then(|| behind_main(d)).flatten()?;
        match forward::to_main(&top, &default_branch_here(&top), n, until) {
            Ok(moved) => {
                moved.into_iter().for_each(tell);
                None
            }
            Err(stale) => Some(stale),
        }
    };
    match event["tool_name"].as_str() {
        Some("Bash" | "Monitor") => {
            let command = event["tool_input"]["command"].as_str().unwrap_or_default();
            let flag = &event["tool_input"]["run_in_background"];
            let background = flag.as_bool() == Some(true) || flag.as_str() == Some("true");
            refused(
                command,
                &cwd,
                &current_branch,
                &shared_main,
                &behind,
                &loose_in_projects,
                &Builds {
                    tmpfs: &on_tmpfs,
                    inherited: Vars::inherited(std::env::vars_os().filter_map(|(name, value)| {
                        Some((name.into_string().ok()?, value.into_string().ok()?))
                    })),
                },
            )
            // last, so a graver refusal is never hidden behind it
            .or_else(|| {
                if background {
                    crate::bounded::refused(command)
                } else {
                    None
                }
            })
        }
        Some("Write" | "Edit" | "MultiEdit" | "NotebookEdit") => {
            let input = &event["tool_input"];
            let path = ["file_path", "notebook_path"]
                .iter()
                .find_map(|k| input[k].as_str())
                .map(|p| cwd.join(p))?;
            loose_in_projects(&path).then(|| loose_write(&path))
        }
        Some("Read" | "Grep" | "Glob") => {
            let input = &event["tool_input"];
            let path = ["file_path", "path"]
                .iter()
                .find_map(|k| input[k].as_str())
                .map_or_else(|| cwd.clone(), |p| cwd.join(p));
            behind(&path).map(|stale| stale_read("this read", &stale))
        }
        Some(SESSION_START | SESSION_HAND_OFF) => event["tool_input"]["title"]
            .as_str()
            .filter(|t| !agreed_title(t))
            .map(title_refused),
        _ => None,
    }
}

crate::realises!(
    crate::ideas::D_2026_12_09_NAMES_HELD_BEFORE_START,
    "d318f12d7307caf3"
);
/// The Claude app's tools that start a session under a title.
pub const SESSION_START: &str = "mcp__ccd_session__start_session";
pub const SESSION_HAND_OFF: &str = "mcp__ccd_session__hand_off_to_session";

/// Whether a session's title is the agreed name: ABBR--ROLE--DOMAIN--PURPOSE, four parts split by two dashes,
/// each lowercase letters and digits in words joined by one dash.
pub fn agreed_title(title: &str) -> bool {
    let parts: Vec<&str> = title.split("--").collect();
    parts.len() == 4
        && parts.iter().all(|p| {
            p.split('-').all(|w| {
                !w.is_empty()
                    && w.chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            })
        })
}

fn title_refused(title: &str) -> String {
    format!(
        "this start is refused: the title `{title}` is not the agreed name. A session is titled \
         ABBR--ROLE--DOMAIN--PURPOSE - four parts split by two dashes, each lowercase words joined by one dash, \
         as in `b-rio-pp--builder--rust-ide-one--pacman-packages` - its handle the ABBR. Record the purpose in \
         the base it answers in, then `ikb name --role R --purpose ID [--domain D]` there prints the title \
         (practice 31; decision 2026-12-09-names-held-before-start)."
    )
}
/// The clone a path is in and how many commits its HEAD is behind its local origin/main, when the path is in a
/// shared clone's main checkout under ~/Projects (`shared_main`) that is behind; no fetch - every worktree add
/// fetches through the clone, so its origin/main is as new as the last session's.
pub fn behind_main(path: &Path) -> Option<(PathBuf, u32)> {
    let projects = std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Projects"))?;
    if !path.starts_with(&projects) {
        return None;
    }
    let dir = path.ancestors().find(|a| a.is_dir())?;
    if !shared_main(dir) {
        return None;
    }
    let git = |args: &[&str]| {
        Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
    };
    let main = format!("HEAD..refs/remotes/origin/{}", default_branch_here(dir));
    let n: u32 = git(&["rev-list", "--count", &main])?.parse().ok()?;
    let top = git(&["rev-parse", "--show-toplevel"])?;
    (n > 0).then(|| (PathBuf::from(top), n))
}

fn stale_read(what: &str, stale: &Stale) -> String {
    let (t, n, why) = (stale.top.display(), stale.behind, &stale.why);
    format!(
        "{what} is refused: {t} is a shared clone {n} commit(s) behind its origin's default branch, and what a role \
         acts on is main. The guard could not bring it there itself: {why}. Read main in a worktree of your own - \
         `branch --read {t}` makes one at origin/HEAD in the worktree home and moves you there - or one file with \
         `git -C {t} show origin/HEAD:PATH`; the brief your start named is whole in the file it gave. Where the \
         clone is yours to mend, `git pull --ff-only` there brings it to main (SHARED_CLONE_OK=1 for a deliberate \
         read)."
    )
}

/// Programs that run in a stale shared clone without reading its state: git (how main is reached), `branch`
/// (which leaves for a worktree), and those that only look where they are.
fn reads_no_state(program: &str) -> bool {
    matches!(
        program,
        "git" | "branch" | "ls" | "pwd" | "echo" | "printf" | "true" | "false" | "test" | "["
    )
}

/// Where every worktree lives (decision 2026-11-23-structure-lab-machine-homes, linux-phone-oco/docs):
/// $AGENT_WORKTREES, else ~/.local/share/agent-worktrees - what agent-env's `branch` makes.
pub fn worktree_home() -> PathBuf {
    std::env::var_os("AGENT_WORKTREES")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share/agent-worktrees"))
        })
        .unwrap_or_default()
}

/// A word as the shell would give it for a path: `~`, `~/`, `$HOME` and `${HOME}` expanded; a relative path
/// joined to where the command runs; any other variable left as it is.
pub(crate) fn expand_path(word: &str, here: &Path) -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    let w = if word == "~" || word == "$HOME" || word == "${HOME}" {
        home.clone()
    } else if let Some(rest) = word
        .strip_prefix("~/")
        .or_else(|| word.strip_prefix("$HOME/"))
        .or_else(|| word.strip_prefix("${HOME}/"))
    {
        format!("{home}/{rest}")
    } else {
        word.to_string()
    };
    if w.starts_with('/') || w.starts_with('$') {
        PathBuf::from(w)
    } else {
        here.join(w)
    }
}

/// `git worktree add PATH` with PATH outside the worktree home. A path that begins with a variable other than
/// HOME cannot be told and passes; one with a variable later is judged by what comes before it.
fn worktree_outside_home(args: &[String], here: &Path) -> Option<String> {
    // git's own options before the subcommand: -C DIR moves where a relative path is read from
    let mut here = here.to_path_buf();
    let mut i = 0;
    while i < args.len() && args[i].starts_with('-') {
        if args[i] == "-C" {
            if let Some(d) = args.get(i + 1) {
                here = expand_path(d, &here);
            }
            i += 1;
        } else if args[i] == "-c" {
            i += 1;
        }
        i += 1;
    }
    if args.get(i).map(String::as_str) != Some("worktree")
        || args.get(i + 1).map(String::as_str) != Some("add")
    {
        return None;
    }
    let mut rest = args[i + 2..].iter();
    let path = loop {
        let a = rest.next()?;
        match a.as_str() {
            "-b" | "-B" | "--reason" => {
                rest.next();
            }
            "--" => break rest.next()?,
            o if o.starts_with('-') => {}
            _ => break a,
        }
    };
    let p = expand_path(path, &here).to_string_lossy().into_owned();
    let known = p.split('$').next().unwrap_or_default();
    if known.is_empty() {
        return None;
    }
    let home = worktree_home().to_string_lossy().into_owned();
    let inside = Path::new(known).starts_with(&home)
        || (p.contains('$') && format!("{home}/").starts_with(known));
    (!inside).then(|| {
        format!(
            "`git worktree add {path}` is refused: every worktree lives in {home}/REPO/NAME (decision \
             2026-11-23-structure-lab-machine-homes) - `branch ROLE/WHAT` makes one to write in from origin/main, \
             `branch --read CLONE` a detached one to read main in; a tool makes its own there, under its name \
             (REPO/TOOL/NAME)."
        )
    })
}
/// Where a simple command writes a file by redirection: the targets of its output operators (`>`, `>>`, `2>`,
/// `&>`, `>|`), as the shell reader found them where the quotes were still known - never a `>` inside a quoted word,
/// never a descriptor duplicated (`2>&1`).
fn redirect_targets(redirections: &[(String, String)], here: &Path) -> Vec<PathBuf> {
    redirections
        .iter()
        .filter(|(op, target)| {
            op.contains('>')
                && !op.ends_with('&')
                && !target.is_empty()
                && target != "/dev/null"
                && !target.starts_with('&')
        })
        .map(|(_, target)| expand_path(target, here))
        .collect()
}

/// The files `tee` writes: each operand that is not an option (after `--` every one is), `-` and `/dev/null`
/// excepted.
fn tee_targets(args: &[String], here: &Path) -> Vec<PathBuf> {
    let mut options = true;
    let mut targets = Vec::new();
    for a in args {
        if options && a == "--" {
            options = false;
        } else if a != "-" && a != "/dev/null" && !(options && a.starts_with('-')) {
            targets.push(expand_path(a, here));
        }
    }
    targets
}

/// Whether a path under ~/Projects is outside every git working tree there - a loose file where only clones
/// belong (decision 2026-11-23-structure-checks-refuse-wrong-homes). A place outside git that says what it is -
/// a README.md at its top, as a build area kept under ~/Projects has - is a home of its own; and a README.md
/// itself is how a place says so, never loose.
pub fn loose_in_projects(path: &Path) -> bool {
    let Some(projects) = std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Projects")) else {
        return false;
    };
    if !path.starts_with(&projects) || path.file_name().is_some_and(|n| n == "README.md") {
        return false;
    }
    let explained = path
        .ancestors()
        .skip(1)
        .take_while(|a| *a != projects)
        .any(|a| a.join("README.md").is_file());
    if explained {
        return false;
    }
    let Some(dir) = path
        .parent()
        .and_then(|p| p.ancestors().find(|a| a.is_dir()))
    else {
        return false;
    };
    !Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["rev-parse", "--is-inside-work-tree"])
        .output()
        .is_ok_and(|o| o.status.success() && o.stdout.starts_with(b"true"))
}

fn loose_write(path: &Path) -> String {
    format!(
        "writing {} is refused: under ~/Projects only clones live - and places outside git whose README says what \
         they are - and this is in neither (decision 2026-11-23-structure-checks-refuse-wrong-homes). A file belongs in a repository - in a \
         worktree of your own (`branch ROLE/WHAT`) - a run's output in $AGENT_BUILD, a note in your session's \
         scratchpad.",
        path.display()
    )
}

/// Whether a directory is in the main checkout of a clone under ~/Projects - the one other sessions read and land
/// from - rather than in a linked worktree of its own (a worktree's git dir differs from the common one).
pub fn shared_main(dir: &Path) -> bool {
    let git = |args: &[&str]| {
        Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
    };
    let (Some(top), Some(own), Some(common)) = (
        git(&["rev-parse", "--show-toplevel"]),
        git(&["rev-parse", "--absolute-git-dir"]),
        git(&["rev-parse", "--path-format=absolute", "--git-common-dir"]),
    ) else {
        return false;
    };
    let projects = std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join("Projects"));
    own == common && projects.is_some_and(|p| Path::new(&top).starts_with(p))
}

fn current_branch(dir: &Path) -> Option<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["symbolic-ref", "--short", "-q", "HEAD"])
        .output()
        .ok()?;
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string()).filter(|b| !b.is_empty())
}

/// How long the guard may take over one call, however many lines it reads for it: its hook is given 10 s
/// (`adapter::HOOKS`), and a hook that runs out of its time lets the call by.
pub const HOOK_PATIENCE: Duration = Duration::from_secs(8);

/// A fault in the guard itself: it panicked, or could not start, so it has no verdict (`way_back` finds one).
#[derive(Debug, PartialEq, Eq)]
pub struct Crashed;

/// What `judge` says, waited for so long; a refusal if it does not end, as a hook that runs out of its time is one
/// Claude Code lets by. A judging given up on runs on until the program ends.
pub fn judged(
    patience: Duration,
    judge: impl FnOnce() -> Option<String> + Send + 'static,
) -> Result<Option<String>, Crashed> {
    let (answer, answered) = mpsc::channel();
    // as much stack as the program's first thread has
    std::thread::Builder::new()
        .stack_size(8 << 20)
        .spawn(move || answer.send(judge()))
        .map_err(|_| Crashed)?;
    match answered.recv_timeout(patience) {
        Ok(verdict) => Ok(verdict),
        Err(RecvTimeoutError::Timeout) => Ok(Some(unreadable(Unread::Slow))),
        Err(RecvTimeoutError::Disconnected) => Err(Crashed),
    }
}

/// Why this command is refused, if it is.
pub fn refused(
    command: &str,
    cwd: &Path,
    branch_of: &dyn Fn(&Path) -> Option<String>,
    shared: &dyn Fn(&Path) -> bool,
    behind: &dyn Fn(&Path) -> Option<Stale>,
    loose: &dyn Fn(&Path) -> bool,
    builds: &Builds,
) -> Option<String> {
    let asks = Asks {
        branch_of,
        shared,
        behind,
        loose,
        builds,
    };
    asks.line(command, cwd, builds.inherited.clone())
}

/// What the guard asks of the machine.
struct Asks<'a> {
    branch_of: &'a dyn Fn(&Path) -> Option<String>,
    shared: &'a dyn Fn(&Path) -> bool,
    behind: &'a dyn Fn(&Path) -> Option<Stale>,
    loose: &'a dyn Fn(&Path) -> bool,
    builds: &'a Builds<'a>,
}

/// What a shell has - where it is, its variables: a subshell starts with what the shell that holds it has, and
/// keeps its changes to itself.
fn of_shell<'a, T: Clone + Default>(
    each: &'a mut [Option<T>],
    scopes: &[usize],
    scope: usize,
) -> &'a mut T {
    let mut at = scope;
    let mut new = Vec::new();
    while at > 0 && each[at].is_none() {
        new.push(at);
        at = scopes[at - 1];
    }
    let held = each[at].clone().unwrap_or_default();
    for scope in new {
        each[scope] = Some(held.clone());
    }
    each[scope].get_or_insert(held)
}

impl Asks<'_> {
    /// A line of the shell's own grammar. One the reader cannot read is refused: what it would run is not known,
    /// and the shell runs what stands before a syntax error.
    fn line(&self, command: &str, cwd: &Path, vars: Vars) -> Option<String> {
        match read(command) {
            Ok(line) => self.commands(line.commands, &line.scopes, command, cwd, vars),
            // no fault of the line's: a panic of ours, which must not stand as a refusal of everything it hits
            Err(Unread::Failed) => panic!("the shell reader failed on this line"),
            Err(why) => Some(unreadable(why)),
        }
    }

    /// The simple commands of the text `command`, run from `cwd` with these variables.
    fn commands(
        &self,
        commands: Vec<Simple>,
        scopes: &[usize],
        command: &str,
        cwd: &Path,
        vars: Vars,
    ) -> Option<String> {
        let Asks {
            branch_of,
            shared,
            behind,
            loose,
            builds,
        } = *self;
        // where each shell of the line is: a `cd` moves the commands after it in its own shell
        let mut dirs = vec![None; scopes.len() + 1];
        dirs[0] = Some(cwd.to_path_buf());
        let mut set = vec![None; scopes.len() + 1];
        set[0] = Some(vars);
        for simple in commands {
            let here = of_shell(&mut dirs, scopes, simple.scope).clone();
            let vars = of_shell(&mut set, scopes, simple.scope);
            // a write by redirection, even of a command with no words (`>f`)
            for t in redirect_targets(&simple.redirections, &here) {
                if loose(&t) {
                    return Some(loose_write(&t));
                }
            }
            let words = unwrapped(&simple.words);
            let Some(first) = words.first() else {
                if simple.words.iter().all(|w| is_assignment(w)) {
                    for word in &simple.words {
                        vars.assign(word);
                    }
                }
                continue;
            };
            let program = first.rsplit('/').next().unwrap_or(first);
            let args = &words[1..];
            // what stands before the program: its own environment among it
            let before = &simple.words[..simple.words.len() - words.len()];
            match program {
                "cd" => {
                    let to = expand_path(args.first().map_or("~", String::as_str), &here);
                    dirs[simple.scope] = Some(to);
                    continue;
                }
                "export" => vars.export(args),
                "unset" => vars.unset(args),
                _ => {}
            }
            let cwd = here.as_path();
            if program == "tee" {
                for t in tee_targets(args, cwd) {
                    if loose(&t) {
                        return Some(loose_write(&t));
                    }
                }
            }
            if matches!(program, "sh" | "bash" | "zsh" | "dash" | "fish") {
                if let Some(i) = args
                    .iter()
                    .position(|a| matches!(a.as_str(), "-c" | "-lc" | "-ec" | "--command"))
                {
                    if let Some(inner) = args.get(i + 1) {
                        // fish's text is not the grammar's: read by its own statements
                        let child = vars.of_command(before);
                        let why = if program == "fish" {
                            self.commands(fish(inner), &[], inner, cwd, child)
                        } else {
                            self.line(inner, cwd, child)
                        };
                        if why.is_some() {
                            return why;
                        }
                    }
                }
                continue;
            }
            if !reads_no_state(program) && !command.contains("SHARED_CLONE_OK=1") {
                let home = std::env::var_os("HOME").map(PathBuf::from);
                let named = args.iter().filter_map(|a| match a.strip_prefix("~/") {
                    Some(rest) => home.as_ref().map(|h| h.join(rest)),
                    None => a.starts_with('/').then(|| PathBuf::from(a)),
                });
                if let Some(stale) = std::iter::once(here.clone())
                    .chain(named)
                    .find_map(|p| behind(&p))
                {
                    return Some(stale_read(&format!("`{program}` there"), &stale));
                }
            }
            if is_python(program) && !installs_a_tool(first, program, args) {
                return Some(format!(
                "`{program}` is refused: no Python of our own, and our work never depends on it - shell to \
                 orchestrate, Rust for logic (rust-script for a single file). For JSON reach for jq, for text awk or \
                 sed, for a table tad or duckdb. An established tool written in Python is not installed or \
                 replaced on your own: look for an equally proven one in another stack first (C, Rust, Go, Perl, \
                 git's own); if the Python one is the only one, bring it to the author as an option - proven, its \
                 failure cannot stop our flows (name the fallback), not ours to develop - and he decides. What he \
                 approved runs by name: b4 and patatt from the distribution, dtschema and yamllint by `pipx install` \
                 or a venv under ~/.local/share/venvs (practice 21)."
            ));
            }
            if program == "b4" && b4_sends(args) {
                return Some(
                "`b4` that sends mail is refused: `b4 send`, `b4 ty -S` and `b4 pr -s` send in the author's name, and \
                 sending is his (the author, 2026-11-30: \"allow b4 and patatt for agents, never b4 send\"). Prepare \
                 the series - `b4 prep`, `b4 prep --check`, `b4 trailers`, `b4 am`/`shazam` - and say it waits for him."
                    .to_string(),
            );
            }
            if program == "tad"
                && args.first().is_some_and(|a| a == "sql")
                && args[1..].iter().any(|a| writes(a))
                && !command.contains("TAD_SQL_WRITE_OK=1")
            {
                return Some(
                "`tad sql` that writes is refused: a change to a row goes through its named record, or, where none \
                 covers it, `ikb set TABLE --key K --field NAME=VALUE` or `ikb remove TABLE --key K` - checked, \
                 listing the tables and fields (a one-time migration says TAD_SQL_WRITE_OK=1 and is recorded)."
                    .to_string(),
            );
            }
            if program == "cargo" {
                if let Some(why) = builds.refused(args, &vars.of_command(before), cwd) {
                    return Some(why);
                }
            }
            if program == "git" {
                if let Some(why) = worktree_outside_home(args, cwd) {
                    return Some(why);
                }
                if let Some(why) = git_push_to_main(args, cwd, branch_of) {
                    return Some(why);
                }
                if !command.contains("SHARED_CLONE_OK=1") {
                    if let Some(why) = git_writes_in_shared(args, cwd, shared) {
                        return Some(why);
                    }
                }
            }
        }
        None
    }
}

/// The refusal of a line that is not read: which it was, and the way round.
fn unreadable(why: Unread) -> String {
    format!(
        "this command is refused: the guard cannot read it, so it cannot tell what it would run - {why}. Put the \
         commands in a script file and run that, or split the line into simpler commands."
    )
}

/// SQL that changes rows or tables, in any of the statements it holds.
fn writes(sql: &str) -> bool {
    sql.split(';').any(|s| {
        let s = s.trim_start().to_ascii_uppercase();
        [
            "INSERT", "UPDATE", "DELETE", "ALTER", "DROP", "CREATE", "REPLACE", "TRUNCATE",
        ]
        .iter()
        .any(|w| s.starts_with(w))
    })
}

/// Whether a b4 command sends mail: its `send` subcommand, `ty` with `-S`/`--send-email`, or `pr` with
/// `-s`/`--send-as-identity`. b4 and patatt themselves are let through for agents - distro-packaged, proven,
/// with git send-email as the fallback (the author, 2026-11-30; linux-phone-oco/docs decision
/// 2026-11-29-established-python-tools-b4-patatt) - but sending stays the author's.
fn b4_sends(args: &[String]) -> bool {
    // global options come before the subcommand; -c takes a value
    let mut rest = args.iter();
    let sub = loop {
        match rest.next().map(String::as_str) {
            Some("-c" | "--config") => {
                rest.next();
            }
            Some(a) if a.starts_with('-') => {}
            other => break other,
        }
    };
    let has = |flags: &[&str]| {
        rest.clone().any(|a| {
            flags.contains(&a.as_str()) || flags.iter().any(|f| a.starts_with(&format!("{f}=")))
        })
    };
    match sub {
        Some("send") => true,
        Some("ty") => has(&["-S", "--send-email"]),
        Some("pr") => has(&["-s", "--send-as-identity"]),
        _ => false,
    }
}

crate::realises!(crate::ideas::P_21_NO_NEW_PYTHON, "41bc56ebfc3a5990");
/// The Python tools the author approved for agents to install, each a narrow, named exception to practice 21:
/// dtschema and yamllint for the kernel's dt_binding_check and dtbs_check (the author, 2026-11-19: "its ok to
/// run python if its required"; approved by name 2026-11-30, "its basically a gate keeper for upstreaming"). b4 and patatt (2026-11-30) come from the distribution's packages and are run,
/// never installed here. A new one is the author's call, brought to him against practice 21's three conditions.
const APPROVED_PYTHON_TOOLS: &[&str] = &["dtschema", "yamllint"];

fn is_python(program: &str) -> bool {
    let bare = program.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    matches!(bare, "python" | "pip" | "pipx" | "ipython" | "pypy")
}

crate::realises!(
    crate::ideas::D_2026_11_19_PYTHON_TOOLS_RUN_NOT_WRITTEN,
    "7fe4765e37238826"
);
/// Installing a third-party tool a step requires, in an environment of its own under ~/.local: `pipx`
/// managing packages by name, `python -m venv` making one under ~/.local, or such a venv's own `bin/pip`
/// installing packages by name (decision 2026-11-19-python-tools-run-not-written). A path, a requirements file
/// or an editable install is our own code, and stays refused; so does `pipx run`, which runs a file.
fn installs_a_tool(first: &str, program: &str, args: &[String]) -> bool {
    let bare = program.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    let by_name = |rest: &[String]| {
        rest.iter().all(|a| {
            !matches!(
                a.as_str(),
                "-r" | "--requirement" | "-e" | "--editable" | "-c"
            ) && (a.starts_with('-')
                || !(a.contains('/')
                    || a.starts_with('.')
                    || a.starts_with('~')
                    || a.ends_with(".py")))
        })
    };
    let under_local = |p: &str| {
        p.starts_with("~/.local/")
            || p.starts_with("$HOME/.local/")
            || std::env::var("HOME").is_ok_and(|h| p.starts_with(&format!("{h}/.local/")))
    };
    // what comes in is only a package the author approved, by name (a version pin kept)
    let approved = |rest: &[String]| {
        rest.iter().filter(|a| !a.starts_with('-')).all(|a| {
            let name = a.split(['=', '<', '>', '~', '!', '[']).next().unwrap_or(a);
            APPROVED_PYTHON_TOOLS.contains(&name)
        })
    };
    let Some(verb) = args.first() else {
        return false;
    };
    match bare {
        "pipx" => {
            let brings_in = matches!(
                verb.as_str(),
                "install" | "upgrade" | "reinstall" | "inject"
            );
            matches!(
                verb.as_str(),
                "install"
                    | "upgrade"
                    | "upgrade-all"
                    | "uninstall"
                    | "reinstall"
                    | "inject"
                    | "list"
                    | "ensurepath"
            ) && by_name(&args[1..])
                && (!brings_in || approved(&args[1..]))
        }
        "python" => {
            args.len() >= 3
                && verb == "-m"
                && args[1] == "venv"
                && args[2..].iter().filter(|a| !a.starts_with('-')).count() == 1
                && args[2..]
                    .iter()
                    .filter(|a| !a.starts_with('-'))
                    .all(|a| under_local(a))
        }
        "pip" => {
            under_local(first)
                && first.contains("/bin/pip")
                && matches!(verb.as_str(), "install" | "uninstall" | "list" | "show")
                && by_name(&args[1..])
                && (verb != "install" || approved(&args[1..]))
        }
        _ => false,
    }
}

/// A git command that changes the checkout or its history, run in a shared clone's main checkout.
fn git_writes_in_shared(
    args: &[String],
    cwd: &Path,
    shared: &dyn Fn(&Path) -> bool,
) -> Option<String> {
    let mut dir = cwd.to_path_buf();
    let mut i = 0;
    while i < args.len() && args[i].starts_with('-') {
        match args[i].as_str() {
            "-C" => {
                if let Some(d) = args.get(i + 1) {
                    dir = cwd.join(d);
                }
                i += 2;
            }
            "-c" | "--git-dir" | "--work-tree" | "--namespace" => i += 2,
            _ => i += 1,
        }
    }
    let sub = args.get(i)?.as_str();
    let ff_only = args[i..].iter().any(|a| a == "--ff-only");
    let writes = matches!(
        sub,
        "commit"
            | "add"
            | "reset"
            | "checkout"
            | "switch"
            | "clean"
            | "rebase"
            | "stash"
            | "cherry-pick"
            | "revert"
            | "am"
            | "restore"
    ) || (matches!(sub, "merge" | "pull") && !ff_only);
    (writes && shared(&dir)).then(|| {
        format!(
            "`git {sub}` in a shared clone's main checkout is refused: other sessions read and land from it. \
             Work in a worktree of your own - `branch NAME` makes one from origin/main and moves you there; \
             `git pull --ff-only` keeps this checkout at main (SHARED_CLONE_OK=1 for a deliberate one)."
        )
    })
}

fn git_push_to_main(
    args: &[String],
    cwd: &Path,
    branch_of: &dyn Fn(&Path) -> Option<String>,
) -> Option<String> {
    let mut dir = cwd.to_path_buf();
    let mut i = 0;
    while i < args.len() && args[i].starts_with('-') {
        match args[i].as_str() {
            "-C" => {
                if let Some(d) = args.get(i + 1) {
                    dir = cwd.join(d);
                }
                i += 2;
            }
            "-c" | "--git-dir" | "--work-tree" | "--namespace" => i += 2,
            _ => i += 1,
        }
    }
    if args.get(i).map(String::as_str) != Some("push") {
        return None;
    }
    let rest = &args[i + 1..];
    let refuse = |what: &str| {
        Some(format!(
            "`git push` {what} is refused: every change gets its own branch and lands through its checks \
             (`land`, from a branch of a worktree of your own)."
        ))
    };
    if rest.iter().any(|a| a == "--all" || a == "--mirror") {
        return refuse("of every branch");
    }
    let deleting = rest.iter().any(|a| a == "--delete" || a == "-d");
    let mut positional = Vec::new();
    let mut j = 0;
    while j < rest.len() {
        let a = &rest[j];
        if matches!(
            a.as_str(),
            "-o" | "--push-option" | "--repo" | "--receive-pack" | "--exec"
        ) {
            j += 2;
            continue;
        }
        if !a.starts_with('-') {
            positional.push(a.as_str());
        }
        j += 1;
    }
    let here = || branch_of(&dir);
    // main and master always; the repository's own default (dev, trunk) too, read offline from origin/HEAD
    let default = default_branch_here(&dir);
    let is_main = |b: &str| matches!(b, "main" | "master") || b == default;
    let refspecs = positional.get(1..).unwrap_or(&[]);
    if refspecs.is_empty() {
        return match here() {
            Some(b) if is_main(&b) => refuse("from main"),
            _ => None,
        };
    }
    if deleting {
        return refspecs
            .iter()
            .any(|r| is_main(r.trim_start_matches("refs/heads/")))
            .then(|| "`git push --delete` of main is refused.".to_string());
    }
    for spec in refspecs {
        let spec = spec.trim_start_matches('+');
        let dest = spec.rsplit(':').next().unwrap_or(spec);
        let dest = dest.trim_start_matches("refs/heads/");
        let dest = if dest == "HEAD" || dest == "@" {
            here().unwrap_or_default()
        } else {
            dest.to_string()
        };
        if is_main(&dest) {
            return refuse("to main");
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hook, for a call whose notes to the model are not looked at.
    fn hook(input: &str) -> Option<String> {
        super::hook(input, &|_| {})
    }

    /// A clone that stays behind main.
    fn kept_behind(top: &str, behind: u32) -> Stale {
        Stale {
            top: PathBuf::from(top),
            behind,
            why: "it holds changes not committed".into(),
        }
    }

    /// A machine with no tmpfs, for the rules that are not about builds.
    fn disk() -> Builds<'static> {
        Builds {
            tmpfs: &|_| false,
            inherited: Vars::default(),
        }
    }

    fn says(command: &str, branch: &'static str) -> Option<String> {
        refused(
            command,
            Path::new("/tmp"),
            &move |_| Some(branch.to_string()),
            &|_| false,
            &|_| None,
            &|_| false,
            &disk(),
        )
    }

    /// As says, with /home/u/Projects/docs a shared clone's main checkout and every other place a worktree.
    fn says_shared(command: &str, cwd: &str) -> Option<String> {
        refused(
            command,
            Path::new(cwd),
            &|_| Some("main".into()),
            &|d: &Path| d.starts_with("/home/u/Projects/docs"),
            &|_| None,
            &|_| false,
            &disk(),
        )
    }

    #[test]
    fn writing_in_a_shared_clone_is_refused_and_a_worktree_is_not() {
        for c in [
            "git commit -m x",
            "git reset --hard origin/main",
            "git checkout old",
            "git clean -fd",
            "git add -A",
            "git stash",
            "git pull",
            "git merge feature",
        ] {
            assert!(
                says_shared(c, "/home/u/Projects/docs").is_some_and(|w| w.contains("branch NAME")),
                "refused: {c}"
            );
        }
        assert!(
            says_shared("cd /home/u/Projects/docs && git commit -m x", "/tmp").is_some(),
            "a cd moves the check"
        );
        assert!(
            says_shared("git -C /home/u/Projects/docs reset --hard", "/tmp").is_some(),
            "-C too"
        );
        for c in [
            "git status",
            "git fetch -q",
            "git log",
            "git pull --ff-only",
            "git worktree add ~/.local/share/agent-worktrees/docs/x -b x origin/main",
            "SHARED_CLONE_OK=1 git reset --hard origin/main",
            "git diff --stat",
        ] {
            assert!(
                says_shared(c, "/home/u/Projects/docs").is_none(),
                "allowed: {c}"
            );
        }
        assert!(
            says_shared("git commit -m x", "/home/u/wt/docs-branch").is_none(),
            "a worktree of its own"
        );
    }

    #[test]
    fn a_push_that_reaches_main_is_refused() {
        for c in [
            "git push origin main",
            "git push -f origin main",
            "git push origin HEAD:main",
            "git push origin +feat:refs/heads/main",
            "cd x && git push",
            "git -C ../docs push origin master",
            "git push --all",
            "GIT_TRACE=1 git push -u origin HEAD",
            "bash -c 'git push origin main'",
        ] {
            assert!(says(c, "main").is_some(), "refused: {c}");
        }
    }

    #[test]
    fn b4_and_patatt_run_but_b4_never_sends() {
        for c in [
            "b4 send",
            "b4 send --dry-run",
            "b4 -d send -o /tmp/out",
            "b4 -c key=v send",
            "cd /x && b4 send --reflect",
            "b4 ty -S",
            "b4 ty --send-email --me-too",
            "b4 pr -e -s work 123@x",
            "b4 pr --send-as-identity=work 123@x",
            "/usr/bin/b4 send",
        ] {
            assert!(
                says(c, "feat").is_some_and(|w| w.contains("sends mail")),
                "refused: {c}"
            );
        }
        for c in [
            "b4 prep --check",
            "b4 prep -n topic/x",
            "b4 trailers -u",
            "b4 am 123@x",
            "b4 shazam 123@x",
            "b4 ty --dry-run",
            "b4 pr -e -o out.mbox 123@x",
            "b4 -c key=send prep",
            "patatt sign --hook",
            "git log --grep 'b4 send'",
        ] {
            assert!(says(c, "feat").is_none(), "allowed: {c}");
        }
    }

    #[test]
    fn a_push_of_a_branch_is_not() {
        for c in [
            "git push origin feat",
            "git push -u origin HEAD",
            "git push",
            "git push origin --delete old-branch",
            "echo git push origin main",
            "git log main && git status",
            "land",
        ] {
            assert!(says(c, "feat").is_none(), "allowed: {c}");
        }
    }

    #[test]
    fn tad_sql_that_writes_is_refused() {
        for c in [
            "tad sql \"UPDATE backlog SET status = 'done' WHERE id = 'x'\"",
            "cd docs && tad sql 'insert into sources values (1)'",
            "tad sql \"SELECT 1; DELETE FROM research WHERE id = 'y'\"",
            "sh -c \"tad sql 'DROP TABLE t'\"",
        ] {
            let why = says(c, "feat").unwrap_or_default();
            assert!(why.contains("ikb set"), "refused with the way: {c}");
        }
        for c in [
            "tad sql \"SELECT * FROM backlog\"",
            "tad sql 'select id from research where note like \"%update%\"'",
            "TAD_SQL_WRITE_OK=1 tad sql \"UPDATE backlog SET device = 'x'\"",
            "tad r backlog --id x --title y",
            "ikb set backlog --key x --field status=done",
        ] {
            assert!(says(c, "feat").is_none(), "allowed: {c}");
        }
    }

    #[test]
    fn python_is_refused_wherever_it_runs() {
        for c in [
            "python3 -c 'print(1)'",
            "/usr/bin/python script.py",
            "pip install x",
            "pip3 install --user y",
            "sudo python3 x.py",
            "env FOO=1 python x",
            "timeout 10 python3 x",
            "ls | xargs -n1 python3",
            "echo $(python3 -c 1)",
            "X=\"$(python -V)\"",
            "sh -c \"python3 x\"",
            "pipx run x.py",
            "pipx install ./ours",
            "pip install dtschema",
            "python3 -m venv /tmp/v",
            "python3 -m venv ~/.local/share/venvs/x && python3 ours.py",
            "~/.local/share/venvs/x/bin/pip install -e .",
            "~/.local/share/venvs/x/bin/pip install -r req.txt",
            "~/.local/share/venvs/x/bin/python ours.py",
            "pipx install some-new-tool",
            "pipx inject dtschema requests",
            "~/.local/share/venvs/x/bin/pip install flask",
        ] {
            assert!(says(c, "feat").is_some(), "refused: {c}");
        }
        for c in [
            "grep python file",
            "echo 'python3 x'",
            "rg -n pip src",
            "cargo build --features python",
            "ls ~/.python",
            "pipx install dtschema",
            "pipx install dtschema==2025.2",
            "pipx uninstall something-old",
            "pipx inject dtschema yamllint",
            "pipx list",
            "python3 -m venv ~/.local/share/venvs/dtschema",
            "~/.local/share/venvs/dtschema/bin/pip install dtschema yamllint",
            "make dt_binding_check DT_SCHEMA_FILES=x.yaml",
            "dt-doc-validate x.yaml",
        ] {
            assert!(says(c, "feat").is_none(), "allowed: {c}");
        }
    }

    /// As says, with /home/u/Projects/docs a shared clone 3 behind its origin/main and every other place current.
    fn says_stale(command: &str, cwd: &str) -> Option<String> {
        refused(
            command,
            Path::new(cwd),
            &|_| Some("main".into()),
            &|d: &Path| d.starts_with("/home/u/Projects/docs"),
            &|d: &Path| {
                d.starts_with("/home/u/Projects/docs")
                    .then(|| kept_behind("/home/u/Projects/docs", 3))
            },
            &|_| false,
            &disk(),
        )
    }

    #[test]
    fn reading_in_a_stale_shared_clone_is_refused_and_main_is_not() {
        for c in [
            "tad q ready --for keeper",
            "cat briefs/builder.md",
            "cd /home/u/Projects/docs && tad q next",
            "grep -r x /home/u/Projects/docs/data",
            "sh -c 'cd /home/u/Projects/docs; ikb backlog --id x'",
        ] {
            let cwd = if c.starts_with("cat") || c.starts_with("tad") {
                "/home/u/Projects/docs"
            } else {
                "/tmp"
            };
            assert!(
                says_stale(c, cwd).is_some_and(
                    |w| w.contains("3 commit(s) behind") && w.contains("branch --read")
                ),
                "refused: {c}"
            );
        }
        for c in [
            "git pull --ff-only",
            "git fetch -q",
            "git show origin/main:briefs/builder.md",
            "git worktree add --detach $AGENT_WORKTREES/docs/r origin/main",
            "branch fix-x",
            "ls",
            "SHARED_CLONE_OK=1 tad q next",
        ] {
            assert!(
                says_stale(c, "/home/u/Projects/docs").is_none(),
                "allowed: {c}"
            );
        }
        assert!(
            says_stale("tad q next", "/home/u/wt/docs-r").is_none(),
            "a worktree of its own"
        );
        assert!(
            says_stale("tad q next", "/home/u/Projects/lab").is_none(),
            "a current clone"
        );
    }

    /// As says, with /home/u/Projects/loose and /home/u/Projects/ORG a place outside every clone.
    fn says_loose(command: &str, cwd: &str) -> Option<String> {
        refused(
            command,
            Path::new(cwd),
            &|_| Some("feat".into()),
            &|_| false,
            &|_| None,
            &|p: &Path| p.parent() == Some(Path::new("/home/u/Projects/ORG")),
            &disk(),
        )
    }

    #[test]
    fn a_worktree_lives_in_the_worktree_home() {
        let home = worktree_home();
        let h = home.display();
        for c in [
            "git worktree add -q --detach /home/u/Projects/linux-phone-oco/wt-keeper-1 origin/main",
            "git -C /home/u/Projects/docs worktree add ../docs-read-$(date +%s) origin/main",
            "git worktree add /tmp/x",
            "git worktree add -b x /home/u/Projects/wt-$R origin/main",
        ] {
            assert!(
                says(c, "feat").is_some_and(|w| w.contains("branch --read")),
                "refused: {c}"
            );
        }
        for c in [
            format!("git worktree add -q -b builder/x {h}/docs/builder/x origin/main"),
            format!("git -C /x worktree add --detach {h}/docs/rhizoid/int-$R v7.3"),
            "git worktree add $AGENT_WORKTREES/docs/x origin/main".to_string(),
            "git worktree list".to_string(),
            "git worktree remove /home/u/Projects/wt-old".to_string(),
        ] {
            assert!(says(&c, "feat").is_none(), "allowed: {c}");
        }
    }

    #[test]
    fn a_loose_file_under_projects_is_refused_where_the_parse_sees_it() {
        for c in [
            "echo x > /home/u/Projects/ORG/notes.md",
            "cat a >>/home/u/Projects/ORG/log",
            "cd /home/u/Projects/ORG && ls 2> err.log",
            // an unquoted > ends the word before it, wherever it stands (the Top, 2026-12-24: 0.3.138 let these by)
            "cd /home/u/Projects/ORG && echo hi>loose.txt",
            "cd /home/u/Projects/ORG && echo hi>>loose.txt",
            "cd /home/u/Projects/ORG && echo \"a b\">loose.txt",
            "cd /home/u/Projects/ORG && echo hi > loose.txt",
            "cd /home/u/Projects/ORG && echo hi 2>loose.txt",
            "cd /home/u/Projects/ORG && echo \"a>b\">loose.txt",
            "cd /home/u/Projects/ORG && >loose.txt",
            "cd /home/u/Projects/ORG && echo hi &>loose.txt",
        ] {
            assert!(
                says_loose(c, "/tmp").is_some_and(|w| w.contains("only clones live")),
                "refused: {c}"
            );
        }
        for c in [
            "echo x > /home/u/Projects/ORG/clone/notes.md",
            "make 2>&1 | tee build.log",
            "cmd > /dev/null 2>&1",
            "git clone https://example.org/x /home/u/Projects/ORG/x",
            // a quoted filter is an argument, never a redirection (the Top, 2026-12-24)
            "cd /home/u/Projects/ORG && gh pr list --json updatedAt -q '.[] | select(.updatedAt > \"2026-12-24T07:10\") | \"x\"'",
            "cd /home/u/Projects/ORG && awk '$3 > 10 { print $1 }' f",
        ] {
            assert!(says_loose(c, "/tmp").is_none(), "allowed: {c}");
        }
    }

    /// `tee` writes each file it is given (the Top, 2026-12-24: "tee is a way of writing it still doesn't see").
    #[test]
    fn what_tee_writes_is_a_write() {
        for c in [
            "echo x | tee /home/u/Projects/ORG/loose.txt",
            "echo x | tee -a /home/u/Projects/ORG/loose.txt",
            "echo x | tee --append /tmp/a /home/u/Projects/ORG/loose.txt",
            "echo x | sudo tee -- /home/u/Projects/ORG/loose.txt >/dev/null",
            "cd /home/u/Projects/ORG && echo x | tee loose.txt",
        ] {
            assert!(
                says_loose(c, "/tmp").is_some_and(|w| w.contains("only clones live")),
                "refused: {c}"
            );
        }
        for c in [
            "make 2>&1 | tee build.log",
            "cd /home/u/Projects/ORG && echo x | tee /dev/null",
            "cd /home/u/Projects/ORG && echo x | tee -a -",
            "echo x | tee /home/u/Projects/ORG/clone/notes.md",
        ] {
            assert!(says_loose(c, "/tmp").is_none(), "allowed: {c}");
        }
    }

    fn assert_python(command: &str) {
        assert!(
            says(command, "feat").is_some_and(|w| w.contains("no Python")),
            "refused: {command}"
        );
    }

    /// Where the shell takes `'` as plain text - `${x:-...}` in double quotes or a here-document - what stands
    /// between them runs; and a process substitution runs wherever the word is unquoted (review, 2026-12-24).
    #[test]
    fn quotes_inside_braces_in_quotes_are_text() {
        for c in [
            r#"echo "${x:-'$(python3 -V)'}""#,
            r#"echo "${x:-"'$(python3 -V)'"}""#,
            "cat <<EOF\n${x:-'$(python3 -V)'}\nEOF",
            "echo $(( '$(python3 -V)' ))",
            "echo ${x:-<(python3 -V)}",
            "x=a; echo ${x#<(python3 -V)}",
            "export x=<(python3 -V)",
            "echo foo<(python3 -V)",
        ] {
            assert_python(c);
        }
        // the grammar takes no substitution in a bare assignment: refused unread, never let by
        assert!(says("x=<(python3 -V)", "feat").is_some());
        assert!(says(r#"echo "${x:='$(git push origin main)'}""#, "feat")
            .is_some_and(|w| w.contains("to main")));
        // (`"${x:-it's}"` stays refused unread: `bash -n` itself does not take it)
        for c in [
            "cat <<EOF\n${x:-it's}\nEOF",
            "echo ${x:-'$(python3 -V)'}",
            r#"x=a; echo "${x#'$(python3 -V)'}""#,
            r#"echo "${x:-<(python3 -V)}""#,
        ] {
            assert_eq!(says(c, "feat"), None, "allowed: {c}");
        }
    }

    /// A line cannot crash the guard into letting it run: a deep one is read on a stack that holds it, a deeper
    /// one is refused (Claude Code blocks on exit 2 alone, so a crash is a pass).
    #[test]
    fn a_line_that_nests_deep_is_judged_or_refused() {
        let braces = format!("python3 x; {}ls;{}", "{ ".repeat(2000), " };".repeat(2000));
        assert_python(&braces);
        let bangs = format!("python3 x; [[ {}-n x ]]", "! ".repeat(5000));
        assert!(says(&bangs, "feat").is_some_and(|w| w.contains("nests too deep")));
    }

    /// A line the guard cannot read is refused saying which of three it was, and what to do instead.
    #[test]
    fn a_refusal_of_an_unread_line_names_why_and_the_way_round() {
        let deep = "( ".repeat(5001);
        let long = || {
            std::thread::sleep(Duration::from_secs(60));
            None
        };
        for (why, which) in [
            (says("echo 'a", "feat"), "it does not parse"),
            (says(&deep, "feat"), "it nests too deep"),
            (Some(unreadable(Unread::Slow)), "past the deadline"),
            (
                judged(Duration::from_millis(50), long).expect("no crash"),
                "past the deadline",
            ),
        ] {
            let why = why.expect(which);
            assert!(why.contains(which), "{which}: {why}");
            assert!(
                why.contains("script file") && why.contains("simpler commands"),
                "{why}"
            );
        }
    }

    /// A hook that runs out of its time lets the call by, so the guard refuses before: one deadline for the whole
    /// of a call, however many lines it reads, under what the hook is given. A panic is no verdict at all.
    #[test]
    fn a_judging_has_one_deadline_and_a_panic_is_a_crash() {
        let wait = Duration::from_millis(50);
        assert_eq!(judged(wait, || panic!("x")), Err(Crashed));
        assert_eq!(judged(wait, || None), Ok(None));
        let hook = crate::adapter::HOOKS
            .iter()
            .find(|h| h.subcommand == "guard")
            .expect("the guard's hook");
        assert!(HOOK_PATIENCE < Duration::from_secs(hook.timeout.into()));
    }

    /// A `cd` in a pipeline's member stays in it; only the last may move the shell that holds it (zsh runs that one
    /// there).
    #[test]
    fn a_cd_in_a_pipeline_stays_in_its_member() {
        for c in [
            "cd /tmp | cat; echo x > loose.txt",
            "{ cd /tmp; } | cat; echo x > loose.txt",
            "echo | cd /tmp | cat; echo x > loose.txt",
        ] {
            assert!(
                says_loose(c, "/home/u/Projects/ORG").is_some(),
                "refused: {c}"
            );
        }
        for c in [
            "echo | cd /tmp; echo x > loose.txt",
            "cd /tmp && echo x > loose.txt | cat",
        ] {
            assert!(
                says_loose(c, "/home/u/Projects/ORG").is_none(),
                "allowed: {c}"
            );
        }
    }

    /// fish runs `{ ... }` as a block, the braces against a word or apart from it.
    #[test]
    fn a_fish_block_hides_no_command() {
        for c in [
            "fish -c 'true; {python3 x}'",
            "fish -c '{python3 x}'",
            "fish -c 'not {python3 x}'",
            "fish -c '{{python3 x}}'",
            "fish -c '{echo {a,b}; python3 x}'",
        ] {
            assert_python(c);
        }
        for c in [
            "fish -c '{ git push origin main}'",
            "fish -c '{git push origin main}'",
        ] {
            assert!(
                says(c, "feat").is_some_and(|w| w.contains("to main")),
                "refused: {c}"
            );
        }
        assert!(says_loose(
            "fish -c '{echo x} > /home/u/Projects/ORG/loose.txt'",
            "/tmp"
        )
        .is_some());
        for c in [
            "fish -c 'echo {python3,x}'",
            "fish -c '{echo {a,python3}}'",
            "fish -c 'echo a{b}python3 \"{\" python3 \"}\"'",
        ] {
            assert_eq!(says(c, "feat"), None, "allowed: {c}");
        }
    }

    /// fish is the login shell: its own text is read by its statements, not by bash's grammar.
    #[test]
    fn fish_text_is_read_as_fish() {
        for c in [
            "fish -c 'echo (date)'",
            "fish -c 'for f in *.rs; echo $f; end'",
            "fish -c 'if test -f x; echo python3; else; echo z; end'",
            "fish -c 'set x (ls); and echo $x # python3'",
        ] {
            assert_eq!(says(c, "feat"), None, "allowed: {c}");
        }
        for c in [
            "fish -c 'python3 x.py'",
            "fish -c 'echo (python3 -V)'",
            "fish -c 'echo \"$(python3 -V)\"'",
            "fish -c 'for f in a; python3 $f; end'",
            "fish -c 'true; and python3 x'",
            "fish -c 'if not python3 x; end'",
            "fish -c 'begin; ls | python3; end'",
        ] {
            assert_python(c);
        }
        assert!(says("fish -c 'git push origin main'", "feat").is_some());
        for c in [
            "fish -c 'echo x > /home/u/Projects/ORG/loose.txt'",
            "fish -c 'begin; echo; end > /home/u/Projects/ORG/loose.txt'",
            "fish -c 'cd /home/u/Projects/ORG; echo x | tee loose.txt'",
        ] {
            assert!(
                says_loose(c, "/tmp").is_some_and(|w| w.contains("only clones live")),
                "refused: {c}"
            );
        }
    }

    /// `>&FILE` writes the file, with descriptor 1 or none - and, in zsh, with any.
    #[test]
    fn output_duplicated_onto_a_file_is_a_write() {
        for c in [
            "echo hi 1>&/home/u/Projects/ORG/loose.txt",
            "cd /home/u/Projects/ORG && echo hi 1>&loose.txt",
            "cd /home/u/Projects/ORG && echo hi 2>&loose.txt",
        ] {
            assert!(says_loose(c, "/tmp").is_some(), "refused: {c}");
        }
        let projects = PathBuf::from(std::env::var("HOME").expect("HOME")).join("Projects");
        let under = |p: &Path| p.starts_with(&projects);
        assert!(refused(
            "echo hi >& $HOME/Projects/loose.txt",
            Path::new("/tmp"),
            &|_| None,
            &|_| false,
            &|_| None,
            &under,
            &disk(),
        )
        .is_some());
        for c in ["make 2>&1", "echo x >&2", "exec 3>&-", "echo x >&$fd"] {
            assert!(
                says_loose(c, "/home/u/Projects/ORG").is_none(),
                "allowed: {c}"
            );
        }
    }

    /// A `cd` in a subshell or a substitution is its own: the shell that holds it stays where it was.
    #[test]
    fn a_cd_in_a_subshell_stays_in_it() {
        for c in [
            "cat > loose.txt <<EOF\n$(cd /tmp)\nEOF",
            "echo $(cd /tmp) > loose.txt",
            "echo `cd /tmp` > loose.txt",
            "echo <(cd /tmp) > loose.txt",
            "(cd /tmp); echo x > loose.txt",
            "cd /tmp & echo x > loose.txt",
        ] {
            assert!(
                says_loose(c, "/home/u/Projects/ORG").is_some(),
                "refused: {c}"
            );
        }
        for c in [
            "(cd /tmp && echo x > loose.txt)",
            "echo $(cd /tmp; echo x > loose.txt)",
            "cd /tmp && echo x > loose.txt",
            "(cd /tmp; (echo x > loose.txt))",
            "{ cd /tmp; }; echo x > loose.txt",
        ] {
            assert!(
                says_loose(c, "/home/u/Projects/ORG").is_none(),
                "allowed: {c}"
            );
        }
    }

    /// What the grammar reads and a reader by characters did not: each of these writes or runs.
    #[test]
    fn what_a_compound_command_holds_is_judged() {
        for c in [
            "echo x >& /home/u/Projects/ORG/loose.txt",
            "for f in a; do echo x > /home/u/Projects/ORG/loose.txt; done",
            "{ echo x; } > /home/u/Projects/ORG/loose.txt",
        ] {
            assert!(
                says_loose(c, "/tmp").is_some_and(|w| w.contains("only clones live")),
                "refused: {c}"
            );
        }
        for c in [
            "if true; then python3 x.py; fi",
            "while read f; do pip install $f; done < list",
        ] {
            assert!(
                says(c, "feat").is_some_and(|w| w.contains("no Python")),
                "refused: {c}"
            );
        }
    }

    /// As says, with /tmp and /dev/shm a tmpfs and every other place on disk; `env` is what the hook got.
    fn says_tmpfs(command: &str, cwd: &str, env: &[(&str, &str)]) -> Option<String> {
        let tmpfs = |p: &Path| p.starts_with("/tmp") || p.starts_with("/dev/shm");
        refused(
            command,
            Path::new(cwd),
            &|_| Some("feat".into()),
            &|_| false,
            &|_| None,
            &|_| false,
            &Builds {
                tmpfs: &tmpfs,
                inherited: Vars::inherited(
                    env.iter()
                        .map(|(name, value)| ((*name).into(), (*value).into())),
                ),
            },
        )
    }

    #[test]
    fn a_build_on_a_tmpfs_is_refused() {
        for c in [
            "cargo build",
            "cargo t -q",
            "cargo +1.88.0 clippy --all-targets -- -D warnings",
            "cargo --locked check",
            "cargo nextest run",
            "cargo doc --no-deps",
            "cargo bench",
            "cargo run -q -- --help",
            "timeout -k 30s 30m cargo test 2>&1 | tail -5",
            "~/.cargo/bin/cargo r",
            "cargo install --path .",
            "sh -c 'cargo build'",
            "fish -c 'cargo build'",
        ] {
            let why = says_tmpfs(c, "/tmp/x", &[]).unwrap_or_default();
            assert!(
                why.contains("on a tmpfs") && why.contains("CARGO_TARGET_DIR=$AGENT_BUILD/target"),
                "refused with the way: {c}: {why}"
            );
        }
        for c in [
            "cd /tmp/x && cargo build",
            "mkdir -p /tmp/new && cd /tmp/new && cargo build",
            "(cd /dev/shm/x; cargo build)",
            "CARGO_TARGET_DIR=/tmp/t cargo build",
            "env CARGO_TARGET_DIR=/tmp/t cargo test",
            "CARGO_TARGET_DIR=/tmp/t timeout 600 cargo test",
            "export CARGO_TARGET_DIR=/tmp/t; cargo build",
            "export CARGO_TARGET_DIR=/tmp/t && sh -c 'cargo build'",
            "cargo build --target-dir /tmp/t",
            "cargo build --target-dir=/tmp/t",
            "cargo build --manifest-path /tmp/x/Cargo.toml",
            "cargo -C /tmp/x build",
            "S=/tmp/s; cd $S/wt && cargo build",
            "S=/tmp/s; CARGO_TARGET_DIR=${S}/t cargo build",
            "T=/tmp/s && mkdir -p $T && cd \"$T\" && cargo test",
            "cd /tmp/x && CARGO_TARGET_DIR=$PWD/target cargo build",
            "cargo build --target-dir /tmp/t-$$",
            "TMPDIR=/tmp/t cargo install ripgrep",
            "cargo install ripgrep --version 1.0.0 --target-dir /tmp/t",
            "cargo install ripgrep --root /home/u/r --target-dir /tmp/t",
            "CARGO_TARGET_DIR=/tmp/t cargo install ripgrep",
            "cargo install --path /tmp/x",
        ] {
            assert!(
                says_tmpfs(c, "/home/u/wt", &[]).is_some_and(|w| w.contains("on a tmpfs")),
                "refused: {c}"
            );
        }
        // what the hook itself inherited, every command of the session has
        assert!(says_tmpfs(
            "cargo build",
            "/home/u/wt",
            &[("CARGO_TARGET_DIR", "/tmp/t")]
        )
        .is_some());
    }

    #[test]
    fn a_build_on_disk_or_one_that_cannot_be_told_is_not() {
        for c in [
            "cargo build",
            "cargo test -q",
            "cargo run -- --target-dir /tmp/x",
            "CARGO_TARGET_DIR=$AGENT_BUILD/target cargo build",
            // only the binaries land under --root: what fills memory is where it is built
            "cargo install ripgrep --root /tmp/r",
            "CARGO_INSTALL_ROOT=/tmp/r cargo install ripgrep",
            "cargo install --path . --root /tmp/r",
            // back where it was, which only the shell knows
            "cd /tmp/s && ls; cd - >/dev/null; cargo test",
        ] {
            assert_eq!(says_tmpfs(c, "/home/u/wt", &[]), None, "allowed: {c}");
        }
        for c in [
            "CARGO_TARGET_DIR=$AGENT_BUILD/target cargo build",
            "env CARGO_TARGET_DIR=/home/u/t cargo test",
            "export CARGO_TARGET_DIR=$AGENT_BUILD/t && cargo build",
            "export CARGO_TARGET_DIR=/home/u/t; sh -c 'cargo build'",
            "CARGO_TARGET_DIR=/home/u/t sh -c 'cargo build'",
            "cargo build --target-dir ~/t",
            "cd /home/u/wt && cargo build",
            "cargo build --manifest-path /home/u/wt/Cargo.toml",
            // builds nothing
            "cargo fmt --check",
            "cargo metadata --format-version 1",
            "cargo --version",
            "cargo build --help",
            "cargo clippy --version",
            "cargo install --list",
            // its build goes to TMPDIR, which the session's start puts on disk
            "cargo install ripgrep",
            // not this shell's, or not run
            "ssh host cargo build",
            "echo cargo build",
            // where, only the shell knows
            "cd $W && cargo build",
            "cd \"$(git rev-parse --show-toplevel)\" && cargo build",
            "W=$(mktemp -d); cd $W && cargo build",
            "CARGO_TARGET_DIR=$T cargo build",
            "cargo build --target-dir `cat where`",
        ] {
            assert_eq!(says_tmpfs(c, "/tmp/x", &[]), None, "allowed: {c}");
        }
        assert_eq!(
            says_tmpfs(
                "cargo build",
                "/tmp/x",
                &[("CARGO_TARGET_DIR", "/home/u/t")]
            ),
            None,
            "inherited"
        );
        // an export stays in its subshell, and an unset ends it
        for c in [
            "(export CARGO_TARGET_DIR=/tmp/t); cargo build",
            "export CARGO_TARGET_DIR=/tmp/t; unset CARGO_TARGET_DIR; cargo build",
        ] {
            assert_eq!(says_tmpfs(c, "/home/u/wt", &[]), None, "allowed: {c}");
        }
    }

    /// A member builds into its workspace's target, which is what is judged.
    #[test]
    fn the_target_judged_is_the_workspaces_own() {
        let root = std::env::temp_dir().join(format!("guard-workspace-{}", std::process::id()));
        let member = root.join("crates/a");
        std::fs::create_dir_all(&member).expect("fixture");
        std::fs::write(
            root.join("Cargo.toml"),
            "[workspace]\nmembers = [\"crates/a\"]\n",
        )
        .expect("fixture");
        std::fs::write(member.join("Cargo.toml"), "[package]\nname = \"a\"\n").expect("fixture");
        let target = root.join("target");
        let tmpfs = |p: &Path| p == target;
        let says = |command: &str| {
            refused(
                command,
                &member,
                &|_| None,
                &|_| false,
                &|_| None,
                &|_| false,
                &Builds {
                    tmpfs: &tmpfs,
                    inherited: Vars::default(),
                },
            )
        };
        let here = says("cargo build");
        let by_manifest = says("cargo test --manifest-path Cargo.toml");
        std::fs::remove_dir_all(&root).expect("fixture");
        assert!(here.is_some(), "from a member");
        assert!(by_manifest.is_some(), "by its manifest");
    }

    /// A tmpfs is told by the filesystem, of the nearest ancestor that is there; what cannot be told is none.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_tmpfs_is_told_by_its_filesystem() {
        assert!(on_tmpfs(Path::new("/dev/shm/not-there/target")));
        assert!(!on_tmpfs(Path::new("/proc/not-there")));
        assert!(!on_tmpfs(Path::new("not-there")));
    }

    #[test]
    fn cd_home_goes_home() {
        let home = std::env::var("HOME").unwrap();
        for w in ["~", "$HOME", "${HOME}"] {
            assert_eq!(expand_path(w, Path::new("/x")), PathBuf::from(&home));
        }
        assert_eq!(
            expand_path("~/a", Path::new("/x")),
            PathBuf::from(&home).join("a")
        );
        assert_eq!(expand_path("a", Path::new("/x")), PathBuf::from("/x/a"));
        // a stale clone left by `cd ~` is left: the next command does not run there
        let r = refused(
            "cd ~ && cat f",
            Path::new("/home/u/Projects/docs"),
            &|_| Some("main".into()),
            &|_| true,
            &|d: &Path| {
                d.starts_with("/home/u/Projects/docs")
                    .then(|| kept_behind("/d", 1))
            },
            &|_| false,
            &disk(),
        );
        assert!(r.is_none(), "{r:?}");
    }

    #[test]
    fn bash_and_reads_are_read_and_nothing_else() {
        assert!(
            hook(r#"{"tool_name":"Write","tool_input":{"command":"pip install x"}}"#).is_none()
        );
        assert!(hook(r#"{"tool_name":"Bash","tool_input":{"command":"pip install x"}}"#).is_some());
        // a watcher runs a shell line too; its end is the harness's
        let watch = r#"{"tool_name":"Monitor","tool_input":{"command":"pip install x"}}"#;
        assert!(hook(watch).is_some());
        let watch = r#"{"tool_name":"Monitor","tool_input":{"command":"tail -f log"}}"#;
        assert!(hook(watch).is_none());
        assert!(hook("not json").is_none());
    }

    #[test]
    fn a_background_job_without_an_end_is_refused_at_the_hook() {
        let event = |command: &str, background: serde_json::Value| {
            serde_json::json!({"tool_name": "Bash", "cwd": "/tmp",
                "tool_input": {"command": command, "run_in_background": background}})
            .to_string()
        };
        let hung = "docker run --rm lem ./prove.sh";
        for bg in [serde_json::json!(true), serde_json::json!("true")] {
            let why = hook(&event(hung, bg)).expect("refused in the background");
            assert!(why.contains("without an end"), "{why}");
        }
        assert_eq!(
            hook(&event(hung, serde_json::json!(false))),
            None,
            "a foreground call"
        );
        assert_eq!(
            hook(&event(
                "timeout -k 30s 30m make test",
                serde_json::json!(true)
            )),
            None
        );
        // a graver refusal comes first
        let push = hook(&event("git push origin main", serde_json::json!(true))).expect("refused");
        assert!(!push.contains("without an end"), "{push}");
    }

    #[test]
    fn a_session_starts_only_under_the_agreed_name() {
        for good in [
            "b-rio-pp--builder--rust-ide-one--pacman-packages",
            "lc-gr-o--lane-coordinator--git-rhizoid--owner",
            "c-t-o--coordinator--top--owner",
        ] {
            assert!(agreed_title(good), "{good}");
        }
        for bad in [
            "rhizoid builder: follow matches idealkb 0.36.2",
            "rhizoid-coordinator",
            "b--builder--rhizoid",
            "b---builder--rhizoid--x",
            "B--builder--rhizoid--x",
            "b--builder--rhizoid--x--y",
            "",
        ] {
            assert!(!agreed_title(bad), "{bad}");
        }
        let start = |tool: &str, input: &str| {
            hook(&format!(r#"{{"tool_name":"{tool}","tool_input":{input}}}"#))
        };
        let refused = start(SESSION_START, r#"{"title":"rhizoid builder"}"#).unwrap();
        assert!(
            refused.contains("ikb name --role R --purpose ID"),
            "{refused}"
        );
        assert!(refused.contains("ABBR--ROLE--DOMAIN--PURPOSE"), "{refused}");
        assert!(start(SESSION_HAND_OFF, r#"{"title":"fix the land"}"#).is_some());
        assert!(start(SESSION_START, r#"{"title":"b-l-f--builder--land--fix"}"#).is_none());
        // a proposal started by its id carries no title
        assert!(start(SESSION_START, r#"{"proposal_id":"p1"}"#).is_none());
    }
}
