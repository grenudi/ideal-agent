//! The guard that refuses a change built on a stale tree (was lab-machine's tests/land-guard.sh): each case is a
//! branch whose own diff takes out what main landed lately, or one that does not. A gh that refuses everything.
use crate::world::{each_line, edit, git, line_swap, read, write, World};
use std::path::{Path, PathBuf};

/// A history of 25 commits; then main lands y.txt (ten lines) and deletes h3.txt. Returns the world, origin `o`
/// (a plain repository) and the clone `w`, fetched.
fn history() -> (World, PathBuf, PathBuf) {
    let world = World::new("refuse");
    let o = world.at("o");
    std::fs::create_dir_all(&o).expect("o");
    git(&o, &["init", "-q", "-b", "main"]);
    for i in 0..25 {
        write(
            &o.join(format!("h{i}.txt")),
            &format!("line {i} of the history\n"),
        );
        git(&o, &["add", "."]);
        git(&o, &["commit", "-qm", &format!("chore: h{i}")]);
    }
    git(&world.root, &["clone", "-q", "o", "w"]);
    let w = world.at("w");
    let y: String = (0..10)
        .map(|i| format!("a line main added lately {i}\n"))
        .collect();
    write(&o.join("y.txt"), &y);
    git(&o, &["add", "."]);
    git(&o, &["commit", "-qm", "feat: y"]);
    git(&o, &["rm", "-q", "h3.txt"]);
    git(&o, &["commit", "-qm", "fix: drop h3"]);
    git(&w, &["fetch", "-q", "origin"]);
    (world, o, w)
}

/// What land said on the branch checked out in `w`, LAND_REVERT_OK as given.
fn said(world: &World, w: &Path, revert_ok: &str) -> String {
    world.land(w).env("LAND_REVERT_OK", revert_ok).go().all()
}

fn refused(world: &World, w: &Path) -> bool {
    said(world, w, "0").contains("takes out what main landed")
}

/// A branch from `from`, edited by `f`, committed with `message` (`git commit -am`).
fn branch(w: &Path, name: &str, from: &str, message: &str, f: impl FnOnce(&Path)) {
    git(w, &["checkout", "-q", "-b", name, from]);
    f(w);
    git(w, &["commit", "-qam", message]);
}

fn first_lines(text: &str, n: usize) -> String {
    text.split_inclusive('\n').take(n).collect()
}

fn without_first_lines(text: &str, n: usize) -> String {
    text.split_inclusive('\n').skip(n).collect()
}

pub fn a_stale_tree_refused() {
    let (world, _o, w) = history();
    // 1. a stale tree: its parent is main's tip, but y.txt lost five of its lines
    branch(
        &w,
        "stale",
        "origin/main",
        "fix: something unrelated",
        |w| edit(&w.join("y.txt"), |t| first_lines(t, 5)),
    );
    assert!(
        refused(&world, &w),
        "1: a stale tree dropping new lines was not refused"
    );
    assert!(
        !said(&world, &w, "1").contains("takes out what main landed"),
        "1: LAND_REVERT_OK=1 did not override"
    );
    // 2. a file main deleted lately comes back
    git(&w, &["checkout", "-q", "-b", "readds", "origin/main"]);
    write(&w.join("h3.txt"), "line 3 of the history\n");
    git(&w, &["add", "."]);
    git(&w, &["commit", "-qm", "fix: unrelated"]);
    assert!(
        said(&world, &w, "0").contains("added back; main deleted it recently"),
        "2: a re-added file was not refused"
    );
    // 3. a file main added lately is deleted
    git(&w, &["checkout", "-q", "-b", "deletes", "origin/main"]);
    git(&w, &["rm", "-q", "y.txt"]);
    git(&w, &["commit", "-qm", "fix: unrelated"]);
    assert!(
        said(&world, &w, "0").contains("deleted; main added it recently"),
        "3: a deleted new file was not refused"
    );
    // 4. an ordinary change, and a small fix of lately added lines, pass the guard
    branch(&w, "fine", "origin/main", "fix: add a line", |w| {
        edit(&w.join("y.txt"), |t| format!("{t}one more line\n"))
    });
    assert!(!refused(&world, &w), "4: an ordinary change was refused");
    branch(&w, "small", "origin/main", "fix: reword", |w| {
        edit(&w.join("y.txt"), |t| {
            format!(
                "a line main added lately, reworded\n{}",
                without_first_lines(t, 1)
            )
        })
    });
    assert!(
        !refused(&world, &w),
        "4: a one-line fix of a new line was refused"
    );
    // 5. lines that only change - a record count, a version - are no revert, even when main added them lately
    branch(&w, "counts", "origin/main", "fix: recount", |w| {
        edit(&w.join("y.txt"), |t| {
            each_line(t, |l| match l.strip_prefix("a line main added lately ") {
                Some(i) => format!("a line main added lately {i}, counted again"),
                None => l.into(),
            })
        })
    });
    assert!(
        !refused(&world, &w),
        "5: changed lines were taken for a revert"
    );
    // 6. the same ten lines taken out with nothing in their place are refused
    git(&w, &["checkout", "-q", "-b", "gone", "origin/main"]);
    edit(&w.join("y.txt"), |t| without_first_lines(t, 10));
    write(&w.join("other.txt"), "x\n");
    git(&w, &["add", "-A"]);
    git(&w, &["commit", "-qm", "fix: unrelated"]);
    assert!(
        refused(&world, &w),
        "6: ten lines taken out were not refused"
    );
    // 7. a file taken out on purpose is named in the commit message: that file passes, another does not
    branch(
        &w,
        "named",
        "origin/main",
        "fix: slim y\n\nTakes-out: y.txt",
        |w| edit(&w.join("y.txt"), |t| without_first_lines(t, 10)),
    );
    assert!(!refused(&world, &w), "7: a named file was refused");
    branch(
        &w,
        "named-other",
        "origin/main",
        "fix: slim y\n\nTakes-out: z.txt",
        |w| edit(&w.join("y.txt"), |t| without_first_lines(t, 10)),
    );
    assert!(
        refused(&world, &w),
        "7: a file named wrongly was not refused"
    );
}

