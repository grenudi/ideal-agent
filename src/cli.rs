//! How each command of ideal-agent does its work; main.rs reads which one runs.
use crate::contract::{Command, Contract};
use anyhow::{Context, Result};
use argenv_resolve::generate::{self, Program, Shell};
use argenv_resolve::*;
use ideal_agent::{
    adapter, guard, hook_output, ide_hint, ide_use, idea, layout, moments, practices, precompact,
    prune, roles, schemas, session_work, shell_logic, start_env, stop, watch, way_back,
};
use std::io::Read;
use std::path::{Path, PathBuf};

const ABOUT: &str = "The ideal agent's hooks: the ways held when they are tried, and the practices at the start of every session";

/// The command the arguments ask for; None when they only asked for help or the version (printed here). A word
/// that is no command ends the run with 2.
pub fn command_asked() -> Option<Command> {
    let first = std::env::args().nth(1);
    let Some(first) = first else {
        print!("{}", usage());
        return None;
    };
    match first.as_str() {
        "-h" | "--help" | "help" => {
            print!("{}", usage());
            return None;
        }
        "-V" | "--version" => {
            println!("ideal-agent {}", env!("CARGO_PKG_VERSION"));
            return None;
        }
        _ => {}
    }
    let Some(command) = Command::parse(&first) else {
        eprint!("ideal-agent: '{first}' is not a command\n\n{}", usage());
        std::process::exit(2);
    };
    Some(command)
}

/// What the invocation gave, resolved once against the contract.
pub struct Given {
    from: Option<PathBuf>,
    root: Option<PathBuf>,
    env_file: Option<PathBuf>,
    shell: Option<String>,
    date: Option<String>,
    mode: Option<String>,
    since: Option<String>,
    /// ide-use's --days, 1 when not given (argenv has refused one that is not a whole number).
    days: u64,
    session: Option<String>,
    check: bool,
    projects: Option<PathBuf>,
    home: Option<PathBuf>,
    runtime_dir: Option<PathBuf>,
    write: bool,
    stamp: bool,
    realised: bool,
    diff: Option<String>,
    repo: Option<PathBuf>,
    changed_from: Option<String>,
}

impl Given {
    pub fn resolve() -> Given {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let resolved = Invocation {
            args: &args,
            env: &ProcessEnv,
        }
        .resolve(&Contract::records());
        let p = Contract::problems();
        assert!(p.is_empty(), "declaration errors: {p:#?}");
        handle_problems(
            &lint(&Contract::records(), &resolved),
            OnProblems::FailOnError,
        );
        let get = |input: &Input<String, Command>| {
            input
                .get_from_or_default(&resolved)
                .filter(|v| !v.is_empty())
        };
        Given {
            from: get(&Contract::FROM).map(PathBuf::from),
            root: get(&Contract::PLUGIN_ROOT).map(PathBuf::from),
            env_file: get(&Contract::ENV_FILE).map(PathBuf::from),
            shell: get(&Contract::SHELL),
            date: get(&Contract::DATE),
            mode: get(&Contract::MODE),
            since: get(&Contract::SINCE),
            days: get(&Contract::DAYS)
                .and_then(|d| d.parse().ok())
                .unwrap_or(1),
            session: get(&Contract::SESSION),
            check: get(&Contract::CHECK).is_some_and(|v| v == "true"),
            projects: get(&Contract::PROJECTS).map(PathBuf::from),
            home: get(&Contract::HOME).map(PathBuf::from),
            runtime_dir: get(&Contract::RUNTIME_DIR).map(PathBuf::from),
            write: get(&Contract::WRITE).is_some_and(|v| v == "true"),
            stamp: get(&Contract::STAMP).is_some_and(|v| v == "true"),
            realised: get(&Contract::REALISED).is_some_and(|v| v == "true"),
            diff: get(&Contract::DIFF),
            repo: get(&Contract::REPO).map(PathBuf::from),
            changed_from: get(&Contract::CHANGED_FROM),
        }
    }

    /// The repository ideas and adapter work on: --root, else here.
    fn repo(&self) -> PathBuf {
        self.repo.clone().unwrap_or_else(|| PathBuf::from("."))
    }

    fn practices(&self) -> (String, String) {
        practices::read(self.from.as_deref(), self.root.as_deref())
    }
}

/// The PreToolUse hook: a refused command exits 2, saying why.
pub fn guard() -> Result<()> {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input)?;
    let call = input.clone();
    let judging = move || {
        // the way back is proven by making it be needed: a crash that a debug build alone can be asked for
        #[cfg(debug_assertions)]
        if std::env::var_os("IDEAL_AGENT_GUARD_PANIC").is_some_and(|v| v == "1") {
            panic!("IDEAL_AGENT_GUARD_PANIC");
        }
        guard::hook(&call)
    };
    match guard::judged(guard::HOOK_PATIENCE, judging) {
        Ok(None) => {}
        Ok(Some(why)) => {
            eprintln!("ideal-agent guard: {why}");
            std::process::exit(2);
        }
        Err(guard::Crashed) => std::process::exit(way_back::judge(&input)),
    }
    // a question to the author: a note on the way of a question, never a refusal
    let event: serde_json::Value = serde_json::from_str(&input).unwrap_or_default();
    if event["tool_name"] == "AskUserQuestion" {
        let session = event["session_id"].as_str().unwrap_or("");
        let role = roles::recall(session).flatten().map(|n| n.role);
        if let Some(note) =
            ideal_agent::purpose::ask_note(role.as_deref(), subagent_of(&event).is_some())
        {
            println!("{}", ideal_agent::purpose::pre_tool_note(&note));
        }
    }
    Ok(())
}

