//! A data file names the schema generated from its types, and keeps to it (the software-engineering canon's
//! practice schema-from-the-types; decision 2026-12-08-a-data-file-names-its-generated-schema). `ideal-agent
//! schemas` reads each data file of our own formats - TOML, JSON, YAML, EDN - for the schema its first lines name
//! (TOML `#:schema URL`, JSON a `$schema` key, YAML `# yaml-language-server: $schema=URL`, EDN `;; #:schema URL`),
//! reads that schema and checks the file against it. A URL into this repository (raw GitHub at any ref) is read
//! from the working tree, offline, against this commit's types; one into another repository from its clone under
//! ~/Projects at that ref, then the network (never from land's own check, which says it did not check). Files a tool
//! owns (Cargo.toml, a dot-folder's) and a tad base's data rows (tables.toml is their schema) are not asked.
//! With a ref, only the files changed since it are asked, and a file that names no schema is refused only when
//! the change adds it: debts only shrink.

use crate::producers::{self, Producer};
use anyhow::{anyhow, bail, Context, Result};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

crate::realises!(
    crate::ideas::D_2026_12_08_A_DATA_FILE_NAMES_ITS_GENERATED_SCHEMA,
    "db4245059bee5e0c"
);
crate::realises!(
    crate::ideas::D_2026_12_08_SOFTWARE_PRACTICES_STATED_IN_THE_CANON,
    "8b8f9ecbdc949fc9"
);

/// The practice's id in the software-engineering canon, where it is stated once.
pub const PRACTICE: &str = "schema-from-the-types";

/// A data format whose files name their schema.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Toml,
    Json,
    Yaml,
    Edn,
}

impl Format {
    /// The format of a file, by its extension.
    pub fn of(path: &str) -> Option<Format> {
        let ext = path.rsplit_once('.')?.1;
        match ext {
            "toml" => Some(Format::Toml),
            "json" => Some(Format::Json),
            "yaml" | "yml" => Some(Format::Yaml),
            "edn" => Some(Format::Edn),
            _ => None,
        }
    }

    /// The line that names a schema in this format.
    pub fn schema_line(self) -> &'static str {
        match self {
            Format::Toml => "#:schema URL",
            Format::Json => "\"$schema\": \"URL\" (its first key)",
            Format::Yaml => "# yaml-language-server: $schema=URL",
            Format::Edn => ";; #:schema URL",
        }
    }
}

/// Where a schema may be read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// The working tree, a clone under ~/Projects, then the network.
    Network,
    /// The working tree and the clones only: a schema only the network has is said not checked (land's own check
    /// before its push).
    Offline,
}

/// What is wrong with one data file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// It names no schema.
    NoSchema(Format),
    /// It names one, and is off it, or it or its schema cannot be read.
    Off(String),
    /// Its schema is only on the network, and the check was offline: said, never refused.
    NotChecked(String),
}

impl Problem {
    fn says(&self) -> String {
        match self {
            Problem::NoSchema(format) => format!(
                "names no schema: its first line is to name the one generated from the types that write it - `{}`, \
                 the URL raw GitHub at the producer's tag (the canon's practice {PRACTICE})",
                format.schema_line()
            ),
            Problem::Off(why) | Problem::NotChecked(why) => why.clone(),
        }
    }
}

/// What the check says of one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub file: String,
    pub problem: Problem,
    /// Whether it fails the check: false for a debt the change did not make (a file it changed but did not add,
    /// naming no schema) and for a schema not checked offline.
    pub refused: bool,
    /// Who produces it, where that is recorded: whom a refusal is escalated to.
    pub producer: Option<Producer>,
}

/// A data file a change touches.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Asked {
    file: String,
    added: bool,
}

/// Every finding in the repository at `repo`: all tracked data files, or with `changed_from` those changed
/// since that ref (its merge base with HEAD, working tree and untracked files included), each with its producer
/// among those `known`. The count asked comes first.
pub fn check(
    repo: &Path,
    changed_from: Option<&str>,
    reach: Reach,
    known: &[Producer],
) -> Result<(usize, Vec<Finding>)> {
    let files = asked(repo, changed_from)?;
    judged(repo, files, changed_from.is_none(), reach, known)
}

