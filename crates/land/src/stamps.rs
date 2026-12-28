//! The times of a fresh worktree's files, so cargo builds again only what a landing changes. cargo tells a changed
//! source from a built one by its file time, and a tree checked out anew has every file new: each check then built
//! all of the repository's own crates (lab-tools', 2026-12-28: 195 s, and 18 s when one file had changed).
//!
//! A check that passes on an old build is worse than a slow one, and cargo does not know every input: a second
//! module file, a clippy.toml that was not there, a file a build script or a macro reads and does not name. So a tree
//! gets its old times back only where it differs from the last one checked into the same cargo target in nothing but
//! files cargo follows by itself (Rust sources, Cargo.toml, Cargo.lock, Markdown), changed or added; those get a new
//! time. A file gone, or any other changed or added, a mode, a link, a source added beside one of the same module:
//! every file is new, as it was before this. What is left out: a build script or macro that reads such a file and
//! does not name it to cargo. So old times are given only where GitHub runs the same land-check, from nothing, on
//! every pull request, which land waits for before main moves (workflows.rs, check_runs_there_too).
//!
//! The record of the last tree lies in the target it speaks of, so they go together. It is out while a check runs: one
//! that is interrupted, or that touched something of the tree, leaves none, and the next check builds all of ours
//! anew. Only land's check builds there.
use super::proc::git;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

crate::realises!(
    crate::ideas::D_2026_12_28_UNCHANGED_FILES_KEEP_THEIR_TIME,
    "a775965550e450e9"
);

/// The record's name in the target.
const RECORD: &str = ".land-stamps";
/// What stands for a folder, whose object is no matter: what is in it stands for itself.
const FOLDER: &str = "folder";
/// What stands for a path of the tree that is not there.
const ABSENT: &str = "absent";

/// Per path: what it is (a file's mode and object as git has them, or a folder), and the time it was given, in
/// nanoseconds since 1970.
type Given = HashMap<String, (String, u64)>;

/// The last tree checked into a target, and a time no build in the target is later than.
#[derive(Default)]
struct Last {
    until: u64,
    given: Given,
}

/// A tree laid out for a check, its record not yet written.
pub(super) struct Laid {
    given: Given,
    /// Each path's inode and the time of its last change of any kind, which no program can set back.
    sealed: HashMap<String, (u64, i64, i64)>,
    at: u64,
    since: Instant,
}

fn clock() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64)
}

/// The tree checked out at `wt`: each path and what it is.
fn tree(wt: &Path) -> Result<Vec<(String, String)>, String> {
    let o = git(wt, &["ls-tree", "-r", "-t", "-z", "HEAD"]);
    if !o.ok {
        return Err(format!("git ls-tree: {}", super::proc::oneline(&o.stderr)));
    }
    Ok(o.stdout
        .split('\0')
        .filter_map(|line| {
            let (what, path) = line.split_once('\t')?;
            let what = if what.starts_with("040000") {
                FOLDER
            } else {
                what
            };
            Some((path.to_string(), what.to_string()))
        })
        .collect())
}

/// The record in `target`; one that is missing or does not read whole is none.
fn read(target: &Path) -> Option<Last> {
    let text = std::fs::read_to_string(target.join(RECORD)).ok()?;
    let mut lines = text.strip_suffix("\0end\0")?.split('\0');
    let until = lines.next()?.parse().ok()?;
    let given = lines
        .map(|line| {
            let (time, rest) = line.split_once(' ')?;
            let (what, path) = rest.split_once('\t')?;
            Some((path.to_string(), (what.to_string(), time.parse().ok()?)))
        })
        .collect::<Option<Given>>()?;
    Some(Last { until, given })
}

/// Whether cargo builds again by itself what a change of this file changes. Markdown is one: a crate's documentation
/// takes it in by include_str!, which cargo follows.
fn cargo_follows(path: &str) -> bool {
    path.ends_with(".rs")
        || path.ends_with(".md")
        || matches!(
            path.rsplit('/').next(),
            Some("Cargo.toml") | Some("Cargo.lock")
        )
}

/// The other file that the module of the source at `path` could be in: `a/mod.rs` for `a.rs`, and `a.rs` for
/// `a/mod.rs`. With both there rustc refuses the module; cargo, which knows of the first one only, builds nothing.
fn twin(path: &str) -> Option<String> {
    match path.strip_suffix("/mod.rs") {
        Some(folder) => Some(format!("{folder}.rs")),
        None => path.strip_suffix(".rs").map(|p| format!("{p}/mod.rs")),
    }
}

