//! What land does on GitHub: push the branch, open or reuse its pull request, wait for its checks (re-running once
//! a check GitHub left in_progress after its log ended, approving a release bot's runs held for approval), merge it
//! with a conventional squash title, and bring main back here. The route of the shell land, carried over with its
//! tests (tests/land/push.sh, stuck.sh, approve.sh, title.sh); the local route (local.rs) uses the push, the pull
//! request and the title, and leaves GitHub's checks and merge out.
use super::guards::conventional;
use super::proc::{default_branch, gh, gh_says, git, git_says, oneline, pause, status_within};
use super::Stop;
use std::path::Path;

/// Pushes the branch. A plain push; if the remote refuses it and the branch is the change's own (never main or
/// master), its remote tip the one this clone last saw and not in its history - the branch was rebased since its
/// last push - pushes again with a lease set to that tip, so only it is replaced. A remote branch that moved since
/// this clone last looked is never overwritten.
pub fn push_branch(dir: &Path, b: &str) -> Result<(), Stop> {
    let first = git(dir, &["push", "-q", "-u", "origin", b]);
    if first.ok {
        return Ok(());
    }
    let mut err = first.stderr;
    let tip = if b == "main" || b == "master" || b == default_branch(dir) {
        String::new()
    } else {
        git_says(dir, &["ls-remote", "origin", &format!("refs/heads/{b}")])
            .split('\t')
            .next()
            .unwrap_or("")
            .to_string()
    };
    let seen = git_says(
        dir,
        &[
            "rev-parse",
            "-q",
            "--verify",
            &format!("refs/remotes/origin/{b}"),
        ],
    );
    let ancestor = |a: &str, d: &str| git(dir, &["merge-base", "--is-ancestor", a, d]).ok;
    if !tip.is_empty() && tip == seen && !ancestor(&tip, "HEAD") && !ancestor("HEAD", &tip) {
        let lease = format!("--force-with-lease={b}:{tip}");
        let again = git(dir, &["push", "-q", "-u", &lease, "origin", b]);
        if again.ok {
            println!(
                "land: {b} pushed over its old head {} (rebased) with a lease",
                &tip[..7.min(tip.len())]
            );
            return Ok(());
        }
        err = again.stderr;
    }
    Err(Stop::refuse(format!(
        "land: push of {b} refused ({}) - nothing landed",
        oneline(&err)
    )))
}

/// The open pull request of this branch: an earlier, merged or closed one of the same name is never reused.
fn open_pr(dir: &Path, b: &str) -> String {
    gh_says(
        dir,
        &[
            "pr",
            "list",
            "--head",
            b,
            "--state",
            "open",
            "--json",
            "number",
            "-q",
            ".[0].number // empty",
        ],
    )
}

/// The branch's open pull request, opened when there is none (title and body from the commits).
pub fn pull_request(dir: &Path, b: &str) -> Result<String, Stop> {
    let mut pr = open_pr(dir, b);
    if pr.is_empty() {
        let out = gh(
            dir,
            &[
                "pr",
                "create",
                "--fill",
                "--head",
                b,
                "--base",
                &default_branch(dir),
            ],
        );
        if !out.ok {
            return Err(Stop::refuse(format!(
                "land: could not open the pull request for {b} ({}) - the branch is pushed, nothing merged",
                oneline(&out.both())
            )));
        }
        pr = open_pr(dir, b);
    }
    if pr.is_empty() {
        return Err(Stop::refuse(format!(
            "land: no open pull request for {b} after opening one - nothing merged"
        )));
    }
    println!(
        "land: {}",
        gh_says(dir, &["pr", "view", &pr, "--json", "url", "-q", ".url"])
    );
    Ok(pr)
}

/// The squash commit's title: the PR's own when it is conventional, else the first conventional commit title of
/// the branch - `gh pr create --fill` titles a PR of several commits with the branch name - with " (#N)" after it,
/// as GitHub writes it. None when neither is conventional.
pub fn squash_title(dir: &Path, pr: &str) -> Option<String> {
    let mut t = gh_says(dir, &["pr", "view", pr, "--json", "title", "-q", ".title"]);
    if !conventional(&t) {
        t = git_says(
            dir,
            &[
                "log",
                "--reverse",
                "--format=%s",
                &format!("origin/{}..HEAD", default_branch(dir)),
            ],
        )
        .lines()
        .find(|l| conventional(l))
        .unwrap_or("")
        .to_string();
    }
    if t.is_empty() {
        return None;
    }
    let number = format!(" (#{pr})");
    Some(if t.ends_with(&number) {
        t
    } else {
        format!("{t}{number}")
    })
}