/// The findings of a landing: only what the branch commits since `base` (their merge base to HEAD) - never a file
/// only in the tree, as a report a check left (backlog land-schema-untracked).
pub fn check_branch(
    repo: &Path,
    base: &str,
    reach: Reach,
    known: &[Producer],
) -> Result<(usize, Vec<Finding>)> {
    let from = git(repo, &["merge-base", base, "HEAD"])?;
    let diff = git(
        repo,
        &[
            "diff",
            "--name-status",
            "-z",
            "--diff-filter=ACMR",
            from.trim(),
            "HEAD",
        ],
    )?;
    let listed = changes(&diff)?;
    // the files are read from the tree: one the tree holds otherwise than the branch commits (fixed but not
    // committed, deleted, edited) would be judged by text the landing does not push - so it is not judged at all
    let dirty = git(repo, &["diff", "--name-only", "-z", "HEAD"])?;
    let dirty: Vec<&str> = dirty.split('\0').filter(|f| !f.is_empty()).collect();
    if let Some(a) = listed
        .iter()
        .find(|a| Format::of(&a.file).is_some() && dirty.contains(&a.file.as_str()))
    {
        anyhow::bail!(
            "{} differs in the working tree from what the branch commits - commit it, or restore it (git restore {}), and land again",
            a.file,
            a.file
        );
    }
    let files = data_files(repo, listed);
    judged(repo, files, false, reach, known)
}

/// The findings of the files asked; `every_file`: all tracked files were asked, so an old file naming no schema is
/// refused too.
fn judged(
    repo: &Path,
    files: Vec<Asked>,
    every_file: bool,
    reach: Reach,
    known: &[Producer],
) -> Result<(usize, Vec<Finding>)> {
    let mut schemas = Schemas {
        repo,
        origin: origin_of(repo),
        reach,
        read: HashMap::new(),
    };
    // a file whose reader is named as publishing no schema is not asked
    let files: Vec<Asked> = files
        .into_iter()
        .filter(|a| !producers::of(known, &a.file).is_some_and(Producer::publishes_none))
        .collect();
    let findings = files
        .iter()
        .filter_map(|a| {
            let problem = schemas.problem(&a.file)?;
            let refused = match problem {
                Problem::NoSchema(_) => a.added || every_file,
                Problem::Off(_) => true,
                Problem::NotChecked(_) => false,
            };
            Some(Finding {
                file: a.file.clone(),
                problem,
                refused,
                producer: producers::of(known, &a.file).cloned(),
            })
        })
        .collect();
    Ok((files.len(), findings))
}

/// The data files asked.
fn asked(repo: &Path, changed_from: Option<&str>) -> Result<Vec<Asked>> {
    let listed = match changed_from {
        None => nul_separated(&git(repo, &["ls-files", "-z"])?)
            .map(|file| Asked { file, added: true })
            .collect::<Vec<_>>(),
        Some(r) => {
            let base = git(repo, &["merge-base", r, "HEAD"])?;
            let diff = git(
                repo,
                &[
                    "diff",
                    "--name-status",
                    "-z",
                    "--diff-filter=ACMR",
                    base.trim(),
                ],
            )?;
            let mut changed = changes(&diff)?;
            changed.extend(
                nul_separated(&git(
                    repo,
                    &["ls-files", "-z", "--others", "--exclude-standard"],
                )?)
                .map(|file| Asked { file, added: true }),
            );
            changed
        }
    };
    Ok(data_files(repo, listed))
}

/// The data files among those listed that are there and no tool's own.
fn data_files(repo: &Path, listed: Vec<Asked>) -> Vec<Asked> {
    listed
        .into_iter()
        .filter(|a| Format::of(&a.file).is_some() && !tool_owned(repo, &a.file))
        .filter(|a| repo.join(&a.file).is_file())
        .collect()
}

fn nul_separated(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split('\0').filter(|f| !f.is_empty()).map(String::from)
}

/// `git diff --name-status -z`, read as a stream: a status, then one path - or two for a rename or a copy
/// (R100, C75), whose new path is the one asked. A copy is a file the branch adds; a rename moves an old one.
fn changes(diff: &str) -> Result<Vec<Asked>> {
    let mut tokens = diff.split('\0').filter(|t| !t.is_empty());
    let mut out = Vec::new();
    while let Some(status) = tokens.next() {
        let two = status.starts_with('R') || status.starts_with('C');
        if two {
            tokens
                .next()
                .with_context(|| format!("git diff: {status} with no old path"))?;
        }
        let file = tokens
            .next()
            .with_context(|| format!("git diff: {status} with no path"))?;
        out.push(Asked {
            file: file.to_string(),
            added: status == "A" || status.starts_with('C'),
        });
    }
    Ok(out)
}

