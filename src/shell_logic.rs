//! Logic in shell, measured (practice 21: shell only for one-off glue - no parsing, no loops over data, no
//! functions; finding agents-route-around-the-model). A rough marker, the same one the finding counted with: a
//! command that opens with `for`, `while` or `until`, a function (`NAME() {` or `function NAME`), or a command
//! `sed`, `awk` or `jq`. A command is read as the first word of each piece of a line split at `;`, `&&`, `||`,
//! `|`, `(` and `{`, after the keywords `do`, `then`, `else`, `!` and `time`; a line that opens with `#` is a
//! comment. Quotes are not followed, so a `;` inside a string may start a piece: the marker counts, it does not
//! prove. A script that runs on a phone with no Rust there (BusyBox) says so on a line of its own,
//! `# shell-logic: phone-side`, and is counted apart.

crate::realises!(crate::ideas::P_21_NO_NEW_PYTHON, "41bc56ebfc3a5990");

/// The line a phone-side script carries.
pub const PHONE_SIDE: &str = "# shell-logic: phone-side";

/// What one script carries: the markers found (each named once, in the order met) and whether it says it is
/// phone-side.
#[derive(Debug, PartialEq, Eq, Default)]
pub struct Reading {
    pub markers: Vec<&'static str>,
    pub phone_side: bool,
}

impl Reading {
    pub fn has_logic(&self) -> bool {
        !self.markers.is_empty()
    }
}

/// The paths whose files can carry shell (git pathspecs): scripts, scripts kept as text, awk programs, and Rust
/// that may hand strings to a shell.
pub const PATHSPECS: &[&str] = &["*.sh", "*.bash", "*.sh.txt", "*.awk", "*.rs"];

/// What a file carries by its kind, or None when it is no shell at all (backlog shell-logic-hidden-forms): a script
/// (`.sh`, `.bash`, a script kept as `.sh.txt`) read as shell; an awk program, logic by what it is; Rust - outside
/// its tests - read for the scripts its string literals hold (`rust_scripts`).
pub fn reading_of(path: &str, text: &str) -> Option<Reading> {
    if path.ends_with(".sh") || path.ends_with(".bash") || path.ends_with(".sh.txt") {
        return Some(read(text));
    }
    if path.ends_with(".awk") {
        return Some(Reading {
            markers: vec!["awk"],
            phone_side: text.lines().any(|l| l.trim() == PHONE_SIDE),
        });
    }
    // a test is data about shell, not shell the code runs: tests/ by path, test items by `rust_scripts`
    let in_tests = path.starts_with("tests/") || path.contains("/tests/");
    if path.ends_with(".rs") && !in_tests {
        let scripts = rust_scripts(text);
        if scripts.is_empty() {
            return None;
        }
        let mut r = Reading {
            phone_side: text
                .lines()
                .any(|l| l.trim() == "// shell-logic: phone-side"),
            ..Reading::default()
        };
        for s in scripts {
            for m in read(&s).markers {
                if !r.markers.contains(&m) {
                    r.markers.push(m);
                }
            }
        }
        return Some(r);
    }
    None
}

/// The scripts in Rust source, read by Rust's own parser (syn): every string literal outside `#[cfg(test)]` and
/// `#[test]` items, kept when it holds a shell control structure (a loop's `do`/`done`, an if's `then`/`fi`, after
/// `;` or a newline) - wherever it goes, `sh -c` or a phone's shell over a pty - or, in a file that names a shell
/// (`sh`, `bash`, `/bin/sh`, `/bin/bash`), when it opens with `sed`, `awk` or `jq`. Source that does not parse is
/// read as having none.
fn rust_scripts(text: &str) -> Vec<String> {
    use syn::visit::{self, Visit};
    #[derive(Default)]
    struct Literals(Vec<String>);
    fn is_test(attrs: &[syn::Attribute]) -> bool {
        attrs.iter().any(|a| {
            a.path().is_ident("test")
                || (a.path().is_ident("cfg")
                    && a.parse_args::<syn::Ident>().is_ok_and(|i| i == "test"))
        })
    }
    impl<'ast> Visit<'ast> for Literals {
        fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
            if !is_test(&m.attrs) {
                visit::visit_item_mod(self, m);
            }
        }
        fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
            if !is_test(&f.attrs) {
                visit::visit_item_fn(self, f);
            }
        }
        fn visit_item_const(&mut self, c: &'ast syn::ItemConst) {
            if !is_test(&c.attrs) {
                visit::visit_item_const(self, c);
            }
        }
        fn visit_item_static(&mut self, s: &'ast syn::ItemStatic) {
            if !is_test(&s.attrs) {
                visit::visit_item_static(self, s);
            }
        }
        fn visit_lit_str(&mut self, l: &'ast syn::LitStr) {
            self.0.push(l.value());
        }
        // a format string's literal is a macro's token, not parsed as an expression: read its tokens' literals too
        fn visit_macro(&mut self, m: &'ast syn::Macro) {
            for t in m.tokens.clone() {
                if let proc_macro2::TokenTree::Literal(l) = t {
                    if let Ok(s) = syn::parse_str::<syn::LitStr>(&l.to_string()) {
                        self.0.push(s.value());
                    }
                }
            }
        }
    }
    let Ok(file) = syn::parse_file(text) else {
        return Vec::new();
    };
    let mut lits = Literals::default();
    lits.visit_file(&file);
    let names_a_shell = lits
        .0
        .iter()
        .any(|s| matches!(s.as_str(), "sh" | "bash" | "/bin/sh" | "/bin/bash"));
    let control = |s: &str| {
        let seps = |kw: &str| {
            ["; ", "\n"].iter().any(|sep| {
                s.contains(&format!("{sep}{kw} ")) || s.contains(&format!("{sep}{kw}\n"))
            })
        };
        (seps("do") && s.contains("done")) || (seps("then") && s.contains("fi"))
    };
    // a command with its arguments, never the tool's name alone (a list of names in the code is no script)
    let opens_with_a_tool = |s: &str| {
        let mut words = s.split_whitespace();
        matches!(words.next(), Some("sed" | "awk" | "jq")) && words.next().is_some()
    };
    lits.0
        .into_iter()
        .filter(|s| control(s) || (names_a_shell && opens_with_a_tool(s)))
        .collect()
}

