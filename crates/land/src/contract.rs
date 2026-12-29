//! land's inputs, declared once with argenv: every flag and variable it reads. The parsing and the help come from
//! these declarations (cli.rs), for the `land` binary and for `ideal-agent land` alike.
use argenv_resolve::*;

contract! {
    /// The home land's token and cargo's home are under.
    HOME: String = Input {
        key:         "home",
        ty:          Type::Path,
        env:         Some(Env { name: "HOME", ..Env::EMPTY }),
        summary:     "The user's home: the GitHub token's file is read under its .config/ideal-agent/, and cargo's home is its .cargo unless CARGO_HOME says",
        ..Input::EMPTY
    };
    /// The clone land works in.
    LAND_DIR: String = Input {
        key:         "land_dir",
        ty:          Type::Path,
        arg:         Some(Arg { value_name: "REPO_DIR", ..Arg::positional(0) }),
        summary:     "The clone (or worktree) whose current branch is landed (default: here)",
        ..Input::EMPTY
    };
    /// Whether land lands only a waiting release PR.
    LAND_RELEASE_ONLY: String = Input {
        key:         "release_only",
        ty:          Type::Bool,
        arg:         Some(Arg::long("release")),
        summary:     "Land only the release, whatever LAND_RELEASE says: in a repository released here, make its release PR, land it and release main (or release main when no PR is due); else land a waiting release PR (release-plz or release-please), its runs held for approval approved first",
        ..Input::EMPTY
    };
    /// The tag land moves onto what landed.
    LAND_TAG: String = Input {
        key:         "tag",
        ty:          Type::String,
        arg:         Some(Arg { value_name: "NAME", ..Arg::long("tag") }),
        summary:     "Tag what landed NAME (force-moved, pushed) once the pull request shows merged",
        ..Input::EMPTY
    };
    /// A second tag land moves with --tag.
    LAND_MOVE: String = Input {
        key:         "move",
        ty:          Type::String,
        arg:         Some(Arg { value_name: "NAME", ..Arg::long("move") }),
        summary:     "With --tag, move the tag NAME too (a moving tag such as v1)",
        ..Input::EMPTY
    };
    /// Work done by hand, recorded in the same change.
    LAND_MANUAL: String = Input {
        key:         "manual",
        // one action: argenv 0.4 declares a repeatable flag only as a list of allowed tokens, and an action is free text
        ty:          Type::String,
        arg:         Some(Arg { value_name: "ACTION", ..Arg::long("manual") }),
        summary:     "Work done by hand, recorded with `ocoeco manual ACTION` in the same change; without it nothing is recorded",
        ..Input::EMPTY
    };
    /// Kept for old callers.
    LAND_NO_MANUAL: String = Input {
        key:         "no_manual",
        ty:          Type::Bool,
        arg:         Some(Arg::long("no-manual")),
        summary:     "Accepted and does nothing (kept for old callers)",
        ..Input::EMPTY
    };
    /// Which way the change reaches main.
    LAND_ROUTE: String = Input {
        key:         "route",
        ty:          Type::Enum,
        allowed:     &["github", "local"],
        arg:         Some(Arg { value_name: "ROUTE", ..Arg::long("route") }),
        summary:     "github: GitHub's checks and squash merge; local: checked here on the merged tree, GitHub's main moved to it. Default: the clone's `git config land.route`, else github",
        ..Input::EMPTY
    };
    /// The GitHub token land and gh use.
    GH_TOKEN: String = Input {
        key:         "gh_token",
        ty:          Type::String,
        env:         Some(Env { name: "GH_TOKEN", ..Env::EMPTY }),
        summary:     "The GitHub token gh uses; else read from ~/.config/ideal-agent/token (mode 600). Never printed",
        ..Input::EMPTY
    };
    /// Where cargo keeps the crates.io token `cargo login` writes.
    CARGO_HOME: String = Input {
        key:         "cargo_home",
        ty:          Type::Path,
        env:         Some(Env { name: "CARGO_HOME", ..Env::EMPTY }),
        summary:     "Cargo's home (default ~/.cargo): a repository released here is released only when its credentials.toml - the crates.io token `cargo login` writes, mode 600 - is there, or CARGO_REGISTRY_TOKEN is set. land asks only whether it is there, never reads it",
        ..Input::EMPTY
    };
    /// The crates.io token cargo publish may take from the environment.
    CARGO_REGISTRY_TOKEN: String = Input {
        key:         "cargo_registry_token",
        ty:          Type::String,
        env:         Some(Env { name: "CARGO_REGISTRY_TOKEN", ..Env::EMPTY }),
        summary:     "A crates.io token in the environment, for cargo publish under release-plz release; land asks only whether it is set, never reads or prints it",
        ..Input::EMPTY
    };
    /// Who signs the landing.
    AGENT_NAME: String = Input {
        key:         "agent_name",
        ty:          Type::String,
        env:         Some(Env { name: "AGENT_NAME", ..Env::EMPTY }),
        summary:     "The session that lands, written as the squash commit's Landed-by trailer (agent-env sets it); unknown when unset",
        ..Input::EMPTY
    };
    /// Whether a release PR is landed after the change.
    LAND_RELEASE: String = Input {
        key:         "land_release",
        ty:          Type::String,
        env:         Some(Env { name: "LAND_RELEASE", ..Env::EMPTY }),
        summary:     "1 (the default): a release PR the landing brings is landed too; anything else leaves it and says so (land --release lands it)",
        ..Input::EMPTY
    };
    /// Whether the schema check is waived.
    LAND_SCHEMA_OK: String = Input {
        key:         "land_schema_ok",
        ty:          Type::String,
        env:         Some(Env { name: "LAND_SCHEMA_OK", ..Env::EMPTY }),
        summary:     "1: land a branch whose data files name no schema or are off it, deliberately - name the producer's item in the commit",
        ..Input::EMPTY
    };
    /// Whether the revert guards are waived.
    LAND_REVERT_OK: String = Input {
        key:         "land_revert_ok",
        ty:          Type::String,
        env:         Some(Env { name: "LAND_REVERT_OK", ..Env::EMPTY }),
        summary:     "1: land a change that puts back lines main changed, or takes out what main landed lately, when that is meant",
        ..Input::EMPTY
    };
    /// Whether the licence-mark guard is waived.
    LAND_LICENCE_MARK_OK: String = Input {
        key:         "land_licence_mark_ok",
        ty:          Type::String,
        env:         Some(Env { name: "LAND_LICENCE_MARK_OK", ..Env::EMPTY }),
        summary:     "1: land a change that adds a licence mark (an SPDX line) or a REUSE file, for others' code keeping its own terms",
        ..Input::EMPTY
    };
    /// How far back the stale-tree guard looks.
    LAND_REVERT_WINDOW: String = Input {
        key:         "land_revert_window",
        ty:          Type::String,
        env:         Some(Env { name: "LAND_REVERT_WINDOW", ..Env::EMPTY }),
        summary:     "How many of main's last commits the stale-tree guard reads (20)",
        ..Input::EMPTY
    };
    /// When a watched check is looked at for a stall.
    LAND_STUCK_AFTER: String = Input {
        key:         "land_stuck_after",
        ty:          Type::String,
        env:         Some(Env { name: "LAND_STUCK_AFTER", ..Env::EMPTY }),
        summary:     "Seconds after which a check still in_progress with its job's log ended is re-run once (default: 3 x the median of the last 20 successful runs + 120, else 1800); 8 such looks with nothing to re-run refuse (and, when not set here, at least an hour)",
        ..Input::EMPTY
    };
    /// How long a cancelled run is waited for.
    LAND_CANCEL_WAIT: String = Input {
        key:         "land_cancel_wait",
        ty:          Type::String,
        env:         Some(Env { name: "LAND_CANCEL_WAIT", ..Env::EMPTY }),
        summary:     "Seconds a stuck run, cancelled, is waited for to complete before its re-run (120)",
        ..Input::EMPTY
    };
    /// Whether land rebases a repository that declares land-regen.
    LAND_REGEN: String = Input {
        key:         "land_regen",
        ty:          Type::String,
        env:         Some(Env { name: "LAND_REGEN", ..Env::EMPTY }),
        summary:     "0: never rebase; else a repository that declares `make land-regen` has its branch rebased on origin/main, its records and pages settled",
        ..Input::EMPTY
    };
    /// Where a pinned Rust toolchain is fetched from.
    LAND_RUST_DIST: String = Input {
        key:         "land_rust_dist",
        ty:          Type::String,
        env:         Some(Env { name: "LAND_RUST_DIST", ..Env::EMPTY }),
        summary:     "Rust's dist server the local route fetches a pinned toolchain from when the installed rustc is not the pin (default https://static.rust-lang.org; a file:// URL for a mirror)",
        ..Input::EMPTY
    };
    /// Whether land keeps the branch's commits as they are.
    LAND_KEEP_COMMITS: String = Input {
        key:         "keep_commits",
        ty:          Type::Bool,
        arg:         Some(Arg::long("keep-commits")),
        summary:     "Land the branch's commits each as it is - title, body, trailers - not one squash: main fast-forwards to them (the branch rebased on main first when it is behind), the checks run once on the final tree, every title is held to the conventional rule, and Checked-tree, Checked-with and Landed-by go on the last commit. The local route only, for now",
        ..Input::EMPTY
    };
    /// Whether land only says its version.
    LAND_VERSION: String = Input {
        key:         "show_version",
        ty:          Type::Bool,
        arg:         Some(Arg::long("version")),
        summary:     "Say the version land runs (`land VERSION`) - so a pin check can ask it - and change nothing, land nothing",
        ..Input::EMPTY
    };
    /// Whether land only shows its cache.
    LAND_CACHE: String = Input {
        key:         "show_cache",
        ty:          Type::Bool,
        arg:         Some(Arg::long("cache")),
        summary:     "Show land's cache ($XDG_CACHE_HOME/land, else ~/.cache/land: a folder per clone the local route checks in, the toolchains fetched for pins) - each entry, its size and last use, the whole against its limit - and change nothing, land nothing",
        ..Input::EMPTY
    };
    /// The size land's cache is pruned to.
    LAND_CACHE_LIMIT: String = Input {
        key:         "land_cache_limit",
        ty:          Type::String,
        env:         Some(Env { name: "LAND_CACHE_LIMIT", ..Env::EMPTY }),
        summary:     "The size land's cache is held to (60G; bytes, or K, M, G, T): each landing by the local route then removes what was used least lately, never what another landing holds, and empties its own cargo targets when they alone are over it, and says so; a target over half of it loses the repository's own builds after the check",
        ..Input::EMPTY
    };
    /// The days after which an unused cache entry goes.
    LAND_CACHE_DAYS: String = Input {
        key:         "land_cache_days",
        ty:          Type::String,
        env:         Some(Env { name: "LAND_CACHE_DAYS", ..Env::EMPTY }),
        summary:     "Days after which a cache entry no landing used is removed, by each landing by the local route (14)",
        ..Input::EMPTY
    };
    /// The free space land's cache leaves on its disk.
    LAND_CACHE_FLOOR: String = Input {
        key:         "land_cache_floor",
        ty:          Type::String,
        env:         Some(Env { name: "LAND_CACHE_FLOOR", ..Env::EMPTY }),
        summary:     "The free space land's cache leaves on its disk (10%, a share of the disk, or a size such as 100G): where LAND_CACHE_LIMIT would leave less, the cache is held to what leaves this much; a landing's own dependencies' builds, and what was used within the day, go only once half of it is gone",
        ..Input::EMPTY
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_declaration_holds() {
        let problems = Contract::problems();
        assert!(problems.is_empty(), "{problems:#?}");
    }
}