/// Files whose schema is not ours to give: a tool's own (Cargo.toml; SchemaStore has their schemas), anything
/// in a dot-folder or a dot-file (.github, .claude-plugin, .cargo), a schema itself, and a tad base's
/// `data/*.json` rows - JSON Lines with no place for a line, checked against tables.toml by `tad check`.
pub fn tool_owned(repo: &Path, path: &str) -> bool {
    const TOOLS: &[&str] = &[
        "Cargo.toml",
        "rust-toolchain.toml",
        "rustfmt.toml",
        "clippy.toml",
        "deny.toml",
        "release-plz.toml",
        "cliff.toml",
        "typos.toml",
        "_typos.toml",
        "taplo.toml",
        "tombi.toml",
        "Cross.toml",
        "REUSE.toml",
        "book.toml",
        "netlify.toml",
        "pyproject.toml",
        "package.json",
        "package-lock.json",
        "tsconfig.json",
        "jsconfig.json",
        "deno.json",
        "renovate.json",
        "vercel.json",
        "tauri.conf.json",
        "release-please-config.json",
        "flake.lock",
        "mkdocs.yml",
        "action.yml",
        "action.yaml",
        "Chart.yaml",
        "docker-compose.yml",
        "docker-compose.yaml",
        "compose.yml",
        "compose.yaml",
        "pnpm-lock.yaml",
        "pnpm-workspace.yaml",
        "codecov.yml",
    ];
    let name = path.rsplit('/').next().unwrap_or(path);
    let tad_row = path.ends_with(".json")
        && Path::new(path)
            .parent()
            .filter(|d| d.file_name().is_some_and(|n| n == "data"))
            .and_then(Path::parent)
            .is_some_and(|base| repo.join(base).join("tables.toml").is_file());
    TOOLS.contains(&name)
        || path.split('/').any(|part| part.starts_with('.'))
        || name.ends_with(".schema.json")
        || path == "hooks/hooks.json"
        || tad_row
}

/// The schemas a run reads, each read once.
struct Schemas<'r> {
    repo: &'r Path,
    origin: Option<String>,
    reach: Reach,
    read: HashMap<PathBuf, Result<Value, Problem>>,
}

impl Schemas<'_> {
    /// What is wrong with one file, if anything.
    fn problem(&mut self, file: &str) -> Option<Problem> {
        let format = Format::of(file)?;
        let off = |why: String| Some(Problem::Off(why));
        let text = match std::fs::read_to_string(self.repo.join(file)) {
            Ok(t) => t,
            Err(e) => return off(format!("could not be read: {e}")),
        };
        let Some(url) = named_schema(format, &text) else {
            return Some(Problem::NoSchema(format));
        };
        let schema = match self.schema(file, &url) {
            Ok(s) => s,
            Err(p) => return Some(p),
        };
        let mut data = match as_json(format, &text) {
            Ok(d) => d,
            Err(e) => return off(format!("could not be read as {format:?} data: {e:#}")),
        };
        // the key a JSON file names its schema by is no key of the data, unless the schema says it is
        let named = |perhaps| names_its_key(&schema, &schema, perhaps, &mut Vec::new());
        let mut whole = None;
        if format == Format::Json && !named(false) {
            whole = named(true).then(|| data.clone());
            if let Some(map) = data.as_object_mut() {
                map.remove("$schema");
            }
        }
        let validator = match jsonschema::validator_for(&schema) {
            Ok(v) => v,
            Err(e) => return off(format!("its schema {url} is not a schema: {e}")),
        };
        let off_it = |data: &Value| -> Vec<String> {
            validator
                .iter_errors(data)
                .map(|e| {
                    let at = e.instance_path().to_string();
                    if at.is_empty() {
                        e.to_string()
                    } else {
                        format!("{e} (at {at})")
                    }
                })
                .collect()
        };
        let mut errors = off_it(&data);
        // named by some of the shapes the schema allows: right when it is right with the key or without it
        if let (false, Some(whole)) = (errors.is_empty(), whole) {
            if off_it(&whole).is_empty() {
                errors.clear();
            }
        }
        (!errors.is_empty())
            .then(|| Problem::Off(format!("is off its schema {url}: {}", errors.join("; "))))
    }

    /// The schema a file names, read once per place in a run.
    fn schema(&mut self, file: &str, url: &str) -> Result<Value, Problem> {
        let key = PathBuf::from(if url.contains("://") {
            url.to_string()
        } else {
            let beside = Path::new(file).parent().unwrap_or(Path::new(""));
            beside.join(url).to_string_lossy().into_owned()
        });
        if let Some(known) = self.read.get(&key) {
            return known.clone();
        }
        let got = match schema_text(self.repo, file, url, self.origin.as_deref(), self.reach) {
            Ok(Some(text)) => serde_json::from_str::<Value>(&text)
                .map_err(|e| Problem::Off(format!("its schema {url} is not JSON: {e}"))),
            Ok(None) => Err(Problem::NotChecked(format!(
                "not checked: its schema {url} is only on the network, and this check reads none (run \
                 `ideal-agent schemas` to read it)"
            ))),
            Err(e) => Err(Problem::Off(format!("its schema {url} could not be read: {e:#}"))),
        };
        self.read.insert(key, got.clone());
        got
    }
}

