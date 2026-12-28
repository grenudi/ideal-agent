//! The local route (decision 2026-12-09-land-merges-locally-github-a-mirror): main moves here, to a tree checked
//! here, and GitHub gets that same commit. Under the repository's landing lock, the branch is squashed onto
//! origin/main; that tree is checked in a fresh worktree of its own with the toolchain the repository pins,
//! running its `make land-check`, which must leave the tree as it found it; the commit says so in its trailers
//! Checked-tree and Checked-with; it goes to the pull request's branch, the status land/check is posted on it,
//! and then GitHub's main is moved to it - the pull request shows merged. On a failure nothing moves.
use super::github;
use super::proc::{default_branch, git, git_says, oneline, pause, run, run_env, Out};
use super::Stop;
use std::fs::File;
use std::os::unix::io::AsRawFd;
use std::path::{Path, PathBuf};

crate::realises!(
    crate::ideas::D_2026_12_28_CHECKS_BUILD_WITHOUT_DEBUG_INFO,
    "d6c9a6aef34c0017"
);

/// The commit status the local route posts: a repository whose main must be protected requires this context.
pub const STATUS: &str = "land/check";

/// The repository's landing lock: one lander per repository at a time, the others wait in line (flock on a file in
/// its common git dir, so every worktree of the clone shares it). Let go when dropped, or when land ends. The local
/// route's landing holds it, and so does a release from finding its PR to its merge, so main never moves under
/// another land's check. A release takes it after its own hold (running::claim_release) and no holder of this lock
/// takes that one: two lands never wait for each other.
pub struct Lock {
    _held: File,
}

impl Lock {
    pub fn take(dir: &Path) -> Result<Lock, Stop> {
        let common = common_dir(dir)?;
        let path = common.join("land.lock");
        let file = File::create(&path).map_err(|e| {
            Stop::refuse(format!(
                "land: cannot open the landing lock {} ({e}) - nothing landed",
                path.display()
            ))
        })?;
        let fd = file.as_raw_fd();
        // SAFETY: flock on a file descriptor this File owns; it is let go when the File closes.
        if unsafe { libc::flock(fd, libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            println!("land: waiting for this repository's landing lock (another land holds it)");
            // SAFETY: as above, blocking until the other lander lets go.
            if unsafe { libc::flock(fd, libc::LOCK_EX) } != 0 {
                return Err(Stop::refuse(format!(
                    "land: the landing lock {} could not be taken - nothing landed",
                    path.display()
                )));
            }
        }
        Ok(Lock { _held: file })
    }
}

fn common_dir(dir: &Path) -> Result<PathBuf, Stop> {
    let c = git_says(
        dir,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    );
    if c.is_empty() {
        return Err(Stop::refuse("land: not in a clone - nothing landed"));
    }
    Ok(PathBuf::from(c))
}

/// Where the local route checks: a folder per clone under the cache - named by the clone's folder and a hash of
/// its git dir, so two clones of one name never share it while each holds its own lock - with the worktree and the
/// cargo target.
pub(super) fn place(dir: &Path) -> Result<PathBuf, Stop> {
    use sha2::Digest;
    let common = common_dir(dir)?;
    let top = if common.file_name().is_some_and(|n| n == ".git") {
        common.parent().unwrap_or(&common).to_path_buf()
    } else {
        common.clone()
    };
    let name = top
        .file_name()
        .map(|n| n.to_string_lossy().trim_end_matches(".git").to_string())
        .unwrap_or_else(|| "repository".into());
    let hash = sha2::Sha256::digest(common.to_string_lossy().as_bytes());
    let short: String = hash.iter().take(6).map(|b| format!("{b:02x}")).collect();
    Ok(super::cache::root().join(format!("{name}-{short}")))
}

/// The squash of `head` onto `main` (both commits, read once), as a tree: git merges the two in memory; a conflict
/// refuses.
fn merged_tree(dir: &Path, main: &str, head: &str) -> Result<String, Stop> {
    let o = git(
        dir,
        &["merge-tree", "--write-tree", "--no-messages", main, head],
    );
    let tree = o.stdout.lines().next().unwrap_or("").to_string();
    if !o.ok || tree.is_empty() {
        let files: Vec<&str> = o.stdout.lines().skip(1).filter(|l| !l.is_empty()).collect();
        let main = default_branch(dir);
        // a base that declares land-regen is rebased by land itself, its records and pages settled: main moved under
        // the merge, so land again - a rebase by hand meets the conflicts land would have settled
        let how = if super::regen::renders_pages(dir) {
            format!("land again with a clean tree and LAND_REGEN unset: land rebases on origin/{main} itself, settling records and pages a rebase by hand would leave in conflict")
        } else {
            format!("rebase on origin/{main} and land again")
        };
        return Err(Stop::refuse(format!(
            "land: the branch conflicts with {main} ({how}) - nothing landed{}",
            if files.is_empty() {
                String::new()
            } else {
                format!(":\n{}", files.join("\n"))
            }
        )));
    }
    Ok(tree)
}

/// A commit of `tree` on origin/main with `message`.
fn commit_tree(dir: &Path, tree: &str, parent: &str, message: &str) -> Result<String, Stop> {
    let (email, name) = super::proc::ident(dir);
    let env = [
        (
            "GIT_AUTHOR_NAME",
            std::env::var("GIT_AUTHOR_NAME").unwrap_or(name.clone()),
        ),
        (
            "GIT_AUTHOR_EMAIL",
            std::env::var("GIT_AUTHOR_EMAIL").unwrap_or(email.clone()),
        ),
        (
            "GIT_COMMITTER_NAME",
            std::env::var("GIT_COMMITTER_NAME").unwrap_or(name),
        ),
        (
            "GIT_COMMITTER_EMAIL",
            std::env::var("GIT_COMMITTER_EMAIL").unwrap_or(email),
        ),
    ];
    let env: Vec<(&str, &str)> = env.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let o = run_env(
        "git",
        &["commit-tree", tree, "-p", parent, "-m", message],
        dir,
        &env,
    );
    if !o.ok || o.stdout.is_empty() {
        return Err(Stop::refuse(format!(
            "land: git commit-tree failed ({}) - nothing landed",
            oneline(&o.stderr)
        )));
    }
    Ok(o.stdout)
}

/// What the check ran with, for the Checked-with trailer, and what of the cache it used.
struct Checked {
    with: String,
    used: Vec<PathBuf>,
}

/// A fresh worktree of `commit`, removed when dropped.
pub(super) struct Fresh<'a> {
    clone: &'a Path,
    pub(super) at: PathBuf,
}