/// The squash commit's body: the PR's, and which session landed it.
pub fn squash_body(dir: &Path, pr: &str, landed_by: &str) -> String {
    let body = gh_says(dir, &["pr", "view", pr, "--json", "body", "-q", ".body"]);
    format!("{body}\n\nLanded-by: {landed_by}")
}

/// Merges a pull request: the plain merge, then (a protected branch whose checks all passed) with the owner's
/// bypass; a merge gh reports failed that GitHub shows merged stands.
pub fn merge(dir: &Path, pr: &str, landed_by: &str) -> Result<(), Stop> {
    let body = squash_body(dir, pr, landed_by);
    let subject = squash_title(dir, pr);
    let with = |admin: bool| {
        let mut a = vec!["pr", "merge", pr, "--squash", "--delete-branch"];
        if admin {
            a.push("--admin");
        }
        if let Some(s) = &subject {
            a.extend(["--subject", s]);
        }
        a.extend(["--body", &body]);
        gh(dir, &a)
    };
    if with(false).ok {
        return Ok(());
    }
    let admin = with(true);
    if admin.ok || state(dir, pr) == "MERGED" {
        return Ok(());
    }
    Err(Stop::refuse(format!(
        "land: merge of {pr} refused, plain and with --admin (admin: {}) - not merged",
        oneline(&admin.stderr)
    )))
}

/// The pull request's state as GitHub says it (OPEN, MERGED, CLOSED), or nothing.
pub fn state(dir: &Path, pr: &str) -> String {
    gh_says(dir, &["pr", "view", pr, "--json", "state", "-q", ".state"])
}

/// Back at the default branch (main below) once merged: on it where this clone may check it out, or - in a
/// worktree, where another clone holds it - at origin's, detached.
pub fn back_at_main(dir: &Path) -> Result<(), Stop> {
    let main = default_branch(dir);
    let ok = git(dir, &["fetch", "-q", "origin", &main]).ok
        && if git(dir, &["checkout", "-q", &main]).ok {
            git(dir, &["pull", "-q", "--ff-only"]).ok
        } else {
            git(
                dir,
                &["checkout", "-q", "--detach", &format!("origin/{main}")],
            )
            .ok
        };
    if ok {
        Ok(())
    } else {
        Err(Stop::refuse(format!("land: the merge went through, but updating {main} here failed (git fetch / checkout / pull of origin {main}) - read git status")))
    }
}

/// The repository as GitHub names it, OWNER/NAME.
pub fn name_with_owner(dir: &Path) -> String {
    gh_says(
        dir,
        &[
            "repo",
            "view",
            "--json",
            "nameWithOwner",
            "-q",
            ".nameWithOwner",
        ],
    )
}

/// What the waits for checks need to know of the run.
pub struct Waits {
    /// LAND_STUCK_AFTER: seconds after which a watch looks for a stuck check (else 3 x the usual time + 120).
    pub stuck_after: Option<u64>,
    /// LAND_CANCEL_WAIT: seconds a cancelled run is waited for to complete (120).
    pub cancel_wait: u64,
}

/// How long this repository's checks usually take, in seconds: the median of its last 20 successful runs.
fn usual_seconds(dir: &Path) -> Option<u64> {
    let s = gh_says(dir, &["run", "list", "--status", "success", "--limit", "20", "--json", "startedAt,updatedAt", "-q", "[.[] | ((.updatedAt | fromdate) - (.startedAt | fromdate))] | sort | if length == 0 then empty else .[(length / 2 | floor)] end"]);
    s.trim().parse::<f64>().ok().map(|v| v as u64)
}

/// A check still in_progress whose job's log has ended (a finished job's log is complete; a running job has none
/// yet): GitHub lost its completion. (run, job) of each.
fn ended_but_in_progress(dir: &Path, pr: &str) -> Vec<(String, String)> {
    let links = gh_says(
        dir,
        &[
            "pr",
            "checks",
            pr,
            "--json",
            "name,state,link",
            "-q",
            ".[] | select(.state == \"IN_PROGRESS\") | .link",
        ],
    );
    links
        .lines()
        .filter(|l| !l.is_empty())
        .filter_map(|link| {
            let job = link.rsplit('/').next()?.to_string();
            let run = link.split("/job/").next()?.rsplit('/').next()?.to_string();
            gh(dir, &["run", "view", "--job", &job, "--log"])
                .ok
                .then_some((run, job))
        })
        .collect()
}