/// The schema URL a file names, in the line its format gives it.
pub fn named_schema(format: Format, text: &str) -> Option<String> {
    let leading = |comment: &str| {
        text.lines()
            .map(str::trim)
            .take_while(|l| l.is_empty() || l.starts_with(comment))
            .map(String::from)
            .collect::<Vec<_>>()
    };
    let word = |s: &str| s.split_whitespace().next().map(String::from);
    match format {
        Format::Toml => leading("#")
            .iter()
            .find_map(|l| l.strip_prefix("#:schema").and_then(word)),
        Format::Edn => leading(";").iter().find_map(|l| {
            l.trim_start_matches(';')
                .trim()
                .strip_prefix("#:schema")
                .and_then(word)
        }),
        Format::Yaml => leading("#").iter().find_map(|l| {
            l.trim_start_matches('#')
                .trim()
                .strip_prefix("yaml-language-server:")
                .and_then(|r| r.trim().strip_prefix("$schema="))
                .and_then(word)
        }),
        Format::Json => serde_json::from_str::<Value>(text).ok()?["$schema"]
            .as_str()
            .map(String::from),
    }
}

/// Whether the schema itself has the key `$schema` among the data's own, at the top of the data: as a property or a
/// required key, there or in a part that always holds for the same place (a `$ref` into the schema, allOf) - or, with
/// `perhaps`, in one that holds for some data (anyOf, oneOf, then, else). `seen`: the references followed, so one
/// that comes back to itself ends.
fn names_its_key(root: &Value, at: &Value, perhaps: bool, seen: &mut Vec<String>) -> bool {
    let here = at["properties"].get("$schema").is_some()
        || at["required"]
            .as_array()
            .is_some_and(|keys| keys.iter().any(|k| k == "$schema"));
    if here {
        return true;
    }
    if let Some(place) = at["$ref"].as_str().and_then(|r| r.strip_prefix('#')) {
        if !seen.iter().any(|s| s == place) {
            seen.push(place.to_string());
            if let Some(part) = root.pointer(place) {
                if names_its_key(root, part, perhaps, seen) {
                    return true;
                }
            }
        }
    }
    let (lists, branches): (&[&str], &[&str]) = match perhaps {
        true => (&["allOf", "anyOf", "oneOf"], &["then", "else"]),
        false => (&["allOf"], &[]),
    };
    lists
        .iter()
        .filter_map(|k| at[*k].as_array())
        .flatten()
        .chain(branches.iter().filter_map(|k| at.get(*k)))
        .any(|part| names_its_key(root, part, perhaps, seen))
}

/// The file's data as JSON, whole. What JSON cannot hold (a TOML nan, an EDN ratio over zero) fails, never turns
/// into null.
fn as_json(format: Format, text: &str) -> Result<Value> {
    match format {
        Format::Toml => toml_json(toml::Value::Table(text.parse::<toml::Table>()?)),
        Format::Json => Ok(serde_json::from_str(text)?),
        Format::Yaml => serde_norway::from_str(text).context(
            "YAML read as JSON: one document, string keys (a file of several documents is not read)",
        ),
        Format::Edn => {
            edn_json(&clojure_reader::edn::read_string(text).map_err(|e| anyhow!("{e:?}"))?)
        }
    }
}

fn number(f: f64) -> Result<Value> {
    serde_json::Number::from_f64(f)
        .map(Value::Number)
        .with_context(|| format!("{f} is no JSON number"))
}

