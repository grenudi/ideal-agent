//! No background job without an end (decision 2026-12-10-no-background-job-without-an-end): a Bash call with
//! `run_in_background: true` passes only when every simple command in it ends by itself - under `timeout`, a
//! `sleep`, or a command that ends at once - and it holds no function and no loop but a `for` over words, as the
//! commands of the others do not tell that they end. A job that hangs then still ends, and its end wakes the
//! session that started it. Foreground commands are the harness's to bound.

use crate::shell::{is_assignment, read, Line, Simple};

crate::realises!(
    crate::ideas::D_2026_12_10_NO_BACKGROUND_JOB_WITHOUT_AN_END,
    "087e5b2f04fa6aed"
);
crate::realises!(
    crate::ideas::D_2026_12_28_SHORT_WORK_ENDS_BY_ITSELF,
    "303d969f25869def"
);

/// Commands that end at once: the shell's own and a few that only look or set up. A list of what ends is short
/// and safe; a list of what hangs never is whole. `wait` waits for jobs of the same line, each of which ends.
const QUICK: &str = "cd pushd popd export unset set echo printf true false : test [ [[ ]] exit break continue \
                     umask wait kill mkdir rmdir mktemp touch chmod mv ln rm ls stat readlink realpath basename \
                     dirname pwd date uptime nproc df du pgrep";

/// Commands that read files, or what is piped to them, and end with it: the command before them in the pipe is
/// held to an end of its own. A background job's own input is empty. A sed script that runs commands itself
/// (`1e make`) is not looked into.
const READERS: &str =
    "tee head cat grep sed sort uniq wc cut tr paste jq diff cmp sha256sum cp tar";

/// Whether a list above names the program.
fn listed(list: &str, program: &str) -> bool {
    list.split_whitespace().any(|p| p == program)
}

/// What only runs the command after it, looked through to the command itself (`nohup timeout ...`).
const WRAPPERS: [&str; 5] = ["nohup", "exec", "env", "nice", "time"];

/// The compound commands that run what they hold once, or once for each word of a list: they end when it does.
const ENDS_WITH_ITS_PARTS: [&str; 4] = ["for", "if", "case", "(("];

/// Why a background command is refused, or nothing when every part of it ends.
pub fn refused(command: &str) -> Option<String> {
    let open = match read(command) {
        // what cannot be read cannot be told to end
        Err(_) => command.to_string(),
        Ok(line) => {
            // any other loop, or a function, is not told from its commands to end: all of it goes under a timeout
            let looping = line
                .compounds
                .iter()
                .find(|keyword| !ENDS_WITH_ITS_PARTS.contains(keyword));
            let devices = Devices::of(command, &line);
            match looping {
                Some(keyword) => (*keyword).to_string(),
                None => line.commands.iter().find_map(|simple| {
                    opens_endless(simple, &devices)
                        .or_else(|| (!ends(simple, &devices)).then(|| simple.words.join(" ")))
                })?,
            }
        }
    };
    Some(format!(
        "A background job without an end is refused: `{open}` would run until it ends by itself, and if it hangs \
         nothing wakes you (decision 2026-12-10-no-background-job-without-an-end). Bound it: `timeout -k 30s 30m \
         COMMAND` (a bound the job's own length fits); a loop or a redirection goes inside, `timeout -k 30s 30m \
         bash -c '...'`. A container: `timeout` ends only the docker client, so name it and remove it in the same \
         command - `timeout -k 30s 30m docker run --rm --init --name N ...; docker rm -f N`."
    ))
}

/// The redirection of a command to a file that may never answer, as it is written: the shell itself opens it, so
/// outside of any timeout in the line. A here-document's text is no file, and the kernel's bottomless files open
/// at once: whether a command that reads them ends is asked of the command, where there is one.
fn opens_endless(simple: &Simple, devices: &Devices) -> Option<String> {
    simple
        .redirections
        .iter()
        .filter(|(operator, _)| !operator.contains("<<"))
        .find(|(operator, file)| {
            devices.reads(file) && (simple.words.is_empty() || !bottomless(file))
                || devices.here && operator.contains('<') && bare(file)
        })
        .map(|(operator, file)| format!("{operator} {file}"))
}