fn run_completed(dir: &Path, run: &str) -> bool {
    gh_says(
        dir,
        &["run", "view", run, "--json", "status", "-q", ".status"],
    ) == "completed"
}

/// GitHub refuses a re-run of a run that has not completed: cancel it, wait for it to complete, then re-run it. A
/// run already completed (one job left in_progress after the run ended) cannot be cancelled: re-run at once.
fn rerun_stuck(dir: &Path, run: &str, w: &Waits) -> Result<(), Stop> {
    if run_completed(dir, run) {
        println!("land: run {run} is already completed; re-running it without a cancel");
    } else {
        if !gh(dir, &["run", "cancel", run]).ok {
            return Err(Stop::refuse(format!(
                "land: the cancel of run {run} was refused - not merged"
            )));
        }
        println!("land: run {run} cancelled; waiting for it to complete");
        let mut left = w.cancel_wait as i64;
        while !run_completed(dir, run) {
            if left <= 0 {
                return Err(Stop::refuse(format!(
                    "land: run {run} did not complete within {} s after the cancel - not merged",
                    w.cancel_wait
                )));
            }
            pause(5);
            left -= 5;
        }
    }
    if !gh(dir, &["run", "rerun", run]).ok {
        return Err(Stop::refuse(format!(
            "land: the re-run of run {run} was refused - not merged"
        )));
    }
    println!("land: re-running run {run}");
    Ok(())
}

/// How a watch of the checks ended.
enum Watched {
    Passed,
    Failed,
    Refused(Stop),
}

/// Waits for a PR's checks to pass or one to fail. A watch past the limit looks at the checks still in_progress:
/// one whose job's log has ended gets exactly one re-run of its run; a second such stall is a refusal.
fn wait_checks(dir: &Path, pr: &str, w: &Waits) -> Watched {
    let mut limit = w.stuck_after;
    if limit.is_none() {
        if let Some(usual) = usual_seconds(dir) {
            let l = usual * 3 + 120;
            println!("land: checks usually take {usual} s; one in_progress past {l} s with its log ended is re-run once");
            limit = Some(l);
        }
    }
    let watch = ["pr", "checks", pr, "--watch", "--interval", "10"];
    let mut rerun = false;
    loop {
        let rc = status_within("gh", &watch, dir, limit);
        if limit.is_none() || rc != 124 {
            return if rc == 0 {
                Watched::Passed
            } else {
                Watched::Failed
            };
        }
        let stuck = ended_but_in_progress(dir, pr);
        let Some((run, job)) = stuck.first() else {
            continue;
        };
        if rerun {
            return Watched::Refused(Stop::refuse(format!(
                "land: a check stalled again after one re-run (run {run}, job {job}) - not merged"
            )));
        }
        println!("land: a check is stuck in_progress past {} s with its job's log ended - re-running run {run} (cancelled first only if not completed; once)", limit.unwrap_or(0));
        if let Err(stop) = rerun_stuck(dir, run, w) {
            return Watched::Refused(stop);
        }
        rerun = true;
    }
}

/// What approve_held saw.
#[derive(Default)]
struct Approvals {
    bot: bool,
    said_author: bool,
    approved: bool,
}

