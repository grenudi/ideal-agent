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
            Command::Guard => "PreToolUse hook: read the event on standard input; refuse (exit 2, the reason on standard error) a Bash command that pushes to main, writes through tad sql, runs Python (the distro-packaged b4 and patatt let through) or sends mail with b4, and a command or a Read, Grep or Glob in a shared clone behind its origin/main that it could not bring there itself (a clean one on main it does, and says so); a git worktree add outside the worktree home; a file written under ~/Projects outside a git working tree",
            Command::Start => "SessionStart hook (the event on standard input): a resumed or compacted session's role and practices again, or a role given by --agent; at a new start only where they come from; and the red runs on main the session owns, each once (backlog item red-runs-reach-owner)",
            Command::Role => "UserPromptSubmit hook (the event on standard input): at a session's first prompt, the role its brief names (Role: NAME) - its card and only its practices - or every practice when none is named; at every prompt, the red runs on main the session owns and has not been told of",
            Command::Practices => "The practices, numbered, each with why and for whom - live from ideal-agent's main, else the installed copy",
            Command::Prune => "What agents leave behind, nothing written to for 3 days: build run folders (~/.cache/agent-build/RUN) and clean linked worktrees of the clones under ~/Projects - removed (now) or shown (show); a worktree with uncommitted changes, or with files git ignores that cargo did not build (a run's log), is kept and named. In the worktrees that stay, a cargo target nothing wrote to for a day goes too. The session start runs `prune now` once a day",
            Command::LayoutCheck => "Check the repository here against its README's ## Map: every tracked top-level folder (dot-folders and LICENSES aside) has a README.md and a Map line `NAME/`, and the Map names no folder that is gone; exit 1 naming each, for a CI step",
            Command::ShellLogic => "Measure logic in shell (practice 21) in the repository here: each tracked file that can carry shell - a .sh, .bash or a script kept as .sh.txt, an .awk program, and Rust outside its tests whose string literals hold a script - with a loop, a function, sed, awk or jq is named, and the share printed; a file with the line `# shell-logic: phone-side` (in Rust `// shell-logic: phone-side`) is counted apart. With --since REF, the files added or changed since REF (where it parted from HEAD) are read - an added one whole, a changed or renamed one by what the change adds (a loop, function, sed, awk or jq it now holds more times than before, in its text or its script literals; logic it had before is said as old, never failed) - and the run exits 1 when one adds logic and is not phone-side, for a CI step",
            Command::IdeUse => "Measure whether sessions work on Rust through the IDE, from their Claude Code transcripts (with their subagents): per session that worked on Rust, one line of key=value counts - calls to rust-ide-one's bridge and the LSP tool (ide, rename), Edit or Write on .rs (rust-edits), .rs changed by shell: sed or perl in place, a redirect or tee (rust-shell-edits), sed or perl in place on any file (in-place), grep, rg or Grep on Rust (rust-searches) - then a summary line. The sessions written to in the last --days (1), or the one --session names. With --check, exit 1 when a session changed Rust by shell",
            Command::IdeHint => "ide-hint's note alone (the hooks call `moment`, whose built-in row it is; kept for a hand run and its tests): after a text search on Rust in a session that has called no IDE tool yet, or a .rs file changed by shell, add a note naming the IDE call that answers it and how to load the deferred tools (decision 2026-12-08-the-ide-at-the-moment); never refuses",
            Command::Precompact => "PreCompact hook (the event on standard input): tell the summary to keep the session's task - its role, the brief's Name and Brief path, the places it worked in with their branch and what is not landed there, the step in hand and what is owed to whom (backlog item precompact-keeps-task); its standard output becomes the summary's instructions",
            Command::Stop => "Stop hook (the event on standard input): when a place the session wrote in (Edit, Write, NotebookEdit) holds changes not committed or commits not on origin/main, keep the turn going once with a reason naming them - land, or say why they stay (backlog item guard-stop-unlanded); the same state is named once, and never while already continuing from a Stop hook",
            Command::Moment => "PostToolUse hook (the event on standard input): each way bound to this act's moment in the plugin's data/moments.json said as added context - its words and its practice, once per session or at every such act; a row built in (ide-hint) by its own condition (backlog item ways-at-their-moment); never refuses",
            Command::Ideas => "The ideas of the base pinned in its code (decision 2026-12-08-the-idea-pinned-in-the-code): --write writes crates/idea-pins/src/ideas.rs, a stamp per decision, practice and moment; --check names each realises! pin whose idea moved (both stamps and how to read the change), each citation of a superseded, retired or unknown idea, and a stale ideas.rs, exit 1; --diff ID shows the idea as pinned beside the idea now; --stamp prints each idea's stamp; --realised each idea's pins",
            Command::Adapter => "Claude Code's adapter rendered from the program: hooks/hooks.json from its typed hook list, .claude-plugin/plugin.json and marketplace.json with its version; --write writes them, --check exits 1 naming each that differs",
            Command::Schemas => "Each data file of our own formats (TOML, JSON, YAML, EDN) names the schema generated from its types and keeps to it (the canon's practice schema-from-the-types; decision 2026-12-08-a-data-file-names-its-generated-schema): one line per file that does not; a URL into this repository is read from the working tree, one into another from its clone under ~/Projects at that ref, then the network; a tool's own file and a tad base's data rows are not asked. With --changed-from REF only the files changed since REF, and one naming no schema refused only when the change adds it. --check exits 1 on a refusal; `land` checks what a branch commits the same way, offline, before its push. Each refused file names its producer, the item there and its owner, to escalate to (this base's producers rows; decision 2026-12-08-a-refused-schema-escalates-to-its-producer)",
            Command::ChecksDeclared => "Whether the repository declares its checks once (backlog item checks-declared-once): its Makefile has land-check - what land's local route runs on the merged tree - and every step of a workflow run on pull requests that runs a command runs only `make land-check` (a `uses:` step, checkout or a toolchain, is let be); one line per place that keeps a second list. --check exits 1 on one",
            Command::Completions => "Print shell completions: bash, zsh, fish or nushell",
            Command::Land => ideal_agent::land::cli::ABOUT,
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
        subcommands: &[Command::IdeUse],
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
    /// The queue of red runs, when it is not where lpoco-host keeps it.
    RED_RUNS: String, Command = Input {
        key:         "red_runs",
        ty:          Type::Path,
        subcommands: &[Command::Start, Command::Role],
        env:         Some(Env { name: "IDEAL_AGENT_RED_RUNS", ..Env::EMPTY }),
        summary:     "The queue of red runs on main, one JSON object per line, instead of lpoco-host's lpoco/red-runs.jsonl in the state folder: the session's start and its prompts say the red runs it owns, each once",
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
