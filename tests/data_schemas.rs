//! What the practice "a data file names the schema generated from its types" must hold, from research
//! data-schemas (2026-12-08): a data file of our own format that names no schema is refused, one that names its
//! schema and keeps to it is allowed, one off its schema is refused, a tool-owned file is not asked, and the
//! moment that says the practice reaches every data-file extension. Written failing before items
//! data-schema-check and moment-path-alternatives were built; they hold them now.
use ideal_agent::moments;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A git repository of its own in the temp dir, holding the files given (path, text), all tracked.
fn repo(what: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ia-schemas-{what}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (path, text) in files {
        let file = dir.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    for args in [&["init", "-q"][..], &["add", "-A"][..]] {
        assert!(Command::new("git")
            .args(args)
            .current_dir(&dir)
            .status()
            .unwrap()
            .success());
    }
    dir
}

/// `ideal-agent schemas --check` run in a repository: whether it passed, and what it said.
fn check(dir: &Path) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_ideal-agent"))
        .args(["schemas", "--check"])
        .current_dir(dir)
        .output()
        .unwrap();
    let said =
        String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
    (out.status.success(), said)
}

/// The schema a producer commits beside its types: draft-07, unknown keys refused (`deny_unknown_fields`).
const SCHEMA: &str = r#"{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "Conf",
  "type": "object",
  "properties": { "name": { "type": "string" } },
  "required": ["name"],
  "additionalProperties": false
}
"#;

/// A file read by a tool outside the commons that publishes no schema (sched-ext's scx_loader reads
/// /etc/scx_loader.toml): its reader is named once, a producer row with `schema: "none"`, and the file is not asked,
/// so no landing needs a bypass (one-research item low-latency-arch-schema-gap). A file of the same format whose
/// reader is not named is still refused.
#[test]
fn a_file_read_by_an_outside_tool_without_a_schema_is_not_asked() {
    let dir = repo(
        "outside",
        &[
            ("etc/scx_loader.toml", "default_sched = \"scx_lavd\"\n"),
            ("etc/other.toml", "x = 1\n"),
        ],
    );
    let (passed, said) = check(&dir);
    assert!(
        !said.contains("scx_loader.toml"),
        "a file whose reader publishes no schema was asked: {said}"
    );
    assert!(!passed && said.contains("other.toml"), "{said}");
}

#[test]
fn a_data_file_without_its_schema_is_refused() {
    let dir = repo("none", &[("conf.toml", "name = \"x\"\n")]);
    let (passed, said) = check(&dir);
    assert!(!passed, "a TOML file naming no schema passed: {said}");
    assert!(
        said.contains("conf.toml"),
        "the refusal names no file: {said}"
    );
}

#[test]
fn a_data_file_naming_its_schema_and_keeping_to_it_is_allowed() {
    let dir = repo(
        "kept",
        &[
            ("schema/conf.schema.json", SCHEMA),
            (
                "conf.toml",
                "#:schema ./schema/conf.schema.json\nname = \"x\"\n",
            ),
            (
                "conf.json",
                "{ \"$schema\": \"./schema/conf.schema.json\", \"name\": \"x\" }\n",
            ),
            (
                "conf.yaml",
                "# yaml-language-server: $schema=./schema/conf.schema.json\nname: x\n",
            ),
            // a tool-owned file: its schema is the tool's (SchemaStore), never asked of us
            ("Cargo.toml", "[package]\nname = \"x\"\n"),
        ],
    );
    let (passed, said) = check(&dir);
    assert!(passed, "files naming their schema were refused: {said}");
}