const MANIFEST: &str = "[package]\nname = \"a\"\n\n[dependencies]\nold = \"1\"\ndep = { git = \"https://example.test/dep\" }\n";
const LOCK: &str = "[[package]]\nname = \"a\"\nversion = \"0.1.0\"\n\n[[package]]\nname = \"dep\"\nversion = \"0.1.0\"\nsource = \"git+https://example.test/dep#0123456789abcdef\"\ndependencies = [\n \"dep-inner\",\n \"shared-helper\",\n]\n\n[[package]]\nname = \"dep-inner\"\nversion = \"0.2.0\"\nsource = \"git+https://example.test/dep#0123456789abcdef\"\n\n[[package]]\nname = \"old\"\nversion = \"1.0.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"\n";

/// The lock without dep-inner's package (awk's paragraph mode: each kept block, a blank line after it).
fn without_dep_inner(lock: &str) -> String {
    lock.split("\n\n")
        .map(|b| b.trim_matches('\n'))
        .filter(|b| !b.is_empty() && !b.contains("name = \"dep-inner\""))
        .map(|b| format!("{b}\n\n"))
        .collect()
}

/// dep moved to a tag: the manifest's line and the lock's sources.
fn dep_at_tag(dir: &Path) {
    edit(&dir.join("Cargo.toml"), |t| {
        each_line(t, |l| {
            if l.starts_with("dep = ") {
                "dep = { git = \"https://example.test/dep\", tag = \"v0.2.0\" }".into()
            } else {
                l.into()
            }
        })
    });
    edit(&dir.join("Cargo.lock"), |t| {
        t.replace("#0123456789abcdef\"", "?tag=v0.2.0#fedcba9876543210\"")
    });
}