impl<'a> Fresh<'a> {
    pub(super) fn add(clone: &'a Path, at: PathBuf, commit: &str) -> Result<Fresh<'a>, Stop> {
        let f = Fresh { clone, at };
        f.remove();
        if let Some(p) = f.at.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        let at = f.at.to_string_lossy().to_string();
        let o = git(clone, &["worktree", "add", "-q", "--detach", &at, commit]);
        if !o.ok {
            return Err(Stop::refuse(format!(
                "land: a fresh worktree of {commit} could not be made ({}) - nothing landed",
                oneline(&o.stderr)
            )));
        }
        Ok(f)
    }

    fn remove(&self) {
        let at = self.at.to_string_lossy().to_string();
        git(self.clone, &["worktree", "remove", "--force", &at]);
        let _ = std::fs::remove_dir_all(&self.at);
        git(self.clone, &["worktree", "prune"]);
    }
}

impl Drop for Fresh<'_> {
    fn drop(&mut self) {
        self.remove();
    }
}

/// A land-check made ready in a fresh worktree of the candidate, not yet run: what it will be checked with is known
/// already - so the commit that lands can carry it, and be pushed, before the check runs (backlog
/// land-checks-side-by-side). The toolchain its rust-toolchain file pins (rustup reads it there), cargo's target
/// kept per repository, and unchanged files with the time they had (stamps.rs), so only what changed is built again.
struct Prepared<'a> {
    _held: File,
    /// Held while the check runs with it, so another landing's pruning leaves it.
    _toolchain: super::toolchain::Use,
    fresh: Fresh<'a>,
    env: Vec<(String, String)>,
    with: String,
    used: Vec<PathBuf>,
    target: PathBuf,
    laid: super::stamps::Laid,
    /// The cache's end: over half of its limit the target loses the repository's own builds after the check.
    rules: super::cache::Rules,
    tree: String,
    trunk: String,
}

