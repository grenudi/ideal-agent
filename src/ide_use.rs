//! Whether a session read and changed Rust through the IDE, counted from its Claude Code transcript (decision
//! 2026-12-08-rust-through-the-ide): the calls to rust-ide-one's bridge and the LSP tool, against the
//! changes made to .rs files by shell (sed -i, perl -i, a redirect or tee onto one) and the text searches on
//! them (grep, rg, the Grep tool). A command line is read as its simple commands by `shell`, the guard's
//! reader (quotes kept together, a here-document's body data). A file named in full under /tmp is a probe, not
//! a source; one named by a variable or relative path is counted, wherever it lies. A search names Rust when
//! an operand ends in `.rs`, a glob is `*.rs` or it asks for the rust type: a search over a folder of Rust that
//! names neither is not counted. The count is a marker, not a proof.

use crate::shell;
use serde_json::Value;

crate::realises!(
    crate::ideas::D_2026_12_08_RUST_THROUGH_THE_IDE,
    "3198e64a0687a5ba"
);

/// What one session did with Rust, each a number of tool calls (a command line holding three greps counts three).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Count {
    /// Calls to rust-ide-one's bridge (`mcp__plugin_rust-ide-one_*`) and to Claude Code's LSP tool.
    pub ide: u32,
    /// Of them, renames.
    pub rename: u32,
    /// Edit, MultiEdit or Write on a .rs file.
    pub rust_file_edits: u32,
    /// A .rs file changed by shell: sed or perl in place, a redirect or tee onto it.
    pub rust_shell_edits: u32,
    /// sed or perl in place, on any file.
    pub in_place: u32,
    /// grep, rg or the Grep tool on Rust.
    pub rust_searches: u32,
}

impl Count {
    /// Whether the session worked on Rust at all.
    pub fn on_rust(&self) -> bool {
        self.ide + self.rust_file_edits + self.rust_shell_edits + self.rust_searches > 0
    }

    pub fn add(&mut self, other: &Count) {
        self.ide += other.ide;
        self.rename += other.rename;
        self.rust_file_edits += other.rust_file_edits;
        self.rust_shell_edits += other.rust_shell_edits;
        self.in_place += other.in_place;
        self.rust_searches += other.rust_searches;
    }

    /// One line, `key=value` each, the shape `ideal-agent ide-use` prints.
    pub fn render(&self) -> String {
        format!(
            "ide={} rename={} rust-edits={} rust-shell-edits={} in-place={} rust-searches={}",
            self.ide,
            self.rename,
            self.rust_file_edits,
            self.rust_shell_edits,
            self.in_place,
            self.rust_searches
        )
    }
}

/// The count of a transcript's text, one JSON object per line; a line that is not an assistant's turn, or not
/// JSON, counts nothing.
pub fn count(transcript: &str) -> Count {
    let mut c = Count::default();
    for line in transcript.lines() {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if v["type"] != "assistant" {
            continue;
        }
        for tool in v["message"]["content"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|t| t["type"] == "tool_use")
        {
            tool_use(tool["name"].as_str().unwrap_or(""), &tool["input"], &mut c);
        }
    }
    c
}

pub const BRIDGE: &str = "mcp__plugin_rust-ide-one_";

/// The count of one tool call, by the tool's name and its input.
pub fn call(name: &str, input: &Value) -> Count {
    let mut c = Count::default();
    tool_use(name, input, &mut c);
    c
}

fn tool_use(name: &str, input: &Value, c: &mut Count) {
    let s = |k: &str| input[k].as_str().unwrap_or("");
    match name {
        _ if name.starts_with(BRIDGE) || name == "LSP" => {
            c.ide += 1;
            if name.ends_with("rename_symbol") || s("operation").contains("rename") {
                c.rename += 1;
            }
        }
        "Edit" | "MultiEdit" | "Write" if s("file_path").ends_with(".rs") => c.rust_file_edits += 1,
        "Grep" if s("type") == "rust" || names_rust(s("glob")) || s("path").ends_with(".rs") => {
            c.rust_searches += 1
        }
        "Bash" => command_line(s("command"), c),
        _ => {}
    }
}

/// A Bash call's line, each simple command counted. An in-place edit whose files come from elsewhere on the
/// line (`git ls-files '*.rs' | xargs sed -i`, `find -name '*.rs' -exec sed -i ... {} +`) is on Rust when the
/// line names Rust.
pub fn command_line(line: &str, c: &mut Count) {
    // each redirection the reader found (where the quotes were known) given back as one word, OPERATOR+TARGET,
    // the shape redirects_onto_rust reads - a `>` inside a quoted word is never one
    let commands: Vec<Vec<String>> = shell::parse(line)
        .into_iter()
        .map(|s| {
            let mut w = shell::unwrapped(&s.words);
            w.extend(s.redirections.into_iter().map(|(op, t)| format!("{op}{t}")));
            w
        })
        .collect();
    let line_on_rust = commands.iter().flatten().any(|w| names_rust(w));
    for words in &commands {
        simple_command(words, line_on_rust, c);
        if let Some(exec) = find_exec(words) {
            simple_command(&shell::unwrapped(exec), line_on_rust, c);
        }
    }
}

