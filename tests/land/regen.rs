//! land's rebase for repositories that declare `make land-regen` (was lab-machine's tests/land-regen.sh): records
//! appended on two branches and the pages generated from them settle by themselves; a real conflict is undone, the
//! branch left as it was; LAND_REGEN=0 leaves the branch alone. A gh that refuses everything.
use crate::world::{append, edit, git, line_swap, read, run, write, World};

pub fn records_settle_on_a_rebase() {
    let world = World::new("refuse");
    let o = world.at("o");
    std::fs::create_dir_all(&o).expect("o");
    git(&o, &["init", "-q", "-b", "main"]);
    write(
        &o.join("data/rows.json"),
        "{\"id\":\"r1\"}\n{\"id\":\"r2\"}\n",
    );
    write(
        &o.join("Makefile"),
        "land-regen:\n\tsed \"s/^/- /\" data/rows.json > docs/rows.md\n",
    );
    write(&o.join("notes.txt"), "one\ntwo\n");
    std::fs::create_dir_all(o.join("docs")).expect("docs");
    run(&o, "make", &["-s", "land-regen"]);
    git(&o, &["add", "."]);
    git(&o, &["commit", "-qm", "feat: base"]);
    git(&world.root, &["clone", "-q", "o", "w"]);
    let w = world.at("w");
    // a branch records a row; meanwhile main records another
    git(&w, &["checkout", "-q", "-b", "mine"]);
    append(&w.join("data/rows.json"), "{\"id\":\"mine\"}\n");
    run(&w, "make", &["-s", "land-regen"]);
    git(&w, &["add", "."]);
    git(&w, &["commit", "-qm", "docs: record mine"]);
    append(&o.join("data/rows.json"), "{\"id\":\"theirs\"}\n");
    run(&o, "make", &["-s", "land-regen"]);
    git(&o, &["commit", "-qam", "docs: record theirs"]);
    git(&w, &["fetch", "-q", "origin"]);

    let l = world.land(&w).go();
    assert!(
        l.said(&["rebased on origin/main"]),
        "the branch was not rebased: {}",
        l.all()
    );
    assert_eq!(
        git(&w, &["merge-base", "origin/main", "HEAD"]),
        git(&w, &["rev-parse", "origin/main"]),
        "not on main's tip"
    );
    let rows = read(&w.join("data/rows.json"));
    assert!(
        rows.contains("\"mine\"") && rows.contains("\"theirs\""),
        "a record was lost: {rows}"
    );
    let page = read(&w.join("docs/rows.md"));
    assert!(
        page.contains("- {\"id\":\"mine\"}") && page.contains("- {\"id\":\"theirs\"}"),
        "the page was not regenerated: {page}"
    );
    for t in [&rows, &page] {
        assert!(
            !t.lines()
                .any(|l| l.starts_with("<<<<<<<") || l.starts_with(">>>>>>>")),
            "conflict markers are left"
        );
    }
    assert_eq!(git(&w, &["status", "--porcelain"]), "", "the tree is dirty");

    // a real conflict (the same line of a plain file changed on both sides) is undone, the branch left as it was
    git(&w, &["checkout", "-q", "-b", "clash", "origin/main"]);
    edit(&w.join("notes.txt"), |t| line_swap(t, "one", "one, mine"));
    git(&w, &["commit", "-qam", "fix: mine"]);
    let before = git(&w, &["rev-parse", "HEAD"]);
    edit(&o.join("notes.txt"), |t| line_swap(t, "one", "one, theirs"));
    git(&o, &["commit", "-qam", "fix: theirs"]);
    git(&w, &["fetch", "-q", "origin"]);
    let l = world.land(&w).go();
    assert!(
        l.said(&["conflicts with main for real"]),
        "a real conflict was not named: {}",
        l.all()
    );
    assert_eq!(
        git(&w, &["rev-parse", "HEAD"]),
        before,
        "the branch moved after a real conflict"
    );
    assert_eq!(
        git(&w, &["status", "--porcelain"]),
        "",
        "the tree is dirty after a real conflict"
    );

    // LAND_REGEN=0 leaves the branch alone
    let l = world.land(&w).env("LAND_REGEN", "0").go();
    assert!(
        !l.said(&["rebased on origin/main"]),
        "LAND_REGEN=0 still rebased: {}",
        l.all()
    );
}
