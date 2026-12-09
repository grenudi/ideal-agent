//! The ideas of this base pinned in its code (decision 2026-12-08-the-idea-pinned-in-the-code). An idea row -
//! a decision, a practice, a moment - is pinned by its id and a stamp: the first 16 hex digits of SHA-256 over
//! its id and the fields that carry the idea, never bookkeeping. `src/ideas.rs` holds every row's stamp, written
//! by `ideal-agent ideas --write`; code cites an idea by `realises!(ideas::X, "STAMP")` beside the item, which
//! fails to compile once the idea moved. `ideal-agent ideas --check` also reads the text citations - decision
//! ids and practice numbers in code, cards, skills, hooks and scripts - and refuses a superseded, retired or
//! unknown one.
use anyhow::{bail, Context, Result};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// One idea row as the code sees it: its id, its table and its stamp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Idea {
    pub id: &'static str,
    pub table: &'static str,
    pub stamp: &'static str,
}

/// Whether two stamps are the same, at compile time.
pub const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// `realises!(ideas::X, "STAMP")` beside the item that realises the idea: the build fails once the idea's stamp
/// is no longer the one pinned, an unknown idea does not resolve, and a superseded one is deprecated.
#[macro_export]
macro_rules! realises {
    ($idea:path, $stamp:literal) => {
        const _: () = assert!(
            $crate::idea::same($idea.stamp, $stamp),
            concat!(
                "the idea ",
                stringify!($idea),
                " moved since it was pinned at ",
                $stamp,
                ": `ideal-agent ideas --check` names it, `ideal-agent ideas --diff ID` shows what changed"
            )
        );
    };
}

/// A table whose rows are ideas: where its rows are, the prefix of their consts and the fields stamped.
struct Table {
    name: &'static str,
    prefix: &'static str,
    fields: &'static [&'static str],
}

/// The tables of ideas, in the order src/ideas.rs holds them. Only the fields that carry the idea are stamped:
/// a decision's tracked_by, a practice's shown_in, a moment's once and why are bookkeeping or reason, never the
/// idea itself, so recording progress moves no pin.
const TABLES: &[Table] = &[
    Table {
        name: "decisions",
        prefix: "D_",
        fields: &["brief", "decision", "why", "rejected", "scope"],
    },
    Table {
        name: "practices",
        prefix: "P_",
        fields: &["practice", "why"],
    },
    Table {
        name: "moments",
        prefix: "M_",
        fields: &[
            "event", "tools", "command", "path", "built_in", "says", "practice",
        ],
    },
];

/// Decisions cited here that are held in another base, each with its home: the one place an id that is not
/// this base's may be cited from. A new one is added here, by hand, naming its base.
pub const ELSEWHERE: &[(&str, &str)] = &[
    (
        "2026-11-18-decisions-are-superseded-not-edited",
        "grenudi/ideal-knowledge-base",
    ),
    ("2026-11-18-workarounds-read-as-one", "linux-phone-oco/docs"),
    (
        "2026-11-23-structure-checks-refuse-wrong-homes",
        "linux-phone-oco/docs",
    ),
    (
        "2026-11-23-structure-lab-machine-homes",
        "linux-phone-oco/docs",
    ),
    (
        "2026-11-29-established-python-tools-b4-patatt",
        "linux-phone-oco/docs",
    ),
    (
        "2026-12-02-every-thing-answers-the-same-questions",
        "grenudi/one-research",
    ),
    (
        "2026-12-03-an-answer-comes-from-the-thing-or-its-one-origin",
        "grenudi/one-research",
    ),
    (
        "2026-12-09-land-merges-locally-github-a-mirror",
        "grenudi/one-research",
    ),
    (
        "2026-12-09-land-and-its-check-are-one-rust-program",
        "grenudi/one-research",
    ),
];

/// The generated module, relative to the root.
pub const MODULE: &str = "src/ideas.rs";

/// This module, relative to the root: its text citations are examples, not read.
const SELF: &str = "src/idea.rs";

/// Where citations are read: the code and the adapter's files. tests/ is left out - its fixtures name ideas
/// that are not.
const CITING: &[&str] = &[
    "src",
    "agents",
    "skills",
    "hooks",
    "scripts",
    ".claude-plugin",
];