/// Every practice, whole.
pub fn practices(given: &Given) -> Result<()> {
    let (text, source) = given.practices();
    print!("{}", practices::render(&text, &source));
    Ok(())
}

/// The SessionStart hook: the neutral start named, then the role's card and practices - or every practice.
pub fn start(given: &Given) -> Result<()> {
    let event = read_event();
    if let (Some(f), Some(r)) = (given.env_file.as_deref(), given.root.as_deref()) {
        agent_env(f, r);
        // only a real session start (Claude Code gave its environment file), never a test or a hand run
        prune_daily();
    }
    let root = given.root.as_deref();
    let session = event["session_id"].as_str().unwrap_or("");
    let source = event["source"].as_str().unwrap_or("");
    let subagent = subagent_of(&event);
    let (text, from_where) = given.practices();
    // after a resume, a compaction or a clear the session's own purpose comes back first, before its card - the one
    // way text returns by mechanism after a compaction (a SessionStart hook's output) - within the start's budget;
    // a subagent's is not its parent's
    let before = if subagent.is_none() && !session.is_empty() && source != "startup" {
        let name = roles::kept_name_and_brief(session).0;
        roles::purpose_section(session, name.as_deref())
    } else {
        String::new()
    };
    let mut out = if let Some(named) = carded_agent(root, &event) {
        // started as a role (claude --agent ideal-agent:ROLE), or a role subagent: its card is the system
        // prompt already. Kept only by the session itself, and at a compaction never over what is kept - so a
        // subagent's compaction whose event lacked agent_id still could not change its parent's
        if subagent.is_none() && (source != "compact" || roles::recall(session).is_none()) {
            roles::remember(session, Some(&named));
        }
        roles::render(root, session, &named, &text, &from_where, &before)
    } else if subagent.is_some() {
        // a subagent with no role card: every practice, the parent's state left as it is
        all_practices("", &text, &from_where)
    } else if let Some(kept) = (source != "startup")
        .then(|| roles::recall(session))
        .flatten()
    {
        // a resume, a compaction or a clear reads again what this session was given
        match kept {
            Some(named) => roles::render(root, session, &named, &text, &from_where, &before),
            None => all_practices(&before, &text, &from_where),
        }
    } else if session.is_empty() {
        all_practices("", &text, &from_where)
    } else if source != "startup" && !roles::awaiting(session) {
        // a resumed session with no state kept under the first-prompt rule - started before roles, or
        // re-roled by a message under 0.3.1: every practice, and no later prompt names its role
        roles::remember(session, None);
        all_practices(&before, &text, &from_where)
    } else {
        roles::await_first(session);
        "## The practices (ideal-agent)\n\nThey come with your first prompt: your role's card and only its practices when the brief names a role (`Role: NAME` - coordinator, lane-coordinator, orchestrator, keeper, research-lead, builder, patrol, steward), else every practice.\n".to_string()
    };
    out.push_str(roles::CLOSING);
    say(out, &whole_key(&event, session), "start");
    Ok(())
}

/// What a hook says on standard output, fitted under the app's cut (hook_output); whole, when cut, in the
/// session's file for that hook. The guard's refusals and ide-hint's notes are a few lines each and are printed
/// as they are.
fn say(out: String, session: &str, hook: &str) {
    print!(
        "{}",
        hook_output::fit(out, roles::whole_file(session, hook).as_deref())
    );
}

/// The UserPromptSubmit hook: on a session's first prompt only, the role it names - or every practice.
pub fn role(given: &Given) -> Result<()> {
    let event = read_event();
    let session = event["session_id"].as_str().unwrap_or("");
    // only the first prompt of a session that started with roles: never a later one, never a message, never a
    // subagent's (it carries its parent's session_id)
    if subagent_of(&event).is_some() || !roles::awaiting(session) {
        return Ok(());
    }
    let (text, from_where) = given.practices();
    let root = given.root.as_deref();
    let carded = |role: &str| root.is_none_or(|r| roles::card_path(r, role).is_file());
    let out = match roles::named_in(event["prompt"].as_str().unwrap_or("")) {
        Some(named) if carded(&named.role) => {
            roles::remember(session, Some(&named));
            // a renewal under the same name finds its predecessor's purpose: the hand-over's first words
            let before = roles::purpose_section(session, named.name.as_deref());
            roles::render(root, session, &named, &text, &from_where, &before)
        }
        // a Role line in prose ("Role: comment watch (ideal-agent), ...") names no card: kept as every practice,
        // and said - never as a role of that word; its Name (the work is signed with it) and Brief are kept
        Some(named) => {
            let kept = roles::Named {
                role: "-".into(),
                ..named.clone()
            };
            roles::remember(session, Some(&kept));
            let brief = named
                .brief
                .as_deref()
                .map_or_else(String::new, |b| format!(" Your brief: {b}."));
            let said = format!(
                "The Role line names no card ('{}'): every practice holds. A role is one of the plugin's cards - `Role: patrol`, `Role: builder` - or no Role line.{brief}\n\n",
                named.role
            );
            all_practices(
                &(said + &roles::purpose_section(session, named.name.as_deref())),
                &text,
                &from_where,
            )
        }
        None => {
            roles::remember(session, None);
            all_practices(&roles::purpose_section(session, None), &text, &from_where)
        }
    };
    say(out, session, "role");
    Ok(())
}