fn simple_command(words: &[String], line_on_rust: bool, c: &mut Count) {
    let Some(first) = words.first() else {
        return;
    };
    let name = first.rsplit('/').next().unwrap_or(first);
    let args = &words[1..];
    match name {
        "sed" | "perl" if args.iter().any(|w| in_place_flag(name, w)) => {
            c.in_place += 1;
            let files = operands(name, args);
            let from_elsewhere = files.iter().all(|f| f == "{}");
            if files.iter().any(|f| is_rust_source(f)) || (from_elsewhere && line_on_rust) {
                c.rust_shell_edits += 1;
            }
        }
        "tee" if args.iter().any(|f| is_rust_source(f)) => c.rust_shell_edits += 1,
        "grep" | "egrep" | "fgrep" | "rg" if searches_rust(name, args) => c.rust_searches += 1,
        "git" if args.first().is_some_and(|a| a == "grep") && searches_rust("git", &args[1..]) => {
            c.rust_searches += 1
        }
        _ => {}
    }
    if redirects_onto_rust(words) {
        c.rust_shell_edits += 1;
    }
}

/// The command `find ... -exec CMD ... ;` or `+` runs, when there is one.
fn find_exec(words: &[String]) -> Option<&[String]> {
    if words
        .first()
        .is_none_or(|w| w.rsplit('/').next() != Some("find"))
    {
        return None;
    }
    let start = words.iter().position(|w| w == "-exec" || w == "-execdir")? + 1;
    let end = words[start..]
        .iter()
        .position(|w| w == ";" || w == "\\;" || w == "+")
        .map_or(words.len(), |p| start + p);
    Some(&words[start..end])
}

/// Whether a word asks sed or perl to edit in place: `-i`, `-i.bak`, `--in-place`, or a cluster of short flags
/// with `i` in it (`-Ei`, `-0pi`) - not a flag that takes a value of its own (`-Mstrict`, `-I dir`, `-e`).
fn in_place_flag(name: &str, w: &str) -> bool {
    if w == "--in-place" || w.starts_with("--in-place=") {
        return true;
    }
    let Some(cluster) = w.strip_prefix('-').filter(|c| !c.starts_with('-')) else {
        return false;
    };
    let letters = cluster.split('.').next().unwrap_or("");
    let plain: &str = if name == "perl" {
        "0123456789aplnwie"
    } else {
        "Enrsuzi"
    };
    letters.contains('i') && letters.chars().all(|ch| plain.contains(ch))
}

/// The operands that are files: the script (`-e S`, or the first word that is not a flag when no -e is given)
/// is not one.
fn operands(name: &str, args: &[String]) -> Vec<String> {
    let mut files = vec![];
    let mut script_given = false;
    let mut i = 0;
    while i < args.len() {
        let w = &args[i];
        let takes_script = w == "-e"
            || w == "--expression"
            || (name == "perl" && w.starts_with('-') && !w.starts_with("--") && w.ends_with('e'));
        if takes_script {
            script_given = true;
            i += 2;
            continue;
        }
        if w.starts_with('-') && w.len() > 1 {
            i += 1;
            continue;
        }
        if script_given {
            files.push(w.clone());
        } else {
            script_given = true;
        }
        i += 1;
    }
    files
}

/// Whether a grep or rg names Rust: a file or glob operand, `--include`/`-g`/`--glob` of *.rs, or the rust type.
fn searches_rust(name: &str, args: &[String]) -> bool {
    let glob_flag = args.iter().enumerate().any(|(i, a)| {
        let value = match a.as_str() {
            "-g" | "--glob" | "--include" => args.get(i + 1).map(String::as_str).unwrap_or(""),
            _ => a
                .strip_prefix("--include=")
                .or_else(|| a.strip_prefix("--glob="))
                .unwrap_or(""),
        };
        names_rust(value)
    });
    let typed = args
        .windows(2)
        .any(|p| (p[0] == "-t" || p[0] == "--type") && p[1] == "rust")
        || args.iter().any(|a| a == "--type=rust" || a == "-trust");
    glob_flag || typed || operands(name, args).iter().any(|f| names_rust(f))
}

fn names_rust(w: &str) -> bool {
    w.ends_with(".rs") || w.ends_with("*.rs")
}

/// A .rs file that is a source, not a throwaway probe under /tmp (a session's scratchpad).
fn is_rust_source(path: &str) -> bool {
    names_rust(path) && !path.starts_with("/tmp/")
}

