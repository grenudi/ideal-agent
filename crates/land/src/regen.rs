//! Records appended one line at a time (tad's data/*.json) and pages generated from them (docs/*.md) conflict on
//! every rebase though nothing real does. A repository that declares `make land-regen` has its branch rebased by
//! land when main moved: data/*.json settle row by row against their base (a row neither side kept is a real conflict, never brought back), generated pages - docs/**/*.md, and any file
//! its .gitattributes marks `merge=binary` or `linguist-generated` - by taking main's and regenerating, then `make
//! land-regen` once more. A page changed on one side and deleted on the other, or one the regeneration does not
//! write, is a real conflict, as is any other: the rebase is undone and the branch left as it was (tests/land/regen.rs).
use super::proc::{commit_all, default_branch, git, git_says, run};
use super::Stop;
use std::collections::BTreeSet;
use std::path::Path;

fn declares(dir: &Path, target: &str) -> bool {
    dir.join("Makefile").is_file() && run("make", &["-n", target], dir).ok
}

/// Whether the repository renders its pages from its records: it declares `make land-regen`.
pub fn renders_pages(dir: &Path) -> bool {
    declares(dir, "land-regen")
}

/// A page such a repository generates from data/: docs/**/*.md but docs/README.md, which says by hand what the folder
/// holds (a base that writes it from data/ marks it in .gitattributes). Its lines follow its records, so what it gains or
/// loses is judged by the records' own change, never by the page's.
pub fn generated_page(path: &str) -> bool {
    path.starts_with("docs/") && path.ends_with(".md") && path != "docs/README.md"
}

/// A file settled like a page in such a repository's rebase, and judged by its records' change in its stale-tree
/// check: docs/**/*.md, or one its .gitattributes marks as generated.
pub fn settles_as_page(dir: &Path, path: &str) -> bool {
    generated_page(path) || marked_generated(dir, path)
}

/// Whether a conflicted file is there on both sides (stages 2 and 3): one side's deletion is never settled.
fn both_sides(dir: &Path, path: &str) -> bool {
    let stages: BTreeSet<String> = git_says(dir, &["ls-files", "-u", "--", path])
        .lines()
        .filter_map(|l| l.split_whitespace().nth(2).map(String::from))
        .collect();
    stages.contains("2") && stages.contains("3")
}

/// A file the repository marks as generated in its .gitattributes: `merge=binary` (a page ikb lays so that it is
/// never merged by hand) or `linguist-generated`. Settled like a page: main's taken, then regenerated.
fn marked_generated(dir: &Path, path: &str) -> bool {
    crate::realises!(
        crate::ideas::D_2026_12_23_GENERATED_FILES_ARE_NEVER_MERGED_BY_HAND,
        "faab5ea5484f125e"
    );
    git_says(
        dir,
        &["check-attr", "merge", "linguist-generated", "--", path],
    )
    .lines()
    .any(|l| {
        l.ends_with(": merge: binary")
            || l.ends_with(": linguist-generated: set")
            || l.ends_with(": linguist-generated: true")
    })
}

fn rebasing(dir: &Path) -> bool {
    ["rebase-merge", "rebase-apply"].iter().any(|p| {
        let path = git_says(dir, &["rev-parse", "--git-path", p]);
        !path.is_empty() && dir.join(path).is_dir()
    })
}

fn abort(dir: &Path, why: String) -> Stop {
    git(dir, &["rebase", "--abort"]);
    Stop::refuse(why)
}

