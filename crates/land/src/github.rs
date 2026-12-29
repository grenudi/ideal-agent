//! What land does on GitHub: push the branch, open or reuse its pull request, wait for its checks (re-running once
//! a check GitHub left in_progress after its log ended, approving a release bot's runs held for approval), judge them
//! by the rollup's conclusions after the wait and again right before the merge (Verdict), merge it on the head commit
//! read, with a conventional squash title, and bring main back here. The route of the shell land, carried over with its
//! tests (tests/land/push.sh, stuck.sh, approve.sh, title.sh); the local route (local.rs) uses the push, the pull
//! request and the title, and leaves GitHub's checks and merge out.
use super::guards::conventional;
use super::proc::{default_branch, gh, gh_says, git, git_says, oneline, pause, status_within};
use super::{workflows, Stop};
use std::collections::BTreeSet;
use std::path::Path;
use std::time::Instant;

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

/// Merges a pull request whose checks `checks` judged: the plain merge, then (a protected branch whose checks all
/// passed) with the owner's bypass; a merge gh reports failed that GitHub shows merged stands. Before each try the
/// checks are read and judged again on the same head (`gate`), and the merge is tied to that head.
pub fn merge(dir: &Path, pr: &str, landed_by: &str, checked: &Checked) -> Result<(), Stop> {
    let body = squash_body(dir, pr, landed_by);
    let subject = squash_title(dir, pr);
    let with = |admin: bool| -> Result<super::proc::Out, Stop> {
        gate(dir, pr, checked)?;
        let mut a = vec!["pr", "merge", pr, "--squash", "--delete-branch"];
        a.extend(["--match-head-commit", checked.head.as_str()]);
        if admin {
            a.push("--admin");
        }
        if let Some(s) = &subject {
            a.extend(["--subject", s]);
        }
        a.extend(["--body", &body]);
        Ok(gh(dir, &a))
    };
    // a merge gh reports failed (its branch delete, say) that GitHub shows merged stands, before any second try
    if with(false)?.ok || state(dir, pr) == "MERGED" {
        return Ok(());
    }
    let admin = with(true)?;
    if admin.ok || state(dir, pr) == "MERGED" {
        return Ok(());
    }
    Err(Stop::refuse(format!(
        "land: merge of {pr} refused, plain and with --admin (admin: {}) - not merged",
        oneline(&admin.stderr)
    )))
}

/// A commit id GitHub gave: never empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Head(String);