/// A release PR a bot opened has its runs held for approval where the repository asks approval of outside
/// contributors, and a held run fails when the approval expires: each run on the PR's head commit waiting for
/// approval is approved with this token, and said. Only for a PR by github-actions or release-plz; the approval
/// setting is never changed. Err(false): gh could not read the PR or its runs; Err(true): an approval was refused.
fn approve_held(dir: &Path, pr: &str, a: &mut Approvals) -> Result<(), Result<bool, Stop>> {
    a.approved = false;
    let author = gh(
        dir,
        &["pr", "view", pr, "--json", "author", "-q", ".author.login"],
    );
    if !author.ok {
        return Err(Ok(false));
    }
    let author = author.stdout;
    let bot = matches!(
        author.as_str(),
        "app/github-actions" | "github-actions" | "github-actions[bot]"
    ) || author.contains("release-plz");
    if !bot {
        if !a.said_author {
            println!("land: {pr} is by {author}, not a release bot - its runs held for approval, if any, are not approved");
        }
        a.said_author = true;
        return Ok(());
    }
    a.bot = true;
    let sha = gh_says(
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
    if sha.is_empty() {
        return Err(Ok(false));
    }
    let held = gh(
        dir,
        &[
            "run",
            "list",
            "--commit",
            &sha,
            "--status",
            "action_required",
            "--json",
            "databaseId",
            "-q",
            ".[].databaseId",
        ],
    );
    if !held.ok {
        return Err(Ok(false));
    }
    for id in held.stdout.split_whitespace() {
        let path = format!("repos/{{owner}}/{{repo}}/actions/runs/{id}/approve");
        let o = gh(dir, &["api", "-X", "POST", &path]);
        if !o.ok {
            return Err(Err(Stop::refuse(format!(
                "land: the approval of run {id} held on {pr} was refused ({}) - not merged",
                oneline(&o.stderr)
            ))));
        }
        println!(
            "land: approved run {id} of {pr} (held for approval; the release PR's author is a bot)"
        );
        a.approved = true;
    }
    Ok(())
}

fn no_checks(dir: &Path, pr: &str) -> bool {
    gh(dir, &["pr", "checks", pr])
        .both()
        .contains("no checks reported")
}

/// Waits for a PR's checks: none reported is fine (a PR opened by a workflow's own token starts none), a failing
/// one is not. A repository with pull-request workflows has checks - GitHub may take minutes to register them.
pub fn checks(dir: &Path, pr: &str, w: &Waits) -> Result<(), Stop> {
    let ci = has_workflow_with(dir, &["pull_request"], true);
    let mut expect = ci;
    let head = gh_says(
        dir,
        &[
            "pr",
            "view",
            pr,
            "--json",
            "headRefName",
            "-q",
            ".headRefName",
        ],
    );
    let release = head.starts_with("release-plz-") || head.starts_with("release-please-");
    if release {
        expect = false;
    }
    let mut a = Approvals::default();
    for i in 1..=30 {
        if release {
            match approve_held(dir, pr, &mut a) {
                Err(Err(stop)) => return Err(stop),
                Err(Ok(_)) => {
                    if i == 30 {
                        return Err(Stop::refuse(format!("land: could not read {pr} or its runs held for approval (gh pr view, gh run list) - not merged")));
                    }
                    pause(10);
                    continue;
                }
                Ok(()) => {
                    if a.approved {
                        expect = true;
                    }
                    // a release PR a person opened (land's own token, release.rs) runs its checks like any PR:
                    // GitHub takes a moment to register them, so none yet is not none at all
                    if !a.bot {
                        expect = ci;
                    }
                }
            }
        }
        if !no_checks(dir, pr) {
            break;
        }
        if expect || (a.bot && ci && i < 6) {
            pause(10);
        } else {
            break;
        }
    }
    if no_checks(dir, pr) {
        if expect {
            return Err(Stop::refuse(format!(
                "land: this repository has CI, but no checks appeared on {pr} - not merged"
            )));
        }
        println!("land: no checks on {pr}");
        return Ok(());
    }
    match wait_checks(dir, pr, w) {
        Watched::Passed => {
            println!("land: checks passed on {pr}");
            Ok(())
        }
        Watched::Refused(stop) => Err(stop),
        Watched::Failed => {
            for l in gh(dir, &["pr", "checks", pr]).both().lines() {
                println!("land: {l}");
            }
            Err(Stop::refuse(format!(
                "land: a check failed on {pr} - not merged"
            )))
        }
    }
}

/// Whether a workflow of the repository mentions one of `words` (yaml: .yaml files too, as the shell's globs did).
pub fn has_workflow_with(dir: &Path, words: &[&str], yaml: bool) -> bool {
    let Ok(rd) = std::fs::read_dir(dir.join(".github/workflows")) else {
        return false;
    };
    rd.flatten().any(|e| {
        let n = e.file_name().to_string_lossy().to_string();
        (n.ends_with(".yml") || (yaml && n.ends_with(".yaml")))
            && std::fs::read_to_string(e.path()).is_ok_and(|t| words.iter().any(|w| t.contains(w)))
    })
}

/// A release PR of release-plz or release-please, waiting.
pub fn release_pr(dir: &Path) -> Result<String, Stop> {
    let o = gh(
        dir,
        &[
            "pr",
            "list",
            "--json",
            "number,headRefName",
            "-q",
            "[.[] | select(.headRefName | test(\"^release-(plz|please)-\"))][0].number // empty",
        ],
    );
    if !o.ok {
        return Err(Stop::refuse("land: could not list the pull requests (gh pr list failed) - the release PR was not looked for"));
    }
    Ok(o.stdout)
}
