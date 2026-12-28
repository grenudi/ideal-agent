//! Reading a shell line as the commands it runs: each simple command as its words, with what only runs
//! another command (sudo, env, timeout, xargs, ...) stripped, so a rule can look at the program itself.

mod fish;
mod walk;
mod word;

pub use fish::fish;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

/// Strip what only runs another command: assignments, sudo, env, timeout, nice, nohup, exec, command,
/// time, xargs, stdbuf.
pub fn unwrapped(words: &[String]) -> Vec<String> {
    let mut w: Vec<String> = words.to_vec();
    loop {
        let Some(first) = w.first().cloned() else {
            return w;
        };
        let program = first.rsplit('/').next().unwrap_or(&first).to_string();
        let skip = if is_assignment(&first) {
            1
        } else {
            match program.as_str() {
                "sudo" | "doas" => flags_then(
                    &w,
                    1,
                    &["-u", "-g", "-C", "-D", "-h", "-p", "-U", "-r", "-t"],
                ),
                "env" => {
                    let mut k = flags_then(&w, 1, &["-u", "-C", "-S"]);
                    while k < w.len() && is_assignment(&w[k]) {
                        k += 1;
                    }
                    k
                }
                "timeout" => flags_then(&w, 1, &["-s", "-k", "--signal", "--kill-after"]) + 1,
                "nice" => flags_then(&w, 1, &["-n"]),
                "nohup" | "exec" | "command" | "time" | "builtin" => flags_then(&w, 1, &[]),
                "xargs" => flags_then(&w, 1, &["-I", "-n", "-P", "-L", "-d", "-a", "-E", "-s"]),
                "stdbuf" => flags_then(&w, 1, &[]),
                _ => return w,
            }
        };
        if skip == 0 || skip > w.len() {
            return Vec::new();
        }
        w.drain(..skip);
    }
}

fn flags_then(w: &[String], mut k: usize, with_value: &[&str]) -> usize {
    while k < w.len() && w[k].starts_with('-') {
        if w[k] == "--" {
            return k + 1;
        }
        k += if with_value.contains(&w[k].as_str()) {
            2
        } else {
            1
        };
    }
    k
}

/// Whether a word is a variable assignment (`NAME=value`) before a command.
pub fn is_assignment(word: &str) -> bool {
    match word.split_once('=') {
        Some((name, _)) => {
            !name.is_empty()
                && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                && !name.starts_with(|c: char| c.is_ascii_digit())
        }
        None => false,
    }
}

/// One simple command of a shell line: its words, and its redirections - each operator (`>`, `>>`, `2>`, `&>`,
/// `2>&`, `<`, `<<<`, ...) with its target - kept apart from the words, as the shell has them.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Simple {
    pub words: Vec<String>,
    pub redirections: Vec<(String, String)>,
    /// The shell it runs in: 0 is the line's own; any other is a subshell or a substitution, whose parent
    /// `Line::scopes` names. What it changes of its shell - the directory above all - ends with it.
    pub scope: usize,
}

/// A shell line read: the simple commands it would run, and the compound commands that hold some of them, each
/// by its keyword (`for` over words, `for ((`, `while`, `until`, `if`, `case`, `function`, `coproc`, `((`) - a
/// subshell or a brace group is none, as it runs its commands once.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Line {
    pub commands: Vec<Simple>,
    pub compounds: Vec<&'static str>,
    /// The parent of each subshell: `scopes[s - 1]` is the shell that subshell `s` started in.
    pub scopes: Vec<usize>,
}

/// Why a line is not read. None of them is "it runs nothing".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unread {
    /// The grammar does not take it. The shell still runs what stands before a syntax error, and takes a few
    /// forms this grammar does not.
    Grammar,
    /// It holds more openings than `DEPTH`, so it could nest deeper than the reader is proven to hold.
    TooDeep,
    /// The reader failed on it.
    Failed,
    /// Reading it took longer than `PATIENCE`.
    Slow,
}

impl std::fmt::Display for Unread {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Unread::Grammar => f.write_str(
                "it does not parse (a syntax error, or a form the reader does not take, such as a `case` inside \
                 `$(...)` whose patterns have no `(`, or a here-document with no closing word)",
            ),
            Unread::TooDeep => write!(
                f,
                "it nests too deep (more than {DEPTH} brackets, `!`, `&&`, `||` and compound keywords, quoted \
                 text counted too)"
            ),
            Unread::Slow => f.write_str("reading it ran past the deadline"),
            Unread::Failed => f.write_str("the reader failed on it"),
        }
    }
}

