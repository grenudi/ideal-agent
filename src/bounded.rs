//! No background job without an end (decision 2026-12-10-no-background-job-without-an-end): a Bash call with
//! `run_in_background: true` passes only when every simple command in it ends by itself - under `timeout`, a
//! `sleep`, or a command that ends at once - and it holds no loop, condition or function, which its commands do
//! not tell to end. A job that hangs then still ends, and its end wakes the session that started it. Foreground
//! commands are the harness's to bound.

use crate::shell::{is_assignment, read};

crate::realises!(
    crate::ideas::D_2026_12_10_NO_BACKGROUND_JOB_WITHOUT_AN_END,
    "087e5b2f04fa6aed"
);

/// Commands that end at once: the shell's own and a few that only look or set up. A list of what ends is short
/// and safe; a list of what hangs never is whole. `tee` and `head` end with the bounded command they read from.
const QUICK: [&str; 25] = [
    "cd", "pushd", "popd", "export", "unset", "set", "echo", "printf", "true", "false", ":",
    "test", "[", "[[", "]]", "mkdir", "date", "pwd", "basename", "dirname", "rm", "ls", "kill",
    "tee", "head",
];

/// What only runs the command after it, looked through to the command itself (`nohup timeout ...`).
const WRAPPERS: [&str; 5] = ["nohup", "exec", "env", "nice", "time"];

/// Why a background command is refused, or nothing when every part of it ends.
pub fn refused(command: &str) -> Option<String> {
    let open = match read(command) {
        // what cannot be read cannot be told to end
        Err(_) => command.to_string(),
        Ok(line) => match line.compounds.first() {
            // a loop or a condition is not told from its commands to end: the whole of it goes under a timeout
            Some(keyword) => (*keyword).to_string(),
            None => line
                .commands
                .into_iter()
                .map(|simple| simple.words)
                .find(|words| !ends(words))?
                .join(" "),
        },
    };
    Some(format!(
        "A background job without an end is refused: `{open}` would run until it ends by itself, and if it hangs \
         nothing wakes you (decision 2026-12-10-no-background-job-without-an-end). Bound it: `timeout -k 30s 30m \
         COMMAND` (a bound the job's own length fits). A container: `timeout` ends only the docker client, so name \
         it and remove it in the same command - `timeout -k 30s 30m docker run --rm --init --name N ...; docker \
         rm -f N`."
    ))
}

/// Whether one simple command ends by itself: under `timeout`, a `sleep`, a quick command, or docker's own end
/// of a container.
fn ends(words: &[String]) -> bool {
    let mut w: Vec<&str> = words.iter().map(String::as_str).collect();
    // assignments and wrappers (with their own flags and assignments) are looked through
    loop {
        match w.first() {
            Some(f) if is_assignment(f) => {
                w.remove(0);
            }
            Some(f) if program(f).is_some_and(|p| WRAPPERS.contains(&p)) => {
                w.remove(0);
                while w
                    .first()
                    .is_some_and(|a| a.starts_with('-') || a.parse::<i32>().is_ok())
                {
                    w.remove(0);
                }
            }
            _ => break,
        }
    }
    let Some(first) = w.first() else {
        return true;
    };
    let rest = &w[1..];
    match program(first) {
        Some("timeout") => timeout_bounded(rest),
        Some("sleep") => !rest.is_empty() && rest.iter().all(|a| seconds(a).is_some()),
        Some("docker") => {
            // past docker's global flags (--context X, -H X): stop|kill|rm, or container stop|kill|rm
            let mut i = 0;
            while rest.get(i).is_some_and(|a| a.starts_with('-')) {
                i += if rest[i].contains('=') { 1 } else { 2 };
            }
            let sub = rest.get(i).copied();
            let sub = if sub == Some("container") {
                rest.get(i + 1).copied()
            } else {
                sub
            };
            matches!(sub, Some("stop" | "kill" | "rm"))
        }
        Some("tail") => !rest.iter().any(|a| {
            a.starts_with("--follow")
                || (a.starts_with('-')
                    && !a.starts_with("--")
                    && (a.contains('f') || a.contains('F')))
        }),
        // only agent-env is sourced: its own end is known
        Some("source" | ".") => rest.first().is_some_and(|a| a.ends_with("/agent-env")),
        Some(p) => QUICK.contains(&p),
        None => false,
    }
}