/// What agents leave behind - build run folders and clean worktrees nothing wrote to for 3 days: removed or shown.
pub fn prune(given: &Given) -> Result<()> {
    let now = given.mode.as_deref() == Some("now");
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .context("HOME")?;
    let cache =
        std::env::var_os("XDG_CACHE_HOME").map_or_else(|| home.join(".cache"), PathBuf::from);
    let mut fates = prune::sweep_runs(&cache.join("agent-build"), 3, now);
    fates.extend(prune::sweep(&home.join("Projects"), 3, now));
    print!("{}", prune::report(&fates));
    Ok(())
}

/// Once a day, the session start leaves `prune now` running on its own - in a process group of its own, so the
/// hook returns at once - its report appended to ideal-agent's state (pruned.log).
fn prune_daily() {
    use std::os::unix::process::CommandExt;
    let Some(dir) = roles::state_home() else {
        return;
    };
    let stamp = dir.join("pruned");
    let fresh = std::fs::metadata(&stamp)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .is_some_and(|age| age.as_secs() < 24 * 3600);
    if fresh || std::fs::create_dir_all(&dir).is_err() || std::fs::write(&stamp, "").is_err() {
        return;
    }
    let (Ok(exe), Ok(log)) = (
        std::env::current_exe(),
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("pruned.log")),
    ) else {
        return;
    };
    let _ = std::process::Command::new(exe)
        .args(["prune", "now"])
        .stdin(std::process::Stdio::null())
        .stdout(
            log.try_clone()
                .map_or_else(|_| std::process::Stdio::null(), Into::into),
        )
        .stderr(log)
        .process_group(0)
        .spawn();
}

/// The repository here, checked against its README's map: each problem named, exit 1 while any is left.
pub fn layout_check() -> Result<()> {
    let git = |args: &[&str]| -> Result<String> {
        let o = std::process::Command::new("git").args(args).output()?;
        anyhow::ensure!(
            o.status.success(),
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&o.stderr).trim()
        );
        Ok(String::from_utf8_lossy(&o.stdout).into_owned())
    };
    let top = PathBuf::from(git(&["rev-parse", "--show-toplevel"])?.trim());
    // what is tracked: the index, so the check holds before a commit as in CI
    let files: std::collections::BTreeSet<String> =
        git(&["-C", &top.to_string_lossy(), "ls-files"])?
            .lines()
            .map(String::from)
            .collect();
    let folders: Vec<String> = files
        .iter()
        .filter_map(|f| f.split_once('/').map(|(d, _)| d.to_string()))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let readme = std::fs::read_to_string(top.join("README.md")).ok();
    let problems = layout::problems(&folders, &files, readme.as_deref());
    for p in &problems {
        println!("{p}");
    }
    if !problems.is_empty() {
        eprintln!(
            "layout-check: {} problem(s) in {}",
            problems.len(),
            top.display()
        );
        std::process::exit(1);
    }
    println!(
        "layout-check: every top-level folder of {} has a README and a Map line",
        top.display()
    );
    Ok(())
}

/// Logic in shell, measured in the repository here: every tracked file that can carry shell (scripts, scripts kept
/// as text, awk programs, Rust handing strings to a shell - shell_logic::PATHSPECS), or with --since those added or
/// changed since REF, a changed one by what it adds - the latter fails on one that adds logic and is not phone-side.
pub fn shell_logic(given: &Given) -> Result<()> {
    let git = |args: &[&str]| -> Result<String> {
        let o = std::process::Command::new("git").args(args).output()?;
        anyhow::ensure!(
            o.status.success(),
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&o.stderr).trim()
        );
        Ok(String::from_utf8_lossy(&o.stdout).into_owned())
    };
    let top = PathBuf::from(git(&["rev-parse", "--show-toplevel"])?.trim());
    let top_s = top.to_string_lossy().into_owned();
    // with --since: the files added, changed, renamed or retyped since where REF parted from HEAD; a changed or
    // renamed one is judged by what the change adds, against its text there (backlog shell-logic-changed-files)
    let base = match &given.since {
        Some(s) => Some(
            git(&["-C", &top_s, "merge-base", s, "HEAD"])?
                .trim()
                .to_string(),
        ),
        None => None,
    };
    let mut args: Vec<&str> = match &base {
        Some(b) => vec![
            "-C",
            &top_s,
            "diff",
            "--name-status",
            "-z",
            "-M",
            "--diff-filter=AMRT",
            b,
            "HEAD",
            "--",
        ],
        None => vec!["-C", &top_s, "ls-files", "-z", "--"],
    };
    args.extend(shell_logic::PATHSPECS);
    let listed = git(&args)?;
    let listed: Vec<shell_logic::Change> = match &base {
        Some(_) => shell_logic::changes(&listed),
        None => shell_logic::files(&listed)
            .into_iter()
            .map(|path| shell_logic::Change { path, before: None })
            .collect(),
    };
    let mut readings = Vec::new();
    let mut old_debt = Vec::new();
    for change in &listed {
        let path = change.path.as_str();
        let text = std::fs::read_to_string(top.join(path))
            .with_context(|| format!("{path} is listed but cannot be read"))?;
        let before = match (&base, &change.before) {
            (Some(b), Some(was)) => {
                let before = git(&["-C", &top_s, "show", &format!("{b}:{was}")])?;
                // a file that was no shell before (notes.txt renamed to x.sh) is read whole
                shell_logic::reading_of(was, &before).map(|r| (before, r))
            }
            _ => None,
        };
        let reading = match before {
            Some((before, was)) => {
                if was.has_logic() {
                    old_debt.push(path.to_string());
                }
                shell_logic::added_reading(path, &before, &text)
            }
            None => shell_logic::reading_of(path, &text),
        };
        if let Some(r) = reading {
            readings.push((path.to_string(), r));
        }
    }
    for (path, r) in readings.iter().filter(|(_, r)| r.has_logic()) {
        let kind = if r.phone_side { "phone-side" } else { "logic" };
        println!("{kind} {path}: {}", r.markers.join(", "));
    }
    // logic a changed file had before: said, never failed for what it had
    for path in &old_debt {
        println!(
            "old logic {path}: had logic before {}",
            given.since.as_deref().unwrap_or("")
        );
    }
    let (all, logic, phone) = shell_logic::summary(&readings);
    let scope = match &given.since {
        Some(since) => format!(" added or changed since {since} (judged by what each change adds)"),
        None => String::new(),
    };
    println!(
        "shell-logic: {logic} of {all} files that can carry shell{scope} carry logic ({phone} of them phone-side) in {}",
        top.display()
    );
    if given.since.is_some() && logic > phone {
        eprintln!(
            "shell-logic: {} file(s) add logic in shell: logic is Rust, and a relation a tool models is asked of it (practice 21)",
            logic - phone
        );
        std::process::exit(1);
    }
    Ok(())
}

