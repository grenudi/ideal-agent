//! The idea pinned in the program, and Claude's adapter generated from it (research adapter-from-the-idea,
//! decision 2026-12-08-the-idea-pinned-in-the-code). An idea row is pinned in code by its id and a stamp of the
//! fields that carry it; `ideal-agent ideas --check` names every pin that moved, every citation of an idea that
//! is superseded or unknown, and a stale `src/ideas.rs`; `ideal-agent adapter claude --check` says Claude's
//! generated files are fresh. All fail today - there is no `ideas` or `adapter` command - and are ignored until
//! their backlog items land: `cargo test --test idea_pins -- --ignored` shows where they stand.
use std::path::{Path, PathBuf};
use std::process::Command;

fn run(args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_ideal-agent"))
        .args(args)
        .output()
        .unwrap();
    let mut text = String::from_utf8(out.stdout).unwrap();
    text.push_str(&String::from_utf8(out.stderr).unwrap());
    (out.status.success(), text)
}

/// A small root standing in for a repository: one decision table and one source file.
fn root(what: &str, decisions: &str, source: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ia-pins-{what}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("data")).unwrap();
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("data/decisions.json"), decisions).unwrap();
    std::fs::write(dir.join("src/thing.rs"), source).unwrap();
    dir
}

const OLD: &str = r#"{"id":"2026-12-01-old-way","brief":"the old way","decision":"do it the old way","why":"then","rejected":"","scope":"here","supersedes":null}"#;
const NEW: &str = r#"{"id":"2026-12-02-new-way","brief":"the new way","decision":"do it the new way","why":"now","rejected":"","scope":"here","supersedes":"2026-12-01-old-way"}"#;

fn check(root: &Path) -> (bool, String) {
    run(&["ideas", "--check", "--root", root.to_str().unwrap()])
}

#[test]
#[ignore = "fails until backlog item idea-pins: no `ideas` command (2026-12-08)"]
fn this_repositorys_ideas_are_pinned_and_fresh() {
    // Fails on main 5961577 for a second reason too: src/roles.rs cites 2026-12-07-abbr-role-purpose,
    // superseded by 2026-12-07-abbr-role-domain-purpose - the drift this check exists to see.
    let (ok, out) = run(&["ideas", "--check", "--root", env!("CARGO_MANIFEST_DIR")]);
    assert!(
        ok,
        "every pin and citation holds and src/ideas.rs is fresh:\n{out}"
    );
}

#[test]
#[ignore = "fails until backlog item idea-pins: no `ideas` command (2026-12-08)"]
fn a_moved_pin_is_named_with_both_stamps_and_the_way_to_read_the_change() {
    let dir = root(
        "moved",
        &format!("{OLD}\n"),
        "realises!(ideas::D_2026_12_01_OLD_WAY, \"0000000000000000\");\npub fn thing() {}\n",
    );
    let (ok, out) = check(&dir);
    assert!(!ok, "a pin whose idea changed fails the check");
    assert!(out.contains("2026-12-01-old-way"), "names the idea:\n{out}");
    assert!(
        out.contains("0000000000000000"),
        "names the stamp pinned:\n{out}"
    );
    assert!(
        out.contains("ideal-agent ideas --diff 2026-12-01-old-way"),
        "says how to read what changed, Nix-style:\n{out}"
    );
}

#[test]
#[ignore = "fails until backlog item idea-pins: no `ideas` command (2026-12-08)"]
fn a_citation_of_a_superseded_idea_names_its_successor() {
    let dir = root(
        "superseded",
        &format!("{OLD}\n{NEW}\n"),
        "// the way of decision 2026-12-01-old-way\npub fn thing() {}\n",
    );
    let (ok, out) = check(&dir);
    assert!(!ok, "a citation of a superseded idea fails the check");
    assert!(out.contains("src/thing.rs:1"), "names where:\n{out}");
    assert!(
        out.contains("2026-12-02-new-way"),
        "names what replaced it:\n{out}"
    );
}

#[test]
#[ignore = "fails until backlog item idea-pins: no `ideas` command (2026-12-08)"]
fn a_recorded_progress_does_not_move_a_pin() {
    // Only the fields that carry the idea are stamped: a decision's tracked_by changing is bookkeeping.
    let tracked = OLD.replace(
        "\"supersedes\":null",
        "\"supersedes\":null,\"tracked_by\":\"some-item\"",
    );
    let a = run(&[
        "ideas",
        "--stamp",
        "--root",
        root("a", OLD, "").to_str().unwrap(),
    ]);
    let b = run(&[
        "ideas",
        "--stamp",
        "--root",
        root("b", &tracked, "").to_str().unwrap(),
    ]);
    assert!(a.0 && b.0, "stamps are printed:\n{}\n{}", a.1, b.1);
    assert_eq!(a.1, b.1, "the same idea, the same stamp");
}

#[test]
#[ignore = "fails until backlog item claude-adapter-generated: no `adapter` command (2026-12-08)"]
fn claudes_adapter_is_generated_and_fresh() {
    let (ok, out) = run(&[
        "adapter",
        "claude",
        "--check",
        "--root",
        env!("CARGO_MANIFEST_DIR"),
    ]);
    assert!(
        ok,
        "hooks/hooks.json and .claude-plugin/*.json are what the program renders:\n{out}"
    );
}
