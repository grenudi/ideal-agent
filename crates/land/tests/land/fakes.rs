//! The fakes land meets on PATH, carried over from the shell tests' stub scripts, each answer as the stub gave it.
//! A case links a fake's name to this program (World::fake); FAKE_GH says which GitHub the case stands in front of,
//! FAKE_DIR is where the fake keeps its state and what it was asked, the other FAKE_* switch a behaviour.
use std::path::{Path, PathBuf};
use std::process::Command;

/// When this program was called by a fake's name: that fake's exit code.
pub fn called_as_a_fake() -> Option<i32> {
    let argv0 = std::env::args_os().next()?;
    let name = Path::new(&argv0).file_name()?.to_string_lossy().to_string();
    let args: Vec<String> = std::env::args().skip(1).collect();
    match name.as_str() {
        "gh" => Some(gh(&args)),
        "sleep" => Some(0),
        "rustc" => Some(rustc(&args)),
        "labtool" => Some(labtool()),
        "git" => Some(git_moving_the_remote(&args)),
        "release-plz" => Some(release_plz(&args)),
        "cargo" => Some(cargo_install(&args)),
        _ => None,
    }
}

/// `cargo install` as the shim asks it: what it was asked, and the program FAKE_LAND put where --root says.
fn cargo_install(args: &[String]) -> i32 {
    record("cargo", &args.join(" "));
    let Some(root) = args.iter().skip_while(|a| *a != "--root").nth(1) else {
        return refuse("cargo fake: no --root");
    };
    let bin = Path::new(root).join("bin");
    std::fs::create_dir_all(&bin).expect("the root's bin");
    std::os::unix::fs::symlink(var("FAKE_LAND"), bin.join("land")).expect("land installed");
    0
}

fn var(k: &str) -> String {
    std::env::var(k).unwrap_or_default()
}

/// The shell's `[ -n "${K:-}" ]`.
fn set(k: &str) -> bool {
    !var(k).is_empty()
}

fn state(name: &str) -> PathBuf {
    Path::new(&var("FAKE_DIR")).join(name)
}

fn touch(name: &str) {
    std::fs::write(state(name), "").expect("fake state");
}

fn has(name: &str) -> bool {
    state(name).exists()
}

/// Appends a line to a record of what the fake was asked.
fn record(name: &str, line: &str) {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(state(name))
        .expect("fake record");
    writeln!(f, "{line}").expect("fake record");
}

fn real_git(dir: Option<&str>, args: &[&str]) -> bool {
    let mut c = Command::new(var("FAKE_REAL_GIT"));
    if let Some(d) = dir {
        c.arg("-C").arg(d);
    }
    c.args(args).status().map(|s| s.success()).unwrap_or(false)
}

/// A failure GitHub would print, and its exit code.
fn refuse(said: &str) -> i32 {
    eprintln!("{said}");
    1
}

fn gh(args: &[String]) -> i32 {
    let verb = format!(
        "{} {}",
        args.first().map_or("", |s| s.as_str()),
        args.get(1).map_or("", |s| s.as_str())
    );
    let all = args.join(" ");
    if verb == "pr view" && all.contains("statusCheckRollup") && set("FAKE_GH") {
        return rollup(&all);
    }
    // main's last landings: FAKE_LAST_LANDINGS as given, "refused" for a gh that fails; unset, none yet
    if verb == "pr list" && all.contains("--state merged") && set("FAKE_GH") {
        let given = var("FAKE_LAST_LANDINGS");
        if given == "refused" {
            return refuse("HTTP 502");
        }
        println!("{}", if given.is_empty() { "[]" } else { &given });
        return 0;
    }
    if verb.starts_with("api repos/") && set("FAKE_GH") {
        if all.contains("/actions/runs?head_sha=") && all.contains("event=pull_request") {
            return runs();
        }
        if all.contains("/actions/workflows?") {
            println!(
                r#"{{"workflows":[{{"path":".github/workflows/ci.yml","state":"active"}},{{"path":".github/workflows/pages.yaml","state":"{}"}}]}}"#,
                if set("FAKE_PAGES_OFF") {
                    "disabled_manually"
                } else {
                    "active"
                }
            );
            return 0;
        }
    }
    match var("FAKE_GH").as_str() {
        "push" => gh_push(&verb, &all),
        "title" => gh_title(&verb, &all, args),
        "approve" => gh_approve(&verb, &all),
        "stuck" => gh_stuck(&verb, &all, args),
        "local" => gh_local(&verb, &all, args),
        "rerun" => gh_rerun(&verb, &all),
        "release" => gh_release(&verb, &all, args),
        // check, guard, regen: a gh that refuses everything (nothing can reach GitHub)
        _ => 1,
    }
}