ideal_agent::realises!(
    ideal_agent::ideas::D_2026_12_08_RUST_THROUGH_THE_IDE,
    "3198e64a0687a5ba"
);
/// Whether sessions worked on Rust through the IDE: the transcripts asked for, each session's line, the summary,
/// and with --check a failure when one changed Rust by shell.
pub fn ide_use(given: &Given) -> Result<()> {
    let projects = transcripts_home(given)?;
    let sessions = sessions_asked(given, &projects)?;
    let mut read = 0;
    let (mut on_rust, mut with_ide, mut by_shell) = (0, 0, 0);
    let mut out = String::new();
    for transcript in &sessions {
        let c = session_count(transcript)?;
        read += 1;
        if !c.on_rust() {
            continue;
        }
        on_rust += 1;
        with_ide += u32::from(c.ide > 0);
        by_shell += u32::from(c.rust_shell_edits > 0);
        out.push_str(&format!("{} {}\n", session_name(transcript), c.render()));
    }
    out.push_str(&format!(
        "ide-use: {read} sessions read, {on_rust} worked on Rust: {with_ide} through the IDE, {by_shell} changed Rust by shell\n"
    ));
    // a reader that stops early (| head) ends the output, not the run's verdict
    let _ = std::io::Write::write_all(&mut std::io::stdout(), out.as_bytes());
    if given.check && by_shell > 0 {
        eprintln!(
            "ide-use: {by_shell} session(s) changed Rust by shell: Rust is changed with the file tools and renamed through rename_symbol (decision 2026-12-08-rust-through-the-ide)"
        );
        std::process::exit(1);
    }
    Ok(())
}

/// The PostToolUse hook: the IDE named at the moment a session reaches past it. It never fails the call: a
/// mark that cannot be written only means the note may come again whole.
pub fn ide_hint(given: &Given) -> Result<()> {
    let event = read_event();
    if let Some(note) = ide_hint_note(given.runtime_dir.as_deref(), &event) {
        println!("{}", ide_hint::render(&note));
    }
    Ok(())
}

/// After a landing - a natural pause - the session's purpose named once when it is missing or an hour old; never a
/// subagent's (its parent's file is not its own).
fn purpose_note(event: &serde_json::Value) -> Option<String> {
    if subagent_of(event).is_some() || event["tool_name"] != "Bash" {
        return None;
    }
    if !ideal_agent::purpose::lands(event["tool_input"]["command"].as_str().unwrap_or("")) {
        return None;
    }
    let session = event["session_id"].as_str().unwrap_or("");
    let name = roles::kept_name_and_brief(session).0;
    let f = roles::purpose_file(session, name.as_deref())?;
    // a file there whose time is ahead of the clock is fresh, not missing
    let age = std::fs::metadata(&f)
        .and_then(|m| m.modified())
        .ok()
        .map(|t| t.elapsed().unwrap_or_default());
    ideal_agent::purpose::note(&f, age)
}

/// ide-hint's note for one event, its marks kept under the runtime folder.
fn ide_hint_note(runtime_dir: Option<&Path>, event: &serde_json::Value) -> Option<String> {
    let marks = runtime_dir
        .zip(ide_hint::key(event))
        .map(|(d, k)| d.join("ideal-agent/ide-hint").join(k));
    let mark = |name: &str| marks.as_ref().map(|m| m.join(name));
    let seen = ide_hint::Seen {
        ide: mark("ide").is_some_and(|m| m.exists()),
        noted: mark("noted").is_some_and(|m| m.exists()),
    };
    let o = ide_hint::outcome(event, seen);
    for (now, name) in [(o.used_ide && !seen.ide, "ide"), (o.noted, "noted")] {
        if let (true, Some(m)) = (now, mark(name)) {
            let _ = m.parent().map(std::fs::create_dir_all);
            let _ = std::fs::write(m, "");
        }
    }
    o.note
}