/// A producer whose type holds the `$schema` key itself (lab-tools' watch-status: required, no other key allowed)
/// has its right files allowed, and what the schema says of the key's value holds; found by surya's keeper on
/// 2026-12-28, whose verbatim capture was refused for lacking the key it had.
#[test]
fn a_schema_that_names_the_schema_key_itself_is_given_it() {
    let naming = r##"{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "type": "object",
  "properties": { "$schema": { "type": "string", "pattern": "schema.json$" }, "name": { "type": "string" } },
  "required": ["$schema", "name"],
  "additionalProperties": false
}
"##;
    let by_reference = r##"{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "$ref": "#/definitions/Status",
  "definitions": { "Status": {
    "type": "object",
    "properties": { "$schema": { "type": "string" }, "name": { "type": "string" } },
    "required": ["$schema", "name"],
    "additionalProperties": false
  } }
}
"##;
    // only a part of it names the key: at the top, where the file has it, it is no key of the data
    let deeper = r##"{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "type": "object",
  "properties": { "inner": { "type": "object", "properties": { "$schema": { "type": "string" } } } },
  "additionalProperties": false
}
"##;
    // one of two shapes names it: a file of either shape is right
    let either = r##"{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "anyOf": [
    { "type": "object", "properties": { "name": {} }, "required": ["name"], "additionalProperties": false },
    { "type": "object", "properties": { "$schema": {}, "kind": {} }, "required": ["$schema", "kind"], "additionalProperties": false }
  ]
}
"##;
    let dir = repo(
        "names-the-key",
        &[
            ("schema/naming.schema.json", naming),
            ("schema/reference.schema.json", by_reference),
            ("schema/deeper.schema.json", deeper),
            (
                "naming.json",
                "{ \"$schema\": \"./schema/naming.schema.json\", \"name\": \"x\" }\n",
            ),
            (
                "reference.json",
                "{ \"$schema\": \"./schema/reference.schema.json\", \"name\": \"x\" }\n",
            ),
            (
                "deeper.json",
                "{ \"$schema\": \"./schema/deeper.schema.json\", \"inner\": { \"$schema\": \"s\" } }\n",
            ),
            ("schema/either.schema.json", either),
            (
                "plain.json",
                "{ \"$schema\": \"./schema/either.schema.json\", \"name\": \"x\" }\n",
            ),
            (
                "keyed.json",
                "{ \"$schema\": \"./schema/either.schema.json\", \"kind\": \"x\" }\n",
            ),
        ],
    );
    let (passed, said) = check(&dir);
    assert!(passed, "a right file was refused: {said}");

    let strict = naming.replace("schema.json$", "^https://");
    let dir = repo(
        "names-the-key-off",
        &[
            ("schema/naming.schema.json", &strict),
            (
                "naming.json",
                "{ \"$schema\": \"./schema/naming.schema.json\", \"name\": \"x\" }\n",
            ),
        ],
    );
    let (passed, said) = check(&dir);
    assert!(
        !passed && said.contains("^https://"),
        "a value the schema forbids passed: {said}"
    );
}

#[test]
fn a_data_file_off_its_schema_is_refused() {
    let dir = repo(
        "off",
        &[
            ("schema/conf.schema.json", SCHEMA),
            (
                "conf.toml",
                "#:schema ./schema/conf.schema.json\nnmae = \"x\"\n",
            ),
        ],
    );
    let (passed, said) = check(&dir);
    assert!(!passed, "a misspelled key passed its schema: {said}");
    assert!(said.contains("nmae"), "the refusal names no key: {said}");
}

#[test]
fn a_url_into_this_repository_is_read_from_its_own_file() {
    // the line other repositories copy: raw.githubusercontent.com at a tag; here, in the producer, it resolves to
    // the committed file (the local backup), so the check runs offline against the types of this commit
    let dir = repo(
        "own-url",
        &[
            ("schema/conf.schema.json", SCHEMA),
            (
                "conf.toml",
                "#:schema https://raw.githubusercontent.com/o/r/v1.0.0/schema/conf.schema.json\nnmae = \"x\"\n",
            ),
        ],
    );
    assert!(Command::new("git")
        .args(["remote", "add", "origin", "https://github.com/o/r.git"])
        .current_dir(&dir)
        .status()
        .unwrap()
        .success());
    let (passed, said) = check(&dir);
    assert!(
        !passed,
        "the URL was not read from the working tree: {said}"
    );
    assert!(said.contains("nmae"), "the refusal names no key: {said}");
}

#[test]
fn the_moment_reaches_every_data_file_extension() {
    let (rows, skipped) = moments::parse(
        r#"{"id":"data-file-names-its-schema","event":"after-tool","tools":"Edit|Write","path":".toml|.json|.yaml|.yml|.edn","says":"x","once":"session","why":"x"}"#,
    );
    assert!(skipped.is_empty(), "{skipped:?}");
    let event = |path: &str| json!({"tool_name": "Write", "tool_input": {"file_path": path}});
    for path in [
        "/r/a.toml",
        "/r/a.json",
        "/r/a.yaml",
        "/r/a.yml",
        "/r/a.edn",
    ] {
        assert!(rows[0].is_for(&event(path)), "not said for {path}");
    }
    assert!(!rows[0].is_for(&event("/r/src/a.rs")));
}