/// Whether a word sends output to a .rs source: `>`, `>>`, `1>`, `&>` - the file in the same word or the next.
fn redirects_onto_rust(words: &[String]) -> bool {
    words.iter().enumerate().any(|(i, w)| {
        let rest = w.trim_start_matches(|ch: char| ch.is_ascii_digit() || ch == '&');
        let Some(target) = rest.strip_prefix('>') else {
            return false;
        };
        let target = target.trim_start_matches('>');
        if target.starts_with('&') {
            return false;
        }
        let target = match target {
            "" => words.get(i + 1).map(String::as_str).unwrap_or(""),
            t => t,
        };
        is_rust_source(target)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Eight tool calls captured from transcripts of 2026-12-07 and 2026-12-08 (the lens editor core builder
    /// 35932b2b, the rust-analyzer fork builder 2c391f74, a steward of ideal-agent), each line as written, cut
    /// to the call.
    const CAPTURED: &str = include_str!("../tests/ide-use/captured.jsonl");

    fn of_line(line: &str) -> Count {
        let mut c = Count::default();
        command_line(line, &mut c);
        c
    }

    #[test]
    fn counts_the_captured_session() {
        // read off the lines: three greps on .rs paths (line 1); sed -i on src/lib.rs (2); sed -i on README.md
        // and perl -0pi on src/lib.rs (3); an Edit of Cargo.toml (4); a ToolSearch naming the bridge's tools (5),
        // which is no call to them; the bridge's diagnostics (6); the LSP tool (7); an Edit of roles.rs (8)
        let want = Count {
            ide: 2,
            rename: 0,
            rust_file_edits: 1,
            rust_shell_edits: 2,
            in_place: 3,
            rust_searches: 3,
        };
        assert_eq!(count(CAPTURED), want);
        assert!(want.on_rust());
    }

    #[test]
    fn a_rename_through_the_bridge_is_counted() {
        let line = r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"mcp__plugin_rust-ide-one_rust__rename_symbol","input":{}}]}}"#;
        let c = count(line);
        assert_eq!((c.ide, c.rename), (1, 1));
    }

    #[test]
    fn a_heredoc_onto_rust_is_a_shell_edit_and_its_body_is_data() {
        let c = of_line("cat > src/new.rs <<'EOF'\nsed -i x a.rs\ngrep y b.rs\nEOF\ncargo check");
        assert_eq!(
            c,
            Count {
                rust_shell_edits: 1,
                ..Count::default()
            }
        );
    }

    #[test]
    fn redirects_in_their_shapes() {
        assert_eq!(of_line("echo x >src/a.rs").rust_shell_edits, 1);
        assert_eq!(of_line("echo x >> src/a.rs").rust_shell_edits, 1);
        assert_eq!(
            of_line("cargo check 2>&1 | tee build.log").rust_shell_edits,
            0
        );
        assert_eq!(of_line("cat src/a.rs > /dev/null").rust_shell_edits, 0);
    }

    #[test]
    fn edits_whose_files_come_from_elsewhere_on_the_line() {
        // the shapes the review of 2026-12-08 found missed
        assert_eq!(
            of_line("git ls-files '*.rs' | xargs sed -i 's/a/b/'").rust_shell_edits,
            1
        );
        assert_eq!(
            of_line("find src -name '*.rs' -exec sed -i 's/a/b/' {} +").rust_shell_edits,
            1
        );
        assert_eq!(
            of_line("git ls-files '*.md' | xargs sed -i 's/a/b/'").rust_shell_edits,
            0
        );
    }

    #[test]
    fn neither_a_script_nor_a_module_flag_is_an_edit_of_rust() {
        assert_eq!(of_line("sed -i 's/a/*.rs/' Makefile").rust_shell_edits, 0);
        assert_eq!(of_line("perl -Mstrict -ne 'print' a.rs").in_place, 0);
        assert_eq!(of_line("perl -0pie 's/a/b/' a.rs").rust_shell_edits, 1);
        assert_eq!(of_line("sed -Ei 's/a/b/' a.rs").rust_shell_edits, 1);
    }

    #[test]
    fn a_probe_under_tmp_is_no_source() {
        assert_eq!(
            of_line("cat > /tmp/claude-1000/s/1/scratchpad/probe.rs <<'EOF'\nfn main() {}\nEOF")
                .rust_shell_edits,
            0
        );
    }

    #[test]
    fn searches_name_rust_by_operand_glob_or_type() {
        assert_eq!(of_line("grep -rn foo --include=*.rs .").rust_searches, 1);
        assert_eq!(of_line("rg -g '*.rs' foo").rust_searches, 1);
        assert_eq!(of_line("grep -n 'x.rs' README.md").rust_searches, 0);
    }

    #[test]
    fn reading_rust_by_shell_is_no_change() {
        let c =
            of_line("sed -n 1,20p src/lib.rs; FOO=1 rg -t rust Parse | head; grep -rn x crates");
        assert_eq!((c.rust_shell_edits, c.in_place, c.rust_searches), (0, 0, 1));
    }
}