/// The PostToolUse hook: each way bound to this act's moment said (data/moments.json), the built-in ones
/// (ide-hint) by their own condition. It never fails the call.
pub fn moment(given: &Given) -> Result<()> {
    let event = read_event();
    let root = given.root.as_deref();
    let marks = given
        .runtime_dir
        .as_ref()
        .zip(ide_hint::key(&event))
        .map(|(d, k)| d.join("ideal-agent/moment").join(k));
    // the practices are read only when a moment to say names one
    let mut practices_text: Option<String> = None;
    let mut notes = Vec::new();
    for m in moments::read(root)
        .iter()
        .filter(|m| m.event == moments::Event::AfterTool)
    {
        if !m.is_for(&event) {
            continue;
        }
        if m.built_in == Some(moments::BuiltIn::IdeHint) {
            notes.extend(ide_hint_note(given.runtime_dir.as_deref(), &event));
            continue;
        }
        let mark = marks.as_ref().map(|d| d.join(&m.id));
        if m.once == moments::Once::Session {
            match &mark {
                Some(f) if f.exists() => continue,
                Some(f) => {
                    let _ = f.parent().map(std::fs::create_dir_all);
                    let _ = std::fs::write(f, "");
                }
                // no folder to mark in: said every time rather than never
                None => {}
            }
        }
        if m.practice.is_some() && practices_text.is_none() {
            practices_text = Some(practices::installed(root));
        }
        notes.push(m.said(practices_text.as_deref().unwrap_or("")));
    }
    notes.extend(purpose_note(&event));
    if !notes.is_empty() {
        let note = hook_output::head(&notes.join("\n\n"), hook_output::BUDGET).to_string();
        println!("{}", ide_hint::render(&note));
    }
    Ok(())
}

/// The PreCompact hook: the summary told to keep the session's role and task. It never fails the compaction.
pub fn precompact(given: &Given) -> Result<()> {
    let event = read_event();
    let session = event["session_id"].as_str().unwrap_or("");
    // a subagent compacting keeps its own role (its agent_type, when it has a card), never its parent's kept
    // role or brief
    let subagent = subagent_of(&event);
    let kept = match subagent {
        None => roles::recall(session),
        Some(_) => Some(carded_agent(given.root.as_deref(), &event)),
    };
    let brief = subagent.map_or_else(|| roles::brief_file(session), |_| None);
    let places = session_work::worked_in(
        event["transcript_path"].as_str().map(Path::new),
        event["cwd"].as_str().map(Path::new),
        session_work::Touched::Any,
    );
    let mut out = precompact::instructions(
        precompact::Given::from_recall(&kept),
        brief.as_deref(),
        &places,
    );
    // the session's purpose in its own words: its file comes back first after the compaction, and the summary keeps
    // its opening words as they are - a summary written while drifting would carry the drift on
    if subagent.is_none() {
        let (name, brief) = roles::kept_name_and_brief(session);
        // a session given every practice keeps its Name and Brief too (a Role line naming no card)
        if matches!(kept, Some(None)) {
            if let Some(n) = &name {
                out.push_str(&format!("- Name: {n} (the work is signed with it)\n"));
            }
            if let Some(b) = &brief {
                out.push_str(&format!("- Brief: {b}\n"));
            }
        }
        if let Some(f) = roles::purpose_file(session, name.as_deref()) {
            match std::fs::read_to_string(&f).ok().filter(|t| !t.trim().is_empty()) {
                Some(t) => out.push_str(&format!(
                    "- Purpose, in the session's own words (given back whole from {} after the compaction); keep its opening as it is: {}\n",
                    f.display(),
                    ideal_agent::purpose::opening(t.trim(), 400).replace('\n', " ")
                )),
                None => out.push_str(&format!(
                    "- Purpose: not written yet; its place is {}.\n",
                    f.display()
                )),
            }
        }
    }
    say(out, &whole_key(&event, session), "precompact");
    Ok(())
}

/// A subagent's hook event: it carries its parent's session_id and an agent_id of its own (Claude Code's hooks
/// reference; seen in live events, whose ide-hint marks are named SESSION--AGENT_ID). A role once kept is
/// changed only by the session itself, so a subagent's events write nothing of the parent's.
fn subagent_of(event: &serde_json::Value) -> Option<&str> {
    ideal_agent::realises!(
        ideal_agent::ideas::D_2026_12_23_A_SUBAGENT_KEEPS_NO_ROLE_OF_ITS_PARENTS,
        "e2be94905b56ac04"
    );
    event["agent_id"].as_str().filter(|a| !a.is_empty())
}

/// The role an event's agent_type names, when the plugin has a card for it (claude --agent ideal-agent:ROLE, or
/// a role subagent); a general-purpose or Explore subagent has none.
fn carded_agent(root: Option<&Path>, event: &serde_json::Value) -> Option<roles::Named> {
    let a = event["agent_type"]
        .as_str()?
        .trim_start_matches("ideal-agent:");
    root.is_some_and(|p| roles::card_path(p, a).is_file())
        .then(|| roles::Named {
            role: a.to_string(),
            also: vec![],
            name: None,
            brief: None,
        })
}

/// The name a hook's whole-text file goes under: the session's, or a subagent's own (SESSION--AGENT_ID), never
/// its parent's.
fn whole_key(event: &serde_json::Value, session: &str) -> String {
    match subagent_of(event) {
        None => session.to_string(),
        Some(_) => ide_hint::key(event).unwrap_or_else(|| format!("{session}--subagent")),
    }
}

