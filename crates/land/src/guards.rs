//! What land refuses before anything is pushed (poka-yoke: the tool makes the mistake impossible instead of
//! asking for care): work done by hand not recorded, a change without its glimpse, a change that puts back what
//! main changed or takes out what main landed lately, a workflow actionlint refuses, a title that is not a
//! conventional commit. Each carried over from the shell land, its tests with it (tests/land/guard.sh).
use super::proc::{commit_all, default_branch, git, git_says, run_env};
use super::Stop;
use std::collections::BTreeSet;
use std::path::Path;

/// origin's default branch as a revision - `origin/main`, `origin/master` (main in the texts below means it).
fn origin_main(dir: &Path) -> String {
    format!("origin/{}", default_branch(dir))
}

/// `^[a-z]+(\([a-z0-9._/-]+\))?!?: .+` - a conventional commit title (the guard and the squash title read it alike).
pub fn conventional(t: &str) -> bool {
    let b = t.as_bytes();
    let mut i = 0;
    while i < b.len() && b[i].is_ascii_lowercase() {
        i += 1;
    }
    if i == 0 {
        return false;
    }
    if b.get(i) == Some(&b'(') {
        let start = i + 1;
        let mut j = start;
        while j < b.len()
            && (b[j].is_ascii_lowercase() || b[j].is_ascii_digit() || b"._/-".contains(&b[j]))
        {
            j += 1;
        }
        if j == start || b.get(j) != Some(&b')') {
            return false;
        }
        i = j + 1;
    }
    if b.get(i) == Some(&b'!') {
        i += 1;
    }
    b.get(i) == Some(&b':') && b.get(i + 1) == Some(&b' ') && b.len() > i + 2
}

/// `--manual "ACTION"`: each recorded with `ocoeco manual` in the same change, then committed.
pub fn record_manual(dir: &Path, branch: &str, hands: &[String]) -> Result<(), Stop> {
    if hands.is_empty() {
        return Ok(());
    }
    for a in hands.iter().filter(|a| !a.is_empty()) {
        let o = run_env("ocoeco", &["manual", a], dir, &[("OCOECO_CHANGE", branch)]);
        if !o.ok {
            return Err(Stop::refuse("land: manual work not recorded - nothing landed (a repository without a manual_work table lands with --no-manual)"));
        }
    }
    if commit_all(dir, "docs: manual work recorded") {
        println!("land: manual work recorded in this change");
    }
    Ok(())
}

/// A change carries its glimpses: in a repository that records them (oco.toml's `glimpses = "FILE"`), every change
/// says what was done, each linked by a `Glimpse:` trailer to a row of that file.
pub fn glimpses(dir: &Path) -> Result<(), Stop> {
    let Ok(oco) = std::fs::read_to_string(dir.join("oco.toml")) else {
        return Ok(());
    };
    let Some(file) = oco.lines().find_map(|l| {
        l.strip_prefix("glimpses = \"")
            .and_then(|r| r.strip_suffix('"'))
            .filter(|v| !v.is_empty() && !v.contains('"') && !v.contains('@'))
    }) else {
        return Ok(());
    };
    let log = git_says(
        dir,
        &["log", "--format=%B", &format!("{}..HEAD", origin_main(dir))],
    );
    let ids: BTreeSet<&str> = log
        .lines()
        .filter_map(|l| l.strip_prefix("Glimpse: "))
        .collect();
    if ids.is_empty() {
        return Err(Stop::refuse("land: this change carries no glimpse - say what was done (ocoeco glimpse \"...\"), then commit with ocoeco commit - nothing pushed"));
    }
    let rows = std::fs::read_to_string(dir.join(file)).unwrap_or_default();
    for g in ids {
        if !rows.contains(&format!("\"id\":\"{g}\"")) {
            return Err(Stop::refuse(format!(
                "land: the glimpse {g} is not in {file} - nothing pushed"
            )));
        }
    }
    Ok(())
}