/// The most openings a line may hold and be read: several times what any real line has held (1214, of 81,861).
pub const DEPTH: usize = 5000;

/// The stack a line is read on. A line of `DEPTH` levels took at most 160 MiB of it in a debug build, 40 in a
/// release one; it is only reserved, not used, by a shallow line.
const STACK: usize = 256 << 20;

/// The most levels a line could nest to: every mark that can open one, wherever it stands - what is quoted is
/// not known before the line is read.
fn openings(line: &str) -> usize {
    let line = line.replace("\\\n", "");
    let marks = line.bytes().filter(|b| b"({[!".contains(b)).count();
    let chains = line.matches("&&").count() + line.matches("||").count();
    let keywords = line
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|w| matches!(*w, "if" | "for" | "while" | "until" | "case" | "coproc"))
        .count();
    marks + chains + keywords
}

/// How long one reading may take. The grammar backtracks without end on some nestings, and a guard's hook that
/// runs out of its time (10 s) lets the command by.
const PATIENCE: Duration = Duration::from_secs(5);

/// The reading done on a thread with a stack of its own and waited for so long: a panic in it, or no end of it,
/// is an answer and not the end of the caller. A reading given up on runs on until the program ends.
fn on_own_stack<T: Send + 'static>(
    patience: Duration,
    reading: impl FnOnce() -> T + Send + 'static,
) -> Result<T, Unread> {
    let (answer, answered) = mpsc::channel();
    std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(move || answer.send(reading()))
        .map_err(|_| Unread::Failed)?;
    answered.recv_timeout(patience).map_err(|none| match none {
        RecvTimeoutError::Timeout => Unread::Slow,
        RecvTimeoutError::Disconnected => Unread::Failed,
    })
}

/// The simple commands of a shell line, each as its words; redirections are no words (`parse` has them). None at
/// all for a line `read` does not take.
pub fn simple_commands(line: &str) -> Vec<Vec<String>> {
    parse(line).into_iter().map(|s| s.words).collect()
}

/// The simple commands of a shell line, with their redirections. None at all for a line `read` does not take, so
/// what refuses a command by what it does asks `read`, and refuses that line.
pub fn parse(line: &str) -> Vec<Simple> {
    read(line).map(|l| l.commands).unwrap_or_default()
}