/// The Stop hook: a turn kept going once when work is not landed where the session worked. The places come
/// from the transcript alone - the folder the session runs in is a shared clone others may have left changed.
pub fn stop(given: &Given) -> Result<()> {
    let event = read_event();
    // already continuing from a Stop hook: never again, so it cannot loop
    if event["stop_hook_active"].as_bool().unwrap_or(false) {
        return Ok(());
    }
    // without a mark to keep what was named, the same state would be named at every turn: say nothing
    let Some(mark) = given
        .runtime_dir
        .as_ref()
        .zip(ide_hint::key(&event))
        .map(|(d, k)| d.join("ideal-agent/stop").join(k))
    else {
        return Ok(());
    };
    let named = std::fs::read_to_string(&mark).ok();
    let places = session_work::worked_in(
        event["transcript_path"].as_str().map(Path::new),
        None,
        session_work::Touched::Written,
    );
    match stop::answer(&places, named.as_deref()) {
        Some(said) => {
            if keep_mark(&mark, &said.state) {
                println!("{}", said.render());
            }
            return Ok(());
        }
        // all landed: what was named is forgotten, so the same counts later are named again
        None if !places.iter().any(|p| p.unlanded()) => {
            let _ = std::fs::remove_file(&mark);
        }
        None => {}
    }
    watch_stop(&event, &mark.with_extension("watch"));
    Ok(())
}

ideal_agent::realises!(
    ideal_agent::ideas::D_2026_12_10_A_COORDINATOR_WATCHES_BY_A_SLEEP,
    "1b5c35a0dbe10d17"
);
/// The Stop hook's second question (decision 2026-12-10-a-coordinator-watches-by-a-sleep): work this session
/// started is in progress by the app's last note, and no watch sleep runs under it - named once until the next
/// sleep: a sleep seen forgets the mark, so a watch that lapses after a wake is named again.
fn watch_stop(event: &serde_json::Value, mark: &Path) {
    let Some(file) = event["transcript_path"]
        .as_str()
        .and_then(|p| std::fs::File::open(p).ok())
    else {
        return;
    };
    let working = watch::in_progress(&watch::read(std::io::BufReader::new(file)));
    if working.is_empty() {
        let _ = std::fs::remove_file(mark);
        return;
    }
    let Some(sleeping) = watch::sleeping_here(Path::new("/proc")) else {
        return;
    };
    if sleeping {
        let _ = std::fs::remove_file(mark);
        return;
    }
    let named = std::fs::read_to_string(mark).ok();
    if let Some(said) = watch::answer(&working, sleeping, named.as_deref()) {
        if keep_mark(mark, &said.state) {
            println!("{}", said.render());
        }
    }
}

/// Keeps what a block named, so the same state is not named again; false when it cannot be kept.
fn keep_mark(mark: &Path, state: &str) -> bool {
    mark.parent()
        .is_some_and(|d| std::fs::create_dir_all(d).is_ok())
        && std::fs::write(mark, state).is_ok()
}

fn transcripts_home(given: &Given) -> Result<PathBuf> {
    match (&given.projects, &given.home) {
        (Some(p), _) => Ok(p.clone()),
        (None, Some(h)) => Ok(h.join(".claude/projects")),
        (None, None) => anyhow::bail!("no --projects and no HOME: where are the transcripts?"),
    }
}

/// The session transcripts asked for: the one --session names, else those written to in the last --days.
fn sessions_asked(given: &Given, projects: &Path) -> Result<Vec<PathBuf>> {
    let since = std::time::SystemTime::now() - std::time::Duration::from_secs(given.days * 86_400);
    let mut found = vec![];
    for project in std::fs::read_dir(projects)
        .with_context(|| format!("{} cannot be read", projects.display()))?
    {
        for entry in std::fs::read_dir(project?.path()).into_iter().flatten() {
            let path = entry?.path();
            if path.extension().is_none_or(|e| e != "jsonl") {
                continue;
            }
            let stem = path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            let written = path.metadata()?.modified()?;
            let wanted = match &given.session {
                Some(id) => stem.starts_with(id.as_str()),
                None => written >= since,
            };
            if wanted {
                found.push((written, path));
            }
        }
    }
    found.sort();
    Ok(found.into_iter().map(|(_, p)| p).collect())
}

/// A session's count: its transcript and its subagents' (SESSION/subagents/*.jsonl).
fn session_count(transcript: &Path) -> Result<ide_use::Count> {
    let mut c = ide_use::count(&std::fs::read_to_string(transcript)?);
    let subagents = transcript.with_extension("").join("subagents");
    for entry in std::fs::read_dir(subagents).into_iter().flatten() {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "jsonl") {
            c.add(&ide_use::count(&std::fs::read_to_string(&path)?));
        }
    }
    Ok(c)
}

