//! ideal-agent's command line, declared once with argenv: every command and every input it reads. The
//! parsing, the help, the shell completions and the man page all come from these declarations.
use argenv_resolve::*;

// the commands' and inputs' summaries say the ideas their commands realise
ideal_agent::realises!(
    ideal_agent::ideas::D_2026_12_08_THE_IDE_AT_THE_MOMENT,
    "1f4d1b701081e009"
);
ideal_agent::realises!(
    ideal_agent::ideas::D_2026_12_08_RUST_THROUGH_THE_IDE,
    "3198e64a0687a5ba"
);
ideal_agent::realises!(
    ideal_agent::ideas::D_2026_12_08_THE_IDEA_PINNED_IN_THE_CODE,
    "2a396822aab992e3"
);
ideal_agent::realises!(
    ideal_agent::ideas::D_2026_12_08_A_DATA_FILE_NAMES_ITS_GENERATED_SCHEMA,
    "db4245059bee5e0c"
);
ideal_agent::realises!(
    ideal_agent::ideas::D_2026_12_08_A_REFUSED_SCHEMA_ESCALATES_TO_ITS_PRODUCER,
    "39f8498fae9697b0"
);

/// Every command.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    Guard,
    Start,
    Role,
    Practices,
    Prune,
    LayoutCheck,
    ShellLogic,
    IdeUse,
    IdeHint,
    Precompact,
    Stop,
    Moment,
    Ideas,
    Adapter,
    Schemas,
    ChecksDeclared,
    Land,
    Completions,
    Man,
}