/// One idea row read from the base.
#[derive(Clone, Debug)]
pub struct Row {
    pub table: &'static str,
    pub id: String,
    pub konst: String,
    pub stamp: String,
    pub doc: String,
    /// Why code should no longer cite it: superseded by, or retired.
    pub gone: Option<String>,
    pub value: Value,
}

/// Every idea row of the base at ROOT, table by table in file order.
pub fn rows(root: &Path) -> Result<Vec<Row>> {
    let mut all = Vec::new();
    for table in TABLES {
        let lines = read_table(root, table.name)?;
        let superseded_by = linked_by(&lines, "supersedes");
        let amended_by = linked_by(&lines, "amends");
        for value in lines {
            let id = value["id"].as_str().context("an idea row without an id")?;
            let gone = match superseded_by.get(id) {
                Some(new) => Some(format!("superseded by {}", new.join(", "))),
                None => (!value["retired"].is_null()).then(|| "retired".to_string()),
            };
            // an amended idea stays in force: the amendment is said in its doc, where the IDE shows it
            let mut doc = doc_of(table.name, &value);
            if let Some(new) = amended_by.get(id) {
                let _ = write!(doc, "\nAmended in part by {}.", new.join(", "));
            }
            all.push(Row {
                table: table.name,
                id: id.to_string(),
                konst: const_name(table.prefix, id),
                stamp: stamp_of(table, &value),
                doc,
                gone,
                value,
            });
        }
    }
    Ok(all)
}

/// Each row's id under the ids that row names in FIELD: what supersedes or amends each.
fn linked_by(lines: &[Value], field: &str) -> BTreeMap<String, Vec<String>> {
    let mut by: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for v in lines {
        if let (Some(old), Some(new)) = (v[field].as_str(), v["id"].as_str()) {
            by.entry(old.to_string()).or_default().push(new.to_string());
        }
    }
    by
}

/// The rows of one table: one JSON object per line. A base has decisions - a root without them is no base, and
/// nothing is written or passed there; a base without practices or moments has none of them.
fn read_table(root: &Path, name: &str) -> Result<Vec<Value>> {
    let path = root.join("data").join(format!("{name}.json"));
    if !path.exists() && name != "decisions" {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(&path)
        .with_context(|| format!("{}: is the root a knowledge base?", path.display()))?;
    parse_table(&text).with_context(|| path.display().to_string())
}

fn parse_table(text: &str) -> Result<Vec<Value>> {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| Ok(serde_json::from_str(l)?))
        .collect()
}