fn exists(dir: &Path, rev: &str) -> bool {
    git(dir, &["rev-parse", "-q", "--verify", rev]).ok
}

fn lines_of(dir: &Path, rev_path: &str) -> Option<BTreeSet<String>> {
    let o = git(dir, &["show", rev_path]);
    o.ok.then(|| o.stdout.lines().map(String::from).collect())
}

fn long(l: &str) -> bool {
    l.chars().count() >= 8
}

/// A change that puts back what main changed since its branch was cut: for each file the change modifies, a line
/// main dropped since the merge base that the change still carries and main no longer has.
pub fn puts_back(dir: &Path, revert_ok: bool) -> Result<(), Stop> {
    let om = origin_main(dir);
    let om = om.as_str();
    if revert_ok || !exists(dir, om) {
        return Ok(());
    }
    let base = git(dir, &["merge-base", om, "HEAD"]);
    if !base.ok || base.stdout == git_says(dir, &["rev-parse", om]) {
        return Ok(());
    }
    let base = base.stdout;
    let mut reverted = Vec::new();
    for f in git_says(
        dir,
        &["diff", "--name-only", "--diff-filter=M", &base, "HEAD"],
    )
    .lines()
    {
        if git(dir, &["diff", "--quiet", &base, om, "--", f]).ok {
            continue;
        }
        let diff = git_says(dir, &["diff", "-U0", "--no-color", &base, om, "--", f]);
        let head = lines_of(dir, &format!("HEAD:{f}")).unwrap_or_default();
        let main = lines_of(dir, &format!("{om}:{f}")).unwrap_or_default();
        let dropped = diff
            .lines()
            .filter(|l| !l.starts_with("--- "))
            .filter_map(|l| l.strip_prefix('-'));
        if dropped
            .filter(|l| long(l))
            .any(|l| head.contains(l) && !main.contains(l))
        {
            reverted.push(f.to_string());
        }
    }
    if reverted.is_empty() {
        return Ok(());
    }
    Err(Stop::refuse(format!("land: this change puts back lines that main changed since it was cut (rebase on {om}, read git diff --stat {om}...HEAD; LAND_REVERT_OK=1 if meant) - nothing pushed:\n{}", reverted.join("\n"))))
}

/// The lines a diff takes out with nothing put in their place (a hunk `@@ -a,b +c,0 @@`).
fn purely_removed(diff: &str) -> Vec<&str> {
    let mut pure = false;
    let mut out = Vec::new();
    for l in diff.lines() {
        if let Some(h) = l.strip_prefix("@@ -") {
            // past "-a,b +c": what is left starts ",0 " when nothing was put in
            let after_minus = h.split_once(" +").map(|(_, r)| r).unwrap_or("");
            let rest = after_minus.trim_start_matches(|c: char| c.is_ascii_digit());
            pure = rest.starts_with(",0 ");
            continue;
        }
        if l.starts_with("--- ") {
            continue;
        }
        if let Some(r) = l.strip_prefix('-') {
            if pure {
                out.push(r);
            }
        }
    }
    out
}