impl Command {
    pub const ALL: &'static [Command] = &[
        Command::Guard,
        Command::Start,
        Command::Role,
        Command::Practices,
        Command::Prune,
        Command::LayoutCheck,
        Command::ShellLogic,
        Command::IdeUse,
        Command::IdeHint,
        Command::Precompact,
        Command::Stop,
        Command::Moment,
        Command::Ideas,
        Command::Adapter,
        Command::Schemas,
        Command::ChecksDeclared,
        Command::Land,
        Command::Completions,
        Command::Man,
    ];

    /// How it is typed.
    pub const fn token(self) -> &'static str {
        match self {
            Command::Guard => "guard",
            Command::Start => "start",
            Command::Role => "role",
            Command::Practices => "practices",
            Command::Prune => "prune",
            Command::LayoutCheck => "layout-check",
            Command::ShellLogic => "shell-logic",
            Command::IdeUse => "ide-use",
            Command::IdeHint => "ide-hint",
            Command::Precompact => "precompact",
            Command::Stop => "stop",
            Command::Moment => "moment",
            Command::Ideas => "ideas",
            Command::Adapter => "adapter",
            Command::Schemas => "schemas",
            Command::ChecksDeclared => "checks-declared",
            Command::Completions => "completions",
            Command::Land => "land",
            Command::Man => "man",
        }
    }

    /// One line for the help and the man page.
    pub const fn summary(self) -> &'static str {
        match self {
            Command::Guard => "PreToolUse hook: read the event on standard input; refuse (exit 2, the reason on standard error) a Bash command that pushes to main, writes through tad sql, runs Python (the distro-packaged b4 and patatt let through) or sends mail with b4, and a command or a Read, Grep or Glob in a shared clone behind its origin/main; a git worktree add outside the worktree home; a file written under ~/Projects outside a git working tree; a `land` whose branch adds a data file naming no schema or changes one off its schema (schemas --changed-from origin/main)",
            Command::Start => "SessionStart hook (the event on standard input): a resumed or compacted session's role and practices again, or a role given by --agent; at a new start only where they come from",
            Command::Role => "UserPromptSubmit hook (the event on standard input): at a session's first prompt, the role its brief names (Role: NAME) - its card and only its practices - or every practice when none is named",
            Command::Practices => "The practices, numbered, each with why and for whom - live from ideal-agent's main, else the installed copy",
            Command::Prune => "What agents leave behind, nothing written to for 3 days: build run folders (~/.cache/agent-build/RUN) and clean linked worktrees of the clones under ~/Projects - removed (now) or shown (show); a worktree with uncommitted changes is kept and named. The session start runs `prune now` once a day",
            Command::LayoutCheck => "Check the repository here against its README's ## Map: every tracked top-level folder (dot-folders and LICENSES aside) has a README.md and a Map line `NAME/`, and the Map names no folder that is gone; exit 1 naming each, for a CI step",
            Command::ShellLogic => "Measure logic in shell (practice 21) in the repository here: each tracked file that can carry shell - a .sh, .bash or a script kept as .sh.txt, an .awk program, and Rust outside its tests whose string literals hold a script - with a loop, a function, sed, awk or jq is named, and the share printed; a file with the line `# shell-logic: phone-side` (in Rust `// shell-logic: phone-side`) is counted apart. With --since REF, the files added or changed since REF (where it parted from HEAD) are read - an added one whole, a changed or renamed one by what the change adds (a loop, function, sed, awk or jq it now holds more times than before, in its text or its script literals; logic it had before is said as old, never failed) - and the run exits 1 when one adds logic and is not phone-side, for a CI step",
            Command::IdeUse => "Measure whether sessions work on Rust through the IDE, from their Claude Code transcripts (with their subagents): per session that worked on Rust, one line of key=value counts - calls to rust-ide-one's bridge and the LSP tool (ide, rename), Edit or Write on .rs (rust-edits), .rs changed by shell: sed or perl in place, a redirect or tee (rust-shell-edits), sed or perl in place on any file (in-place), grep, rg or Grep on Rust (rust-searches) - then a summary line. The sessions written to in the last --days (1), or the one --session names. With --check, exit 1 when a session changed Rust by shell",
            Command::IdeHint => "ide-hint's note alone (the hooks call `moment`, whose built-in row it is; kept for a hand run and its tests): after a text search on Rust in a session that has called no IDE tool yet, or a .rs file changed by shell, add a note naming the IDE call that answers it and how to load the deferred tools (decision 2026-12-08-the-ide-at-the-moment); never refuses",
            Command::Precompact => "PreCompact hook (the event on standard input): tell the summary to keep the session's task - its role, the brief's Name and Brief path, the places it worked in with their branch and what is not landed there, the step in hand and what is owed to whom (backlog item precompact-keeps-task); its standard output becomes the summary's instructions",
            Command::Stop => "Stop hook (the event on standard input): when a place the session wrote in (Edit, Write, NotebookEdit) holds changes not committed or commits not on origin/main, keep the turn going once with a reason naming them - land, or say why they stay (backlog item guard-stop-unlanded); the same state is named once, and never while already continuing from a Stop hook",
            Command::Moment => "PostToolUse hook (the event on standard input): each way bound to this act's moment in the plugin's data/moments.json said as added context - its words and its practice, once per session or at every such act; a row built in (ide-hint) by its own condition (backlog item ways-at-their-moment); never refuses",
            Command::Ideas => "The ideas of the base pinned in its code (decision 2026-12-08-the-idea-pinned-in-the-code): --write writes crates/idea-pins/src/ideas.rs, a stamp per decision, practice and moment; --check names each realises! pin whose idea moved (both stamps and how to read the change), each citation of a superseded, retired or unknown idea, and a stale ideas.rs, exit 1; --diff ID shows the idea as pinned beside the idea now; --stamp prints each idea's stamp; --realised each idea's pins",
            Command::Adapter => "Claude Code's adapter rendered from the program: hooks/hooks.json from its typed hook list, .claude-plugin/plugin.json and marketplace.json with its version; --write writes them, --check exits 1 naming each that differs",
            Command::Schemas => "Each data file of our own formats (TOML, JSON, YAML, EDN) names the schema generated from its types and keeps to it (the canon's practice schema-from-the-types; decision 2026-12-08-a-data-file-names-its-generated-schema): one line per file that does not; a URL into this repository is read from the working tree, one into another from its clone under ~/Projects at that ref, then the network; a tool's own file and a tad base's data rows are not asked. With --changed-from REF only the files changed since REF, and one naming no schema refused only when the change adds it. --check exits 1 on a refusal; the guard runs it before `land`. Each refused file names its producer, the item there and its owner, to escalate to (this base's producers rows; decision 2026-12-08-a-refused-schema-escalates-to-its-producer)",
            Command::ChecksDeclared => "Whether the repository declares its checks once (backlog item checks-declared-once): its Makefile has land-check - what land's local route runs on the merged tree - and every step of a workflow run on pull requests that runs a command runs only `make land-check` (a `uses:` step, checkout or a toolchain, is let be); one line per place that keeps a second list. --check exits 1 on one",
            Command::Completions => "Print shell completions: bash, zsh, fish or nushell",
            Command::Land => "Land the current branch (the shell land of lab-machine, moved into Rust): refuse what cannot land (work by hand not recorded, no glimpse, lines main changed put back, a stale tree, a licence mark or REUSE file added, a workflow actionlint refuses, a title not conventional), push it, open or reuse its pull request, then by the route: github - wait for every check (one re-run of a check stuck past its usual time, a release bot's held runs approved) and squash-merge there; local - under the repository's landing lock, squash it onto origin/main (or keep its commits, --keep-commits), write Checked-tree and Checked-with on the commit and push it to the pull request's branch first, so GitHub's checks run on it while make land-check runs on that tree in a fresh worktree with the toolchain its rust-toolchain.toml pins (fetched from Rust's dist server, sha256-checked, into land's cache when the installed rustc is not the pin); post the status land/check (failure when the local check fails), wait for GitHub's checks on that commit, and move GitHub's main to it when both passed (decision 2026-12-09-land-merges-locally-github-a-mirror). Then main read back here, a tag moved where asked, and the release: a repository released here (a release-plz config, no release-plz workflow) gets its release PR made by release-plz release-pr with this token, landed by its route, then release-plz release on main (tags, GitHub release, cargo publish with the crates.io token `cargo login` placed); else a bot's release PR landed",
            Command::Man => "Print the man page",
        }
    }

    pub fn parse(token: &str) -> Option<Command> {
        Command::ALL.iter().copied().find(|c| c.token() == token)
    }
}