/// The time each path gets. `now` is later than every build in the target.
fn times(tree: Vec<(String, String)>, last: &Last, now: u64) -> Given {
    let mode = |what: &str| what.split(' ').next().unwrap_or_default().to_string();
    let here: HashSet<&str> = tree.iter().map(|(path, _)| path.as_str()).collect();
    let followed = |path: &str, what: &str| what.starts_with("100") && cargo_follows(path);
    let known = last.given.keys().all(|path| here.contains(path.as_str()))
        && tree.iter().all(|(path, what)| match last.given.get(path) {
            Some((was, _)) => {
                was == what || (mode(was) == mode(what) && (what == FOLDER || followed(path, what)))
            }
            None => {
                what == FOLDER
                    || (followed(path, what)
                        && !twin(path).is_some_and(|t| here.contains(t.as_str())))
            }
        });
    tree.into_iter()
        .map(|(path, what)| {
            let time = match last.given.get(&path) {
                Some((was, time)) if known && *was == what => *time,
                _ => now,
            };
            (path, (what, time))
        })
        .collect()
}

fn seal(at: &Path) -> Option<(u64, i64, i64)> {
    let m = std::fs::symlink_metadata(at).ok()?;
    Some((m.ino(), m.ctime(), m.ctime_nsec()))
}

/// Gives the files and folders of the fresh worktree `wt` their times for a check that builds into `target`, and
/// takes the record out until `settle` writes the new one; it is read only if `trust` says so. An error means that
/// nothing may be built there: the old record would outlive the builds it knows.
pub(super) fn lay(wt: &Path, target: &Path, trust: bool) -> Result<Laid, String> {
    let last = read(target).filter(|_| trust);
    match std::fs::remove_file(target.join(RECORD)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            return Err(format!("{}: {e}", target.join(RECORD).display()))
        }
        _ => {}
    }
    // later than every build there all the same when the clock was set back since: by the record, or where there is
    // none by the builds themselves
    let (last, latest) = match last {
        Some(last) => {
            let until = last.until;
            (last, until)
        }
        None => (Last::default(), newest(target)),
    };
    let at = clock().max(latest + 1);
    let since = Instant::now();
    let mut tree = tree(wt)?;
    for (path, what) in &mut tree {
        // not checked out (a sparse clone), or a name that is no UTF-8: as long as it stays so, nothing changes
        if seal(&wt.join(path)).is_none() {
            *what = ABSENT.into();
        }
    }
    let given = times(tree, &last, at);
    let mut sealed = HashMap::new();
    for (path, (what, time)) in &given {
        let place = wt.join(path);
        // a link and a submodule have no time of their own for cargo, which reads what they lead to
        if what == FOLDER || what.starts_with("100") {
            File::open(&place)
                .and_then(|f| f.set_modified(UNIX_EPOCH + Duration::from_nanos(*time)))
                .map_err(|e| format!("the time of {}: {e}", place.display()))?;
        }
        sealed.extend(seal(&place).map(|s| (path.clone(), s)));
    }
    Ok(Laid {
        given,
        sealed,
        at,
        since,
    })
}

/// The latest time of anything in `target`.
fn newest(target: &Path) -> u64 {
    let mut todo = vec![target.to_path_buf()];
    let mut latest = 0;
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() {
                todo.push(e.path());
            }
            let time = m.modified().ok();
            let time = time.and_then(|t| t.duration_since(UNIX_EPOCH).ok());
            latest = latest.max(time.map_or(0, |d| d.as_nanos() as u64));
        }
    }
    latest
}