/// The stamp: SHA-256 over the id and each stamped field as `name=JSON`, one per line; its first 16 hex digits.
fn stamp_of(table: &Table, row: &Value) -> String {
    let mut text = format!("{}\n", row["id"].as_str().unwrap_or(""));
    for field in table.fields {
        let _ = writeln!(text, "{field}={}", row.get(*field).unwrap_or(&Value::Null));
    }
    Sha256::digest(text.as_bytes())
        .iter()
        .take(8)
        .fold(String::new(), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
}

/// A const's name: the table's prefix and the id in capitals, dashes as underscores.
fn const_name(prefix: &str, id: &str) -> String {
    format!("{prefix}{}", id.to_uppercase().replace('-', "_"))
}

/// What the const's doc says: a decision's brief, a practice's words, a moment's saying or why.
fn doc_of(table: &str, row: &Value) -> String {
    let field = match table {
        "decisions" => "brief",
        "practices" => "practice",
        _ if row["says"].is_string() => "says",
        _ => "why",
    };
    row[field].as_str().unwrap_or("").to_string()
}

/// src/ideas.rs as the base at ROOT writes it.
pub fn generate(root: &Path) -> Result<String> {
    let mut out = String::from(
        "//! Every idea of this base with its stamp, generated by `ideal-agent ideas --write` from data/ - never\n\
         //! written by hand. Code cites one by `realises!(ideas::X, \"STAMP\")` beside the item that realises it\n\
         //! (decision 2026-12-08-the-idea-pinned-in-the-code).\n\
         use crate::idea::Idea;\n",
    );
    for row in rows(root)? {
        out.push('\n');
        for line in row.doc.lines().filter(|l| !l.trim().is_empty()) {
            let _ = writeln!(out, "/// {}", line.trim());
        }
        if let Some(gone) = &row.gone {
            let _ = writeln!(out, "#[deprecated(note = {gone:?})]");
        }
        let _ = writeln!(
            out,
            "pub const {}: Idea = Idea {{\n    id: {:?},\n    table: {:?},\n    stamp: {:?},\n}};",
            row.konst, row.id, row.table, row.stamp
        );
    }
    Ok(out)
}

/// Write src/ideas.rs from the base.
pub fn write(root: &Path) -> Result<()> {
    std::fs::write(root.join(MODULE), generate(root)?)?;
    Ok(())
}

/// Each row's id and stamp, one per line.
pub fn stamps(root: &Path) -> Result<String> {
    Ok(rows(root)?
        .iter()
        .map(|r| format!("{} {}\n", r.id, r.stamp))
        .collect())
}

/// One `realises!` line in the code.
#[derive(Clone, Debug)]
pub struct Pin {
    pub place: String,
    pub konst: String,
    pub stamp: String,
}

/// What a text citation names: a decision id or a practice number.
#[derive(Clone, Debug)]
enum Cited {
    Decision(String),
    Practice(u32),
}

/// One text citation with the place it is written, and whether that line is a comment of Rust code.
struct Citation {
    place: String,
    file: PathBuf,
    in_comment: bool,
    cited: Cited,
}

/// Every file citations are read from, sorted, relative to the root; the generated module left out.
fn citing_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for dir in CITING {
        walk(root, &root.join(dir), &mut files);
    }
    files.retain(|f| f != Path::new(MODULE));
    files.sort();
    files
}

/// The files under AT, links not followed (a folder the base has not is none).
fn walk(root: &Path, at: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(at) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        match entry.file_type() {
            Ok(t) if t.is_dir() => walk(root, &path, files),
            Ok(t) if t.is_file() => {
                if let Ok(rel) = path.strip_prefix(root) {
                    files.push(rel.to_path_buf());
                }
            }
            _ => {}
        }
    }
}

/// A file read for citations: its text, bytes that are not UTF-8 replaced; one that cannot be read stops the run.
fn read(root: &Path, file: &Path) -> Result<String> {
    let bytes = std::fs::read(root.join(file)).with_context(|| file.display().to_string())?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// The pins written in the code at ROOT.
pub fn pins(root: &Path) -> Result<Vec<Pin>> {
    let mut found = Vec::new();
    for file in citing_files(root).iter().filter(|f| is_rust(f)) {
        let text = read(root, file)?;
        let lines: Vec<&str> = text.lines().collect();
        for (n, line) in lines.iter().enumerate() {
            if !line.contains("realises!(") {
                continue;
            }
            // a call rustfmt broke over lines is read with the lines up to its closing parenthesis
            let mut call = line.to_string();
            for next in lines.iter().skip(n + 1).take(4) {
                if call.contains(')') {
                    break;
                }
                call.push_str(next.trim());
            }
            if let Some((konst, stamp)) = pin_in(&call) {
                found.push(Pin {
                    place: format!("{}:{}", file.display(), n + 1),
                    konst,
                    stamp,
                });
            }
        }
    }
    Ok(found)
}

fn is_rust(file: &Path) -> bool {
    file.extension().is_some_and(|e| e == "rs")
}

/// The const and stamp of a `realises!(PATH::X, "STAMP")` line: the macro called at the line's start (its own
/// path before it), never one named in a comment or a string.
fn pin_in(line: &str) -> Option<(String, String)> {
    let line = line.trim_start();
    let at = line.find("realises!(")?;
    if !line[..at]
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == ':')
    {
        return None;
    }
    let rest = &line[at + "realises!(".len()..];
    let (path, rest) = rest.split_once(',')?;
    let konst = path.trim().rsplit("::").next()?.to_string();
    let stamp = rest
        .trim()
        .strip_prefix('"')?
        .split('"')
        .next()?
        .to_string();
    (!konst.is_empty()).then_some((konst, stamp))
}