fn toml_json(v: toml::Value) -> Result<Value> {
    Ok(match v {
        toml::Value::String(s) => Value::String(s),
        toml::Value::Integer(i) => i.into(),
        toml::Value::Float(f) => number(f)?,
        toml::Value::Boolean(b) => b.into(),
        toml::Value::Datetime(d) => Value::String(d.to_string()),
        toml::Value::Array(a) => Value::Array(a.into_iter().map(toml_json).collect::<Result<_>>()?),
        toml::Value::Table(t) => Value::Object(
            t.into_iter()
                .map(|(k, v)| Ok((k, toml_json(v)?)))
                .collect::<Result<_>>()?,
        ),
    })
}

/// EDN read as JSON: a keyword `:name` is the key or string `name`, a set and a list are arrays, a tagged value
/// its value; what has no JSON form fails.
fn edn_json(e: &clojure_reader::edn::Edn) -> Result<Value> {
    use clojure_reader::edn::Edn;
    let key = |k: &Edn| -> Result<String> {
        Ok(match edn_json(k)? {
            Value::String(s) => s,
            other => other.to_string(),
        })
    };
    let all = |items: &mut dyn Iterator<Item = &Edn>| -> Result<Value> {
        Ok(Value::Array(items.map(edn_json).collect::<Result<_>>()?))
    };
    Ok(match e {
        Edn::Vector(v) | Edn::List(v) => all(&mut v.iter())?,
        Edn::Set(s) => all(&mut s.iter())?,
        Edn::Map(m) => Value::Object(
            m.iter()
                .map(|(k, v)| Ok((key(k)?, edn_json(v)?)))
                .collect::<Result<_>>()?,
        ),
        Edn::Key(k) | Edn::Symbol(k) | Edn::Str(k) => {
            Value::String(k.trim_start_matches(':').to_string())
        }
        Edn::Int(i) => (*i).into(),
        Edn::Double(d) => number(d.into_inner())?,
        Edn::Tagged(_, v) => edn_json(v)?,
        Edn::Rational((n, d)) if *d != 0 => number(*n as f64 / *d as f64)?,
        Edn::Char(c) => Value::String(c.to_string()),
        Edn::Bool(b) => (*b).into(),
        Edn::Nil => Value::Null,
        other => bail!("{other:?} has no JSON form"),
    })
}

/// The schema's text: a URL into this repository from the working tree; raw GitHub into another from its clone
/// under ~/Projects at that ref, else the network (None when offline); a path from beside the file.
fn schema_text(
    repo: &Path,
    file: &str,
    url: &str,
    origin: Option<&str>,
    reach: Reach,
) -> Result<Option<String>> {
    let network = |url: &str| match reach {
        Reach::Network => fetch(url).map(Some),
        Reach::Offline => Ok(None),
    };
    if let Some(rest) = url.strip_prefix("https://raw.githubusercontent.com/") {
        let parts: Vec<&str> = rest.splitn(4, '/').collect();
        let [owner, name, git_ref, path] = parts[..] else {
            bail!("not a raw GitHub file URL (OWNER/REPO/REF/PATH)");
        };
        let full = format!("{owner}/{name}");
        if origin.is_some_and(|o| o.eq_ignore_ascii_case(&full)) {
            return read(&repo.join(path)).map(Some);
        }
        if let Some(clone) = std::env::var_os("HOME")
            .map(|h| PathBuf::from(h).join("Projects").join(owner).join(name))
            .filter(|c| c.is_dir())
        {
            if let Ok(text) = git(&clone, &["show", &format!("{git_ref}:{path}")]) {
                return Ok(Some(text));
            }
        }
        return network(url);
    }
    if url.starts_with("http://") || url.starts_with("https://") {
        return network(url);
    }
    let path = url.strip_prefix("file://").unwrap_or(url);
    let beside = Path::new(file).parent().unwrap_or(Path::new(""));
    read(&repo.join(beside).join(path)).map(Some)
}

fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).with_context(|| format!("{} is not there", path.display()))
}