/// A change built on a stale tree takes recent landings back out: its own diff removes lines, deletes or re-adds
/// files that main gained in its last `window` commits. A `Takes-out: PATH` line in a commit message names a file
/// taken out on purpose; a Cargo.lock changed beside a Cargo.toml in its folder or under it follows the manifest;
/// in a repository that renders its pages (`make land-regen`), a changed page (docs/**/*.md) follows its records.
pub fn stale_tree(dir: &Path, revert_ok: bool, window: u32) -> Result<(), Stop> {
    let om = origin_main(dir);
    let om = om.as_str();
    if revert_ok || !exists(dir, om) {
        return Ok(());
    }
    let base = git(dir, &["merge-base", om, "HEAD"]);
    if !base.ok {
        return Ok(());
    }
    let base = base.stdout;
    let recent = {
        let r = git(
            dir,
            &["rev-parse", "-q", "--verify", &format!("{om}~{window}")],
        );
        if r.ok {
            r.stdout
        } else {
            git_says(dir, &["rev-list", "--max-parents=0", om])
                .lines()
                .last()
                .unwrap_or("")
                .to_string()
        }
    };
    let span = format!("{recent}..{om}");
    let log = git_says(dir, &["log", "--format=%B", &format!("{base}..HEAD")]);
    let declared: BTreeSet<&str> = log
        .lines()
        .filter_map(|l| l.strip_prefix("Takes-out: "))
        .collect();
    let changed = git_says(dir, &["diff", "--name-only", &base, "HEAD"]);
    let manifests: Vec<&str> = changed
        .lines()
        .filter(|f| *f == "Cargo.toml" || f.ends_with("/Cargo.toml"))
        .collect();
    let renders = super::regen::renders_pages(dir);
    let mut taken = Vec::new();
    for line in git_says(
        dir,
        &["diff", "--name-status", "--no-renames", &base, "HEAD"],
    )
    .lines()
    {
        let Some((st, f)) = line.split_once('\t') else {
            continue;
        };
        if declared.contains(f) {
            continue;
        }
        // a page rendered from data/ follows its records: a renewed row moves within it (docs #1340), and the
        // records' own change is what is judged
        if st == "M" && renders && super::regen::settles_as_page(dir, f) {
            continue;
        }
        if st == "M" && f == "Cargo.lock" && !manifests.is_empty() {
            continue;
        }
        if st == "M" && f.ends_with("/Cargo.lock") {
            let folder = &f[..f.len() - "Cargo.lock".len()];
            if manifests.iter().any(|m| m.starts_with(folder)) {
                continue;
            }
        }
        let touched_by = |filter: &str| {
            !git_says(dir, &["log", filter, "--format=%h", "-1", &span, "--", f]).is_empty()
        };
        match st {
            "D" if touched_by("--diff-filter=A") => {
                taken.push(format!("{f} (deleted; main added it recently)"))
            }
            "A" if touched_by("--diff-filter=D") => {
                taken.push(format!("{f} (added back; main deleted it recently)"))
            }
            "M" => {
                let added_diff =
                    git_says(dir, &["diff", "-U0", "--no-color", &recent, om, "--", f]);
                let main_added: BTreeSet<&str> = added_diff
                    .lines()
                    .filter(|l| !l.starts_with("+++ "))
                    .filter_map(|l| l.strip_prefix('+'))
                    .collect();
                let own = git_says(dir, &["diff", "-U0", "--no-color", &base, "HEAD", "--", f]);
                let n = purely_removed(&own)
                    .into_iter()
                    .filter(|l| long(l) && main_added.contains(l))
                    .count();
                if n >= 3 {
                    taken.push(format!("{f} ({n} lines main added recently are removed)"));
                }
            }
            _ => {}
        }
    }
    if taken.is_empty() {
        return Ok(());
    }
    Err(Stop::refuse(format!("land: this change takes out what main landed in its last {window} commits - a branch on a stale tree? (rebase on {om} and read git diff --stat {om}...HEAD; a file taken out on purpose is named by a `Takes-out: PATH` line in a commit message, or LAND_REVERT_OK=1 for all) - nothing pushed:\n{}", taken.join("\n"))))
}