/// The decision ids cited on a line: a date, a dash and a slug of small letters, digits and dashes (an
/// underscore read too, so a misspelt id is named whole). One inside a path or a word - after `/`, `.`, `_`, a
/// letter or a digit - is a file's name, not a citation.
fn decision_ids(line: &str) -> Vec<String> {
    let b = line.as_bytes();
    let mut ids = Vec::new();
    let mut i = 0;
    while i + 11 < b.len() {
        let boundary = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b"-/._".contains(&b[i - 1]));
        let date = (0..10).all(|k| match k {
            4 | 7 => b[i + k] == b'-',
            _ => b[i + k].is_ascii_digit(),
        });
        if boundary && date && b[i + 10] == b'-' && b[i + 11].is_ascii_lowercase() {
            let mut j = i + 11;
            while j < b.len()
                && (b[j].is_ascii_lowercase() || b[j].is_ascii_digit() || b"-_".contains(&b[j]))
            {
                j += 1;
            }
            ids.push(line[i..j].trim_end_matches('-').to_string());
            i = j;
        } else {
            i += 1;
        }
    }
    ids
}

/// The practice numbers cited on a line: "practice N", "practices N, M and K", "practices N-M", and a role
/// card's list "Practices: 01 07 08".
fn practice_numbers(line: &str) -> Vec<u32> {
    if let Some(list) = line.trim_start().strip_prefix("Practices:") {
        return list
            .split_whitespace()
            .map_while(|n| n.parse().ok())
            .collect();
    }
    let lower = line.to_lowercase();
    let mut numbers = Vec::new();
    let mut from = 0;
    while let Some(at) = lower[from..].find("practice") {
        let start = from + at;
        from = start + "practice".len();
        if start > 0 && lower.as_bytes()[start - 1].is_ascii_alphanumeric() {
            continue;
        }
        let rest = lower[from..].strip_prefix('s').unwrap_or(&lower[from..]);
        let Some(rest) = rest.strip_prefix(' ') else {
            continue;
        };
        numbers.extend(number_list(rest));
    }
    numbers
}

/// A list of numbers at the start of the text: "21", "21, 26 and 27", "47-49".
fn number_list(text: &str) -> Vec<u32> {
    let mut numbers = Vec::new();
    let mut rest = text;
    let mut range_from: Option<u32> = None;
    loop {
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        let Ok(n) = digits.parse::<u32>() else {
            break;
        };
        rest = &rest[digits.len()..];
        match range_from.take() {
            Some(a) if a < n => numbers.extend(a + 1..=n),
            _ => numbers.push(n),
        }
        if let Some(r) = rest.strip_prefix('-') {
            range_from = Some(n);
            rest = r;
        } else if let Some(r) = [", and ", ", ", " and "]
            .iter()
            .find_map(|sep| rest.strip_prefix(sep))
        {
            rest = r;
        } else {
            break;
        }
    }
    numbers
}

/// Every text citation in the files read, with its place and whether the line is a comment of code.
fn citations(root: &Path) -> Result<Vec<Citation>> {
    let mut found = Vec::new();
    // this module names ideas only as examples and as ELSEWHERE; its own pins are read by pins()
    for file in citing_files(root)
        .into_iter()
        .filter(|f| f != Path::new(SELF))
    {
        let text = read(root, &file)?;
        for (n, line) in text.lines().enumerate() {
            let place = format!("{}:{}", file.display(), n + 1);
            let in_comment = is_rust(&file) && line.trim_start().starts_with("//");
            let cited = decision_ids(line)
                .into_iter()
                .map(Cited::Decision)
                .chain(practice_numbers(line).into_iter().map(Cited::Practice));
            for cited in cited {
                found.push(Citation {
                    place: place.clone(),
                    file: file.clone(),
                    in_comment,
                    cited,
                });
            }
        }
    }
    Ok(found)
}