/// The session's id, and its title where the app gave one (SESSION/custom-title.json).
fn session_name(transcript: &Path) -> String {
    let id = transcript
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let title = std::fs::read_to_string(transcript.with_extension("").join("custom-title.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v["customTitle"].as_str().map(str::to_string));
    match title {
        Some(t) => format!("{id} {t}"),
        None => format!("{id} -"),
    }
}

/// The ideas pinned in the code: write the module, check the pins and citations, or show a stamp, a change or
/// the realisations - one of them, asked by its flag.
pub fn ideas(given: &Given) -> Result<()> {
    let root = given.repo();
    let asked = [
        given.write,
        given.check,
        given.diff.is_some(),
        given.stamp,
        given.realised,
    ];
    if asked.iter().filter(|a| **a).count() != 1 {
        anyhow::bail!("say one: --write, --check, --diff ID, --stamp or --realised");
    }
    if given.write {
        return idea::write(&root);
    }
    if given.check {
        return refuse_any(idea::check(&root)?, "ideas");
    }
    if let Some(id) = &given.diff {
        print!("{}", idea::diff(&root, id)?);
        return Ok(());
    }
    if given.stamp {
        print!("{}", idea::stamps(&root)?);
        return Ok(());
    }
    print!("{}", idea::realised(&root)?);
    Ok(())
}

/// Claude's adapter, rendered from the program: written, or checked against what is committed.
pub fn adapter(given: &Given) -> Result<()> {
    let root = given.repo();
    let version = env!("CARGO_PKG_VERSION");
    match (given.write, given.check) {
        (true, false) => adapter::write(&root, version),
        (false, true) => refuse_any(adapter::check(&root, version)?, "adapter"),
        _ => anyhow::bail!("say one: --write or --check"),
    }
}

/// The data files and their schemas: each one that does not keep the practice, and with --check exit 1 on a
/// refusal.
pub fn schemas(given: &Given) -> Result<()> {
    let (asked, findings) = schemas::check(
        &given.repo(),
        given.changed_from.as_deref(),
        schemas::Reach::Network,
        &ideal_agent::producers::known(),
    )?;
    print!("{}", schemas::report(asked, &findings));
    if given.check && findings.iter().any(|f| f.refused) {
        std::process::exit(1);
    }
    Ok(())
}

/// Whether the repository declares its checks once: land-check, and pull-request workflows that only call it.
pub fn checks_declared(given: &Given) -> Result<()> {
    let repo = given.repo();
    let findings = ideal_agent::checks_declared::check(&repo);
    print!("{}", ideal_agent::checks_declared::report(&repo, &findings));
    if given.check && !findings.is_empty() {
        std::process::exit(1);
    }
    Ok(())
}

/// Print each problem and exit 1 when there is one.
fn refuse_any(problems: Vec<String>, what: &str) -> Result<()> {
    if problems.is_empty() {
        return Ok(());
    }
    for p in &problems {
        println!("{p}");
    }
    eprintln!("ideal-agent {what}: {} to fix", problems.len());
    std::process::exit(1);
}

/// Shell completions, from the contract.
pub fn completions(given: &Given) -> Result<()> {
    let shell = given
        .shell
        .as_deref()
        .and_then(Shell::parse)
        .context("bash, zsh, fish or nushell")?;
    let commands = commands();
    print!(
        "{}",
        generate::completions(shell, &program(&commands, ""), &Contract::records())?
    );
    Ok(())
}

/// The manual page, from the contract.
pub fn man(given: &Given) -> Result<()> {
    let date = given.date.clone().unwrap_or_default();
    let commands = commands();
    print!(
        "{}",
        generate::man_page(&program(&commands, &date), &Contract::records())?
    );
    Ok(())
}

fn usage() -> String {
    let mut s = format!(
        "ideal-agent {}: {ABOUT}\n\nusage: ideal-agent COMMAND [...]   (ideal-agent man for the whole)\n\n",
        env!("CARGO_PKG_VERSION")
    );
    for c in Command::ALL {
        s.push_str(&format!("  {:<12} {}\n", c.token(), c.summary()));
    }
    s
}

fn commands() -> Vec<generate::Command<'static>> {
    Command::ALL
        .iter()
        .map(|c| generate::Command {
            name: c.token(),
            summary: c.summary(),
        })
        .collect()
}

fn program<'a>(commands: &'a [generate::Command<'a>], date: &'a str) -> Program<'a> {
    Program {
        name: "ideal-agent",
        version: env!("CARGO_PKG_VERSION"),
        about: ABOUT,
        commands,
        exit_status: &[
            ("0", "done; for guard, the command may run"),
            ("1", "it could not be done"),
            ("2", "guard: the command is refused, and why is on standard error; otherwise the invocation is wrong"),
        ],
        see_also: &["claude(1)"],
        date,
        asked: &[],
    }
}

/// The hook's event, from standard input when it is not a terminal; an empty object otherwise.
fn read_event() -> serde_json::Value {
    use std::io::IsTerminal;
    let mut input = String::new();
    if !std::io::stdin().is_terminal() {
        let _ = std::io::stdin().read_to_string(&mut input);
    }
    serde_json::from_str(&input).unwrap_or(serde_json::Value::Null)
}

ideal_agent::realises!(
    ideal_agent::ideas::D_2026_12_02_AGENT_ENV_THROUGH_A_STABLE_LINK,
    "d29a589d2eb151d9"
);
/// Name the neutral start (scripts/agent-env) in the session's environment file, once, through the link that
/// outlives the plugin's versions (start_env; decision 2026-12-02-agent-env-through-a-stable-link).
fn agent_env(file: &Path, root: &Path) {
    if root.join("scripts").join(start_env::NAME).is_file() {
        start_env::write(
            file,
            &start_env::named(root, roles::state_home().as_deref()),
        );
    }
}

/// The core, then every practice, each its first sentence, within the room a hook has: a session given no role reads
/// the purpose before the ways too.
fn all_practices(before: &str, text: &str, source: &str) -> String {
    let core = format!(
        "## Purpose first (ideal-agent)\n\n{}\n\n",
        ideal_agent::adapter::CORE.trim_end()
    );
    let title = "## The practices (ideal-agent)\n\n";
    let room = hook_output::BUDGET
        .saturating_sub(before.len() + core.len() + title.len() + roles::CLOSING.len());
    format!(
        "{before}{core}{title}{}",
        practices::render_within(text, source, None, room)
    )
}