/// How gh's watch ends in rerun.rs: the first FAKE_WATCH_BROKEN of them badly, as for a request GitHub did not answer
/// (lab-tools #1006, 2026-12-29), whatever the checks say; the others well.
fn watch_ends() -> i32 {
    record("watches", "watch");
    let n = std::fs::read_to_string(state("watches")).map_or(0, |t| t.lines().count());
    if n <= var("FAKE_WATCH_BROKEN").parse().unwrap_or(0) {
        return refuse("HTTP 502: Bad Gateway (https://api.github.com/graphql)");
    }
    0
}

/// The PR's checks as `gh pr view --json headRefOid,statusCheckRollup` gives them, shaped as lab-tools #890's
/// (2026-12-23): its check "build, test, lint" beside one that passed. FAKE_ROLLUPS names that check's state at
/// each read in turn, the last one kept - SUCCESS, CANCELLED, IN_PROGRESS, QUEUED, FAILURE, MISSING (gone from the
/// rollup), UNREAD (GitHub does not answer) or SUPERSEDED (a failed run, and a later one on the same head that
/// passed); unset, all passed. The head is the clone's own HEAD, as land pushed it - or FAKE_HEADS' entry for that
/// read (a push by another).
fn rollup(all: &str) -> i32 {
    let list = |k: &str| -> Vec<String> {
        var(k)
            .split(',')
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect()
    };
    let (states, heads) = (list("FAKE_ROLLUPS"), list("FAKE_HEADS"));
    let n = if states.is_empty() && heads.is_empty() {
        0
    } else {
        let n = std::fs::read_to_string(state("rollup-reads"))
            .map(|t| t.lines().count())
            .unwrap_or(0);
        record("rollup-reads", "read");
        n
    };
    let pick = |l: &[String]| l.get(n.min(l.len().saturating_sub(1))).cloned();
    let at = pick(&states).unwrap_or_else(|| "SUCCESS".into());
    if at == "UNREAD" {
        return refuse("HTTP 502: Bad Gateway (https://api.github.com/graphql)");
    }
    // the PR's head as GitHub has it: where the fake knows origin (FAKE_BARE), PR 1's is the change's branch
    // (FAKE_BRANCH) there and any other PR's the release branch pushed there last; else the clone's own HEAD
    let head = pick(&heads).unwrap_or_else(|| {
        let o = if set("FAKE_BARE") && set("FAKE_BRANCH") {
            let refs = if all.contains("pr view 1 ") {
                format!("refs/heads/{}", var("FAKE_BRANCH"))
            } else {
                "refs/heads/release-*".to_string()
            };
            std::process::Command::new("git")
                .args([
                    "-C",
                    &var("FAKE_BARE"),
                    "for-each-ref",
                    "--sort=-committerdate",
                    "--count=1",
                    "--format=%(objectname)",
                    &refs,
                ])
                .output()
                .expect("git")
        } else {
            std::process::Command::new("git")
                .args(["rev-parse", "HEAD"])
                .output()
                .expect("git")
        };
        String::from_utf8_lossy(&o.stdout).trim().to_string()
    });
    let check = |status: &str, conclusion: &str, started: &str| {
        format!(
            r#"{{"__typename":"CheckRun","name":"build, test, lint","status":"{status}","conclusion":"{conclusion}","workflowName":"CI","startedAt":"{started}"}}"#
        )
    };
    let build = match at.as_str() {
        "MISSING" => vec![],
        "SUPERSEDED" => vec![
            check("COMPLETED", "FAILURE", "2026-12-23T15:00:00Z"),
            check("COMPLETED", "SUCCESS", "2026-12-23T15:20:00Z"),
        ],
        "IN_PROGRESS" | "QUEUED" => vec![check(&at, "", "2026-12-23T15:20:00Z")],
        _ => vec![check("COMPLETED", &at, "2026-12-23T15:20:00Z")],
    };
    let other = r#"{"__typename":"CheckRun","name":"our .deb packed and installed for arm64 (qemu-user)","status":"COMPLETED","conclusion":"SUCCESS","workflowName":"CI","startedAt":"2026-12-23T15:20:00Z"}"#;
    // a second workflow's check, there from FAKE_PAGES_FROM's read on: its run registered late
    let pages = var("FAKE_PAGES_FROM")
        .parse::<usize>()
        .is_ok_and(|from| n >= from)
        .then(|| r#"{"__typename":"CheckRun","name":"built","status":"COMPLETED","conclusion":"SUCCESS","workflowName":"pages","startedAt":"2026-12-23T15:20:00Z"}"#.to_string());
    let all: Vec<String> = build
        .into_iter()
        .chain([other.to_string()])
        .chain(pages)
        .collect();
    println!(
        r#"{{"headRefOid":"{head}","statusCheckRollup":[{}]}}"#,
        all.join(",")
    );
    0
}

/// The runs of a pull request, by workflow file: ci.yml's and spelling.yml's done; pages.yaml's there from
/// FAKE_PAGES_FROM's rollup read on (or once run 903 is approved), or in the state FAKE_PAGES_RUN names (queued,
/// action_required, again) all along.
fn runs() -> i32 {
    if set("FAKE_RUNS_REFUSED") {
        return refuse("HTTP 502");
    }
    let run = |id: u32, file: &str, status: &str, conclusion: &str| {
        format!(
            r#"{{"id":{id},"path":".github/workflows/{file}","status":"{status}","conclusion":"{conclusion}","run_started_at":"2026-12-23T15:20:00Z"}}"#
        )
    };
    let mut all = vec![
        run(1, "ci.yml", "completed", "success"),
        run(3, "spelling.yml", "completed", "success"),
    ];
    // the read the runs are asked after
    let read = std::fs::read_to_string(state("rollup-reads"))
        .map_or(0, |t| t.lines().count().saturating_sub(1));
    match var("FAKE_PAGES_RUN").as_str() {
        "" => {
            if var("FAKE_PAGES_FROM")
                .parse::<usize>()
                .is_ok_and(|from| read >= from)
                || has("approved-903")
            {
                all.push(run(2, "pages.yaml", "completed", "success"));
            }
        }
        "action_required" => all.push(run(2, "pages.yaml", "completed", "action_required")),
        // cancelled, then run again: two runs, the newer listed first, its file with the ref GitHub may add
        "again" => {
            all.push(run(5, "pages.yaml@refs/heads/main", "completed", "success"));
            all.push(run(2, "pages.yaml", "completed", "cancelled"));
        }
        status => all.push(run(2, "pages.yaml", status, "")),
    }
    if set("FAKE_NO_RUNS") {
        all.clear();
    }
    println!(r#"{{"workflow_runs":[{}]}}"#, all.join(","));
    0
}

/// The state of PR 1 as the shell stubs kept it: merged once the file "merged" is there.
fn merged_or_open() -> &'static str {
    if has("merged") {
        "MERGED"
    } else {
        "OPEN"
    }
}

/// push.sh's gh: a PR is open once "pr" is there; FAKE_CREATE_FAIL, FAKE_MERGE_* switch the failures.
fn gh_push(verb: &str, all: &str) -> i32 {
    match verb {
        "pr view" if all.contains("url") => {
            if !has("pr") {
                return 1;
            }
            println!("https://example.test/pr/1");
        }
        "pr view" if all.contains("state") => println!("{}", merged_or_open()),
        "pr view" => println!("{}", var("FAKE_BRANCH")),
        "pr create" => {
            if set("FAKE_CREATE_FAIL") {
                return refuse("boom: pr create refused");
            }
            touch("pr");
            println!("https://example.test/pr/1");
        }
        "pr checks" => return refuse("no checks reported on the branch"),
        "pr merge" => {
            if set("FAKE_MERGE_PLAIN_FAIL") && !all.contains("--admin") {
                return 1;
            }
            if set("FAKE_MERGE_FAIL_BUT_MERGED") {
                touch("merged");
                return 1;
            }
            if set("FAKE_MERGE_FAIL") {
                return 1;
            }
            touch("merged");
            if set("FAKE_MERGE_BREAKS_ORIGIN") {
                let gone = state("gone").to_string_lossy().to_string();
                real_git(None, &["remote", "set-url", "origin", &gone]);
            }
        }
        "pr list" if all.contains("--head") => {
            if has("pr") {
                println!("1");
            }
        }
        "pr list" => return 1,
        "repo view" => println!("owner/repo"),
        _ => {}
    }
    0
}

/// title.sh's gh: PR 1 titled FAKE_TITLE; each merge's arguments go to "merge", one per line.
fn gh_title(verb: &str, all: &str, args: &[String]) -> i32 {
    match verb {
        "pr view" if all.contains("url") => println!("https://example.test/pr/1"),
        "pr view" if all.contains("state") => println!("{}", merged_or_open()),
        "pr view" if all.contains("title") => println!("{}", var("FAKE_TITLE")),
        "pr view" if all.contains("body") => println!("a body"),
        "pr view" => println!("{}", var("FAKE_BRANCH")),
        "pr create" => {
            touch("pr");
            println!("https://example.test/pr/1");
        }
        "pr list" => {
            if has("pr") {
                println!("1");
            }
        }
        "pr checks" => return refuse("no checks reported on the branch"),
        "pr merge" => {
            for a in &args[2..] {
                record("merge", a);
            }
            if set("FAKE_MERGE_PLAIN_FAIL") && !all.contains("--admin") {
                return 1;
            }
            touch("merged");
        }
        "repo view" => println!("owner/repo"),
        _ => {}
    }
    0
}

/// approve.sh's gh: release PR 7 on head abc123 by FAKE_AUTHOR; runs 901 and 902 held (action_required) until
/// approved, then its checks register and pass; every api call goes to "api".
fn gh_approve(verb: &str, all: &str) -> i32 {
    match verb {
        "pr list" => println!("7"),
        "pr view" if all.contains("author") => println!("{}", var("FAKE_AUTHOR")),
        "pr view" if all.contains("headRefOid") => println!("abc123"),
        "pr view" if all.contains("headRefName") => println!("release-plz-2026-12-08T18-12-24Z"),
        "pr view" if all.contains("state") => println!("{}", merged_or_open()),
        "pr view" if all.contains("title") => println!("chore: release v0.2.0"),
        "run list" => {
            let held = all
                .find("--commit abc123")
                .is_some_and(|i| all[i..].contains("--status action_required"));
            if !held {
                return 0;
            }
            record("looks", "x");
            let looks = std::fs::read_to_string(state("looks"))
                .unwrap_or_default()
                .lines()
                .count();
            if set("FAKE_LIST_FAILS_ONCE") && looks <= 1 {
                return refuse("HTTP 502");
            }
            let from: usize = var("FAKE_HELD_FROM").parse().unwrap_or(1);
            if looks < from {
                return 0;
            }
            for id in ["901", "902"] {
                if !has(&format!("approved-{id}")) {
                    println!("{id}");
                }
            }
            // a run held only once the first checks are there
            if set("FAKE_HELD_LATE") && looks > 1 && !has("approved-903") {
                println!("903");
            }
        }
        v if v.starts_with("api ") => {
            record("api", all);
            if set("FAKE_APPROVE_REFUSED") {
                return refuse("HTTP 403: Must have admin rights");
            }
            let Some(rest) = all.strip_prefix("api -X POST repos/{owner}/{repo}/actions/runs/")
            else {
                return 1;
            };
            let Some(id) = rest.strip_suffix("/approve") else {
                return 1;
            };
            touch(&format!("approved-{id}"));
        }
        "pr checks" => {
            if !(has("approved-901") && has("approved-902")) {
                return refuse(
                    "no checks reported on the 'release-plz-2026-12-08T18-12-24Z' branch",
                );
            }
            if !all.contains("--watch") {
                println!("CI\tpass\t1m\thttps://example.test/r/1");
            }
        }
        "pr merge" => touch("merged"),
        "repo view" => println!("owner/repo"),
        _ => {}
    }
    0
}

/// rerun.rs's gh: lab-tools #890 as land saw it - its watch ends at once (gh counts a cancelled check as neither
/// failed nor pending), while the rollup (FAKE_ROLLUPS) says what the check really is. A merge is recorded with
/// its arguments.
fn gh_rerun(verb: &str, all: &str) -> i32 {
    match verb {
        "pr view" if all.contains("url") => println!("https://example.test/pr/1"),
        "pr view" if all.contains("state") => println!("{}", merged_or_open()),
        "pr view" => println!("{}", var("FAKE_BRANCH")),
        "pr create" => {
            touch("pr");
            println!("https://example.test/pr/1");
        }
        "pr list" => {
            if has("pr") {
                println!("1");
            }
        }
        "pr checks" if all.contains("--watch") => return watch_ends(),
        // FAKE_FAILED: the check gh itself counts as failed (a push run's, beside a pull request's that passed)
        "pr checks" if all.contains("--json name,bucket") => println!("{}", var("FAKE_FAILED")),
        "pr checks" => println!("build, test, lint\tpass\t1m\thttps://example.test/r/1"),
        "pr merge" => {
            record("merges", all);
            // a protected branch: the plain merge refused, the owner's --admin taken
            if set("FAKE_PLAIN_MERGE_REFUSED") && !all.contains("--admin") {
                return refuse("the base branch policy prohibits the merge");
            }
            touch("merged");
        }
        "repo view" => println!("owner/repo"),
        _ => {}
    }
    0
}

/// stuck.sh's gh: the check "build" in_progress at run 77, job 88. Its watch blocks (a real wait, longer than the
/// limit land sets) until a re-run happened, then passes - except under FAKE_STUCK_FOR_EVER. FAKE_LOG_ENDED: the
/// job's log is complete. GitHub refuses a re-run of a run not completed, and a cancel of a completed one.
fn gh_stuck(verb: &str, all: &str, args: &[String]) -> i32 {
    match verb {
        "pr view" if all.contains("url") => println!("https://example.test/pr/1"),
        "pr view" if all.contains("state") => println!("{}", merged_or_open()),
        "pr view" => println!("{}", var("FAKE_BRANCH")),
        "pr create" => {
            touch("pr");
            println!("https://example.test/pr/1");
        }
        "pr list" => {
            if has("pr") {
                println!("1");
            }
        }
        // FAKE_WATCH_BREAKS_EACH: every so-manyth watch ends at once, as for a request GitHub did not answer
        "pr checks" if all.contains("--watch") => {
            record("watches", "watch");
            let n = std::fs::read_to_string(state("watches")).map_or(0, |t| t.lines().count());
            if var("FAKE_WATCH_BREAKS_EACH")
                .parse::<usize>()
                .is_ok_and(|each| n.is_multiple_of(each))
            {
                return refuse("HTTP 502: Bad Gateway (https://api.github.com/graphql)");
            }
            if has("rerun") && !set("FAKE_STUCK_FOR_EVER") {
                return 0;
            }
            std::thread::sleep(std::time::Duration::from_secs(6));
            return 1;
        }
        "pr checks" if all.contains("--json") => {
            println!("https://example.test/o/r/actions/runs/77/job/88")
        }
        "pr checks" => {
            println!("build\tpending\t0\thttps://example.test/o/r/actions/runs/77/job/88")
        }
        "run list" => {
            record("run-list", all);
            println!("60");
        }
        "run view" if all.contains("--json") => {
            let done =
                set("FAKE_RUN_COMPLETED") || (has("cancelled") && !set("FAKE_NEVER_COMPLETES"));
            println!("{}", if done { "completed" } else { "in_progress" });
        }
        "run view" => {
            if !set("FAKE_LOG_ENDED") {
                return refuse(
                    "run is still in progress; logs will be available when it is complete",
                );
            }
            println!("build  step  done");
        }
        "run cancel" => {
            if set("FAKE_RUN_COMPLETED") || set("FAKE_CANCEL_REFUSED") {
                return refuse("HTTP 409: cannot cancel");
            }
            record("events", "cancel");
            touch("cancelled");
        }
        "run rerun" => {
            if !(has("cancelled") || set("FAKE_RUN_COMPLETED")) {
                return refuse("HTTP 403: cannot rerun a run that has not completed");
            }
            record("reruns", args.get(2).map_or("", |s| s.as_str()));
            record("events", "rerun");
            touch("rerun");
        }
        "pr merge" => touch("merged"),
        "repo view" => println!("owner/repo"),
        _ => {}
    }
    0
}

/// local.sh's gh: PR 1 open once created, MERGED once origin's default branch (FAKE_TRUNK, else main) holds the PR
/// branch's head; the creation, api calls and merges recorded (a merge moves origin's default, as GitHub's would).
fn gh_local(verb: &str, all: &str, _args: &[String]) -> i32 {
    let bare = var("FAKE_BARE");
    let branch = var("FAKE_BRANCH");
    let trunk = std::env::var("FAKE_TRUNK").unwrap_or_else(|_| "main".into());
    match verb {
        "pr view" if all.contains("url") => println!("https://example.test/pr/1"),
        "pr view" if all.contains("state") => {
            let merged = real_git(
                Some(&bare),
                &[
                    "merge-base",
                    "--is-ancestor",
                    &format!("refs/heads/{branch}"),
                    &format!("refs/heads/{trunk}"),
                ],
            );
            println!("{}", if merged { "MERGED" } else { "OPEN" });
        }
        "pr view" if all.contains("title") => println!("{branch}"),
        "pr view" if all.contains("body") => println!("a body"),
        "pr view" => println!("{branch}"),
        "pr create" => {
            record("create", all);
            touch("pr");
            println!("https://example.test/pr/1");
        }
        "pr list" => {
            if has("pr") {
                println!("1");
            }
        }
        // FAKE_LOCAL_CI: GitHub's checks run on the pushed commit (their outcome is FAKE_ROLLUPS', by rollup())
        "pr checks" if set("FAKE_LOCAL_CI") => {
            if !all.contains("--watch") {
                println!("ci\tpass\t1m\thttps://example.test/r/1");
            }
        }
        "pr checks" => return refuse("no checks reported on the branch"),
        "pr merge" => {
            record("merge", all);
            real_git(
                Some(&bare),
                &[
                    "update-ref",
                    &format!("refs/heads/{trunk}"),
                    &format!("refs/heads/{branch}"),
                ],
            );
        }
        v if v.starts_with("api ") => record("api", all),
        "repo view" => println!("owner/repo"),
        _ => {}
    }
    0
}

/// The branch the fake release-plz pushes its release PR to (PR 7).
pub const RELEASE_BRANCH: &str = "release-plz-2026-12-09T13-00-00Z";

/// release.rs's gh: the change's PR 1 on FAKE_BRANCH and release-plz's PR 7 on RELEASE_BRANCH, by the token's
/// owner; a PR shows MERGED once origin's main holds its branch; a merge moves origin's main to the branch, as
/// GitHub's would; api calls and merges recorded.
fn gh_release(verb: &str, all: &str, args: &[String]) -> i32 {
    let bare = var("FAKE_BARE");
    let n = args.get(2).map_or("", |s| s.as_str());
    let branch = if n == "7" {
        RELEASE_BRANCH.to_string()
    } else {
        var("FAKE_BRANCH")
    };
    match verb {
        "pr view" if all.contains("url") => println!("https://example.test/pr/1"),
        "pr view" if all.contains("author") => println!("the-author"),
        "pr view" if all.contains("headRefName") => println!("{branch}"),
        "pr view" if all.contains("state") => {
            let merged = real_git(
                Some(&bare),
                &[
                    "merge-base",
                    "--is-ancestor",
                    &format!("refs/heads/{branch}"),
                    "refs/heads/main",
                ],
            );
            println!("{}", if merged { "MERGED" } else { "OPEN" });
        }
        "pr view" if all.contains("title") && n == "7" => println!("chore: release v0.2.0"),
        "pr view" if all.contains("title") => println!("{branch}"),
        "pr view" if all.contains("body") => println!("a body"),
        "pr view" => println!("{branch}"),
        "pr create" => {
            touch("pr");
            println!("https://example.test/pr/1");
        }
        "pr list" => {
            if has("pr") {
                println!("1");
            }
        }
        // FAKE_CI: the repository's CI registers on a PR only after two looks (land looks twice before it decides
        // there are none, so one look would not tell a wait from none), then passes
        "pr checks" if set("FAKE_CI") => {
            record(&format!("checks-{n}"), all);
            let looks = std::fs::read_to_string(state(&format!("checks-{n}")))
                .unwrap_or_default()
                .lines()
                .count();
            if looks <= 2 {
                return refuse("no checks reported on the branch");
            }
            if !all.contains("--watch") {
                println!("CI\tpass\t1m\thttps://example.test/r/1");
            }
        }
        "pr checks" => return refuse("no checks reported on the branch"),
        "pr merge" => {
            record("merge", all);
            real_git(
                Some(&bare),
                &[
                    "update-ref",
                    "refs/heads/main",
                    &format!("refs/heads/{branch}"),
                ],
            );
        }
        v if v.starts_with("api ") => record("api", all),
        "repo view" => println!("owner/repo"),
        _ => {}
    }
    0
}

/// release.rs's release-plz, each call recorded in "release-plz" with what it was given (its git token set or not,
/// its TMPDIR and CARGO_TARGET_DIR, the branch it ran on, the commit). release-pr refuses a detached HEAD as the real
/// one does; it opens PR 7 - a commit on RELEASE_BRANCH pushed to the clone's origin - unless FAKE_NOTHING says
/// every package is up to date. release says it released x 0.2.0. Logs on stderr, the JSON alone on stdout, as the
/// real one prints them.
fn release_plz(args: &[String]) -> i32 {
    let here = std::env::current_dir().expect("a folder");
    let here = here.to_string_lossy().to_string();
    let says = |a: &[&str]| -> String {
        Command::new(var("FAKE_REAL_GIT"))
            .arg("-C")
            .arg(&here)
            .args(a)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default()
    };
    let verb = args.first().map_or("", |s| s.as_str());
    let branch = says(&["rev-parse", "--abbrev-ref", "HEAD"]);
    record(
        "release-plz",
        &format!(
            "{verb} token={} tmp={} target={} branch={branch} at={}",
            if set("GIT_TOKEN") { "set" } else { "unset" },
            var("TMPDIR"),
            var("CARGO_TARGET_DIR"),
            says(&["rev-parse", "HEAD"])
        ),
    );
    eprintln!("INFO using release-plz config file ./release-plz.toml");
    match verb {
        "release-pr" => {
            if branch == "HEAD" {
                return refuse("release-pr requires a branch. Check out the target branch instead of a detached HEAD");
            }
            if set("FAKE_NOTHING") {
                eprintln!("INFO x: already up to date");
                println!("{{\"prs\":[]}}");
                return 0;
            }
            let made = real_git(Some(&here), &["checkout", "-q", "-b", RELEASE_BRANCH])
                && std::fs::write(Path::new(&here).join("VERSION"), "0.2.0\n").is_ok()
                && real_git(Some(&here), &["add", "VERSION"])
                && real_git(
                    Some(&here),
                    &["commit", "-q", "-m", "chore: release v0.2.0"],
                )
                && real_git(Some(&here), &["push", "-q", "origin", RELEASE_BRANCH]);
            if !made {
                return refuse("the release PR's branch could not be pushed");
            }
            println!("{{\"prs\":[{{\"head_branch\":\"{RELEASE_BRANCH}\",\"base_branch\":\"{branch}\",\"html_url\":\"https://example.test/pr/7\",\"number\":7,\"releases\":[{{\"package_name\":\"x\",\"version\":\"0.2.0\"}}]}}]}}");
        }
        "release" => {
            if set("FAKE_RELEASE_FAILS") {
                return refuse("ERROR failed to publish x: the remote server responded with an error (status 403)");
            }
            println!("{{\"releases\":[{{\"package_name\":\"x\",\"prs\":[],\"tag\":\"v0.2.0\",\"version\":\"0.2.0\"}}]}}");
        }
        _ => return refuse("release-plz: no such verb in the fake"),
    }
    0
}

/// local.sh's rustc: the installed one, never the pin.
fn rustc(args: &[String]) -> i32 {
    println!("rustc 9.9.9 (land-local test)");
    if args.first().is_some_and(|a| a == "-vV") {
        println!("host: x86_64-test-linux");
    }
    0
}

/// check.sh's tool only some hosts have: FAKE_LABTOOL=pass passes, else it says why it cannot.
fn labtool() -> i32 {
    if var("FAKE_LABTOOL") == "pass" {
        println!("checked crates: host, devlab (both changed)");
        return 0;
    }
    eprintln!("graph unreadable: unknown field pins");
    2
}

/// push.sh's git: under FAKE_MOVE_REMOTE, another hand (the clone FAKE_O) pushes to the branch "lease" just before
/// land's leased push; then the real git runs.
fn git_moving_the_remote(args: &[String]) -> i32 {
    use std::os::unix::process::CommandExt;
    if set("FAKE_MOVE_REMOTE") && args.iter().any(|a| a.starts_with("--force-with-lease")) {
        let o = var("FAKE_O");
        let moved = real_git(Some(&o), &["fetch", "-q", "origin"])
            && real_git(Some(&o), &["checkout", "-q", "-B", "lease", "origin/lease"])
            && std::fs::write(Path::new(&o).join("x"), "x\n").is_ok()
            && real_git(Some(&o), &["add", "x"])
            && real_git(Some(&o), &["commit", "-q", "-m", "feat: x"])
            && real_git(Some(&o), &["push", "-q", "origin", "lease"]);
        assert!(moved, "the other hand could not push");
    }
    // under FAKE_MOVE_MAIN_AT_FETCH=N: at the Nth fetch, once, another hand (the clone FAKE_O) records a row on main,
    // regenerates its page and pushes - main moves between land's rebase and its merge
    if set("FAKE_MOVE_MAIN_AT_FETCH") && args.iter().any(|a| a == "fetch") {
        record("fetches", "fetch");
        let n = std::fs::read_to_string(state("fetches"))
            .map(|t| t.lines().count())
            .unwrap_or(0);
        let at: usize = var("FAKE_MOVE_MAIN_AT_FETCH").parse().unwrap_or(0);
        if n >= at && !has("main-moved") {
            touch("main-moved");
            let o = var("FAKE_O");
            let rows = Path::new(&o).join("data/rows.json");
            let moved = real_git(Some(&o), &["pull", "-q", "origin", "main"])
                && std::fs::OpenOptions::new()
                    .append(true)
                    .open(&rows)
                    .and_then(|mut f| std::io::Write::write_all(&mut f, b"{\"id\":\"theirs\"}\n"))
                    .is_ok()
                && Command::new("make")
                    .args(["-s", "land-regen"])
                    .current_dir(&o)
                    .status()
                    .is_ok_and(|s| s.success())
                && real_git(Some(&o), &["commit", "-q", "-am", "docs: record theirs"])
                && real_git(Some(&o), &["push", "-q", "origin", "HEAD:main"]);
            assert!(moved, "the other hand could not move main");
        }
    }
    let e = Command::new(var("FAKE_REAL_GIT")).args(args).exec();
    eprintln!("git: {e}");
    127
}