/// After the check, passed or failed: records the tree it built from in `target`. Nothing is recorded when the check
/// touched something of the tree, even what it put back - a file, or a folder moved away with all in it: a build of
/// what was there in between may be in the target. Then the path it touched is given back.
pub(super) fn settle(wt: &Path, target: &Path, laid: &Laid) -> Option<String> {
    // by the clock that is never set back, too
    let until = clock().max(laid.at + laid.since.elapsed().as_nanos() as u64);
    let mut text = until.to_string();
    for (path, (what, time)) in &laid.given {
        if laid.sealed.get(path).copied() != seal(&wt.join(path)) {
            return Some(path.clone());
        }
        text.push_str(&format!("\0{time} {what}\t{path}"));
    }
    text.push_str("\0end\0");
    if target.is_dir() {
        // one that is not written whole does not read
        let _ = std::fs::write(target.join(RECORD), text);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(files: &[(&str, &str)]) -> Vec<(String, String)> {
        files
            .iter()
            .map(|(p, w)| (p.to_string(), w.to_string()))
            .collect()
    }

    fn after(files: &[(&str, &str)], last: &Last, now: u64) -> Last {
        Last {
            until: now,
            given: times(tree(files), last, now),
        }
    }

    const ONE: &str = "100644 blob 1";
    const TWO: &str = "100644 blob 2";

    #[test]
    fn a_source_keeps_its_time_only_while_it_stays_the_same() {
        let one = after(&[("a.rs", ONE), ("b.rs", ONE)], &Last::default(), 10);
        let two = after(&[("a.rs", TWO), ("b.rs", ONE)], &one, 20);
        assert_eq!((two.given["a.rs"].1, two.given["b.rs"].1), (20, 10));
        // back to what it was in the first tree: the builds in the target are the second's
        let three = after(&[("a.rs", ONE), ("b.rs", ONE)], &two, 30);
        assert_eq!((three.given["a.rs"].1, three.given["b.rs"].1), (30, 10));
    }

    #[test]
    fn a_change_cargo_may_not_follow_makes_every_file_new() {
        let was = [
            ("a.rs", ONE),
            ("s", FOLDER),
            ("s/data.txt", ONE),
            ("s/link.rs", "120000 blob 1"),
            ("s/Cargo.toml", ONE),
        ];
        let one = after(&was, &Last::default(), 10);
        type Tree = Vec<(&'static str, &'static str)>;
        let kept = |change: &dyn Fn(&mut Tree)| {
            let mut now = was.to_vec();
            change(&mut now);
            after(&now, &one, 20).given["a.rs"].1 == 10
        };
        assert!(kept(&|_| {}), "the same tree");
        assert!(kept(&|t| t[4].1 = TWO), "a Cargo.toml's contents");
        assert!(!kept(&|t| t[2].1 = TWO), "a file of another kind");
        assert!(!kept(&|t| t[3].1 = "120000 blob 2"), "a link");
        assert!(!kept(&|t| t[4].1 = "100755 blob 1"), "a mode");
        assert!(kept(&|t| t.push(("b/mod.rs", ONE))), "a source added");
        assert!(!kept(&|t| t.push(("a/mod.rs", ONE))), "a.rs twice");
        assert!(!kept(&|t| t.push(("clippy.toml", ONE))), "one added");
        assert!(
            !kept(&|t| t.push(("l.rs", "120000 blob 1"))),
            "a link added"
        );
        assert!(!kept(&|t| t.truncate(4)), "one gone");
        assert!(!kept(&|t| t[2].0 = "s/other.txt"), "one renamed");
    }

    /// A clock set back: a time later than every build all the same; and what is laid out is what is recorded.
    #[test]
    fn a_new_file_is_later_than_every_build_whatever_the_clock_says() {
        let dir = std::env::temp_dir().join(format!("land-stamps-clock-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (wt, target) = (dir.join("wt"), dir.join("target"));
        std::fs::create_dir_all(wt.join("s")).unwrap();
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(wt.join("s/a.rs"), "1").unwrap();
        let who = ["-c", "user.name=t", "-c", "user.email=t@example.test"];
        for args in [
            &["init", "-q"][..],
            &["add", "."],
            &[&who[..], &["commit", "-qm", "one"]].concat(),
        ] {
            assert!(git(&wt, args).ok);
        }
        let hour = 3_600_000_000_000;
        let later = clock() + hour;
        std::fs::write(target.join(RECORD), format!("{later}\0end\0")).unwrap();
        let laid = lay(&wt, &target, true).unwrap();
        assert!(read(&target).is_none(), "the record stayed while it runs");
        let time = |p: &str| {
            let m = std::fs::metadata(wt.join(p)).unwrap();
            m.mtime() as u64 * 1_000_000_000 + m.mtime_nsec() as u64
        };
        assert!(time("s/a.rs") > later && time("s") > later);
        assert_eq!(settle(&wt, &target, &laid), None);
        let last = read(&target).unwrap();
        assert!(last.until > later);
        assert_eq!(last.given["s/a.rs"].1, time("s/a.rs"));
        // a folder moved away and back holds its files as they were: only it tells
        std::fs::rename(wt.join("s"), wt.join("aside")).unwrap();
        std::fs::rename(wt.join("aside"), wt.join("s")).unwrap();
        assert_eq!(settle(&wt, &target, &laid).as_deref(), Some("s"));
        lay(&wt, &target, true).unwrap();
        assert!(read(&target).is_none(), "interrupted");
        settle(&wt, &target, &lay(&wt, &target, true).unwrap());
        lay(&wt, &target, false).unwrap();
        assert!(read(&target).is_none(), "not trusted, so not kept");
        // a sparse clone's worktree lacks files of the tree: the same as long as it does, and new when it comes
        let others = |stop: bool| {
            let laid = lay(&wt, &target, true).unwrap();
            if stop {
                return laid.given["s"].1 < laid.at;
            }
            assert_eq!(settle(&wt, &target, &laid), None);
            laid.given["s"].1 < laid.at
        };
        std::fs::remove_file(wt.join("s/a.rs")).unwrap();
        others(false);
        assert!(others(false), "still absent");
        std::fs::write(wt.join("s/a.rs"), "1").unwrap();
        assert!(!others(true), "it came");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_record_that_does_not_read_whole_is_none() {
        let dir = std::env::temp_dir().join(format!("land-stamps-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let whole = format!("20\x0010 {ONE}\ta b\0end\0");
        std::fs::write(dir.join(RECORD), &whole).unwrap();
        let last = read(&dir).expect("a whole one");
        assert_eq!((last.until, &last.given["a b"].0[..]), (20, ONE));
        std::fs::write(dir.join(RECORD), &whole[..whole.len() - 1]).unwrap();
        assert!(read(&dir).is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