/// A command word's program: a bare name, or one under /usr/bin or /bin - never a repository's own `./test`.
fn program(word: &str) -> Option<&str> {
    if !word.contains('/') {
        return Some(word);
    }
    ["/usr/bin/", "/bin/"]
        .iter()
        .find_map(|d| word.strip_prefix(d))
        .filter(|p| !p.contains('/'))
}

/// `timeout [OPTION]... DURATION COMMAND...` with a finite duration above zero (0 means no limit).
fn timeout_bounded(args: &[&str]) -> bool {
    let mut i = 0;
    while let Some(a) = args.get(i) {
        match *a {
            "-k" | "-s" | "--kill-after" | "--signal" => i += 2,
            a if a.starts_with('-') => i += 1,
            _ => break,
        }
    }
    args.get(i)
        .and_then(|d| seconds(d))
        .is_some_and(|s| s > 0.0)
        && args.len() > i + 1
}

/// A duration as timeout(1) and sleep(1) read it - a number, `s` `m` `h` or `d` after it - in seconds; none for
/// `inf`, `infinity` or anything not finite.
fn seconds(d: &str) -> Option<f64> {
    let split = d
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(d.len());
    let (n, unit) = d.split_at(split);
    let n: f64 = n.parse().ok()?;
    let scale = match unit {
        "" | "s" => 1.0,
        "m" => 60.0,
        "h" => 3600.0,
        "d" => 86400.0,
        _ => return None,
    };
    Some(n * scale).filter(|s| s.is_finite())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_background_job_has_an_end() {
        for ok in [
            "sleep 900",
            "timeout 30m make test",
            "timeout -k 30s 30m docker run --rm --init --name prove lem ./prove.sh; docker rm -f prove",
            "cd /x && FOO=1 timeout --signal=INT 2h cargo build --release",
            ". ~/Projects/grenudi/ideal-agent/scripts/agent-env && timeout 1h land",
            "mkdir -p out && timeout 600 sh -c 'make a; make b' > out/log 2>&1",
            "nohup timeout 1h ./serve > log 2>&1",
            "env X=1 timeout 10m make",
            "timeout 30m cargo test 2>&1 | tail -20",
            "timeout 30m make 2>&1 | tee build.log",
            "docker --context lab container rm -f prove",
            "sleep 15m",
        ] {
            assert_eq!(refused(ok), None, "refused: {ok}");
        }
        for bad in [
            "docker run --rm lem ./prove.sh",
            "cd /x && make test",
            "timeout 30m make a; make b",
            "nohup ./serve &",
            "cargo build 2>&1 | tee log",
            "timeout 0 make",
            "timeout -k 5 0s make",
            "timeout infinity make",
            "sleep infinity",
            ". ./loop.sh",
            "./test --forever",
            "/tmp/x/timeout 0 make",
            "timeout 10m make; tail -f log",
        ] {
            let why = refused(bad).unwrap_or_else(|| panic!("passed: {bad}"));
            assert!(why.contains("timeout"), "{why}");
        }
    }

    /// A loop of quick commands never ends by itself for all that each of its commands does.
    #[test]
    fn a_compound_command_has_no_end_of_its_own() {
        for bad in [
            "while true; do echo waiting; done",
            "until [ -f x ]; do sleep 5; done",
            "for ((;;)); do sleep 1; done",
            "if true; then sleep 1; fi",
            "f() { f; }; f",
            "echo $(while :; do :; done)",
        ] {
            let why = refused(bad).unwrap_or_else(|| panic!("passed: {bad}"));
            assert!(why.contains("timeout"), "{why}");
        }
    }

    #[test]
    fn a_container_is_told_how_it_ends() {
        let why = refused("docker run --rm lem ./prove.sh").expect("refused");
        assert!(
            why.contains("--init") && why.contains("docker rm -f"),
            "{why}"
        );
    }
}