/// The markers in a script's text.
pub fn read(text: &str) -> Reading {
    let mut r = Reading::default();
    for line in text.lines() {
        let t = line.trim();
        if t == PHONE_SIDE {
            r.phone_side = true;
        }
        if t.starts_with('#') {
            continue;
        }
        for piece in t.split([';', '|', '&', '(', '{', '`']) {
            if let Some(m) = marker(piece, t) {
                if !r.markers.contains(&m) {
                    r.markers.push(m);
                }
            }
        }
    }
    r
}

/// The marker a piece of a line opens with, if any; `line` is the whole line, for a function's `NAME() {`.
fn marker(piece: &str, line: &str) -> Option<&'static str> {
    let mut words = piece.split_whitespace().peekable();
    while let Some(w) = words.peek() {
        if matches!(*w, "do" | "then" | "else" | "!" | "time") {
            words.next();
        } else {
            break;
        }
    }
    let first = words.next()?;
    let named = ["for", "while", "until", "function", "sed", "awk", "jq"]
        .into_iter()
        .find(|k| *k == first);
    if let Some(k) = named {
        return Some(if k == "function" { "function" } else { k });
    }
    // NAME() { or NAME () {: the piece is the name, the line goes on with "()"
    let is_name = first
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    let rest = line.trim_start();
    if is_name && words.next().is_none() && rest.starts_with(first) {
        let after = rest[first.len()..].trim_start();
        if after.starts_with("()") {
            return Some("function");
        }
    }
    None
}