fn prepare<'a>(
    dir: &'a Path,
    candidate: &str,
    tree: &str,
    dist: &str,
    rules: &super::cache::Rules,
) -> Result<Prepared<'a>, Stop> {
    let place = place(dir)?;
    // held while the check runs, so the cache's pruning by another landing leaves this folder
    let held =
        super::cache::hold(&super::cache::place_lock(&place), false, true).ok_or_else(|| {
            Stop::refuse(format!(
                "land: the cache folder {} could not be locked - nothing landed",
                place.display()
            ))
        })?;
    let _ = std::fs::create_dir_all(&place);
    super::cache::mark_used(&place);
    let fresh = Fresh::add(dir, place.join("check"), candidate)?;
    let wt = fresh.at.as_path();
    if !run("make", &["-n", "land-check"], wt).ok {
        return Err(Stop::refuse("land: this repository declares no land-check (a Makefile target running its checks) - the local route has nothing to check; nothing landed"));
    }
    let cache = place.parent().unwrap_or(&place).to_path_buf();
    let rust = super::toolchain::for_tree(wt, &cache, dist)?;
    // a name of its own: a land before 0.3.163 builds into target or target-own, and from another profile
    let own = match &rust.bin {
        Some(_) => format!("target-lean-{}", rust.key),
        None => "target-lean".to_string(),
    };
    // what an older land or an older pin built there is of no use any more
    for e in std::fs::read_dir(&place).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with("target") && name != own && name != "target-release" {
            let size = super::cache::said_size(super::cache::bytes(&e.path()));
            match std::fs::remove_dir_all(e.path()) {
                Ok(()) => {
                    println!("land: cache: removed {name} ({size}), builds of an older land or pin")
                }
                Err(why) => println!("land: cache: {name} could not be removed ({why})"),
            }
        }
    }
    let target = place.join(own);
    let trust = super::workflows::check_runs_there_too(wt);
    let laid = super::stamps::lay(wt, &target, trust).map_err(|why| {
        Stop::refuse(format!(
            "land: the record of what was built last could not be renewed ({why}) - nothing landed"
        ))
    })?;
    let mut env = vec![
        (
            "CARGO_TARGET_DIR".to_string(),
            target.to_string_lossy().to_string(),
        ),
        ("CARGO_INCREMENTAL".to_string(), "0".to_string()),
        // a check's builds are never debugged, and a panic names its file and line without it: lab-tools' take 2.4 GB
        // so, and 12 with it (research why-landings-build-anew)
        ("CARGO_PROFILE_DEV_DEBUG".to_string(), "0".to_string()),
    ];
    if let Some(bin) = &rust.bin {
        let path = match std::env::var("PATH").unwrap_or_default() {
            p if p.is_empty() => bin.display().to_string(),
            p => format!("{}:{p}", bin.display()),
        };
        env.push(("PATH".into(), path));
        env.push(("RUSTC".into(), bin.join("rustc").to_string_lossy().into()));
        env.push((
            "RUSTDOC".into(),
            bin.join("rustdoc").to_string_lossy().into(),
        ));
    }
    let mut with = "make land-check, a fresh worktree".to_string();
    if !rust.said.is_empty() {
        with.push_str(&format!(", {}", rust.said));
    }
    let used = std::iter::once(place.clone())
        .chain(rust.home.clone())
        .collect();
    Ok(Prepared {
        _held: held,
        _toolchain: rust,
        fresh,
        env,
        with,
        used,
        target,
        laid,
        rules: rules.clone(),
        tree: tree.to_string(),
        trunk: default_branch(dir),
    })
}

impl Prepared<'_> {
    /// Runs the land-check; the tree must be left as it was found - a check that rewrites a tracked file (a
    /// Cargo.lock: cargo without --locked) fails.
    fn run(&self) -> Result<Checked, Stop> {
        let wt = self.fresh.at.as_path();
        let env: Vec<(&str, &str)> = self
            .env
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        println!(
            "land: checking the squash on origin/{} (tree {}) in a fresh worktree: make land-check",
            self.trunk,
            &self.tree[..12.min(self.tree.len())]
        );
        let o: Out = run_env("make", &["-s", "land-check"], wt, &env);
        // read before the clean, so nothing the clean does is laid to the check
        let left = git_says(wt, &["status", "--porcelain"]);
        if let Some(path) = super::stamps::settle(wt, &self.target, &self.laid) {
            println!("land: the check touched {path}, so the next one builds all of this repository's crates again (a check that leaves the tracked files and folders alone lets it build only what changed)");
        }
        let rules = self.rules.here(&super::cache::root());
        if super::cache::bytes(&self.target) > rules.limit / 2 {
            clean(wt, &env, &self.target);
        }
        if !o.ok {
            return Err(Stop::refuse(format!(
                "land: make land-check failed on the merged tree - nothing landed:\n{}",
                o.both()
            )));
        }
        if !left.is_empty() {
            return Err(Stop::refuse(format!("land: make land-check changed the tree it checked - a check must leave it as it found it (cargo --locked) - nothing landed:\n{left}")));
        }
        println!(
            "land: make land-check passed on the merged tree ({})",
            self.with
        );
        super::said_tail(&o.both());
        Ok(Checked {
            with: self.with.clone(),
            used: self.used.clone(),
        })
    }
}

