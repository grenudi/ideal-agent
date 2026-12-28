//! What cargo built in a worktree, and its end (practice 48): a landing leaves nothing behind that nobody needs
//! (lab-tools' owner, 2026-12-28: 2 to 20 GB per worktree stayed on disk until the worktree was removed). land drops
//! it once the branch is on main; ideal-agent's daily prune drops it in a worktree whose branch waits.
//!
//! Only what cargo can make again: a real folder that git ignores and that holds cargo's own `.rustc_info.json`.
use super::proc::{git, git_says};
use std::path::{Path, PathBuf};

crate::realises!(
    crate::ideas::P_48_EVERY_LIMIT_HAS_AN_OWNER,
    "a44ecadd70937dc6"
);
crate::realises!(
    crate::ideas::D_2026_12_28_A_LANDING_LEAVES_NO_BUILDS,
    "647a66de742e2bab"
);

/// The profiles a cargo target holds builds of, each with its target triple when it is not the host's own folder: a
/// folder with cargo's `.cargo-lock` in it. As cargo names them: the folder `debug` is the profile `dev`.
pub fn profiles(target: &Path) -> Vec<(Option<String>, String)> {
    let folders = |at: &Path| -> Vec<(String, bool)> {
        std::fs::read_dir(at)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .map(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                (name, e.path().join(".cargo-lock").is_file())
            })
            .collect()
    };
    let profile = |folder: String| match folder.as_str() {
        "debug" => "dev".to_string(),
        _ => folder,
    };
    let mut found = Vec::new();
    for (name, is_profile) in folders(target) {
        if is_profile {
            found.push((None, profile(name)));
        } else {
            for (inner, is_profile) in folders(&target.join(&name)) {
                if is_profile {
                    found.push((Some(name.clone()), profile(inner)));
                }
            }
        }
    }
    found.sort();
    found
}

/// Whether somebody is using the target folder `at` of the worktree `top`: a program from it runs or works in it, or
/// a cargo runs in the worktree - `cargo test` on a finished build writes nothing for as long as its tests take.
pub fn in_use(at: &Path, top: &Path) -> bool {
    let real = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    let (at, top) = (real(at), real(top));
    std::fs::read_dir("/proc")
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().parse::<u32>().is_ok())
        .any(|e| {
            let link = |what: &str| std::fs::read_link(e.path().join(what)).unwrap_or_default();
            let (exe, cwd) = (link("exe"), link("cwd"));
            let cargo = exe.file_name().is_some_and(|n| {
                let n = n.to_string_lossy();
                n.starts_with("cargo") || n.starts_with("rustc") || n.starts_with("rustup")
            });
            exe.starts_with(&at) || cwd.starts_with(&at) || (cargo && cwd.starts_with(&top))
        })
}

/// The cargo target folders in the worktree at `top`, wherever its crates keep them.
pub fn in_worktree(top: &Path) -> Vec<PathBuf> {
    let o = git(
        top,
        &[
            "ls-files",
            "-z",
            "--others",
            "--ignored",
            "--exclude-standard",
            "--directory",
        ],
    );
    if !o.ok {
        return Vec::new();
    }
    // never through a link: what it points at is another's
    let built = |p: &Path| {
        std::fs::symlink_metadata(p).is_ok_and(|m| m.is_dir())
            && std::fs::symlink_metadata(p.join(".rustc_info.json")).is_ok_and(|m| m.is_file())
    };
    o.stdout
        .split('\0')
        .filter_map(|p| p.strip_suffix('/'))
        .map(|p| top.join(p))
        .filter(|p| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_dir()))
        .flat_map(|p| {
            if built(&p) {
                return vec![p];
            }
            // one folder down: offload builds into target/offload, a project's own build/ may hold a target
            std::fs::read_dir(&p)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|c| built(c))
                .collect()
        })
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// Removes the target folder `at`. The folder it is in keeps its time, so a worktree nobody writes to is still as old
/// as its last work when the prune asks.
pub fn remove(at: &Path) -> std::io::Result<()> {
    let parent = at.parent().and_then(|p| std::fs::File::open(p).ok());
    let when = parent
        .as_ref()
        .and_then(|f| f.metadata().ok())
        .and_then(|m| m.modified().ok());
    std::fs::remove_dir_all(at)?;
    if let (Some(f), Some(t)) = (parent, when) {
        let _ = f.set_modified(t);
    }
    Ok(())
}

/// After a landing: the landed worktree's build output goes, each folder said. Left alone: a clone's main checkout,
/// which many share, and a worktree with work not committed, whose owner is still at it.
pub fn after_landing(dir: &Path) -> Vec<String> {
    let of = |what: &str| git_says(dir, &["rev-parse", "--path-format=absolute", what]);
    let (own, common, top) = (
        of("--git-dir"),
        of("--git-common-dir"),
        of("--show-toplevel"),
    );
    if own.is_empty() || top.is_empty() || own == common {
        return Vec::new();
    }
    let status = git(dir, &["status", "--porcelain", "--untracked-files=normal"]);
    if !status.ok || !status.stdout.is_empty() {
        return Vec::new();
    }
    let top = Path::new(&top);
    in_worktree(top)
        .into_iter()
        .map(|p| {
            if in_use(&p, top) {
                return format!(
                    "land: landed; its build output {} is in use and stays (the daily prune takes it later)",
                    p.display()
                );
            }
            let size = super::cache::said_size(super::cache::bytes(&p));
            match remove(&p) {
                Ok(()) => format!(
                    "land: landed, so its build output went: {} ({size})",
                    p.display()
                ),
                Err(e) => format!(
                    "land: the build output {} could not be removed ({e})",
                    p.display()
                ),
            }
        })
        .collect()
}