/// A rows file in conflict, marked with its base (diff3: ours, `|||||||` base, `=======`, theirs), settled line by
/// line as a three-way merge does: a base row still on both sides stays; one gone from one side only was removed or
/// changed there and goes; each side's new rows come in, each once. A base row gone from both sides - removed on one
/// and changed on the other, or changed on both - is a real conflict (None): a row one side removed never comes back,
/// and no row is kept twice (decision 2026-12-23-rows-are-never-merged-by-union).
fn settle_rows(text: &str) -> Option<String> {
    crate::realises!(
        crate::ideas::D_2026_12_23_ROWS_ARE_NEVER_MERGED_BY_UNION,
        "ef6d593dcd20a6c3"
    );
    #[derive(PartialEq)]
    enum At {
        Out,
        Ours,
        Base,
        Theirs,
    }
    let mut at = At::Out;
    let (mut ours, mut base, mut theirs): (Vec<&str>, Vec<&str>, Vec<&str>) = Default::default();
    let mut out = String::new();
    for l in text.lines() {
        match at {
            At::Out if l.starts_with("<<<<<<<") => at = At::Ours,
            At::Out => {
                out.push_str(l);
                out.push('\n');
            }
            At::Ours if l.starts_with("|||||||") => at = At::Base,
            // no base section: what each side did cannot be told
            At::Ours if l.starts_with("=======") => return None,
            At::Ours => ours.push(l),
            At::Base if l.starts_with("=======") => at = At::Theirs,
            At::Base => base.push(l),
            At::Theirs if l.starts_with(">>>>>>>") => {
                if base
                    .iter()
                    .any(|b| !ours.contains(b) && !theirs.contains(b))
                {
                    return None;
                }
                let kept = base
                    .iter()
                    .filter(|b| ours.contains(b) && theirs.contains(b));
                let new = ours.iter().chain(&theirs).filter(|r| !base.contains(r));
                let mut seen = BTreeSet::new();
                for r in kept.chain(new) {
                    if seen.insert(*r) {
                        out.push_str(r);
                        out.push('\n');
                    }
                }
                (ours, base, theirs) = Default::default();
                at = At::Out;
            }
            At::Theirs => theirs.push(l),
        }
    }
    (at == At::Out).then_some(out)
}