/// The counts a run prints last: scripts read, with logic, of those phone-side.
pub fn summary(readings: &[(String, Reading)]) -> (usize, usize, usize) {
    let logic = readings.iter().filter(|(_, r)| r.has_logic()).count();
    let phone = readings
        .iter()
        .filter(|(_, r)| r.has_logic() && r.phone_side)
        .count();
    (readings.len(), logic, phone)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glue_is_not_logic() {
        let glue = "#!/bin/sh\n# for each part, a line: not code\nset -e\ncargo build --release\nosfact pack now --out \"$OUT\"\necho done for now\n";
        assert_eq!(read(glue), Reading::default());
    }

    #[test]
    fn the_debian_profile_test_carries_logic() {
        // lines of google-walleye-lab tests/host/osfact-debian-profile.sh (main f502a04f), the case of the finding
        let text = "say() { echo \"$1 x\"; exit $?; }\nfor n in 1 2; do\n  true\ndone\ngrep -h '^path' \"$@\" | sed 's/x/y/' > f\nwhile read -r path; do\n  [ -e \"$path\" ]\ndone < f\n";
        assert_eq!(read(text).markers, vec!["function", "for", "sed", "while"]);
    }

    #[test]
    fn a_piece_after_a_keyword_or_a_pipe_counts() {
        assert_eq!(read("x | jq .a").markers, vec!["jq"]);
        assert_eq!(read("if a; then awk '{print}' f; fi").markers, vec!["awk"]);
        assert_eq!(read("v=$(sed -n 1p f)").markers, vec!["sed"]);
        assert_eq!(read("function go {\n:\n}").markers, vec!["function"]);
        assert_eq!(read("go () {\n:\n}").markers, vec!["function"]);
    }

    /// The drift round's three forms (2026-12-23), each counted 0 though a reader found logic: shell kept as Rust
    /// string consts handed to a shell (walleye procedures/steps/src/modem_reads.rs: FIRST, SECOND, REST), an .awk
    /// file (build/initramfs-modem/log-timed.awk), a script kept as .sh.txt (pack-charger.sh.txt).
    #[test]
    fn the_hidden_forms_are_read() {
        let rs = "const FIRST: &str = \"until [ -e /dev/wwan0 ]; do sleep 1; done\";\nconst REST: &str = r#\"for f in /sys/x/*; do cat \"$f\"; done\"#;\nfn go() { Command::new(\"sh\").args([\"-c\", FIRST]).status(); Command::new(\"sh\").args([\"-c\", REST]).status(); }\nconst SAID: &str = \"for the reader; while it lasts\";\n";
        let r = reading_of("procedures/steps/src/modem_reads.rs", rs)
            .expect("a .rs handing strings to sh");
        assert!(
            r.markers.contains(&"until") && r.markers.contains(&"for"),
            "{:?}",
            r.markers
        );
        // a string not handed to the shell (SAID) is not read: only `until` and `for` from FIRST and REST
        assert!(!r.markers.contains(&"while"), "{:?}", r.markers);
        // a literal plainly a script is read wherever it goes - walleye's consts go to the phone's shell over a pty
        let pty = "const SECOND: &str = \"echo ---wait; while [ $(cut -d. -f1 UPTIME) -lt AT ]; do sleep 1; done\";\n";
        assert_eq!(
            reading_of("modem_reads.rs", pty).expect("read").markers,
            vec!["while"]
        );
        let phone = format!("// shell-logic: phone-side\n{pty}");
        assert!(reading_of("modem_reads.rs", &phone).is_some_and(|r| r.phone_side));
        // Rust with no script in it, or scripts only in its tests, is not read
        assert!(reading_of("src/x.rs", "const T: &str = \"for the reader\";\n").is_none());
        assert!(reading_of(
            "src/y.rs",
            "#[cfg(test)]\nconst T: &str = \"for x in y; do z; done\";\n"
        )
        .is_none());
        // the review's cases (2026-12-24): a lone quote before a script, a script with \n escapes, /bin/sh with
        // .arg("-c"), a const after a test module, a test file by path, a grep for the word
        let quoted =
            "const Q: char = '\"';\n// a 6\" pipe\nconst X: &str = \"for x in y; do z; done\";\n";
        assert_eq!(
            reading_of("src/q.rs", quoted).expect("read").markers,
            vec!["for"]
        );
        let newlines =
            "fn f() { Command::new(\"sh\").args([\"-c\", \"set -e\\nwhile a\\ndo b\\ndone\"]); }\n";
        assert_eq!(
            reading_of("src/n.rs", newlines).expect("read").markers,
            vec!["while"]
        );
        let bin_sh = "fn f() { Command::new(\"/bin/sh\").arg(\"-c\").arg(\"jq .a f\"); }\n";
        assert_eq!(
            reading_of("src/b.rs", bin_sh).expect("read").markers,
            vec!["jq"]
        );
        let after = "#[cfg(test)]\nmod tests {}\nconst LATE: &str = \"until a; do b; done\";\n";
        assert_eq!(
            reading_of("src/a.rs", after).expect("read").markers,
            vec!["until"]
        );
        assert!(reading_of(
            "tools/x/tests/ufs_check.rs",
            "const T: &str = \"for x in y; do z; done\";\n"
        )
        .is_none());
        assert!(reading_of(
            "src/g.rs",
            "fn f() { Command::new(\"sh\").args([\"-c\", \"grep -c for f\"]); }\n"
        )
        .is_none());
        let awk = reading_of(
            "build/initramfs-modem/log-timed.awk",
            "{ print strftime(), $0 }\n",
        )
        .expect("awk");
        assert!(awk.has_logic(), "an awk program is logic");
        let txt =
            reading_of("pack-charger.sh.txt", "while read l; do echo $l; done\n").expect(".sh.txt");
        assert_eq!(txt.markers, vec!["while"]);
        assert!(reading_of("notes.txt", "for x in y; do z; done\n").is_none());
        assert!(reading_of("a.sh", "echo hi\n").is_some_and(|r| !r.has_logic()));
    }

    #[test]
    fn a_word_inside_another_is_not_a_marker() {
        assert!(!read("used=1\nforward=2\nsedate x\n").has_logic());
    }

    #[test]
    fn phone_side_is_counted_apart() {
        let r =
            read("#!/bin/sh\n# shell-logic: phone-side\nfor f in /sys/x/*; do cat \"$f\"; done\n");
        assert!(r.has_logic() && r.phone_side);
        let all = vec![
            ("a.sh".to_string(), r),
            ("b.sh".to_string(), read("echo hi\n")),
        ];
        assert_eq!(summary(&all), (2, 1, 1));
    }
}
