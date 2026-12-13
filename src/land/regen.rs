//! Records appended one line at a time (tad's data/*.json) and pages generated from them (docs/*.md) conflict on
//! every rebase though nothing real does. A repository that declares `make land-regen` has its branch rebased by
//! land when main moved: data/*.json settle by keeping both sides' lines, generated pages by taking main's and
//! regenerating, then `make land-regen` once more. Any other conflict is real: the rebase is undone and the branch
//! left as it was (tests/land/regen.sh).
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

/// A page such a repository generates from data/: docs/**/*.md. Its lines follow its records, so what it gains or
/// loses is judged by the records' own change, never by the page's.
pub fn generated_page(path: &str) -> bool {
    path.starts_with("docs/") && path.ends_with(".md")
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

/// Keeps every line of both sides once, conflict markers taken out (awk's `!seen[$0]++`).
fn settle_rows(text: &str) -> String {
    let mut seen = BTreeSet::new();
    let mut out = String::new();
    for l in text.lines() {
        if l.starts_with("<<<<<<<") || l.starts_with("=======") || l.starts_with(">>>>>>>") {
            continue;
        }
        if seen.insert(l) {
            out.push_str(l);
            out.push('\n');
        }
    }
    out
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
            for f in git_says(dir, &["diff", "--name-only", "--diff-filter=U"]).lines() {
                if f.starts_with("data/") && f.ends_with(".json") {
                    // a file one side deleted has nothing to settle: that conflict is real
                    let Ok(text) = std::fs::read_to_string(dir.join(f)) else {
                        return Err(abort(dir, format!("land: {f} conflicts with main for real - the rebase is undone, rebase by hand - nothing pushed")));
                    };
                    if std::fs::write(dir.join(f), settle_rows(&text)).is_err() {
                        return Err(abort(
                            dir,
                            format!("land: {f} could not be written in the rebase - undone, nothing pushed"),
                        ));
                    }
                    git(dir, &["add", "--", f]);
                } else if generated_page(f) {
                    git(dir, &["checkout", "-q", "--ours", "--", f]);
                    git(dir, &["add", "--", f]);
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
        let t = "{\"id\":\"r1\"}\n<<<<<<< HEAD\n{\"id\":\"theirs\"}\n=======\n{\"id\":\"mine\"}\n>>>>>>> x\n";
        assert_eq!(
            super::settle_rows(t),
            "{\"id\":\"r1\"}\n{\"id\":\"theirs\"}\n{\"id\":\"mine\"}\n"
        );
    }
}