/// After a check, passed or failed, that left more than half of the cache's limit in its target (the limit as the
/// disk's free space leaves it, cache.rs): what it built of the
/// repository's own crates goes, since each release leaves another copy beside the last (lab-tools', 2026-12-28:
/// 37 GB, 6 GB without them), and the next check builds them all again. The dependencies' builds stay. The check's
/// verdict never hangs on it: where cargo refuses to clean, that is said, and the cache's limit ends the target
/// instead (cache.rs).
///
/// cargo cleans one workspace, for one profile and target at a time (dev for the host when not told), so it is asked
/// for each workspace here - a tracked Cargo.lock beside its Cargo.toml - and each profile folder the target holds.
fn clean(wt: &Path, env: &[(&str, &str)], target: &Path) {
    let locks = git_says(
        wt,
        &["ls-files", "--", "Cargo.lock", ":(glob)**/Cargo.lock"],
    );
    let built = super::builds::profiles(target);
    let mut failed: Option<String> = None;
    for lock in locks.lines() {
        let manifest = wt.join(lock).with_file_name("Cargo.toml");
        if !manifest.is_file() {
            continue;
        }
        let manifest = manifest.to_string_lossy();
        // each member by name: `clean --workspace` is newer than the cargo a repository may pin (1.88 has none)
        let members = match members(wt, env, &manifest) {
            Ok(m) => m,
            Err(why) => {
                failed.get_or_insert(why);
                continue;
            }
        };
        for (triple, profile) in &built {
            let mut args = vec![
                "clean",
                "--locked",
                "--manifest-path",
                &manifest,
                "--profile",
                profile,
            ];
            args.extend(members.iter().flat_map(|m| ["-p", m.as_str()]));
            if let Some(t) = triple {
                args.extend(["--target", t]);
            }
            let o = run_env("cargo", &args, wt, env);
            if !o.ok && failed.is_none() {
                failed = Some(format!("cargo {}: {}", args.join(" "), oneline(&o.stderr)));
            }
        }
    }
    if let Some(why) = failed {
        println!("land: some of the check's own builds stay in the cache - {why}");
    }
}

/// The members of the workspace at `manifest`, each as cargo's `-p` takes it: NAME@VERSION.
fn members(wt: &Path, env: &[(&str, &str)], manifest: &str) -> Result<Vec<String>, String> {
    let args = [
        "metadata",
        "--no-deps",
        "--format-version",
        "1",
        "--locked",
        "--manifest-path",
        manifest,
    ];
    let o = run_env("cargo", &args, wt, env);
    let said = serde_json::from_str::<serde_json::Value>(&o.stdout).unwrap_or_default();
    let named: Vec<String> = said["packages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| {
            Some(format!(
                "{}@{}",
                p["name"].as_str()?,
                p["version"].as_str()?
            ))
        })
        .collect();
    if !o.ok || named.is_empty() {
        return Err(format!(
            "cargo metadata named no crate of {manifest}: {}",
            oneline(&o.stderr)
        ));
    }
    Ok(named)
}