/// land: the current branch to main by its route (crates/land), its inputs read from the invocation as the
/// contract declares them. A stop says why and exits with its code; nothing else is printed of it.
pub fn land() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().skip(1).any(|a| a == "-h" || a == "--help") {
        print!("{}", land_help());
        return Ok(());
    }
    let resolved = Invocation {
        args: &args,
        env: &ProcessEnv,
    }
    .resolve(&Contract::records());
    handle_problems(
        &lint(&Contract::records(), &resolved),
        OnProblems::FailOnError,
    );
    let get = |input: &Input<String, Command>| {
        input
            .get_from_or_default(&resolved)
            .filter(|v| !v.is_empty())
    };
    let home = get(&Contract::HOME).map(PathBuf::from);
    // the token gh is given: the one in the environment, else the owner's file - read, never printed
    if get(&Contract::GH_TOKEN).is_none() {
        if let Some(t) = home
            .as_ref()
            .and_then(|h| std::fs::read_to_string(h.join(".config/ideal-agent/token")).ok())
        {
            std::env::set_var("GH_TOKEN", t.trim());
        }
    }
    // argenv 0.4 keeps the last of a repeated --manual and drops an empty one: refused, not lost silently
    let manuals: Vec<&String> = args
        .iter()
        .zip(args.iter().skip(1))
        .filter(|(flag, _)| *flag == "--manual")
        .map(|(_, v)| v)
        .collect();
    if manuals.len() > 1 || manuals.iter().any(|v| v.is_empty()) {
        eprintln!("land: --manual takes one action, not empty, e.g. --manual \"patch source code by matching text\" (more than one: land once per action)");
        std::process::exit(2);
    }
    let cache = match ideal_agent::land::cache::Rules::read(
        get(&Contract::LAND_CACHE_LIMIT).as_deref(),
        get(&Contract::LAND_CACHE_DAYS).as_deref(),
    ) {
        Ok(rules) => rules,
        Err(said) => {
            eprintln!("{said}");
            std::process::exit(2);
        }
    };
    let release = get(&Contract::LAND_RELEASE);
    let cargo_home = get(&Contract::CARGO_HOME)
        .map(PathBuf::from)
        .or_else(|| home.as_ref().map(|h| h.join(".cargo")))
        .unwrap_or_else(|| PathBuf::from(".cargo"));
    let registry_token = get(&Contract::CARGO_REGISTRY_TOKEN).is_some()
        || cargo_home.join("credentials.toml").is_file();
    // seconds; 0 is no limit, as timeout(1) reads it
    let secs = |input: &Input<String, Command>| {
        get(input)
            .and_then(|v| v.parse::<u64>().ok())
            .filter(|s| *s > 0)
    };
    let options = ideal_agent::land::Options {
        dir: get(&Contract::LAND_DIR).map_or_else(|| PathBuf::from("."), PathBuf::from),
        release_only: get(&Contract::LAND_RELEASE_ONLY).is_some_and(|v| v == "true"),
        tag: get(&Contract::LAND_TAG),
        move_tag: get(&Contract::LAND_MOVE),
        manual: get(&Contract::LAND_MANUAL).into_iter().collect(),
        route: get(&Contract::LAND_ROUTE).and_then(|r| ideal_agent::land::Route::parse(&r)),
        landed_by: get(&Contract::AGENT_NAME).unwrap_or_else(|| "unknown".into()),
        release: release.as_deref().is_none_or(|v| v == "1"),
        release_said: release.unwrap_or_default(),
        revert_ok: get(&Contract::LAND_REVERT_OK).as_deref() == Some("1"),
        schema_ok: get(&Contract::LAND_SCHEMA_OK).as_deref() == Some("1"),
        revert_window: get(&Contract::LAND_REVERT_WINDOW)
            .and_then(|v| v.parse().ok())
            .unwrap_or(20),
        licence_mark_ok: get(&Contract::LAND_LICENCE_MARK_OK).as_deref() == Some("1"),
        regen: get(&Contract::LAND_REGEN).as_deref() != Some("0"),
        waits: ideal_agent::land::github::Waits {
            stuck_after: secs(&Contract::LAND_STUCK_AFTER),
            cancel_wait: secs(&Contract::LAND_CANCEL_WAIT).unwrap_or(120),
        },
        rust_dist: get(&Contract::LAND_RUST_DIST)
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| ideal_agent::land::toolchain::DIST.into()),
        cache,
        show_cache: get(&Contract::LAND_CACHE).is_some_and(|v| v == "true"),
        show_version: get(&Contract::LAND_VERSION).is_some_and(|v| v == "true"),
        keep_commits: get(&Contract::LAND_KEEP_COMMITS).is_some_and(|v| v == "true"),
        cargo_home,
        registry_token,
    };
    if let Err(stop) = ideal_agent::land::land(&options) {
        eprintln!("{}", stop.said);
        std::process::exit(stop.code);
    }
    Ok(())
}

/// land's help: its line of the contract, and each of its inputs.
fn land_help() -> String {
    let mut s = format!(
        "ideal-agent land [OPTIONS] [REPO_DIR]\n\n{}\n\n",
        Command::Land.summary()
    );
    for r in Contract::records() {
        if !r.subcommands.iter().any(|c| c == "land") {
            continue;
        }
        let how = match (&r.arg, &r.env) {
            (Some(a), _) if a.position.is_some() => a.value_name.clone().unwrap_or_default(),
            (Some(a), _) => format!("--{}", a.long.clone().unwrap_or_default()),
            (None, Some(e)) => format!("${}", e.name),
            _ => r.key.clone(),
        };
        s.push_str(&format!(
            "  {how}\n      {}\n",
            r.summary.clone().unwrap_or_default()
        ));
    }
    s
}