/// The rebase, where the repository declares land-regen and `on` is true.
pub fn rebase(dir: &Path, on: bool) -> Result<(), Stop> {
    if !on || !declares(dir, "land-regen") {
        return Ok(());
    }
    let om = format!("origin/{}", default_branch(dir));
    let om = om.as_str();
    if !git(dir, &["rev-parse", "-q", "--verify", om]).ok {
        return Ok(());
    }
    if git_says(dir, &["merge-base", om, "HEAD"]) == git_says(dir, &["rev-parse", om]) {
        return Ok(());
    }
    if !git_says(dir, &["status", "--porcelain"]).is_empty() {
        eprintln!("land: the tree holds uncommitted work - not rebased");
        return Ok(());
    }
    if git(dir, &["rebase", "-q", om]).ok {
        if !run("make", &["-s", "land-regen"], dir).ok {
            return Err(Stop::refuse(
                "land: make land-regen failed after the rebase - nothing pushed",
            ));
        }
    } else {
        let mut n = 0;
        while rebasing(dir) {
            n += 1;
            if n > 60 {
                return Err(abort(
                    dir,
                    "land: rebase did not settle - undone, nothing pushed".into(),
                ));
            }
            let mut settled: Vec<String> = Vec::new();
            for f in git_says(dir, &["diff", "--name-only", "--diff-filter=U"]).lines() {
                if f.starts_with("data/") && f.ends_with(".json") {
                    // marked again with its base, so that an addition is told from a removal; a file one side
                    // deleted has nothing to settle: that conflict is real
                    let real = || {
                        format!("land: {f} conflicts with main for real - the rebase is undone, rebase by hand - nothing pushed")
                    };
                    if !both_sides(dir, f)
                        || !git(dir, &["checkout", "-q", "--conflict=diff3", "--", f]).ok
                    {
                        return Err(abort(dir, real()));
                    }
                    let Some(rows) = std::fs::read_to_string(dir.join(f))
                        .ok()
                        .and_then(|t| settle_rows(&t))
                    else {
                        return Err(abort(dir, real()));
                    };
                    if std::fs::write(dir.join(f), rows).is_err() || !git(dir, &["add", "--", f]).ok
                    {
                        return Err(abort(
                            dir,
                            format!("land: {f} could not be written in the rebase - undone, nothing pushed"),
                        ));
                    }
                } else if settles_as_page(dir, f) && both_sides(dir, f) {
                    // main's side now, the branch's records' share by the regeneration below
                    if !git(dir, &["checkout", "-q", "--ours", "--", f]).ok
                        || !git(dir, &["add", "--", f]).ok
                    {
                        return Err(abort(dir, format!("land: {f} could not be settled in the rebase - undone, nothing pushed")));
                    }
                    settled.push(f.to_string());
                } else {
                    return Err(abort(dir, format!("land: {f} conflicts with main for real - the rebase is undone, rebase by hand - nothing pushed")));
                }
            }
            if !run("make", &["-s", "land-regen"], dir).ok {
                return Err(abort(
                    dir,
                    "land: make land-regen failed in the rebase - undone, nothing pushed".into(),
                ));
            }
            // a page main's side was taken for must come back regenerated: one the regeneration leaves as main
            // had it is not generated here, and taking main's would drop the branch's change to it
            if let Some(f) = settled
                .iter()
                .find(|f| git(dir, &["diff", "--quiet", "HEAD", "--", f]).ok)
            {
                return Err(abort(dir, format!("land: {f} conflicts with main and make land-regen does not write it - the rebase is undone, rebase by hand - nothing pushed")));
            }
            git(dir, &["add", "-A"]);
            super::proc::run_env(
                "git",
                &["rebase", "--continue"],
                dir,
                &[("GIT_EDITOR", "true")],
            );
        }
    }
    if !git_says(dir, &["status", "--porcelain"]).is_empty() {
        commit_all(dir, "chore: regenerate after the rebase");
    }
    println!("land: rebased on {om}, its records kept and its pages regenerated (make land-regen)");
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn rows_of_both_sides_kept_once() {
        // both sides added after r2: kept, each once
        let t = "{\"id\":\"r1\"}\n<<<<<<< HEAD\n{\"id\":\"r2\"}\n{\"id\":\"theirs\"}\n||||||| base\n{\"id\":\"r2\"}\n=======\n{\"id\":\"r2\"}\n{\"id\":\"mine\"}\n>>>>>>> x\n";
        assert_eq!(
            super::settle_rows(t).as_deref(),
            Some("{\"id\":\"r1\"}\n{\"id\":\"r2\"}\n{\"id\":\"theirs\"}\n{\"id\":\"mine\"}\n")
        );
    }

    #[test]
    fn a_row_removed_on_one_side_and_changed_on_the_other_is_real() {
        let t = "<<<<<<< HEAD\n{\"id\":\"r2\",\"done\":true}\n||||||| base\n{\"id\":\"r2\"}\n=======\n>>>>>>> x\n";
        assert_eq!(super::settle_rows(t), None);
        // changed on both sides: real too, never two lines with one key
        let t = "<<<<<<< HEAD\n{\"id\":\"r2\",\"a\":1}\n||||||| base\n{\"id\":\"r2\"}\n=======\n{\"id\":\"r2\",\"b\":1}\n>>>>>>> x\n";
        assert_eq!(super::settle_rows(t), None);
        // no base section: cannot be told
        let t = "<<<<<<< HEAD\n{\"id\":\"a\"}\n=======\n{\"id\":\"b\"}\n>>>>>>> x\n";
        assert_eq!(super::settle_rows(t), None);
    }

    #[test]
    fn neighbouring_changes_settle_as_three_way() {
        let r = |s: &str| format!("{{\"id\":\"{s}\"}}");
        let hunk = |ours: &[String], base: &[String], theirs: &[String]| {
            format!(
                "<<<<<<< HEAD\n{}||||||| base\n{}=======\n{}>>>>>>> x\n",
                ours.iter().map(|l| format!("{l}\n")).collect::<String>(),
                base.iter().map(|l| format!("{l}\n")).collect::<String>(),
                theirs.iter().map(|l| format!("{l}\n")).collect::<String>()
            )
        };
        let r2e = "{\"id\":\"r2\",\"e\":1}".to_string();
        // main edits r2, the branch adds r3 beside it: the edit and the row
        let t = hunk(std::slice::from_ref(&r2e), &[r("r2")], &[r("r2"), r("r3")]);
        assert_eq!(
            super::settle_rows(&t),
            Some(format!("{r2e}\n{}\n", r("r3")))
        );
        // main removes r2, the branch adds r3 beside it: r2 stays removed
        let t = hunk(&[], &[r("r2")], &[r("r2"), r("r3")]);
        assert_eq!(super::settle_rows(&t), Some(format!("{}\n", r("r3"))));
        // two hunks in one file, and an empty base (both sides created the rows)
        let t = format!(
            "{}{}\n{}",
            hunk(&[r("a")], &[], &[r("b")]),
            r("mid"),
            hunk(&[r("c")], &[], &[r("c")])
        );
        assert_eq!(
            super::settle_rows(&t),
            Some(format!(
                "{}\n{}\n{}\n{}\n",
                r("a"),
                r("b"),
                r("mid"),
                r("c")
            ))
        );
        // an unclosed hunk: real
        assert_eq!(super::settle_rows("<<<<<<< HEAD\n{}\n"), None);
    }
}