/// Ids of the base's other dated rows - a session log's, a research's - which code may name without pinning.
fn other_dated_ids(root: &Path) -> Result<Vec<String>> {
    let mut ids = Vec::new();
    for table in ["session_log", "research"] {
        for v in read_table(root, table)? {
            if let Some(id) = v["id"].as_str() {
                ids.push(id.to_string());
            }
        }
    }
    Ok(ids)
}

/// What `ideal-agent ideas --check` finds wrong at ROOT, one line each; none when all holds.
pub fn check(root: &Path) -> Result<Vec<String>> {
    let rows = rows(root)?;
    let by_const: BTreeMap<&str, &Row> = rows.iter().map(|r| (r.konst.as_str(), r)).collect();
    let by_id: BTreeMap<&str, &Row> = rows
        .iter()
        .filter(|r| r.table == "decisions")
        .map(|r| (r.id.as_str(), r))
        .collect();
    let practice = |n: u32| {
        rows.iter()
            .find(|r| r.table == "practices" && r.id.starts_with(&format!("{n:02}-")))
    };
    let mut problems = Vec::new();

    let fresh = generate(root)?;
    if std::fs::read_to_string(root.join(MODULE)).ok().as_deref() != Some(fresh.as_str()) {
        problems.push(format!(
            "{MODULE} is not what the base writes: run `ideal-agent ideas --write` and commit it with the change to data/"
        ));
    }

    let pins = pins(root)?;
    for pin in &pins {
        match by_const.get(pin.konst.as_str()) {
            None => problems.push(format!(
                "{}: realises! names {}, which is no idea of this base",
                pin.place, pin.konst
            )),
            Some(row) if row.stamp != pin.stamp => problems.push(format!(
                "{}: the idea {} moved since it was pinned: pinned {}, now {}; read what changed with \
                 `ideal-agent ideas --diff {}`, change the code if it must, then pin the new stamp",
                pin.place, row.id, pin.stamp, row.stamp, row.id
            )),
            Some(row) => {
                if let Some(gone) = &row.gone {
                    problems.push(format!("{}: realises {}, {gone}", pin.place, row.id));
                }
            }
        }
    }

    let pinned_in = |file: &Path, konst: &str| {
        pins.iter()
            .any(|p| p.konst == konst && p.place.starts_with(&format!("{}:", file.display())))
    };
    let other_ids = other_dated_ids(root)?;
    for Citation {
        place,
        file,
        in_comment,
        cited,
    } in citations(root)?
    {
        match cited {
            Cited::Decision(id) => match by_id.get(id.as_str()) {
                Some(row) => {
                    if let Some(gone) = &row.gone {
                        problems.push(format!("{place}: cites decision {id}, {gone}"));
                    } else if is_rust(&file) && !pinned_in(&file, &row.konst) {
                        problems.push(format!(
                            "{place}: cites decision {id} with no pin in this file: add \
                             `realises!(ideas::{}, \"{}\");` beside the item that realises it",
                            row.konst, row.stamp
                        ));
                    }
                }
                None if ELSEWHERE.iter().any(|(e, _)| *e == id) || other_ids.contains(&id) => {}
                None => problems.push(format!(
                    "{place}: cites decision {id}, which is in no table of this base nor named in idea::ELSEWHERE"
                )),
            },
            Cited::Practice(n) => match practice(n) {
                None => problems.push(format!("{place}: cites practice {n}, which there is not")),
                Some(row) => {
                    if let Some(gone) = &row.gone {
                        problems.push(format!("{place}: cites practice {n} ({}), {gone}", row.id));
                    } else if in_comment && !pinned_in(&file, &row.konst) {
                        problems.push(format!(
                            "{place}: cites practice {n} with no pin in this file: add \
                             `realises!(ideas::{}, \"{}\");` beside the item that realises it",
                            row.konst, row.stamp
                        ));
                    }
                }
            },
        }
    }
    Ok(problems)
}

/// Every idea's realisations: the `realises!` lines that pin it, idea by idea.
pub fn realised(root: &Path) -> Result<String> {
    let pins = pins(root)?;
    let mut out = String::new();
    for row in rows(root)? {
        let places: Vec<&str> = pins
            .iter()
            .filter(|p| p.konst == row.konst)
            .map(|p| p.place.as_str())
            .collect();
        if !places.is_empty() {
            let _ = writeln!(out, "{} {}", row.id, places.join(" "));
        }
    }
    Ok(out)
}

