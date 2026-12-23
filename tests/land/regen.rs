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

    // a row the branch removed while main changed it never comes back: the conflict is real (decision
    // 2026-12-23-rows-are-never-merged-by-union)
    git(&w, &["checkout", "-q", "-b", "drop-row", "origin/main"]);
    edit(&w.join("data/rows.json"), |t| {
        t.replace("{\"id\":\"r2\"}\n", "")
    });
    run(&w, "make", &["-s", "land-regen"]);
    git(&w, &["commit", "-qam", "docs: drop r2"]);
    let before = git(&w, &["rev-parse", "HEAD"]);
    edit(&o.join("data/rows.json"), |t| {
        t.replace("{\"id\":\"r2\"}", "{\"id\":\"r2\",\"done\":true}")
    });
    run(&o, "make", &["-s", "land-regen"]);
    git(&o, &["commit", "-qam", "docs: r2 done"]);
    git(&w, &["fetch", "-q", "origin"]);
    let l = world.land(&w).go();
    assert!(
        l.said(&["data/rows.json conflicts with main for real"]),
        "a removed row changed on main was settled: {}",
        l.all()
    );
    assert_eq!(git(&w, &["rev-parse", "HEAD"]), before, "the branch moved");
    assert_eq!(git(&w, &["status", "--porcelain"]), "", "the tree is dirty");

    // LAND_REGEN=0 leaves the branch alone
    let l = world.land(&w).env("LAND_REGEN", "0").go();
    assert!(
        !l.said(&["rebased on origin/main"]),
        "LAND_REGEN=0 still rebased: {}",
        l.all()
    );
}

/// Files a base marks as generated in .gitattributes - `merge=binary` (ikb lays it for its pages, so a page is never
/// merged by hand) or `linguist-generated` - settle like docs/**/*.md: taken from main and regenerated (decision
/// 2026-12-23-generated-files-are-never-merged-by-hand). Two pages outside docs/, one of each mark.
pub fn files_marked_generated_settle_on_a_rebase() {
    let world = World::new("refuse");
    let o = world.at("o");
    std::fs::create_dir_all(o.join("site")).expect("site");
    git(&o, &["init", "-q", "-b", "main"]);
    write(&o.join("data/rows.json"), "{\"id\":\"r1\"}\n");
    write(
        &o.join("Makefile"),
        "land-regen:\n\tsed \"s/^/* /\" data/rows.json > site/rows.txt\n\tsed \"s/^/+ /\" data/rows.json > site/list.txt\n",
    );
    write(
        &o.join(".gitattributes"),
        "site/rows.txt merge=binary\nsite/list.txt linguist-generated\nsite/logo.bin merge=binary\n",
    );
    write(&o.join("site/logo.bin"), "logo one\n");
    run(&o, "make", &["-s", "land-regen"]);
    git(&o, &["add", "."]);
    git(&o, &["commit", "-qm", "feat: base"]);
    git(&world.root, &["clone", "-q", "o", "w"]);
    let w = world.at("w");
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
        "the marked pages did not settle: {}",
        l.all()
    );
    for (page, mark) in [("site/rows.txt", "* "), ("site/list.txt", "+ ")] {
        let t = read(&w.join(page));
        for id in ["mine", "theirs"] {
            assert!(
                t.contains(&format!("{mark}{{\"id\":\"{id}\"}}")),
                "{page} was not regenerated with {id}: {t}"
            );
        }
    }
    assert_eq!(git(&w, &["status", "--porcelain"]), "", "the tree is dirty");

    // a marked file the regeneration does not write (a real binary) is a real conflict: main's is never taken over
    // the branch's change
    let refused =
        |branch: &str, change: &dyn Fn(&std::path::Path), main_change: &dyn Fn(), says: &str| {
            git(&w, &["checkout", "-q", "-b", branch, "origin/main"]);
            change(&w);
            git(&w, &["add", "-A"]);
            git(&w, &["commit", "-qm", &format!("fix: {branch}")]);
            let before = git(&w, &["rev-parse", "HEAD"]);
            main_change();
            git(&w, &["fetch", "-q", "origin"]);
            let l = world.land(&w).go();
            assert!(
                l.said(&[says]),
                "{branch}: not refused as {says}: {}",
                l.all()
            );
            assert_eq!(
                git(&w, &["rev-parse", "HEAD"]),
                before,
                "{branch}: the branch moved"
            );
            assert_eq!(
                git(&w, &["status", "--porcelain"]),
                "",
                "{branch}: the tree is dirty"
            );
        };
    refused(
        "logo",
        &|w| write(&w.join("site/logo.bin"), "logo mine\n"),
        &|| {
            write(&o.join("site/logo.bin"), "logo theirs\n");
            git(&o, &["commit", "-qam", "fix: logo theirs"]);
        },
        "make land-regen does not write it",
    );
    // a page deleted on one side and changed on the other is never settled by taking main's
    refused(
        "drop-page",
        &|w| {
            std::fs::remove_file(w.join("site/rows.txt")).expect("rm");
        },
        &|| {
            append(&o.join("data/rows.json"), "{\"id\":\"later\"}\n");
            run(&o, "make", &["-s", "land-regen"]);
            git(&o, &["commit", "-qam", "docs: record later"]);
        },
        "conflicts with main for real",
    );
}