/// A lock file follows its manifest (docs item land-reads-a-lock-change-as-a-change; grenudi/rust-lowering-chains-
/// lensed #6, 2026-12-08: moving a dependency onto a cut tag took its package's lines out of Cargo.lock). main lately
/// landed Cargo.toml and a Cargo.lock; then it moved the "old" package to "new", so a branch cut before that still
/// carries lines main dropped.
pub fn a_lock_follows_its_manifest() {
    let (world, o, w) = history();
    write(&o.join("Cargo.toml"), MANIFEST);
    write(&o.join("Cargo.lock"), LOCK);
    git(&o, &["add", "."]);
    git(&o, &["commit", "-qm", "feat: depend on dep"]);
    git(&w, &["fetch", "-q", "origin"]);
    git(&w, &["branch", "-q", "-f", "before-new", "origin/main"]);
    edit(&o.join("Cargo.toml"), |t| {
        line_swap(t, "old = \"1\"", "new = \"1\"")
    });
    edit(&o.join("Cargo.lock"), |t| {
        let t = line_swap(t, "name = \"old\"", "name = \"new\"");
        line_swap(
            &t,
            &format!("checksum = \"{}\"", "a".repeat(64)),
            &format!("checksum = \"{}\"", "b".repeat(64)),
        )
    });
    git(&o, &["commit", "-qam", "fix: old -> new"]);
    git(&w, &["fetch", "-q", "origin"]);

    // a. dep moves to a tag that needs no dep-inner: Cargo.toml changes, the lock loses dep-inner's lines: it lands
    branch(&w, "lock-step", "origin/main", "fix: dep at v0.2.0", |w| {
        dep_at_tag(w);
        edit(&w.join("Cargo.lock"), |t| {
            without_dep_inner(&t.replace(" \"dep-inner\",\n", ""))
        });
    });
    assert!(
        !refused(&world, &w),
        "a: a lock change in step with Cargo.toml was refused as a stale tree"
    );
    // b. the same lock lines taken out with no change to a manifest are still refused
    branch(&w, "lock-alone", "origin/main", "fix: unrelated", |w| {
        edit(&w.join("Cargo.lock"), without_dep_inner)
    });
    assert!(
        refused(&world, &w),
        "b: lock lines taken out with no manifest change were not refused"
    );
    // c. a manifest change lets the lock through, never another file: y.txt's lines taken out are still refused
    branch(&w, "lock-and-y", "origin/main", "fix: unrelated", |w| {
        edit(&w.join("Cargo.toml"), |t| {
            line_swap(t, "new = \"1\"", "new = \"1.1\"")
        });
        edit(&w.join("y.txt"), |t| without_first_lines(t, 10));
    });
    assert!(
        refused(&world, &w),
        "c: a manifest change let another file's taken-out lines through"
    );
    // d. a branch cut before main moved old -> new still carries old's lines main dropped: refused as putting back
    branch(
        &w,
        "lock-behind",
        "before-new",
        "fix: dep at v0.2.0",
        dep_at_tag,
    );
    assert!(
        said(&world, &w, "0").contains("puts back lines that main changed"),
        "d: a lock from before main's change was not refused"
    );
    // e. a lock in a folder follows the manifests in that folder or under it, not one elsewhere
    write(&o.join("ws/Cargo.lock"), &read(&o.join("Cargo.lock")));
    write(&o.join("ws/crate/Cargo.toml"), "[package]\nname = \"c\"\n");
    write(&o.join("other/Cargo.toml"), "[package]\nname = \"o\"\n");
    git(&o, &["add", "."]);
    git(&o, &["commit", "-qm", "feat: a workspace"]);
    git(&w, &["fetch", "-q", "origin"]);
    branch(&w, "ws-other", "origin/main", "fix: unrelated", |w| {
        edit(&w.join("ws/Cargo.lock"), without_dep_inner);
        edit(&w.join("other/Cargo.toml"), |t| {
            format!("{t}edition = \"2021\"\n")
        });
    });
    assert!(
        refused(&world, &w),
        "e: a manifest outside the lock's folder let the lock through"
    );
    branch(&w, "ws-own", "origin/main", "fix: dep at v0.2.0", |w| {
        edit(&w.join("ws/Cargo.lock"), without_dep_inner);
        edit(&w.join("ws/crate/Cargo.toml"), |t| {
            format!("{t}edition = \"2021\"\n")
        });
    });
    assert!(
        !refused(&world, &w),
        "e: a lock in step with its workspace's manifest was refused"
    );
}

/// A record renewed in a base that renders its pages (it declares `make land-regen`): the page's old block comes
/// out and the renewed one goes in elsewhere - a page generated from data/, whose own change is a row replaced. It
/// lands without a `Takes-out:` line (docs #1340); the same lines taken out of data/ are still refused.
pub fn a_renewed_row_in_a_generated_page_lands() {
    let (world, o, w) = history();
    let block: String = (0..6)
        .map(|i| format!("the old how-it-stands row, line {i}\n"))
        .collect();
    write(&o.join("Makefile"), "land-regen:\n\ttrue\n");
    write(
        &o.join("docs/research.md"),
        &format!("# Research\n\n{block}\nanother row\n"),
    );
    write(&o.join("data/research.json"), &block);
    git(&o, &["add", "."]);
    git(&o, &["commit", "-qm", "docs: how-it-stands"]);
    git(&w, &["fetch", "-q", "origin"]);
    // a. the page's block moves to the end, renewed: it lands
    branch(
        &w,
        "renewed",
        "origin/main",
        "docs: how-it-stands renewed",
        |w| {
            edit(&w.join("docs/research.md"), |t| {
                t.replace(&block, "") + "\nthe renewed how-it-stands row\n"
            })
        },
    );
    assert!(
        !refused(&world, &w),
        "a: a renewed row in a generated page was refused as a stale tree"
    );
    // b. the same lines taken out of data/ are still a stale tree
    branch(&w, "data-out", "origin/main", "docs: unrelated", |w| {
        write(&w.join("data/research.json"), "")
    });
    assert!(
        refused(&world, &w),
        "b: rows main landed taken out of data/ were not refused"
    );
    // c. docs/README.md is written by hand, never from the data: main's lines taken out of it are a stale tree
    write(&o.join("docs/README.md"), &format!("# docs\n{block}"));
    git(&o, &["add", "."]);
    git(&o, &["commit", "-qm", "docs: what docs holds"]);
    git(&w, &["fetch", "-q", "origin"]);
    branch(&w, "readme-out", "origin/main", "docs: unrelated", |w| {
        write(&w.join("docs/README.md"), "# docs\n")
    });
    assert!(
        refused(&world, &w),
        "c: lines main landed in the hand-written docs/README.md taken out were not refused"
    );
}