impl serde::Serialize for Command {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.token())
    }
}

contract! {
    /// A file to read the practices from instead.
    FROM: String, Command = Input {
        key:         "from",
        ty:          Type::Path,
        subcommands: &[Command::Start, Command::Role, Command::Practices],
        arg:         Some(Arg { value_name: "FILE", ..Arg::long("from") }),
        summary:     "Read the practices from this file (one JSON object per line) instead of ideal-agent's main",
        ..Input::EMPTY
    };
    /// Where the plugin is installed.
    PLUGIN_ROOT: String, Command = Input {
        key:         "plugin_root",
        ty:          Type::Path,
        subcommands: &[Command::Start, Command::Role, Command::Practices, Command::Moment, Command::Precompact],
        env:         Some(Env { name: "CLAUDE_PLUGIN_ROOT", ..Env::EMPTY }),
        summary:     "Where Claude Code installed the plugin: its data/practices.json is read when main cannot be reached, its data/moments.json by moment, and its agents/ by precompact for a subagent's card",
        ..Input::EMPTY
    };
    /// Where Claude Code keeps what every Bash command of the session evaluates first.
    ENV_FILE: String, Command = Input {
        key:         "env_file",
        ty:          Type::Path,
        subcommands: &[Command::Start],
        env:         Some(Env { name: "CLAUDE_ENV_FILE", ..Env::EMPTY }),
        summary:     "The session's environment file (Claude Code gives it to the SessionStart hook): the start names scripts/agent-env in it, so that every Bash command has the token, the PATH, the name the work is signed with, branch and land",
        ..Input::EMPTY
    };
    /// Which shell.
    SHELL: String, Command = Input {
        key:         "shell",
        ty:          Type::Enum,
        required:    true,
        allowed:     &["bash", "zsh", "fish", "nushell"],
        subcommands: &[Command::Completions],
        arg:         Some(Arg { value_name: "SHELL", ..Arg::positional(0) }),
        summary:     "The shell to print completions for",
        ..Input::EMPTY
    };
    /// What prune does.
    MODE: String, Command = Input {
        key:         "mode",
        ty:          Type::Enum,
        required:    true,
        allowed:     &["now", "show"],
        subcommands: &[Command::Prune],
        arg:         Some(Arg { value_name: "MODE", ..Arg::positional(0) }),
        summary:     "now removes what is left behind; show only names it",
        ..Input::EMPTY
    };
    /// The commit new scripts are counted from.
    SINCE: String, Command = Input {
        key:         "since",
        ty:          Type::String,
        subcommands: &[Command::ShellLogic],
        arg:         Some(Arg { value_name: "REF", ..Arg::long("since") }),
        summary:     "Read only the files that can carry shell added or changed since this commit (from where it parted from HEAD), and fail on one whose change adds logic",
        ..Input::EMPTY
    };
    /// How far back ide-use reads.
    DAYS: String, Command = Input {
        key:         "days",
        ty:          Type::Uint,
        subcommands: &[Command::IdeUse],
        arg:         Some(Arg { value_name: "N", ..Arg::long("days") }),
        summary:     "Read the transcripts written to in the last N days (default 1)",
        ..Input::EMPTY
    };
    /// One session for ide-use.
    SESSION: String, Command = Input {
        key:         "session",
        ty:          Type::String,
        subcommands: &[Command::IdeUse],
        arg:         Some(Arg { value_name: "ID", ..Arg::long("session") }),
        summary:     "Read only the session whose id starts with this, whenever it was written",
        ..Input::EMPTY
    };
    /// Whether ide-use fails on a change to Rust by shell.
    CHECK: String, Command = Input {
        key:         "check",
        ty:          Type::Bool,
        subcommands: &[Command::IdeUse, Command::Ideas, Command::Adapter, Command::Schemas, Command::ChecksDeclared],
        arg:         Some(Arg::long("check")),
        summary:     "Check, exit 1 on what fails: ide-use, a session read that changed a .rs file by shell (decision 2026-12-08-rust-through-the-ide); ideas, a moved pin, a gone or unknown idea cited, a stale crates/idea-pins/src/ideas.rs; adapter, a file not as rendered; schemas, a data file refused; checks-declared, no land-check or a second list",
        ..Input::EMPTY
    };
    /// Whether ideas and adapter write what they generate.
    WRITE: String, Command = Input {
        key:         "write",
        ty:          Type::Bool,
        subcommands: &[Command::Ideas, Command::Adapter],
        arg:         Some(Arg::long("write")),
        summary:     "Write the generated files: crates/idea-pins/src/ideas.rs (ideas), or Claude's hooks.json, plugin.json and marketplace.json (adapter)",
        ..Input::EMPTY
    };
    /// Whether ideas prints the stamps.
    STAMP: String, Command = Input {
        key:         "stamp",
        ty:          Type::Bool,
        subcommands: &[Command::Ideas],
        arg:         Some(Arg::long("stamp")),
        summary:     "Print each idea's id and stamp, one per line",
        ..Input::EMPTY
    };
    /// Whether ideas lists the pins per idea.
    REALISED: String, Command = Input {
        key:         "realised",
        ty:          Type::Bool,
        subcommands: &[Command::Ideas],
        arg:         Some(Arg::long("realised")),
        summary:     "Print each pinned idea with the places that realise it (its realises! lines)",
        ..Input::EMPTY
    };
    /// The idea whose change ideas shows.
    DIFF: String, Command = Input {
        key:         "diff",
        ty:          Type::String,
        subcommands: &[Command::Ideas],
        arg:         Some(Arg { value_name: "ID", ..Arg::long("diff") }),
        summary:     "Show the idea ID as pinned in the code (found in git history by its stamp) beside the idea now, field by field",
        ..Input::EMPTY
    };
    /// The repository ideas and adapter work on.
    REPO: String, Command = Input {
        key:         "repo",
        ty:          Type::Path,
        subcommands: &[Command::Ideas, Command::Adapter, Command::Schemas, Command::ChecksDeclared],
        arg:         Some(Arg { value_name: "DIR", ..Arg::long("root") }),
        summary:     "The repository to read and write (default: here)",
        ..Input::EMPTY
    };
    /// The ref schemas asks the changes from.
    CHANGED_FROM: String, Command = Input {
        key:         "changed_from",
        ty:          Type::String,
        subcommands: &[Command::Schemas],
        arg:         Some(Arg { value_name: "REF", ..Arg::long("changed-from") }),
        summary:     "Ask only the data files changed since REF (its merge base with HEAD, the working tree and untracked files included); one naming no schema is refused only when added",
        ..Input::EMPTY
    };
    /// Which agent's adapter.
    TARGET: String, Command = Input {
        key:         "target",
        ty:          Type::Enum,
        required:    true,
        allowed:     &["claude"],
        subcommands: &[Command::Adapter],
        arg:         Some(Arg { value_name: "AGENT", ..Arg::positional(0) }),
        summary:     "The agent whose adapter is rendered: claude",
        ..Input::EMPTY
    };
    /// Where Claude Code keeps the transcripts.
    PROJECTS: String, Command = Input {
        key:         "projects",
        ty:          Type::Path,
        subcommands: &[Command::IdeUse],
        arg:         Some(Arg { value_name: "DIR", ..Arg::long("projects") }),
        summary:     "Where the transcripts are, one folder per project (default ~/.claude/projects)",
        ..Input::EMPTY
    };
    /// The home the default transcripts folder is under.
    HOME: String, Command = Input {
        key:         "home",
        ty:          Type::Path,
        subcommands: &[Command::IdeUse, Command::Land],
        env:         Some(Env { name: "HOME", ..Env::EMPTY }),
        summary:     "The user's home: the transcripts are under its .claude/projects unless --projects says",
        ..Input::EMPTY
    };
    /// Where ide-hint marks a session that has called the IDE.
    RUNTIME_DIR: String, Command = Input {
        key:         "runtime_dir",
        ty:          Type::Path,
        subcommands: &[Command::IdeHint, Command::Stop, Command::Moment],
        env:         Some(Env { name: "XDG_RUNTIME_DIR", ..Env::EMPTY }),
        summary:     "The user's runtime folder: ideal-agent/ide-hint/SESSION[--AGENT]/ marks what a session (or its subagent) has called and been told; without it the search note comes whole every time",
        ..Input::EMPTY
    };
    /// The clone land works in.
    LAND_DIR: String, Command = Input {
        key:         "land_dir",
        ty:          Type::Path,
        subcommands: &[Command::Land],
        arg:         Some(Arg { value_name: "REPO_DIR", ..Arg::positional(0) }),
        summary:     "The clone (or worktree) whose current branch is landed (default: here)",
        ..Input::EMPTY
    };
    /// Whether land lands only a waiting release PR.
    LAND_RELEASE_ONLY: String, Command = Input {
        key:         "release_only",
        ty:          Type::Bool,
        subcommands: &[Command::Land],
        arg:         Some(Arg::long("release")),
        summary:     "Land only the release, whatever LAND_RELEASE says: in a repository released here, make its release PR, land it and release main (or release main when no PR is due); else land a waiting release PR (release-plz or release-please), its runs held for approval approved first",
        ..Input::EMPTY
    };
    /// The tag land moves onto what landed.
    LAND_TAG: String, Command = Input {
        key:         "tag",
        ty:          Type::String,
        subcommands: &[Command::Land],
        arg:         Some(Arg { value_name: "NAME", ..Arg::long("tag") }),
        summary:     "Tag what landed NAME (force-moved, pushed) once the pull request shows merged",
        ..Input::EMPTY
    };
    /// A second tag land moves with --tag.
    LAND_MOVE: String, Command = Input {
        key:         "move",
        ty:          Type::String,
        subcommands: &[Command::Land],
        arg:         Some(Arg { value_name: "NAME", ..Arg::long("move") }),
        summary:     "With --tag, move the tag NAME too (a moving tag such as v1)",
        ..Input::EMPTY
    };
    /// Work done by hand, recorded in the same change.
    LAND_MANUAL: String, Command = Input {
        key:         "manual",
        // one action: argenv 0.4 declares a repeatable flag only as a list of allowed tokens, and an action is free text
        ty:          Type::String,
        subcommands: &[Command::Land],
        arg:         Some(Arg { value_name: "ACTION", ..Arg::long("manual") }),
        summary:     "Work done by hand, recorded with `ocoeco manual ACTION` in the same change; without it nothing is recorded",
        ..Input::EMPTY
    };
    /// Kept for old callers.
    LAND_NO_MANUAL: String, Command = Input {
        key:         "no_manual",
        ty:          Type::Bool,
        subcommands: &[Command::Land],
        arg:         Some(Arg::long("no-manual")),
        summary:     "Accepted and does nothing (kept for old callers)",
        ..Input::EMPTY
    };
    /// Which way the change reaches main.
    LAND_ROUTE: String, Command = Input {
        key:         "route",
        ty:          Type::Enum,
        allowed:     &["github", "local"],
        subcommands: &[Command::Land],
        arg:         Some(Arg { value_name: "ROUTE", ..Arg::long("route") }),
        summary:     "github: GitHub's checks and squash merge; local: checked here on the merged tree, GitHub's main moved to it. Default: the clone's `git config land.route`, else github",
        ..Input::EMPTY
    };
    /// The GitHub token land and gh use.
    GH_TOKEN: String, Command = Input {
        key:         "gh_token",
        ty:          Type::String,
        subcommands: &[Command::Land],
        env:         Some(Env { name: "GH_TOKEN", ..Env::EMPTY }),
        summary:     "The GitHub token gh uses; else read from ~/.config/ideal-agent/token (mode 600). Never printed",
        ..Input::EMPTY
    };
    /// Where cargo keeps the crates.io token `cargo login` writes.
    CARGO_HOME: String, Command = Input {
        key:         "cargo_home",
        ty:          Type::Path,
        subcommands: &[Command::Land],
        env:         Some(Env { name: "CARGO_HOME", ..Env::EMPTY }),
        summary:     "Cargo's home (default ~/.cargo): a repository released here is released only when its credentials.toml - the crates.io token `cargo login` writes, mode 600 - is there, or CARGO_REGISTRY_TOKEN is set. land asks only whether it is there, never reads it",
        ..Input::EMPTY
    };
    /// The crates.io token cargo publish may take from the environment.
    CARGO_REGISTRY_TOKEN: String, Command = Input {
        key:         "cargo_registry_token",
        ty:          Type::String,
        subcommands: &[Command::Land],
        env:         Some(Env { name: "CARGO_REGISTRY_TOKEN", ..Env::EMPTY }),
        summary:     "A crates.io token in the environment, for cargo publish under release-plz release; land asks only whether it is set, never reads or prints it",
        ..Input::EMPTY
    };
    /// Who signs the landing.
    AGENT_NAME: String, Command = Input {
        key:         "agent_name",
        ty:          Type::String,
        subcommands: &[Command::Land],
        env:         Some(Env { name: "AGENT_NAME", ..Env::EMPTY }),
        summary:     "The session that lands, written as the squash commit's Landed-by trailer (agent-env sets it); unknown when unset",
        ..Input::EMPTY
    };
    /// Whether a release PR is landed after the change.
    LAND_RELEASE: String, Command = Input {
        key:         "land_release",
        ty:          Type::String,
        subcommands: &[Command::Land],
        env:         Some(Env { name: "LAND_RELEASE", ..Env::EMPTY }),
        summary:     "1 (the default): a release PR the landing brings is landed too; anything else leaves it and says so (land --release lands it)",
        ..Input::EMPTY
    };
    /// Whether the schema check is waived.
    LAND_SCHEMA_OK: String, Command = Input {
        key:         "land_schema_ok",
        ty:          Type::String,
        subcommands: &[Command::Land],
        env:         Some(Env { name: "LAND_SCHEMA_OK", ..Env::EMPTY }),
        summary:     "1: land a branch whose data files name no schema or are off it, deliberately - name the producer's item in the commit",
        ..Input::EMPTY
    };
    /// Whether the revert guards are waived.
    LAND_REVERT_OK: String, Command = Input {
        key:         "land_revert_ok",
        ty:          Type::String,
        subcommands: &[Command::Land],
        env:         Some(Env { name: "LAND_REVERT_OK", ..Env::EMPTY }),
        summary:     "1: land a change that puts back lines main changed, or takes out what main landed lately, when that is meant",
        ..Input::EMPTY
    };
    /// Whether the licence-mark guard is waived.
    LAND_LICENCE_MARK_OK: String, Command = Input {
        key:         "land_licence_mark_ok",
        ty:          Type::String,
        subcommands: &[Command::Land],
        env:         Some(Env { name: "LAND_LICENCE_MARK_OK", ..Env::EMPTY }),
        summary:     "1: land a change that adds a licence mark (an SPDX line) or a REUSE file, for others' code keeping its own terms",
        ..Input::EMPTY
    };
    /// How far back the stale-tree guard looks.
    LAND_REVERT_WINDOW: String, Command = Input {
        key:         "land_revert_window",
        ty:          Type::String,
        subcommands: &[Command::Land],
        env:         Some(Env { name: "LAND_REVERT_WINDOW", ..Env::EMPTY }),
        summary:     "How many of main's last commits the stale-tree guard reads (20)",
        ..Input::EMPTY
    };
    /// When a watched check is looked at for a stall.
    LAND_STUCK_AFTER: String, Command = Input {
        key:         "land_stuck_after",
        ty:          Type::String,
        subcommands: &[Command::Land],
        env:         Some(Env { name: "LAND_STUCK_AFTER", ..Env::EMPTY }),
        summary:     "Seconds after which a check still in_progress with its job's log ended is re-run once (default: 3 x the median of the last 20 successful runs + 120, else 1800); 8 such looks with nothing to re-run refuse (and, when not set here, at least an hour)",
        ..Input::EMPTY
    };
    /// How long a cancelled run is waited for.
    LAND_CANCEL_WAIT: String, Command = Input {
        key:         "land_cancel_wait",
        ty:          Type::String,
        subcommands: &[Command::Land],
        env:         Some(Env { name: "LAND_CANCEL_WAIT", ..Env::EMPTY }),
        summary:     "Seconds a stuck run, cancelled, is waited for to complete before its re-run (120)",
        ..Input::EMPTY
    };
    /// Whether land rebases a repository that declares land-regen.
    LAND_REGEN: String, Command = Input {
        key:         "land_regen",
        ty:          Type::String,
        subcommands: &[Command::Land],
        env:         Some(Env { name: "LAND_REGEN", ..Env::EMPTY }),
        summary:     "0: never rebase; else a repository that declares `make land-regen` has its branch rebased on origin/main, its records and pages settled",
        ..Input::EMPTY
    };
    /// Where a pinned Rust toolchain is fetched from.
    LAND_RUST_DIST: String, Command = Input {
        key:         "land_rust_dist",
        ty:          Type::String,
        subcommands: &[Command::Land],
        env:         Some(Env { name: "LAND_RUST_DIST", ..Env::EMPTY }),
        summary:     "Rust's dist server the local route fetches a pinned toolchain from when the installed rustc is not the pin (default https://static.rust-lang.org; a file:// URL for a mirror)",
        ..Input::EMPTY
    };
    /// Whether land keeps the branch's commits as they are.
    LAND_KEEP_COMMITS: String, Command = Input {
        key:         "keep_commits",
        ty:          Type::Bool,
        subcommands: &[Command::Land],
        arg:         Some(Arg::long("keep-commits")),
        summary:     "Land the branch's commits each as it is - title, body, trailers - not one squash: main fast-forwards to them (the branch rebased on main first when it is behind), the checks run once on the final tree, every title is held to the conventional rule, and Checked-tree, Checked-with and Landed-by go on the last commit. The local route only, for now",
        ..Input::EMPTY
    };
    /// Whether land only says its version.
    LAND_VERSION: String, Command = Input {
        key:         "show_version",
        ty:          Type::Bool,
        subcommands: &[Command::Land],
        arg:         Some(Arg::long("version")),
        summary:     "Say the version land runs (`land VERSION`) - so a pin check can ask it - and change nothing, land nothing",
        ..Input::EMPTY
    };
    /// Whether land only shows its cache.
    LAND_CACHE: String, Command = Input {
        key:         "show_cache",
        ty:          Type::Bool,
        subcommands: &[Command::Land],
        arg:         Some(Arg::long("cache")),
        summary:     "Show land's cache ($XDG_CACHE_HOME/land, else ~/.cache/land: a folder per clone the local route checks in, the toolchains fetched for pins) - each entry, its size and last use, the whole against its limit - and change nothing, land nothing",
        ..Input::EMPTY
    };
    /// The size land's cache is pruned to.
    LAND_CACHE_LIMIT: String, Command = Input {
        key:         "land_cache_limit",
        ty:          Type::String,
        subcommands: &[Command::Land],
        env:         Some(Env { name: "LAND_CACHE_LIMIT", ..Env::EMPTY }),
        summary:     "The size land's cache is held to (8G; bytes, or K, M, G, T): each landing by the local route then removes what was used least lately, never what it used or another landing holds, and says so",
        ..Input::EMPTY
    };
    /// The days after which an unused cache entry goes.
    LAND_CACHE_DAYS: String, Command = Input {
        key:         "land_cache_days",
        ty:          Type::String,
        subcommands: &[Command::Land],
        env:         Some(Env { name: "LAND_CACHE_DAYS", ..Env::EMPTY }),
        summary:     "Days after which a cache entry no landing used is removed, by each landing by the local route (14)",
        ..Input::EMPTY
    };
    /// The man page's date.
    DATE: String, Command = Input {
        key:         "date",
        ty:          Type::String,
        subcommands: &[Command::Man],
        arg:         Some(Arg { value_name: "YYYY-MM-DD", ..Arg::long("date") }),
        summary:     "The man page's date, so that it is reproducible",
        ..Input::EMPTY
    };
}