/// The branch's commits kept as they are (backlog land-keeps-commits; lab-tools' owner, 2026-12-24: commits each read
/// and reviewed, in different crates, ride together under their own titles, which release-plz needs per crate). The
/// branch is on main's tip - rebased once when it is behind, a conflict refusing - so main fast-forwards to it; a
/// merge in the range is refused (a rebase would drop its own change). `head` is left at the head to check.
fn keep_head(dir: &Path, b: &str, trunk: &str, head: &mut String) -> Result<(), Stop> {
    let om = format!("origin/{trunk}");
    if !git_says(dir, &["rev-list", "--merges", &format!("{om}..HEAD")]).is_empty() {
        return Err(Stop::refuse(format!("land: {b} holds a merge commit - --keep-commits lands a line of commits (a rebase would drop a merge's own change); rebase it into one, or land without --keep-commits; nothing landed")));
    }
    if !git(dir, &["merge-base", "--is-ancestor", &om, "HEAD"]).ok {
        if !git_says(dir, &["status", "--porcelain"]).is_empty() {
            return Err(Stop::refuse(format!("land: {b} is behind {om} and the tree holds uncommitted work - commit or set it aside, and land again; nothing landed")));
        }
        println!("land: {b} is behind {om} - rebasing it, its commits kept");
        if !git(dir, &["rebase", "-q", &om]).ok {
            git(dir, &["rebase", "--abort"]);
            return Err(Stop::refuse(format!("land: {b} conflicts with {om} - the rebase is undone; rebase it by hand and land again (the branch is pushed and its pull request open; nothing landed)")));
        }
        github::push_branch(dir, b)?;
        *head = git_says(dir, &["rev-parse", "HEAD"]);
    }
    Ok(())
}

/// The head `h` to land with its commits kept: its last commit made again - never from the index or a HEAD moved
/// since - by `commit-tree` with the same tree, parent, author and date, its message carrying Checked-tree,
/// Checked-with and Landed-by (replaced if a landing before put them). Every title was held to the conventional
/// rule, and the range to the stale-tree and revert guards, before the push.
fn keep_commit(
    dir: &Path,
    trunk: &str,
    h: &str,
    tree: &str,
    with: &str,
    landed_by: &str,
) -> Result<String, Stop> {
    let om = format!("origin/{trunk}");
    // the checked head's last message, its trailers by git's own rule (no `---` divider; a landing's before replaced)
    let last = git_says(dir, &["log", "-1", "--format=%B", h]);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let msg_file =
        std::env::temp_dir().join(format!("land-keep-{}-{nanos}.msg", std::process::id()));
    let written = std::fs::write(&msg_file, format!("{last}\n")).is_ok()
        && git(
            dir,
            &[
                "interpret-trailers",
                "--in-place",
                "--no-divider",
                "--if-exists",
                "replace",
                "--trailer",
                &format!("Checked-tree: {tree}"),
                "--trailer",
                &format!("Checked-with: {with}"),
                "--trailer",
                &format!("Landed-by: {landed_by}"),
                &msg_file.to_string_lossy(),
            ],
        )
        .ok;
    let message = std::fs::read_to_string(&msg_file).unwrap_or_default();
    let _ = std::fs::remove_file(&msg_file);
    if !written || message.trim().is_empty() {
        return Err(Stop::refuse(
            "land: the last commit's trailers could not be written - nothing landed",
        ));
    }
    // the same commit again - its tree, parent, author and date - with the trailers on its message
    let who = git_says(dir, &["log", "-1", "--format=%an%x00%ae%x00%aI", h]);
    let mut who = who.split('\0');
    let (name, email, date) = (
        who.next().unwrap_or("").to_string(),
        who.next().unwrap_or("").to_string(),
        who.next().unwrap_or("").to_string(),
    );
    let parent = git_says(dir, &["rev-parse", &format!("{h}^")]);
    let o = run_env(
        "git",
        &["commit-tree", tree, "-p", &parent, "-m", &message],
        dir,
        &[
            ("GIT_AUTHOR_NAME", name.as_str()),
            ("GIT_AUTHOR_EMAIL", email.as_str()),
            ("GIT_AUTHOR_DATE", date.as_str()),
        ],
    );
    if !o.ok || o.stdout.is_empty() {
        return Err(Stop::refuse(format!(
            "land: the last commit could not be made again with its trailers ({}) - nothing landed",
            oneline(&o.stderr)
        )));
    }
    let landed = o.stdout;
    let n = git_says(dir, &["rev-list", "--count", &format!("{om}..{landed}")]);
    println!("land: {n} commit(s) kept as they are; the last carries Checked-tree, Checked-with and Landed-by");
    Ok(landed)
}

/// Posts the status land/check on a commit: `state` success or failure, with what was checked (140 chars at most).
fn post_status(dir: &Path, commit: &str, state: &str, description: &str) -> Out {
    let path = format!("repos/{{owner}}/{{repo}}/statuses/{commit}");
    let description: String = description.chars().take(140).collect();
    super::proc::gh(
        dir,
        &[
            "api",
            "-X",
            "POST",
            &path,
            "-f",
            &format!("state={state}"),
            "-f",
            &format!("context={STATUS}"),
            "-f",
            &format!("description={description}"),
        ],
    )
}