/// A workflow the change touches passes actionlint (where actionlint is installed); every commit title is a
/// conventional commit of at most 100 characters, of the standard types where the repository has commitlint.
pub fn workflows_and_titles(dir: &Path) -> Result<(), Stop> {
    let om = origin_main(dir);
    if !exists(dir, &om) {
        return Ok(());
    }
    let wf: Vec<String> = git_says(
        dir,
        &[
            "diff",
            "--name-only",
            "--diff-filter=d",
            &format!("{om}...HEAD"),
        ],
    )
    .lines()
    .filter(|f| {
        f.starts_with(".github/workflows/") && (f.ends_with(".yml") || f.ends_with(".yaml"))
    })
    .map(String::from)
    .collect();
    if !wf.is_empty() && super::proc::run("sh", &["-c", "command -v actionlint"], dir).ok {
        let mut args = vec!["-shellcheck="];
        args.extend(wf.iter().map(String::as_str));
        let ok = std::process::Command::new("actionlint")
            .args(&args)
            .current_dir(dir)
            .status()
            .is_ok_and(|s| s.success());
        if !ok {
            return Err(Stop::refuse(
                "land: a workflow does not pass actionlint - nothing pushed",
            ));
        }
    }
    let strict = std::fs::read_dir(dir).is_ok_and(|rd| {
        rd.flatten().any(|e| {
            let n = e.file_name().to_string_lossy().to_string();
            n.starts_with("commitlint.config.") || n.starts_with(".commitlintrc")
        })
    });
    let mut bad = Vec::new();
    for t in git_says(dir, &["log", "--format=%s", &format!("{om}..HEAD")]).lines() {
        let n = t.chars().count();
        if n > 100 {
            bad.push(format!(
                "a commit title is {n} characters, at most 100: {t}"
            ));
            continue;
        }
        if !conventional(t) {
            bad.push(format!("not a conventional commit title: {t}"));
            continue;
        }
        if strict {
            let ty = t.split(['(', ':', '!']).next().unwrap_or("");
            const STANDARD: &[&str] = &[
                "build", "chore", "ci", "docs", "feat", "fix", "perf", "refactor", "revert",
                "style", "test",
            ];
            if !STANDARD.contains(&ty) {
                bad.push(format!(
                    "this repository allows the standard commit types only, not '{ty}': {t}"
                ));
            }
        }
    }
    if bad.is_empty() {
        return Ok(());
    }
    Err(Stop::refuse(format!(
        "land: {} - nothing pushed",
        bad.join("\n")
    )))
}

crate::realises!(
    crate::ideas::D_2026_12_09_EVERY_PROJECT_0BSD_SAID_ONCE,
    "59c71734e3d7dbd6"
);

/// The two marks a file's licence is imprinted with, spelt apart so this file carries neither.
const LICENCE_MARKS: [&str; 2] = [
    concat!("SPDX-", "License-Identifier:"),
    concat!("SPDX-", "FileCopyrightText:"),
];

/// The comment leaders a licence mark follows, longest first so `//` is taken before `/`.
const COMMENT_LEADERS: [&str; 13] = [
    "<!--", "(*", "{-", "/*", "//", "--", ";;", ".\\\"", "..", "#", "*", ";", "%",
];

/// A line that imprints a licence mark: bare, or after one comment leader (`#`, `//`, `/*`, `*`, `--`, `;`, `%`,
/// `<!--`, `..`, `(*`, `{-`, `.\"`), it begins with one of the marks. A line that only speaks of a mark
/// mid-sentence, or a markdown bullet naming one, is no mark.
fn imprints_a_licence(line: &str) -> bool {
    let line = line.trim_start();
    let body = COMMENT_LEADERS
        .iter()
        .find_map(|l| line.strip_prefix(l))
        .unwrap_or(line)
        .trim_start();
    LICENCE_MARKS.iter().any(|m| body.starts_with(m))
}

/// A file whose lines are another diff (a patch headed upstream): its marks belong to the code it patches.
fn a_patch(path: &str) -> bool {
    path.ends_with(".patch") || path.ends_with(".diff")
}

/// git's answer, or land stops: a guard that cannot read the change does not let it through.
fn git_or_stop(dir: &Path, args: &[&str]) -> Result<String, Stop> {
    let o = git(dir, args);
    if o.ok {
        Ok(o.stdout)
    } else {
        Err(Stop::refuse(format!(
            "land: git {} failed ({}) - the licence-mark guard could not read the change; nothing pushed",
            args.join(" "),
            o.stderr
        )))
    }
}