fn fetch(url: &str) -> Result<String> {
    let out = Command::new("curl")
        .args(["-fsSL", "--max-time", "20", url])
        .output()
        .context("curl could not be run")?;
    if !out.status.success() {
        bail!("{}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// OWNER/REPO of the repository's origin on GitHub.
fn origin_of(repo: &Path) -> Option<String> {
    let url = git(repo, &["remote", "get-url", "origin"]).ok()?;
    let rest = url
        .trim()
        .split_once("github.com")?
        .1
        .trim_start_matches([':', '/']);
    Some(
        rest.trim_end_matches('/')
            .trim_end_matches(".git")
            .to_string(),
    )
}

fn git(dir: &Path, args: &[&str]) -> Result<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .context("git could not be run")?;
    if !out.status.success() {
        bail!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The check's words: each finding, then the count and where the practice is stated.
pub fn report(asked: usize, findings: &[Finding]) -> String {
    let mut out = String::new();
    for f in findings {
        let mark = match (&f.problem, f.refused) {
            (Problem::NoSchema(_), false) => " (a debt this change did not make: not refused)",
            _ => "",
        };
        out.push_str(&format!("{}: {}{mark}\n", f.file, f.problem.says()));
        if f.refused {
            out.push_str(&format!(
                "  {}\n",
                producers::escalate(f.producer.as_ref(), &f.file)
            ));
        }
    }
    let refused = findings.iter().filter(|f| f.refused).count();
    out.push_str(&format!(
        "schemas: {asked} data file(s) asked, {refused} refused - the software-engineering canon's practice \
         {PRACTICE} (decision 2026-12-08-a-data-file-names-its-generated-schema); the producer's test and line \
         are in the skill write-code-by-the-canon\n"
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_format_names_its_schema_in_its_own_line() {
        let cases = [
            (Format::Toml, "# a note\n#:schema ./s.json\nname = 1\n"),
            (Format::Json, "{ \"$schema\": \"./s.json\", \"a\": 1 }"),
            (
                Format::Yaml,
                "# yaml-language-server: $schema=./s.json\na: 1\n",
            ),
            (Format::Edn, ";; #:schema ./s.json\n{:a 1}\n"),
        ];
        for (format, text) in cases {
            assert_eq!(
                named_schema(format, text).as_deref(),
                Some("./s.json"),
                "{format:?}"
            );
        }
        assert_eq!(named_schema(Format::Toml, "name = 1\n#:schema x\n"), None);
    }

    #[test]
    fn edn_is_read_as_json_and_a_float_kept() {
        let v = as_json(Format::Edn, "{:name \"x\" :tags #{:a} :n 2 :r 1.5}").unwrap();
        assert_eq!(v["name"], "x");
        assert_eq!(v["tags"][0], "a");
        assert_eq!(v["n"], 2);
        assert_eq!(v["r"], 1.5);
    }

    #[test]
    fn what_json_cannot_hold_fails() {
        assert!(as_json(Format::Toml, "x = nan\n").is_err());
    }

    #[test]
    fn a_diff_is_read_as_a_stream_a_rename_with_two_paths() {
        // captured from `git diff --name-status -z --diff-filter=ACMR BASE` after `git mv old.toml new.toml`,
        // a new y.toml and a changed z.toml
        let diff = "R100\0old.toml\0new.toml\0A\0y.toml\0M\0z.toml\0";
        let got = changes(diff).unwrap();
        let files: Vec<(&str, bool)> = got.iter().map(|a| (a.file.as_str(), a.added)).collect();
        assert_eq!(
            files,
            vec![("new.toml", false), ("y.toml", true), ("z.toml", false)]
        );
        assert!(changes("M\0").is_err());
    }

    #[test]
    fn a_refusal_names_whom_to_escalate_to_and_a_debt_does_not() {
        let known = producers::parse(producers::BUILT_IN).unwrap();
        let finding = |file: &str, refused: bool| Finding {
            file: file.into(),
            problem: Problem::NoSchema(Format::Toml),
            refused,
            producer: producers::of(&known, file).cloned(),
        };
        let said = report(
            3,
            &[
                finding("tables.toml", true),
                finding("conf/new.toml", true),
                finding("idealkb.toml", false),
            ],
        );
        assert!(
            said.contains("tables.toml: names no schema")
                && said.contains("its producer is creation-guidelines/tad-engine (item schema-of-the-declaration)"),
            "{said}"
        );
        assert!(
            said.contains("ikb producer --data_file conf/new.toml"),
            "{said}"
        );
        assert!(
            !said.contains("grenudi/ideal-knowledge-base"),
            "a debt not refused escalates nothing: {said}"
        );
    }

    #[test]
    fn a_tools_file_and_a_tad_row_are_not_asked() {
        let repo = Path::new("/nonexistent");
        for f in [
            "Cargo.toml",
            "crates/x/Cargo.toml",
            ".github/workflows/ci.yml",
            ".claude-plugin/plugin.json",
            "schema/conf.schema.json",
        ] {
            assert!(tool_owned(repo, f), "{f}");
        }
        assert!(!tool_owned(repo, "conf.toml"));
        assert!(
            !tool_owned(repo, "data/rows.json"),
            "no tables.toml beside it"
        );
    }
}