/// Whether a file gives bytes at once, and without end.
fn bottomless(file: &str) -> bool {
    matches!(file, "/dev/zero" | "/dev/urandom")
}

/// Whether an argument may be a file of the folder the line went to: no flag, number or path of its own.
fn bare(argument: &str) -> bool {
    !argument.starts_with(['-', '/', '~']) && argument.parse::<u64>().is_err()
}

/// What a whole line says of devices, for its commands that read.
struct Devices<'a> {
    /// The line's variables that may hold one.
    held: Vec<&'a str>,
    /// The line goes to a folder of them, where a bare name is one.
    here: bool,
}

impl<'a> Devices<'a> {
    fn of(command: &'a str, line: &'a Line) -> Devices<'a> {
        let here = line.commands.iter().any(|simple| {
            let to = &simple.words;
            matches!(to.first().map(String::as_str), Some("cd" | "pushd"))
                && to[1..].iter().any(|to| endless(&format!("{to}/")))
        });
        let mut devices = Devices { held: vec![], here };
        // the words a `for` goes over are in no command, so there the whole text is asked
        if endless(command) {
            let words: Vec<&str> = command
                .split(|c: char| c.is_whitespace() || "();".contains(c))
                .collect();
            let loops = words.windows(2).filter(|pair| pair[0] == "for");
            devices.held.extend(loops.map(|pair| pair[1]));
        }
        // in the line's order, as one variable may be given another's device; `D=/dev` holds the folder of them
        for word in line.commands.iter().flat_map(|simple| &simple.words) {
            let Some((name, value)) = word.split_once('=').filter(|_| is_assignment(word)) else {
                continue;
            };
            let copied = value.starts_with('$') && !value.starts_with("$(") && devices.reads(value);
            if copied || endless(word) || endless(&format!("{word}/")) {
                devices.held.push(name.trim_end_matches('+'));
            }
        }
        devices
    }

    /// Whether a word names a device, by itself or by a variable of the line that holds one.
    fn reads(&self, word: &str) -> bool {
        let held = |at: usize| {
            let name = word[at + 1..].trim_start_matches('{');
            let end = name.find(|c: char| !c.is_ascii_alphanumeric() && c != '_');
            self.held.contains(&&name[..end.unwrap_or(name.len())])
        };
        endless(word) || word.match_indices('$').any(|(at, _)| held(at))
    }
}

/// Whether one simple command ends by itself: under `timeout`, a `sleep`, a quick command, or docker's own end
/// of a container.
fn ends(simple: &Simple, devices: &Devices) -> bool {
    let mut w: Vec<&str> = simple.words.iter().map(String::as_str).collect();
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
    let sources = || {
        let opened = simple.redirections.iter();
        let opened = opened.filter(|(operator, _)| !operator.contains("<<"));
        let opened = opened.map(|(_, file)| file.as_str());
        rest.iter().copied().chain(opened)
    };
    let by_bare_name = devices.here && rest.iter().any(|a| bare(a));
    let finite = !by_bare_name && !sources().any(|a| devices.reads(a));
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
        Some("tail") => {
            finite
                && !rest.iter().any(|a| {
                    a.starts_with("--follow")
                        || (a.starts_with('-')
                            && !a.starts_with("--")
                            && (a.contains('f') || a.contains('F')))
                })
        }
        // only agent-env is sourced: its own end is known
        Some("source" | ".") => rest.first().is_some_and(|a| a.ends_with("/agent-env")),
        Some("git") => local_git(rest),
        // so many bytes, and no more; by lines it would look for the first line's end
        Some("head")
            if rest
                .iter()
                .any(|a| a.starts_with("-c") || a.starts_with("--bytes")) =>
        {
            !by_bare_name && !sources().any(|a| devices.reads(a) && !bottomless(a))
        }
        // an awk program may run commands of its own
        Some("awk") => {
            finite
                && !rest
                    .iter()
                    .any(|a| a.contains("system") || a.contains("getline"))
        }
        // `host:file` is another machine's
        Some("tar") => finite && !rest.iter().any(|a| a.contains(':')),
        Some("seq") => !rest.iter().any(|a| a.contains("inf")),
        Some(p) if listed(READERS, p) => finite,
        Some(p) => listed(QUICK, p),
        None => false,
    }
}