/// The lines a file's diff adds: the `+` lines inside its hunks (after its first `@@`), so a header never counts and
/// a content line beginning `++` does.
fn added_lines(diff: &str) -> Vec<&str> {
    diff.lines()
        .skip_while(|l| !l.starts_with("@@"))
        .filter(|l| !l.starts_with("@@"))
        .filter_map(|l| l.strip_prefix('+'))
        .collect()
}

/// A path that is a licence system's own file: REUSE.toml, or one under .reuse/ or LICENSES/.
fn a_licence_system_file(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name == "REUSE.toml"
        || path.starts_with(".reuse/")
        || path.starts_with("LICENSES/")
        || path.contains("/.reuse/")
        || path.contains("/LICENSES/")
}

crate::realises!(
    crate::ideas::D_2026_12_08_A_REFUSED_SCHEMA_ESCALATES_TO_ITS_PRODUCER,
    "39f8498fae9697b0"
);
crate::realises!(crate::ideas::P_24_A_CHECK_MUST_STOP, "fbff63842baf8740");
/// A data file the branch adds or changes since the default branch that names no schema or is off it (ideal-agent
/// schemas; the canon's practice schema-from-the-types), checked by land itself at the repository's top - not by the
/// guard guessing land's folder from a shell line (the Top, 2026-12-24: `land 2>&1` was checked in a folder named
/// `2>&1` and let through). Offline; a check that cannot run stops the land and says why (practice 24). Each refused
/// file names its producer, to escalate to (decision 2026-12-08-a-refused-schema-escalates-to-its-producer).
/// LAND_SCHEMA_OK=1 lands it anyway, deliberately.
pub fn schemas(dir: &Path, schema_ok: bool) -> Result<(), Stop> {
    if schema_ok {
        return Ok(());
    }
    let top = git_says(dir, &["rev-parse", "--show-toplevel"]);
    let top = if top.is_empty() {
        dir.to_path_buf()
    } else {
        std::path::PathBuf::from(top)
    };
    let base = format!("origin/{}", default_branch(&top));
    // only what the branch commits: a file only in the tree (a report a check left) is not the landing's
    let (asked, findings) = crate::schemas::check_branch(
        &top,
        &base,
        crate::schemas::Reach::Offline,
        &crate::producers::known(),
    )
    .map_err(|e| {
        Stop::refuse(format!(
            "land: the schema check could not run in {}: {e:#} - nothing pushed (LAND_SCHEMA_OK=1 lands without it, deliberately)",
            top.display()
        ))
    })?;
    if findings.iter().any(|f| f.refused) {
        return Err(Stop::refuse(format!(
            "land: {}Escalate each to its producer's owner as said - a message, or an upstream item naming the \
             producer - so the work goes where it belongs (decision \
             2026-12-08-a-refused-schema-escalates-to-its-producer). LAND_SCHEMA_OK=1 lands it anyway, \
             deliberately: name the producer's item in the commit - nothing pushed",
            crate::schemas::report(asked, &findings)
        )));
    }
    Ok(())
}

