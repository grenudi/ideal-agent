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