/// Git's commands that stay in the clone and ask nobody: none that talks to a remote, and a commit only with its
/// message given, as it opens an editor without.
fn local_git(args: &[&str]) -> bool {
    let mut i = 0;
    while let Some(a) = args.get(i).filter(|a| a.starts_with('-')) {
        i += if matches!(*a, "-C" | "-c") { 2 } else { 1 };
    }
    let Some((sub, rest)) = args.get(i..).and_then(<[&str]>::split_first) else {
        return false;
    };
    match *sub {
        "archive" => !rest.iter().any(|a| a.starts_with("--remote")),
        "add" | "branch" | "diff" | "grep" | "log" | "ls-files" | "ls-tree" | "merge-base"
        | "rev-parse" | "show" | "status" => true,
        "commit" => rest.iter().any(|a| match a.strip_prefix("--") {
            Some(long) => {
                long == "no-edit" || long.starts_with("message") || long.starts_with("file")
            }
            None => a.starts_with('-') && a.contains(['m', 'F']),
        }),
        _ => false,
    }
}

/// Whether a word names a file that may never come to an end or answer: a device (a phone's serial line), or one
/// of the kernel's running logs. The null device, shared memory and the job's own descriptors are none, nor is a
/// folder called `dev` further down (`~/dev/x`). A device reached by climbing (`../../dev/x`) is not seen.
fn endless(word: &str) -> bool {
    let device = word.match_indices("/dev/").any(|(at, dev)| {
        let further_down =
            word[..at].ends_with(|c: char| c.is_ascii_alphanumeric() || "_.~})*".contains(c));
        let name = &word[at + dev.len()..];
        let end = name
            .find(|c: char| !c.is_ascii_alphanumeric())
            .unwrap_or(name.len());
        !further_down
            && !matches!(
                &name[..end],
                "null" | "shm" | "stdin" | "stdout" | "stderr" | "fd" | "tty"
            )
    });
    // a log saved under the same name in a folder of ours ends
    let file = word.rsplit('/').next().unwrap_or(word);
    let live = file == word || word.contains("/proc/") || word.contains("/sys/");
    let log = live && matches!(file, "kmsg" | "trace_pipe" | "trace_pipe_raw");
    device || log || word.contains("/usbmon/")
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

    /// What stands beside the bounded part of real background jobs (330 refused in four days, 303 of them with a
    /// `timeout`): it reads files, or stays in the clone, and ends.
    #[test]
    fn short_work_beside_the_bounded_part_ends() {
        for ok in [
            "cat > run.sh <<'EOF'\nwhile true; do x; done\nEOF\ntimeout 10m sh run.sh",
            "git -C /x add -A && git -C /x commit -qm 'fix: a thing' && timeout 40m land",
            "git add -A; git commit -q -F - <<'EOF'\nfix: a thing\nEOF\ntimeout 40m land",
            "timeout 9m make 2>&1 | grep -v ok | sort | uniq -c | tail -5; cat /proc/loadavg",
            "for n in a b; do timeout 5m ./$n > $n.log 2>&1; echo \"$n $?\"; done",
            "if [ -f x ]; then timeout 5m make; else exit 1; fi",
            "case $x in a) timeout 5m make;; esac",
            "timeout 5m ./a & timeout 5m ./b & wait",
            "grep -c x /dev/shm/log 2>/dev/null; test -e /dev/ttyACM0",
            "git -c a=b commit -m x",
            "head -c 16M /dev/zero > blob.img; head -c 9 /dev/urandom | sha256sum",
            "timeout 30m make | tee /dev/fd/2; echo done > /dev/tty",
            "PORT=/dev/ttyACM0; timeout 60 cat $PORT > log; tail -3 log",
            "awk '{print > \"/dev/stderr\"}' log",
            "cat > notes <<'EOF'\nread /dev/ttyACM0\nEOF",
            "cd ~/dev && cat log; cat ~/dev/x/log $HOME/dev/log /srv/dev/log",
            "tar -xf /tmp/a.tar -C /tmp/a",
            "PORT=/dev/ttyACM0; timeout 30m ./flash.sh $PORT 2>&1 | tee \"$LOG\"",
            "PORT=/dev/ttyACM0; timeout 30m ./flash.sh $PORT > \"$LOG\"; tail -20 \"$LOG\" $PORTS",
            "cd /dev && ls ttyACM* | head -5; cd /dev/serial/by-id && ls -l | tail -n 5",
            "head -c 16M < /dev/urandom > blob; head --bytes=16M /dev/zero > blob",
            "timeout 5m ./fuzz < /dev/urandom",
            "timeout 5m ssh phone dmesg -w | tee run/kmsg; tail -40 logs/kmsg trace_pipe.txt",
            "PORT=/dev/ttyACM0; LOG=log-$(basename $PORT); timeout 5m ./a $PORT | tee $LOG",
        ] {
            assert_eq!(refused(ok), None, "refused: {ok}");
        }
        for bad in [
            "git fetch -q; timeout 40m land",
            "git push origin x",
            "git commit",
            "git commit --amend",
            "git -C /x",
            "git -c a=b fetch",
            "git archive --remote=git@host:o/r HEAD > a.tar",
            "cat /dev/ttyACM0 > log",
            "cat < /dev/ttyACM0",
            "cp /dev/ttyACM0 log",
            "echo hi > /dev/ttyACM0",
            "timeout 60 cat < /dev/ttyACM0 > log",
            "exec 3<>/dev/ttyACM0; cat <&3 > log",
            "{ cat; } < /dev/ttyACM0 > log",
            "(cat) < /dev/ttyACM0",
            "for i in 1; do cat; done < /dev/ttyACM0",
            "PORT=/dev/ttyACM0; cat $PORT > log",
            "export P=/dev/ttyUSB0; grep -m1 login: \"$P\"",
            "cat \"${PORT:-/dev/ttyACM0}\" > log",
            "cat $(ls /dev/ttyACM* | head -1) > log",
            "cat /dev/zero > blob",
            "grep -m1 oops /sys/kernel/tracing/trace_pipe",
            "cat /sys/kernel/debug/usb/usbmon/1u > log",
            "free -h -s 60 > mem.log",
            "for i in $(seq inf); do sleep 5; done",
            "awk 'BEGIN{while (system(\"test -f done\")) system(\"sleep 5\")}'",
            "tar -xf host:/tmp/a.tar",
            "cd /dev && cat ttyACM0 > ~/log",
            "cd /dev/input; head -c 9 event0",
            "for p in /dev/ttyACM*; do cat $p; done",
            "head /dev/zero > blob",
            "cat < /dev/zero > blob",
            "PORT=/dev/ttyACM0; exec 3<>$PORT; cat <&3 > log",
            "PORT=/dev/ttyACM0; cat < $PORT > log",
            "PORT=/dev/ttyACM0; grep -m1 login: < \"${PORT}\"",
            "for p in /dev/ttyACM*; do cat < $p > log; done",
            "D=/dev; cat $D/ttyACM0",
            "T=/sys/kernel/tracing/trace_pipe; cat $T > log",
            "cd /dev; cat < ttyACM0",
            "cd /dev; P=ttyACM0; cat $P > ~/log",
            "PORT=/dev/ttyACM0; DEV=$PORT; cat $DEV > log",
            "(for p in /dev/ttyACM*; do cat $p; done) > log",
            "cat /proc/kmsg > log",
            "cd /sys/kernel/tracing && cat trace_pipe > ~/log",
            "cd /proc && cat kmsg",
            "awk 'BEGIN{system (\"make test\")}'",
            "awk 'BEGIN{while (\"make\" | getline) n++}'",
            "for n in a b; do make $n; done",
            "for n in a b; do while :; do :; done; done",
            "if make; then echo; fi",
            "cat() { cat; }; cat",
        ] {
            assert!(refused(bad).is_some(), "passed: {bad}");
        }
    }

    /// A loop of quick commands never ends by itself for all that each of its commands does.
    #[test]
    fn a_loop_or_a_function_has_no_end_of_its_own() {
        for bad in [
            "while true; do echo waiting; done",
            "until [ -f x ]; do sleep 5; done",
            "for ((;;)); do sleep 1; done",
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