/// A shell line read by the shell's grammar (brush-parser's, without extended globs): the commands of
/// pipelines, lists, subshells, groups, compound commands and function bodies, and of the substitutions in words,
/// in arithmetic and in an unquoted here-document's body. A word is as the shell would leave it - quotes removed,
/// an expansion as written. A line it cannot read is said so (`Unread`), never read as running nothing.
pub fn read(line: &str) -> Result<Line, Unread> {
    if openings(line) > DEPTH {
        return Err(Unread::TooDeep);
    }
    let line = line.to_string();
    on_own_stack(PATIENCE, move || {
        let mut walk = walk::Walk::new();
        walk.program(&line).map_err(|_| Unread::Grammar)?;
        Ok(walk.line)
    })?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn programs(line: &str) -> Vec<String> {
        simple_commands(line)
            .iter()
            .filter_map(|w| unwrapped(w).first().cloned())
            .collect()
    }

    fn redirections(line: &str) -> Vec<(String, String)> {
        parse(line)
            .into_iter()
            .flat_map(|s| s.redirections)
            .collect()
    }

    fn words(line: &str) -> Vec<String> {
        simple_commands(line).concat()
    }

    fn to(op: &str, target: &str) -> (String, String) {
        (op.to_string(), target.to_string())
    }

    #[test]
    fn a_quoted_here_document_is_data() {
        let p = programs("cat > f <<'EOF'\nthen python3 x\n`pip` y\nEOF\necho ok");
        assert_eq!(p, ["cat", "echo"], "{p:?}");
        let p = programs("cat <<\"END\" | tee f\n$(pip install x)\nEND\n");
        assert_eq!(p, ["cat", "tee"], "{p:?}");
    }

    #[test]
    fn an_unquoted_here_documents_substitutions_run() {
        assert!(programs("cat <<EOF\nversion $(python3 -V)\nEOF").contains(&"python3".to_string()));
        assert!(!programs("cat <<EOF\nplain python3 text\nEOF").contains(&"python3".to_string()));
        assert!(!programs("cat <<EOF\n\\$(python3 -V)\nEOF").contains(&"python3".to_string()));
    }

    #[test]
    fn what_follows_a_here_document_is_read() {
        let p = programs("cat <<-EOF\n\tpip\n\tEOF\npip install x");
        assert_eq!(p, ["cat", "pip"], "{p:?}");
        let p = programs("a <<A; b <<B\nx\nA\ny\nB\nc");
        assert_eq!(p, ["a", "b", "c"], "{p:?}");
    }

    #[test]
    fn a_here_string_is_not_a_here_document() {
        assert_eq!(programs("cat <<< 'python3'\nls"), ["cat", "ls"]);
    }

    /// An unquoted `>` is an operator wherever it stands, its target the next word; a quoted one is part of its word
    /// (the Top, 2026-12-24: two faults of a guess made after the quotes were gone).
    #[test]
    fn redirections_are_told_from_quoted_words_by_the_parse() {
        let r = redirections;
        assert_eq!(r("echo hi>loose.txt"), [to(">", "loose.txt")]);
        assert_eq!(words("echo hi>loose.txt"), ["echo", "hi"]);
        assert_eq!(r("echo hi>>loose.txt"), [to(">>", "loose.txt")]);
        assert_eq!(r("echo \"a b\">loose.txt"), [to(">", "loose.txt")]);
        assert_eq!(r("echo \"a>b\">loose.txt"), [to(">", "loose.txt")]);
        assert_eq!(words("echo \"a>b\">loose.txt"), ["echo", "a>b"]);
        assert_eq!(r("echo hi 2>loose.txt"), [to("2>", "loose.txt")]);
        assert_eq!(r("echo hi &>loose.txt"), [to("&>", "loose.txt")]);
        assert_eq!(r("echo hi >&loose.txt"), [to("&>", "loose.txt")]);
        assert_eq!(r("echo hi >|loose.txt"), [to(">|", "loose.txt")]);
        assert_eq!(r(">loose.txt"), [to(">", "loose.txt")]);
        assert!(r("jq '.[] | select(.a > 1)' f").is_empty());
        assert!(r("awk '$3 > 10' f").is_empty());
        assert!(r("echo a\\>b").is_empty(), "an escaped > is quoted");
    }

    #[test]
    fn a_duplicated_descriptor_is_a_redirection_not_a_command() {
        assert_eq!(
            simple_commands("make 2>&1 | tail -5"),
            [vec!["make"], vec!["tail", "-5"]]
        );
        assert_eq!(
            parse("make 2>&1 | tail -5")[0].redirections,
            [to("2>&", "1")]
        );
        assert_eq!(programs("cmd &> log; cat 0<&3"), ["cmd", "cat"]);
        assert_eq!(programs("sleep 1 & ls"), ["sleep", "ls"]);
        assert_eq!(programs("a && b |& c"), ["a", "b", "c"]);
    }

    #[test]
    fn a_word_is_as_the_shell_would_leave_it() {
        assert_eq!(
            words(r#"grep "a\|b \"c\" \$d" 'e\f' g\ h $'i\nj' $K ~/l {m,n} {}"#),
            [
                "grep",
                r#"a\|b "c" $d"#,
                r"e\f",
                "g h",
                "i\nj",
                "$K",
                "~/l",
                "{m,n}",
                "{}"
            ]
        );
    }

    #[test]
    fn what_compound_commands_hold_is_read_and_their_keywords_are_no_commands() {
        let line = "if a; then b; elif c; then d; else e; fi; for x in 1; do f; done; while g; do h; done\n\
                    until i; do j; done; case $x in y) k;; esac; l() { m; }; (n); { o; }; ! p; time q";
        assert_eq!(
            programs(line),
            ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "m", "n", "o", "p", "q"]
        );
        assert_eq!(
            read(line).expect("read").compounds,
            ["if", "for", "while", "until", "case", "function"]
        );
        assert!(read("(a) | { b; }").expect("read").compounds.is_empty());
    }

    #[test]
    fn a_substitution_is_a_command_wherever_it_stands() {
        for line in [
            "echo $(x)",
            "echo \"a $(x) b\"",
            "echo `x`",
            "A=$(x)",
            "a=(1 $(x))",
            "echo > $(x)",
            "cat <<< $(x)",
            "echo ${V:-$(x)}",
            "echo $((1 + $(x)))",
            "(( $(x) > 1 ))",
            "[[ -n $(x) ]]",
            "for f in $(x); do :; done",
            "case $(x) in *) ;; esac",
            "diff <(x) b",
            "b > >(x)",
        ] {
            assert!(programs(line).contains(&"x".to_string()), "{line}");
        }
        assert_eq!(simple_commands("echo \"`a \\\"b c\\\"`\"")[0], ["a", "b c"]);
        assert_eq!(programs("echo '$(x)' \\`x\\` \"\\$(x)\""), ["echo"]);
    }

    #[test]
    fn a_line_the_grammar_does_not_take_is_said_to_be_unread() {
        for line in ["echo a\nfoo(", "echo 'a", "cat <<'EOF'\nno end"] {
            assert_eq!(read(line), Err(Unread::Grammar), "{line}");
        }
    }

    /// Each shape that nests the reader, at the most openings a line may hold, is read on its stack; one more is
    /// refused unread.
    #[test]
    fn the_stack_holds_the_deepest_line_that_is_read() {
        let nest = |a: &str, core: &str, b: &str, n: usize| {
            format!("{}{core}{}", a.repeat(n), b.repeat(n))
        };
        for line in [
            nest("{ ", "ls;", " };", DEPTH),
            nest("if true; then ", "ls", "; fi", DEPTH),
            nest("case x in x) ", "ls", ";; esac", DEPTH),
            nest("for x in a; do ", "ls", "; done", DEPTH),
            nest("f() { ", "ls", "; }", DEPTH / 2),
            nest("cat <(", "ls", ")", DEPTH),
            format!("[[ {}-n x ]]", "! ".repeat(DEPTH - 2)),
            format!("{}ls", "coproc ".repeat(DEPTH)),
        ] {
            let shape: String = line.chars().take(30).collect();
            assert!(read(&line).is_ok(), "{shape}");
        }
        let line = nest("{ ", "ls;", " };", DEPTH + 1);
        assert_eq!(read(&line), Err(Unread::TooDeep));
        // a keyword cut by a line continuation is still counted
        let line = "i\\\nf ".repeat(DEPTH + 1);
        assert_eq!(read(&line), Err(Unread::TooDeep));
    }

    #[test]
    fn a_panic_in_a_reading_or_no_end_of_it_is_an_answer() {
        let answer = on_own_stack(PATIENCE, || panic!("x"));
        assert_eq!(answer, Err::<(), _>(Unread::Failed));
        let long = || std::thread::sleep(Duration::from_secs(60));
        let answer = on_own_stack(Duration::from_millis(10), long);
        assert_eq!(answer, Err(Unread::Slow));
    }

    #[test]
    fn a_command_of_a_subshell_or_substitution_says_its_shell() {
        let line = read("a; (b; $(c)); d $(e) <(f) & g").expect("read");
        let of = |name: &str| {
            line.commands
                .iter()
                .find(|s| s.words.first().is_some_and(|w| w == name))
                .unwrap_or_else(|| panic!("{name}"))
                .scope
        };
        let parent = |scope: usize| line.scopes[scope - 1];
        assert_eq!((of("a"), of("g")), (0, 0));
        assert_eq!(parent(of("b")), 0);
        assert_eq!(parent(of("c")), of("b"));
        assert_eq!(parent(of("e")), of("d"));
        assert_eq!(parent(of("f")), of("d"));
        assert_ne!(of("d"), 0, "`&` runs it apart");
    }

    #[test]
    fn fish_is_read_by_its_statements() {
        let words = |text: &str| fish(text).into_iter().map(|s| s.words).collect::<Vec<_>>();
        assert_eq!(
            words("echo (date +%s) 'a;b' \"c (d)\" # e; f"),
            [vec!["date", "+%s"], vec!["echo", "$()", "a;b", "c (d)"]]
        );
        assert_eq!(
            words("for f in (ls) x; if test -f $f; a; else if b; c; end; end; and d || not e"),
            [
                vec!["ls"],
                vec!["test", "-f", "$f"],
                vec!["a"],
                vec!["b"],
                vec!["c"],
                vec!["d"],
                vec!["e"]
            ]
        );
        let writes = fish("echo hi>f 2>&1 &>g >>h; begin; end > i")
            .into_iter()
            .flat_map(|s| s.redirections)
            .collect::<Vec<_>>();
        assert_eq!(
            writes,
            [
                to(">", "f"),
                to("2>&", "1"),
                to("&>", "g"),
                to(">>", "h"),
                to(">", "i")
            ]
        );
        assert_eq!(
            words("echo \"a $(b) c\" 'open (d"),
            [vec!["b"], vec!["echo", "a $() c", "open (d"]]
        );
    }
}