/// A change that imprints a licence (decision 2026-12-09-every-project-0bsd-said-once): its own diff adds a line
/// carrying a licence mark, or adds a licence system's file. The licence is said once, at the root; others' code
/// keeping its own terms lands with LAND_LICENCE_MARK_OK=1.
pub fn licence_marks(dir: &Path, mark_ok: bool) -> Result<(), Stop> {
    if mark_ok || !exists(dir, "origin/main") {
        return Ok(());
    }
    let base = git(dir, &["merge-base", "origin/main", "HEAD"]);
    if !base.ok {
        return Ok(());
    }
    let base = base.stdout;
    // -z: paths unquoted, whatever their letters; --no-renames: a file moved into place is added there
    let names = |filter: &str| {
        git_or_stop(
            dir,
            &[
                "diff",
                "--name-only",
                "-z",
                "--no-renames",
                filter,
                &base,
                "HEAD",
            ],
        )
    };
    let mut bad: BTreeSet<String> = names("--diff-filter=A")?
        .split('\0')
        .filter(|f| a_licence_system_file(f))
        .map(|f| format!("{f} (a licence system's file)"))
        .collect();
    for f in names("--diff-filter=AM")?.split('\0') {
        if f.is_empty() || a_patch(f) {
            continue;
        }
        let diff = git_or_stop(
            dir,
            &[
                "diff",
                "-U0",
                "--no-color",
                "--no-ext-diff",
                "--no-renames",
                "--src-prefix=a/",
                "--dst-prefix=b/",
                &base,
                "HEAD",
                "--",
                f,
            ],
        )?;
        if added_lines(&diff).iter().any(|l| imprints_a_licence(l)) {
            bad.insert(format!("{f} (a licence mark)"));
        }
    }
    if bad.is_empty() {
        return Ok(());
    }
    Err(Stop::refuse(format!("land: this change imprints a licence - the licence is said once, in the root LICENSE (practice licence-said-once; LAND_LICENCE_MARK_OK=1 for others' code keeping its terms) - nothing pushed:\n{}", bad.into_iter().collect::<Vec<_>>().join("\n"))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_licence_mark_is_one_that_begins_a_line() {
        for l in [
            "// SPDX-License-Identifier: MIT",
            "# SPDX-FileCopyrightText: 2026 grenudi",
            " * SPDX-License-Identifier: 0BSD",
            "/* SPDX-License-Identifier: GPL-2.0-only */",
            "<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->",
            "-- SPDX-License-Identifier: MIT",
            ";; SPDX-License-Identifier: MIT",
            "SPDX-License-Identifier: MIT",
        ] {
            assert!(imprints_a_licence(l), "{l}");
        }
        for l in [
            "no SPDX-License-Identifier line in a file",
            "let m = \"SPDX-License-Identifier:\";",
            "SPDX-License-Identifier = \"MIT\"",
            "// the licence is 0BSD",
            "- SPDX-License-Identifier: is a mark we never write",
        ] {
            assert!(!imprints_a_licence(l), "{l}");
        }
    }

    #[test]
    fn added_lines_are_the_hunks_plus_lines() {
        let d = "diff --git a/x b/x\n--- a/x\n+++ b/x\n@@ -0,0 +1,2 @@\n+one\n++ two\n";
        assert_eq!(added_lines(d), vec!["one", "+ two"]);
        assert!(a_patch("upstream/linux/x/0001-a.patch"));
        assert!(!a_patch("src/patch.rs"));
    }

    #[test]
    fn a_licence_systems_files() {
        for p in [
            "REUSE.toml",
            "sub/REUSE.toml",
            ".reuse/dep5",
            "LICENSES/MIT.txt",
            "a/LICENSES/x",
        ] {
            assert!(a_licence_system_file(p), "{p}");
        }
        for p in ["LICENSE", "README.md", "src/licenses.rs"] {
            assert!(!a_licence_system_file(p), "{p}");
        }
    }

    #[test]
    fn conventional_titles_as_the_shell_regex_reads_them() {
        for t in [
            "feat: a",
            "fix(x): y",
            "feat(a.b/c-d_e): z",
            "feat!: breaking",
            "fix(x)!: y",
        ] {
            assert!(conventional(t), "{t}");
        }
        for t in [
            "builder/x-y",
            "Feat: a",
            "feat:a",
            "feat: ",
            "feat(): a",
            "feat(X): a",
            ": a",
        ] {
            assert!(!conventional(t), "{t}");
        }
    }

    #[test]
    fn purely_removed_lines_only() {
        let d = "--- a/y\n+++ b/y\n@@ -1,2 +0,0 @@\n-gone one\n-gone two\n@@ -5 +3 @@\n-changed\n+changed again\n";
        assert_eq!(purely_removed(d), vec!["gone one", "gone two"]);
    }
}