impl Head {
    pub fn parse(s: &str) -> Option<Head> {
        let s = s.trim();
        (!s.is_empty() && s.chars().all(|c| c.is_ascii_hexdigit())).then(|| Head(s.to_string()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// What `checks` judged and `merge` holds to: the head whose checks passed, and every check seen on it - one gone
/// from a later read is missing, not passed.
#[derive(Debug)]
pub struct Checked {
    head: Head,
    names: BTreeSet<String>,
}

/// The checks read again right before a merge: the same head, every check seen still there, all passed.
fn gate(dir: &Path, pr: &str, checked: &Checked) -> Result<(), Stop> {
    let (head, v) = read_rollup(dir, pr);
    if head.as_ref() != Some(&checked.head) {
        return Err(Stop::refuse(format!(
            "land: {pr}'s head moved since its checks passed (now {}, judged {}) - not merged",
            head.as_ref().map_or("unread", |h| h.as_str()),
            checked.head.as_str()
        )));
    }
    match verdict(&v, &checked.names) {
        Verdict::Passed => Ok(()),
        Verdict::Pending(n) | Verdict::Failed(n) => Err(Stop::refuse(format!(
            "land: right before the merge, a check of {pr} has not passed: {} - not merged",
            n.join(", ")
        ))),
    }
}

/// What a PR's checks say, read from its rollup on the head commit: passed only when every check has a conclusion of
/// success, skipped or neutral (a status: success). Anything not finished - queued, in progress, cancelled (a re-run
/// may follow it), a conclusion not known, a check seen before and gone - is pending; a failure, a time-out, a
/// startup failure, an action required or a stale check has failed.
#[derive(Debug, PartialEq)]
pub enum Verdict {
    Passed,
    Pending(Vec<String>),
    Failed(Vec<String>),
}

/// A check's name in the rollup: a check run's, or a status's context.
fn check_name(c: &serde_json::Value) -> String {
    c["name"]
        .as_str()
        .or(c["context"].as_str())
        .unwrap_or("a check")
        .to_string()
}

/// The newest entry of each check: a re-run of one run replaces its job in the rollup, but a second run on the same
/// head (a title edited, a workflow run again by its event) stands beside the first - the one started last says, and
/// one not finished says before any finished one (a queued run's startedAt is gh's zero time, 0001-01-01, which would
/// sort it oldest). Keyed by kind, name and workflow; the event, which gh's own dedup also keys on, is not in this
/// JSON, so a same-named check of a push run and of a pull_request run count as one.
fn newest(rollup: &[serde_json::Value]) -> Vec<&serde_json::Value> {
    let mut by: std::collections::BTreeMap<(String, String, String), &serde_json::Value> =
        Default::default();
    let rank = |x: &serde_json::Value| {
        let unfinished = if x["__typename"] == "StatusContext" {
            !matches!(
                x["state"].as_str().map(str::to_ascii_uppercase).as_deref(),
                Some("SUCCESS" | "FAILURE" | "ERROR")
            )
        } else {
            x["status"]
                .as_str()
                .is_none_or(|s| !s.eq_ignore_ascii_case("COMPLETED"))
        };
        (
            unfinished,
            x["startedAt"].as_str().unwrap_or("").to_string(),
        )
    };
    for c in rollup {
        let key = (
            c["__typename"].as_str().unwrap_or("").to_string(),
            check_name(c),
            c["workflowName"].as_str().unwrap_or("").to_string(),
        );
        match by.get(&key) {
            Some(old) if rank(old) > rank(c) => {}
            _ => {
                by.insert(key, c);
            }
        }
    }
    by.into_values().collect()
}

/// The names of the checks in a rollup.
fn names(v: &serde_json::Value) -> BTreeSet<String> {
    v["statusCheckRollup"]
        .as_array()
        .map(|r| r.iter().map(check_name).collect())
        .unwrap_or_default()
}

/// The verdict of `gh pr view --json headRefOid,statusCheckRollup`; `required`: the checks seen before, each of which
/// must be there again.
pub fn verdict(v: &serde_json::Value, required: &BTreeSet<String>) -> Verdict {
    crate::realises!(
        crate::ideas::D_2026_12_23_A_CHECK_PASSES_ONLY_BY_ITS_CONCLUSION,
        "bab0379c72e9430a"
    );
    let Some(rollup) = v["statusCheckRollup"].as_array() else {
        return Verdict::Pending(vec!["the checks could not be read".into()]);
    };
    let here = names(v);
    let mut pending: Vec<String> = required
        .difference(&here)
        .map(|n| format!("{n} (missing)"))
        .collect();
    let mut failed = Vec::new();
    for c in newest(rollup) {
        let s = |k: &str| c[k].as_str().unwrap_or("").to_ascii_uppercase();
        let name = check_name(c);
        let said = if c["__typename"] == "StatusContext" {
            match s("state").as_str() {
                "SUCCESS" => continue,
                "FAILURE" | "ERROR" => Err(s("state")),
                other => Ok(other.to_string()),
            }
        } else if s("status") != "COMPLETED" {
            Ok(s("status"))
        } else {
            match s("conclusion").as_str() {
                "SUCCESS" | "SKIPPED" | "NEUTRAL" => continue,
                "FAILURE" | "TIMED_OUT" | "STARTUP_FAILURE" | "ACTION_REQUIRED" | "STALE" => {
                    Err(s("conclusion"))
                }
                other => Ok(other.to_string()),
            }
        };
        match said {
            Ok(state) => pending.push(format!("{name} ({})", state.to_lowercase())),
            Err(state) => failed.push(format!("{name} ({})", state.to_lowercase())),
        }
    }
    if !failed.is_empty() {
        Verdict::Failed(failed)
    } else if !pending.is_empty() {
        Verdict::Pending(pending)
    } else {
        Verdict::Passed
    }
}

/// The PR's head commit and its rollup, read now (Null when gh could not be read).
fn read_rollup(dir: &Path, pr: &str) -> (Option<Head>, serde_json::Value) {
    let o = gh(
        dir,
        &["pr", "view", pr, "--json", "headRefOid,statusCheckRollup"],
    );
    let v: serde_json::Value = if o.ok {
        serde_json::from_str(&o.stdout).unwrap_or_default()
    } else {
        serde_json::Value::Null
    };
    (Head::parse(v["headRefOid"].as_str().unwrap_or("")), v)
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
    /// By itself; `broke`: its exit and gh's words where it did not end well - a failed check, or a request GitHub
    /// did not answer. Never the verdict.
    Ended {
        broke: Option<String>,
    },
    Refused(Stop),
}

/// When no usual time can be read: the limit past which a watch looks for a stuck check.
const STUCK_UNKNOWN: u64 = 1800;

/// How many looks past the limit find nothing to re-run before land refuses: a check left in_progress whose job
/// cannot be read as ended (google-walleye-lab #2036, 2026-12-23: land waited 12 hours) is never waited on for ever.
const LOOKS_PAST_THE_LIMIT: u32 = 8;

/// The least time waited before such a refusal when the limit was read, not set: a median of short runs must not
/// refuse a healthy long check.
const STUCK_FLOOR: u64 = 3600;

/// The limit past which a watch looks for a stuck check: LAND_STUCK_AFTER, else 3 x the usual time + 120 s, else
/// STUCK_UNKNOWN - never none (read and said once per landing).
fn stuck_limit(dir: &Path, w: &Waits) -> Option<u64> {
    if w.stuck_after.is_some() {
        return w.stuck_after;
    }
    let Some(usual) = usual_seconds(dir) else {
        println!("land: no usual time for these checks; one in_progress past {STUCK_UNKNOWN} s is looked at");
        return Some(STUCK_UNKNOWN);
    };
    let l = usual * 3 + 120;
    println!("land: checks usually take {usual} s; one in_progress past {l} s with its log ended is re-run once");
    Some(l)
}

/// What the watches of one landing have seen of a check that does not end. A watch that broke starts none of it
/// again: only one that ended well does, for the count and the clock.
struct Stall {
    /// The one re-run of a stuck check is spent.
    rerun: bool,
    looks: u32,
    since: Instant,
}

/// The checks gh itself counts as failed.
fn failed_by_gh(dir: &Path, pr: &str) -> Vec<String> {
    crate::realises!(
        crate::ideas::D_2026_12_29_A_BROKEN_WATCH_BLAMES_NO_CHECK,
        "8ea8699e3476140d"
    );
    let failed = ".[] | select(.bucket == \"fail\") | .name";
    let args = ["pr", "checks", pr, "--json", "name,bucket", "-q", failed];
    gh_says(dir, &args)
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| format!("{l} (failure)"))
        .collect()
}

/// Waits for a PR's checks to end, well or not: what they concluded is the rollup's to say. A watch past the limit
/// looks at the checks still in_progress: one whose job's log has ended gets exactly one re-run of its run in the
/// whole landing, and a second such stall is a refusal; LOOKS_PAST_THE_LIMIT looks with nothing to re-run are a
/// refusal too.
fn wait_checks(dir: &Path, pr: &str, w: &Waits, limit: Option<u64>, stall: &mut Stall) -> Watched {
    let watch = ["pr", "checks", pr, "--watch", "--interval", "10"];
    // a limit read from the median may be far below a healthy long check: then a refusal also waits STUCK_FLOOR
    let floor = if w.stuck_after.is_some() {
        0
    } else {
        STUCK_FLOOR
    };
    loop {
        let (rc, said) = status_within("gh", &watch, dir, limit);
        if limit.is_none() || rc != 124 {
            if rc == 0 {
                stall.looks = 0;
                stall.since = Instant::now();
                return Watched::Ended { broke: None };
            }
            let why = match said.as_str() {
                "" => format!("exit {rc}"),
                _ => format!("exit {rc}: {said}"),
            };
            return Watched::Ended { broke: Some(why) };
        }
        let stuck = ended_but_in_progress(dir, pr);
        let Some((run, job)) = stuck.first() else {
            stall.looks += 1;
            if stall.looks >= LOOKS_PAST_THE_LIMIT && stall.since.elapsed().as_secs() >= floor {
                let running = gh_says(dir, &["pr", "checks", pr, "--json", "name,state", "-q", ".[] | select(.state != \"SUCCESS\" and .state != \"SKIPPED\" and .state != \"NEUTRAL\") | .name + \" (\" + .state + \")\""]);
                return Watched::Refused(Stop::refuse(format!(
                    "land: a check of {pr} is still not done after {} looks past {} s ({} s in all), and none can be re-run as stuck: {} - not merged",
                    stall.looks,
                    limit.unwrap_or(0),
                    stall.since.elapsed().as_secs(),
                    running.lines().collect::<Vec<_>>().join(", ")
                )));
            }
            continue;
        };
        if stall.rerun {
            return Watched::Refused(Stop::refuse(format!(
                "land: a check stalled again after one re-run (run {run}, job {job}) - not merged"
            )));
        }
        println!("land: a check is stuck in_progress past {} s with its job's log ended - re-running run {run} (cancelled first only if not completed; once)", limit.unwrap_or(0));
        if let Err(stop) = rerun_stuck(dir, run, w) {
            return Watched::Refused(stop);
        }
        stall.rerun = true;
        // the re-run starts the count again
        stall.looks = 0;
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
/// `expect`: the commit land checked here, which the PR's head must be. What it judged is what `merge` holds to.
pub fn checks(dir: &Path, pr: &str, w: &Waits, expect_head: Option<&str>) -> Result<Checked, Stop> {
    let ci = has_workflow_with(dir, &["pull_request"], true);
    let mut expect = ci;
    let branch = gh_says(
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
    let release = branch.starts_with("release-plz-") || branch.starts_with("release-please-");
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
    // the head the checks are judged on: the commit land checked here, where there is one
    let head_now = |dir: &Path| -> Result<Head, Stop> {
        let (head, _) = read_rollup(dir, pr);
        let Some(head) = head else {
            return Err(Stop::refuse(format!(
                "land: could not read {pr}'s head commit - not merged"
            )));
        };
        if let Some(e) = expect_head.filter(|e| *e != head.as_str()) {
            return Err(Stop::refuse(format!(
                "land: {pr}'s head is {}, not {e}, the commit land checked here - not merged",
                head.as_str()
            )));
        }
        Ok(head)
    };
    if no_checks(dir, pr) {
        if expect {
            return Err(Stop::refuse(format!(
                "land: this repository has CI, but no checks appeared on {pr} - not merged"
            )));
        }
        println!("land: no checks on {pr}");
        return Ok(Checked {
            head: head_now(dir)?,
            names: BTreeSet::new(),
        });
    }
    let head = head_now(dir)?;
    // the watch's end is not the verdict, neither way: gh counts a cancelled check as neither failed nor pending
    // (lab-tools #890, merged while its check was re-running), and ends badly for a request GitHub did not answer
    // (lab-tools #1006, refused with every check passed); the rollup says what each check concluded, and each check
    // seen in it must be there at every later read
    let limit = stuck_limit(dir, w);
    let mut stall = Stall {
        rerun: false,
        looks: 0,
        since: Instant::now(),
    };
    let mut seen = BTreeSet::new();
    let mut rounds = 0;
    // looks 10 s apart, over the time a check still running is given (wait_checks)
    let mut queued_looks = 0;
    let queued_most = match w.stuck_after {
        Some(set) => set / 10,
        None => limit.unwrap_or(0).max(STUCK_FLOOR) / 10,
    };
    // the workflows GitHub runs for this head, read once the checks that came have passed
    let mut tree: Option<Result<workflows::Workflows, String>> = None;
    let mut approved = a.approved;
    loop {
        match wait_checks(dir, pr, w, limit, &mut stall) {
            Watched::Ended { broke } => {
                let (now, v) = read_rollup(dir, pr);
                if let Some(now) = now.as_ref().filter(|n| **n != head) {
                    return Err(Stop::refuse(format!("land: {pr}'s head moved while its checks ran (now {}, was {}) - not merged", now.as_str(), head.as_str())));
                }
                seen.extend(names(&v));
                let said = if now.is_none() {
                    Verdict::Pending(vec!["the checks could not be read".into()])
                } else if seen.is_empty() {
                    Verdict::Pending(vec![
                        "no check in the rollup, though checks were reported".into()
                    ])
                } else {
                    verdict(&v, &seen)
                };
                let mut queued = false;
                let said = match (said, broke) {
                    // the rollup alone merges nothing: watched again until a watch ends well. gh tells a push run's
                    // check from a pull request's, which the rollup cannot: one gh calls failed is a failed check
                    (Verdict::Passed, Some(why)) => match failed_by_gh(dir, pr) {
                        n if n.is_empty() => Verdict::Pending(vec![format!(
                            "the rollup shows no failed check, but gh's watch broke ({why})"
                        )]),
                        n => Verdict::Failed(n),
                    },
                    // a workflow whose run has not registered shows no check: not judged by the others' passing
                    (Verdict::Passed, None) => {
                        if tree.is_none() {
                            tree = Some(workflows::Workflows::of(dir, head.as_str()));
                        }
                        let late = match &tree {
                            Some(Ok(t)) => {
                                let none_is_fine = release && a.bot && !approved;
                                workflows::late(dir, head.as_str(), t, none_is_fine)
                            }
                            Some(Err(why)) => Err(why.clone()),
                            None => Ok(Vec::new()),
                        };
                        match late {
                            Ok(late) if late.is_empty() => Verdict::Passed,
                            Ok(late) => {
                                queued = late.iter().all(|l| l.unfinished);
                                Verdict::Pending(late.into_iter().map(|l| l.said).collect())
                            }
                            Err(why) => {
                                tree = tree.filter(Result::is_ok);
                                Verdict::Pending(vec![format!(
                                    "which workflows ran could not be read: {why}"
                                )])
                            }
                        }
                    }
                    (Verdict::Pending(mut n), Some(why)) => {
                        n.push(format!("gh's watch broke ({why})"));
                        Verdict::Pending(n)
                    }
                    (said, _) => said,
                };
                match said {
                    Verdict::Passed => {
                        println!("land: checks passed on {pr}");
                        if let (false, Some(Ok(t))) = (release, &tree) {
                            if let Some(line) = workflows::missing_line(dir, &v, t) {
                                println!("{line}");
                            }
                        }
                        return Ok(Checked { head, names: seen });
                    }
                    Verdict::Failed(n) => {
                        for l in gh(dir, &["pr", "checks", pr]).both().lines() {
                            println!("land: {l}");
                        }
                        return Err(Stop::refuse(format!(
                            "land: a check failed on {pr}: {} - not merged",
                            n.join(", ")
                        )));
                    }
                    Verdict::Pending(n) => {
                        // a run that is there but not done (queued behind another) is waited for as long as a
                        // check is, not as long as one that may never come
                        let (looks, most) = if queued {
                            (&mut queued_looks, queued_most)
                        } else {
                            (&mut rounds, 30)
                        };
                        *looks += 1;
                        if *looks > most {
                            let how = if n.iter().any(|n| n.contains(workflows::NO_RUN)) {
                                " (GitHub starts a run when the branch is pushed: where main gained the workflow since, rebase on it and land again)"
                            } else {
                                ""
                            };
                            return Err(Stop::refuse(format!(
                                "land: the checks of {pr} are not known to have passed after {most} looks: {} - not merged{how}",
                                n.join(", ")
                            )));
                        }
                        println!(
                            "land: the watch ended, but the checks of {pr} are not known to have passed: {} - waiting",
                            n.join(", ")
                        );
                        // a run held for approval may register after the first checks did
                        if release {
                            if let Err(Err(stop)) = approve_held(dir, pr, &mut a) {
                                return Err(stop);
                            }
                            approved |= a.approved;
                        }
                        pause(10);
                    }
                }
            }
            Watched::Refused(stop) => return Err(stop),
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

#[cfg(test)]
mod tests {
    use super::{verdict, Verdict};
    use serde_json::json;
    use std::collections::BTreeSet;

    fn named(name: &str, status: &str, conclusion: &str, started: &str) -> serde_json::Value {
        json!({"__typename": "CheckRun", "name": name, "workflowName": "ci", "status": status,
               "conclusion": conclusion, "startedAt": started})
    }

    fn run(status: &str, conclusion: &str) -> serde_json::Value {
        named(
            "build, test, lint",
            status,
            conclusion,
            "2026-12-23T15:20:00Z",
        )
    }

    fn ok(name: &str) -> serde_json::Value {
        named(name, "COMPLETED", "SUCCESS", "2026-12-23T15:20:00Z")
    }

    fn of(checks: Vec<serde_json::Value>) -> Verdict {
        verdict(
            &json!({"headRefOid": "90cb", "statusCheckRollup": checks}),
            &BTreeSet::new(),
        )
    }

    #[test]
    fn only_success_skipped_or_neutral_pass() {
        assert_eq!(
            of(vec![
                ok("a"),
                named("b", "COMPLETED", "SKIPPED", ""),
                named("c", "COMPLETED", "NEUTRAL", "")
            ]),
            Verdict::Passed
        );
        // lab-tools #890's two moments: cancelled at the watch's end, in progress again after the re-run
        for (status, conclusion) in [
            ("COMPLETED", "CANCELLED"),
            ("IN_PROGRESS", ""),
            ("QUEUED", ""),
            ("COMPLETED", ""),
        ] {
            assert!(
                matches!(
                    of(vec![ok("deb"), run(status, conclusion)]),
                    Verdict::Pending(_)
                ),
                "{status} {conclusion} is not a wait"
            );
        }
        for c in [
            "FAILURE",
            "TIMED_OUT",
            "STARTUP_FAILURE",
            "ACTION_REQUIRED",
            "STALE",
        ] {
            assert!(
                matches!(of(vec![ok("deb"), run("COMPLETED", c)]), Verdict::Failed(_)),
                "{c} is not a failure"
            );
        }
    }

    #[test]
    fn the_newest_run_of_a_check_says() {
        let failed = named("title", "COMPLETED", "FAILURE", "2026-12-23T15:00:00Z");
        let passed = named("title", "COMPLETED", "SUCCESS", "2026-12-23T15:10:00Z");
        assert_eq!(of(vec![failed.clone(), passed.clone()]), Verdict::Passed);
        assert_eq!(of(vec![passed.clone(), failed.clone()]), Verdict::Passed);
        let later_failed = named("title", "COMPLETED", "FAILURE", "2026-12-23T15:20:00Z");
        assert!(matches!(
            of(vec![passed.clone(), later_failed]),
            Verdict::Failed(_)
        ));
        // a second run still queued (gh's zero startedAt) is newer than any finished one, in either order
        let queued = named("title", "QUEUED", "", "0001-01-01T00:00:00Z");
        assert!(matches!(
            of(vec![passed.clone(), queued.clone()]),
            Verdict::Pending(_)
        ));
        assert!(matches!(of(vec![queued, passed]), Verdict::Pending(_)));
    }

    #[test]
    fn statuses_missing_checks_and_unread_rollups() {
        let status =
            |s: &str| json!({"__typename": "StatusContext", "context": "ci/x", "state": s});
        assert_eq!(of(vec![status("SUCCESS")]), Verdict::Passed);
        assert!(matches!(of(vec![status("PENDING")]), Verdict::Pending(_)));
        assert!(matches!(of(vec![status("ERROR")]), Verdict::Failed(_)));
        // a check seen before, gone now: missing, a wait
        let seen: BTreeSet<String> = ["build, test, lint".to_string(), "deb".to_string()].into();
        assert_eq!(
            verdict(&json!({"statusCheckRollup": [ok("deb")]}), &seen),
            Verdict::Pending(vec!["build, test, lint (missing)".into()])
        );
        // none reported, none seen: nothing to wait on
        assert_eq!(
            verdict(&json!({"statusCheckRollup": []}), &BTreeSet::new()),
            Verdict::Passed
        );
        // gh could not be read
        assert!(matches!(
            verdict(&serde_json::Value::Null, &BTreeSet::new()),
            Verdict::Pending(_)
        ));
    }
}