/// A change that imprints a licence is refused (decision 2026-12-09-every-project-0bsd-said-once): a licence-mark
/// line added to a file, or a REUSE.toml added; a change that only speaks of the marks lands; LAND_LICENCE_MARK_OK=1
/// lands others' code keeping its terms. The marks are spelt apart so this file carries neither.
pub fn a_licence_mark_refused() {
    let (world, _o, w) = history();
    let mark = concat!("SPDX-", "License-Identifier: MIT");
    let says = |w: &Path, ok: &str| {
        world
            .land(w)
            .env("LAND_LICENCE_MARK_OK", ok)
            .go()
            .all()
            .contains("imprints a licence")
    };
    // 1. a header line carrying a licence mark
    git(&w, &["checkout", "-q", "-b", "header", "origin/main"]);
    write(
        &w.join("tool.sh"),
        &format!("#!/bin/sh\n# {mark}\necho hi\n"),
    );
    git(&w, &["add", "."]);
    git(&w, &["commit", "-qm", "feat: a tool"]);
    assert!(says(&w, "0"), "1: a licence mark was not refused");
    assert!(!says(&w, "1"), "1: LAND_LICENCE_MARK_OK=1 did not override");
    // 2. a REUSE.toml added
    git(&w, &["checkout", "-q", "-b", "reuse", "origin/main"]);
    write(&w.join("REUSE.toml"), "version = 1\n");
    git(&w, &["add", "."]);
    git(&w, &["commit", "-qm", "chore: reuse"]);
    assert!(says(&w, "0"), "2: a REUSE.toml was not refused");
    // 3. prose that names a mark mid-sentence, and the 0BSD LICENSE itself, land
    git(&w, &["checkout", "-q", "-b", "prose", "origin/main"]);
    write(
        &w.join("notes.md"),
        &format!("No {mark} line goes in a file.\n"),
    );
    write(&w.join("LICENSE"), "Copyright (C) 2026 grenudi\n");
    git(&w, &["add", "."]);
    git(&w, &["commit", "-qm", "docs: the licence"]);
    assert!(!says(&w, "0"), "3: prose naming a mark was refused");
    // 4. a patch headed upstream carries its code's marks: it lands
    git(&w, &["checkout", "-q", "-b", "patch", "origin/main"]);
    write(
        &w.join("upstream/0001-a.patch"),
        &format!("--- /dev/null\n+++ b/a.c\n@@ -0,0 +1 @@\n+// {mark}\n"),
    );
    git(&w, &["add", "."]);
    git(&w, &["commit", "-qm", "feat: a patch"]);
    assert!(!says(&w, "0"), "4: a patch file was refused");
    // 5. git set to drop diff prefixes still shows the mark; a REUSE.toml moved into place is still added
    git(&w, &["checkout", "-q", "-b", "noprefix", "origin/main"]);
    git(&w, &["config", "diff.noprefix", "true"]);
    write(&w.join("tool.sh"), &format!("#!/bin/sh\n# {mark}\n"));
    git(&w, &["add", "."]);
    git(&w, &["commit", "-qm", "feat: a tool"]);
    assert!(says(&w, "0"), "5: a mark under diff.noprefix was missed");
    git(&w, &["config", "--unset", "diff.noprefix"]);
    git(&w, &["checkout", "-q", "-b", "moved", "origin/main"]);
    git(&w, &["mv", "h4.txt", "REUSE.toml"]);
    git(&w, &["commit", "-qm", "chore: move"]);
    assert!(says(&w, "0"), "5: a REUSE.toml moved into place was missed");
}