/// The landing's message: the conventional title, the PR's body, who landed it, and what was checked.
fn message(title: &str, body: &str, tree: &str, with: &str) -> String {
    format!(
        "{title}\n\n{}\nChecked-tree: {tree}\nChecked-with: {with}\n",
        body.trim_start()
    )
}

/// Whether the repository here declares `make land-check`: asked before anything is pushed.
pub fn declares_check(dir: &Path) -> bool {
    dir.join("Makefile").is_file() && run("make", &["-n", "land-check"], dir).ok
}

/// Lands pull request `pr` of branch `b` by the local route: the commit main was moved to, and what of land's
/// cache its check used (kept when the cache is pruned after, cache.rs). `regen`: when main moved between land's
/// rebase and this merge, a repository that declares `make land-regen` is rebased once more here, its records and
/// pages settled, rather than the session sent to rebase by hand (backlog land-rebases-on-a-race).
#[allow(clippy::too_many_arguments)]
pub fn land(
    _held: &Lock,
    dir: &Path,
    b: &str,
    pr: &str,
    landed_by: &str,
    dist: &str,
    cache: &super::cache::Rules,
    regen: bool,
    keep_commits: bool,
    waits: &github::Waits,
) -> Result<(String, Vec<PathBuf>), Stop> {
    let trunk = default_branch(dir);
    if !git(dir, &["fetch", "-q", "origin", &trunk]).ok {
        return Err(Stop::refuse(format!(
            "land: git fetch origin {trunk} failed - nothing landed"
        )));
    }
    let mut main = git_says(dir, &["rev-parse", &format!("origin/{trunk}")]);
    let mut head = git_says(dir, &["rev-parse", "HEAD"]);
    // a rebase here can settle it only when the squash conflicts, the tree is clean and main is not in the branch
    // already - else the refusal stands as it is
    let rebasable = |stop: &Stop| {
        stop.said.contains("conflicts with")
            && git_says(dir, &["status", "--porcelain"]).is_empty()
            && !git(dir, &["merge-base", "--is-ancestor", &main, "HEAD"]).ok
    };
    let tree = match merged_tree(dir, &main, &head) {
        Ok(t) => t,
        Err(stop) if regen && super::regen::renders_pages(dir) && rebasable(&stop) => {
            println!("land: main moved while landing - rebasing on it once more");
            let pushed = |s: Stop| {
                Stop::refuse(format!(
                    "{} (the branch is pushed and its pull request open; nothing landed)",
                    s.said.replace(" - nothing pushed", "")
                ))
            };
            super::regen::rebase(dir, true).map_err(pushed)?;
            github::push_branch(dir, b)?;
            // what the branch is now on: a fetch since may have moved origin's main again
            main = git_says(dir, &["rev-parse", &format!("origin/{trunk}")]);
            head = git_says(dir, &["rev-parse", "HEAD"]);
            merged_tree(dir, &main, &head)?
        }
        Err(stop) => return Err(stop),
    };
    if tree == git_says(dir, &["rev-parse", &format!("{main}^{{tree}}")]) {
        return Err(Stop::refuse(format!(
            "land: the branch changes nothing on origin/{trunk} - nothing to land"
        )));
    }
    // the commit that lands is made before the check - its tree the one checked, what it is checked with known - and
    // pushed first, so GitHub's checks run on it while the local check runs (backlog land-checks-side-by-side)
    let (landed, prepared) = if keep_commits {
        keep_head(dir, b, &trunk, &mut head)?;
        let h = head.clone();
        let tree = git_says(dir, &["rev-parse", &format!("{h}^{{tree}}")]);
        let prepared = prepare(dir, &h, &tree, dist, cache)?;
        let landed = keep_commit(dir, &trunk, &h, &tree, &prepared.with, landed_by)?;
        (landed, prepared)
    } else {
        let candidate = commit_tree(dir, &tree, &main, "land: the candidate")?;
        let prepared = prepare(dir, &candidate, &tree, dist, cache)?;
        let title = github::squash_title(dir, pr).unwrap_or_else(|| {
            git_says(dir, &["log", "-1", "--format=%s", "HEAD"]) + &format!(" (#{pr})")
        });
        let body = github::squash_body(dir, pr, landed_by);
        let landed = commit_tree(
            dir,
            &tree,
            &main,
            &message(&title, &body, &tree, &prepared.with),
        )?;
        (landed, prepared)
    };
    let lease = format!("--force-with-lease=refs/heads/{b}:{head}");
    let o = git(
        dir,
        &[
            "push",
            "-q",
            &lease,
            "origin",
            &format!("{landed}:refs/heads/{b}"),
        ],
    );
    if !o.ok {
        return Err(Stop::refuse(format!(
            "land: the commit to check could not be pushed to {b} ({}) - nothing landed",
            oneline(&o.stderr)
        )));
    }
    println!(
        "land: {} pushed to {b} - GitHub's checks run on it while the local check runs; main moves when both are green",
        &landed[..7]
    );
    let checked = match prepared.run() {
        Ok(c) => c,
        Err(stop) => {
            // a red status on the commit, so a green CI cannot be merged by hand where the status is required; the
            // pull request's branch back where it was, so it never holds a failed commit that reads as checked
            let marked = post_status(dir, &landed, "failure", "failed here: make land-check").ok;
            let back = git(
                dir,
                &[
                    "push",
                    "-q",
                    &format!("--force-with-lease=refs/heads/{b}:{landed}"),
                    "origin",
                    &format!("{head}:refs/heads/{b}"),
                ],
            )
            .ok;
            return Err(Stop::refuse(format!(
                "{} ({} on {}; the pull request's branch {})",
                stop.said,
                if marked {
                    format!("{STATUS} failure posted")
                } else {
                    format!("GitHub refused the {STATUS} failure status")
                },
                &landed[..7],
                if back {
                    format!("is back at {}", &head[..7.min(head.len())])
                } else {
                    "still holds it".to_string()
                }
            )));
        }
    };
    drop(prepared);
    // GitHub shows the pushed commit as the pull request's head before its checks are judged on it
    for _ in 0..15 {
        let at = super::proc::gh_says(
            dir,
            &[
                "pr",
                "view",
                pr,
                "--json",
                "headRefOid",
                "-q",
                ".headRefOid",
            ],
        );
        if at == landed {
            break;
        }
        pause(2);
    }
    // GitHub's checks on that same commit, judged as the GitHub route judges them - before land/check=success is
    // posted, which is itself a check: posted first, it alone could pass for GitHub's runs not registered yet
    github::checks(dir, pr, waits, Some(&landed))?;
    let o = post_status(
        dir,
        &landed,
        "success",
        &format!("checked here: {}", checked.with),
    );
    if !o.ok {
        return Err(Stop::refuse(format!("land: GitHub refused the status {STATUS} on {} ({}) - main not moved; the pull request's branch holds the checked commit", &landed[..7], oneline(&o.both()))));
    }
    // with the commits kept, the local branch follows only now, the check passed - unless it moved since
    if keep_commits
        && !git(
            dir,
            &["update-ref", &format!("refs/heads/{b}"), &landed, &head],
        )
        .ok
    {
        println!("land: {b} moved here during the check - what was checked lands; the commits made since stay on {b} here, not landed");
    }
    let o = git(
        dir,
        &[
            "push",
            "-q",
            "origin",
            &format!("{landed}:refs/heads/{trunk}"),
        ],
    );
    if !o.ok {
        return Err(Stop::refuse(format!("land: GitHub's {trunk} did not take the checked commit ({}) - {trunk} moved by another hand, or a rule refused it; {trunk} not moved, the pull request's branch holds the checked squash: land again", oneline(&o.stderr))));
    }
    println!(
        "land: {trunk} moved to {} - checked here, status {STATUS} posted",
        &landed[..7]
    );
    let mut merged = false;
    for _ in 0..15 {
        if github::state(dir, pr) == "MERGED" {
            merged = true;
            break;
        }
        pause(2);
    }
    if merged {
        if !git(dir, &["push", "-q", "origin", "--delete", b]).ok {
            println!("land: the branch {b} was not deleted on GitHub");
        }
    } else {
        println!("land: GitHub does not show {pr} merged yet - main holds the change; its branch {b} is kept");
    }
    Ok((landed, checked.used))
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_trailers_close_the_message() {
        let m = super::message(
            "feat: a (#3)",
            "a body\n\nLanded-by: x",
            "abc",
            "make land-check",
        );
        assert_eq!(
            m,
            "feat: a (#3)\n\na body\n\nLanded-by: x\nChecked-tree: abc\nChecked-with: make land-check\n"
        );
    }
}