/// land itself checks the schemas at the repository's top - from a subfolder too (a check from a subfolder used to
/// read no file and pass) - and a check that cannot run stops it (practice 24).
#[test]
fn land_refuses_a_branch_adding_a_file_that_names_no_schema() {
    let dir = repo("guard", &[("schema/conf.schema.json", SCHEMA)]);
    let git = |args: &[&str]| {
        assert!(Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .current_dir(&dir)
            .status()
            .unwrap()
            .success())
    };
    git(&["commit", "-q", "-m", "base"]);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let land = |at: &std::path::Path, ok: bool| {
        ideal_agent::land::guards::schemas(at, ok)
            .err()
            .map(|s| s.said)
    };
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    // a file only in the tree, never committed - a report a check left - is not the branch's: never asked
    std::fs::write(dir.join("scratch-report.json"), "{}\n").unwrap();
    assert_eq!(
        land(&dir, false),
        None,
        "an untracked file refused the land"
    );
    std::fs::write(dir.join("sub/conf.toml"), "name = \"x\"\n").unwrap();
    git(&["add", "sub/conf.toml"]);
    git(&["commit", "-q", "-m", "conf"]);
    for at in [dir.clone(), dir.join("sub")] {
        let why =
            land(&at, false).expect("a land adding conf.toml with no schema line was let through");
        assert!(why.contains("conf.toml"), "{}: {why}", at.display());
        assert!(
            !why.contains("scratch-report"),
            "an untracked file was asked: {why}"
        );
    }
    assert!(
        land(&dir, true).is_none(),
        "LAND_SCHEMA_OK=1 did not let it through"
    );
    std::fs::write(
        dir.join("sub/conf.toml"),
        "#:schema ../schema/conf.schema.json\nname = \"x\"\n",
    )
    .unwrap();
    // fixed in the tree but not committed: what land pushes is still the bad one - not judged by the tree's text
    assert!(
        land(&dir, false).is_some_and(|w| w.contains("differs in the working tree")),
        "a fix only in the tree passed a bad commit"
    );
    git(&["commit", "-q", "-am", "conf names its schema"]);
    assert_eq!(
        land(&dir, false),
        None,
        "a file naming its schema was refused"
    );
    // no clone: the check cannot run, and land stops
    let none = std::env::temp_dir().join(format!("ia-schema-no-clone-{}", std::process::id()));
    std::fs::create_dir_all(&none).unwrap();
    assert!(
        land(&none, false).is_some_and(|w| w.contains("could not run")),
        "a check that cannot run let land through"
    );
    let _ = std::fs::remove_dir_all(none);
}

#[test]
fn since_a_ref_only_a_file_the_change_adds_is_refused_for_naming_none() {
    // debts only shrink: an old file naming no schema, changed, is said and let through; a new one is refused
    let dir = repo("changed", &[("old.toml", "a = 1\n")]);
    let git = |args: &[&str]| {
        assert!(Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .current_dir(&dir)
            .status()
            .unwrap()
            .success())
    };
    git(&["commit", "-q", "-m", "base"]);
    git(&["tag", "base"]);
    std::fs::write(dir.join("old.toml"), "a = 2\n").unwrap();
    let run = || {
        let out = Command::new(env!("CARGO_BIN_EXE_ideal-agent"))
            .args(["schemas", "--check", "--changed-from", "base"])
            .current_dir(&dir)
            .output()
            .unwrap();
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).to_string(),
        )
    };
    let (passed, said) = run();
    assert!(passed, "an old debt stopped the change: {said}");
    assert!(said.contains("old.toml"), "the debt is not said: {said}");
    std::fs::write(dir.join("new.toml"), "b = 1\n").unwrap();
    let (passed, said) = run();
    assert!(!passed, "a new file naming no schema passed: {said}");
    assert!(said.contains("new.toml"), "{said}");
}
