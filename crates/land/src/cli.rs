//! The `land` command line: what was asked, resolved against contract.rs, then one landing (lib.rs). The `land`
//! binary and `ideal-agent land` both come here with the words after the command's name.
use crate::contract::Contract;
use argenv_resolve::*;
use std::path::PathBuf;

/// What land does, in one paragraph: its help opens with it, and ideal-agent lists its `land` command by it.
pub const ABOUT: &str = "Land the current branch (the shell land of lab-machine, moved into Rust): refuse what cannot land (work by hand not recorded, no glimpse, lines main changed put back, a stale tree, a licence mark or REUSE file added, a workflow actionlint refuses, a title not conventional), push it, open or reuse its pull request, then by the route: github - wait for every check (one re-run of a check stuck past its usual time, a release bot's held runs approved) and squash-merge there; local - under the repository's landing lock, squash it onto origin/main (or keep its commits, --keep-commits), write Checked-tree and Checked-with on the commit and push it to the pull request's branch first, so GitHub's checks run on it while make land-check runs on that tree in a fresh worktree with the toolchain its rust-toolchain.toml pins (fetched from Rust's dist server, sha256-checked, into land's cache when the installed rustc is not the pin); post the status land/check (failure when the local check fails), wait for GitHub's checks on that commit, and move GitHub's main to it when both passed (decision 2026-12-09-land-merges-locally-github-a-mirror). Then main read back here, a tag moved where asked, and the release: a repository released here (a release-plz config, no release-plz workflow) gets its release PR made by release-plz release-pr with this token, landed by its route, then release-plz release on main (tags, GitHub release, cargo publish with the crates.io token `cargo login` placed); else a bot's release PR landed. A release PR is made and merged under that same landing lock, so a release waits while a land checks and never moves main under its check";

/// One run of land with `args`: its help when asked, else one landing. A wrong call or a stop says why on standard
/// error and ends the process with its code; nothing else is printed of it.
pub fn run(args: Vec<String>) {
    if args.iter().any(|a| a == "-h" || a == "--help") {
        print!("{}", help());
        return;
    }
    let options = asked(&args);
    if let Err(stop) = crate::land(&options) {
        eprintln!("{}", stop.said);
        std::process::exit(stop.code);
    }
}

/// What the invocation asks of land, its inputs as the contract declares them.
fn asked(args: &[String]) -> crate::Options {
    let resolved = Invocation {
        args,
        env: &ProcessEnv,
    }
    .resolve(&Contract::records());
    handle_problems(
        &lint(&Contract::records(), &resolved),
        OnProblems::FailOnError,
    );
    let get = |input: &Input<String>| {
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
    let cache = match crate::cache::Rules::read(
        get(&Contract::LAND_CACHE_LIMIT).as_deref(),
        get(&Contract::LAND_CACHE_DAYS).as_deref(),
        get(&Contract::LAND_CACHE_FLOOR).as_deref(),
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
    let secs = |input: &Input<String>| {
        get(input)
            .and_then(|v| v.parse::<u64>().ok())
            .filter(|s| *s > 0)
    };
    crate::Options {
        dir: get(&Contract::LAND_DIR).map_or_else(|| PathBuf::from("."), PathBuf::from),
        release_only: get(&Contract::LAND_RELEASE_ONLY).is_some_and(|v| v == "true"),
        tag: get(&Contract::LAND_TAG),
        move_tag: get(&Contract::LAND_MOVE),
        manual: get(&Contract::LAND_MANUAL).into_iter().collect(),
        route: get(&Contract::LAND_ROUTE).and_then(|r| crate::Route::parse(&r)),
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
        waits: crate::github::Waits {
            stuck_after: secs(&Contract::LAND_STUCK_AFTER),
            cancel_wait: secs(&Contract::LAND_CANCEL_WAIT).unwrap_or(120),
        },
        rust_dist: get(&Contract::LAND_RUST_DIST)
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| crate::toolchain::DIST.into()),
        cache,
        show_cache: get(&Contract::LAND_CACHE).is_some_and(|v| v == "true"),
        show_version: get(&Contract::LAND_VERSION).is_some_and(|v| v == "true"),
        keep_commits: get(&Contract::LAND_KEEP_COMMITS).is_some_and(|v| v == "true"),
        cargo_home,
        registry_token,
    }
}

/// land's help: what it does, and each of its inputs.
fn help() -> String {
    let mut s = format!("land [OPTIONS] [REPO_DIR]\n\n{ABOUT}\n\n");
    for r in Contract::records() {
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