/// The idea ID as it was when pinned (found in git history by its stamp) beside the idea as it is, field by
/// field.
pub fn diff(root: &Path, id: &str) -> Result<String> {
    let rows = rows(root)?;
    let Some(now) = rows.iter().find(|r| r.id == id) else {
        bail!("no idea {id} in this base");
    };
    let table = TABLES.iter().find(|t| t.name == now.table).unwrap();
    let pinned: Vec<String> = pins(root)?
        .into_iter()
        .filter(|p| p.konst == now.konst)
        .map(|p| p.stamp)
        .collect();
    let mut out = format!("{id} ({}), now {}\n", now.table, now.stamp);
    if pinned.is_empty() {
        let _ = writeln!(out, "pinned nowhere in the code");
    }
    for stamp in pinned.iter().filter(|s| **s != now.stamp) {
        let Some((commit, then)) = as_pinned(root, table, id, stamp)? else {
            let _ = writeln!(
                out,
                "\npinned {stamp}: no version of the row in git history has it"
            );
            continue;
        };
        let _ = writeln!(out, "\npinned {stamp}, as at commit {commit}:");
        for field in table.fields {
            let (a, b) = (&then[*field], &now.value[*field]);
            if a != b {
                let _ = writeln!(out, "  {field}\n  - {}\n  + {}", text(a), text(b));
            }
        }
    }
    Ok(out)
}

fn text(v: &Value) -> String {
    v.as_str().map_or_else(|| v.to_string(), str::to_string)
}

/// The newest version of the row in git history whose stamp is STAMP, with its commit.
fn as_pinned(root: &Path, table: &Table, id: &str, stamp: &str) -> Result<Option<(String, Value)>> {
    let file = format!("data/{}.json", table.name);
    let log = git(root, &["log", "--format=%h", "--", &file])?;
    for commit in log.lines() {
        let Ok(text) = git(root, &["show", &format!("{commit}:{file}")]) else {
            continue;
        };
        let Ok(lines) = parse_table(&text) else {
            continue;
        };
        if let Some(row) = lines.into_iter().find(|v| v["id"] == id) {
            if stamp_of(table, &row) == stamp {
                return Ok(Some((commit.to_string(), row)));
            }
        }
    }
    Ok(None)
}

fn git(root: &Path, args: &[&str]) -> Result<String> {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()?;
    if !out.status.success() {
        bail!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr)
        );
    }
    Ok(String::from_utf8(out.stdout)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_cites_decisions_by_id() {
        assert_eq!(
            decision_ids("(decision 2026-12-01-old-way, after 2026-11-18-x2-y)."),
            ["2026-12-01-old-way", "2026-11-18-x2-y"]
        );
        // a folder of a date, a file named by date and a turn's moment are no decisions
        assert!(decision_ids(
            "research/x/2026-12-08/README.md docs/2026-12-09-a-thing.md 2026-12-08-183739"
        )
        .is_empty());
        // a misspelt id is named whole
        assert_eq!(decision_ids("2026-12-01-old_way"), ["2026-12-01-old_way"]);
    }

    #[test]
    fn a_cards_practices_line_is_read() {
        assert_eq!(practice_numbers("Practices: 01 07 40"), [1, 7, 40]);
    }

    #[test]
    fn a_line_cites_practices_by_number() {
        assert_eq!(practice_numbers("practice 21: no Python"), [21]);
        assert_eq!(practice_numbers("Practices 26, 27 and 32"), [26, 27, 32]);
        assert_eq!(practice_numbers("practices 47-49 apply"), [47, 48, 49]);
        assert!(practice_numbers("the practices at start").is_empty());
    }

    #[test]
    fn a_pin_is_read_off_its_line() {
        assert_eq!(
            pin_in("crate::realises!(crate::ideas::D_X, \"0123456789abcdef\");"),
            Some(("D_X".to_string(), "0123456789abcdef".to_string()))
        );
    }
}
