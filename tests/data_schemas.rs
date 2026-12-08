//! What the practice "a data file names the schema generated from its types" must hold, from research
//! data-schemas (2026-12-08): a data file of our own format that names no schema is refused, one that names its
//! schema and keeps to it is allowed, one off its schema is refused, a tool-owned file is not asked, and the
//! moment that says the practice reaches every data-file extension. All fail today and are ignored until items
//! data-schema-check and moment-path-alternatives land: `cargo test --test data_schemas -- --ignored` shows
//! where they stand.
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

#[test]
#[ignore = "item data-schema-check: ideal-agent has no schemas command yet"]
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
#[ignore = "item data-schema-check: ideal-agent has no schemas command yet"]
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

#[test]
#[ignore = "item data-schema-check: ideal-agent has no schemas command yet"]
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
#[ignore = "item data-schema-check: a URL into this repository at any ref is read from the working tree, offline"]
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
#[ignore = "item moment-path-alternatives: a moment's path is one substring today"]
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
