//! land's cache and its end (practice 48; item land-replaces-the-shell). The local route keeps, under
//! $XDG_CACHE_HOME/land (else ~/.cache/land), a folder per clone - the fresh worktree's place and cargo's targets,
//! named CLONE-HASH - and the toolchains fetched for pins, toolchains/CHANNEL-HOST-HASH. land owns all of it, and
//! nothing else writes there.
//!
//! Its end: an entry is stamped (`.used`) each time a landing uses it. At the end of each landing by the local route
//! land prunes: what was not used for `days` goes, then - while the whole is over `limit` - what was used least
//! lately; what this landing used stays, its cargo targets emptied when it is over the limit alone; never what
//! another landing holds (its lock: the clone folder's `.lock`, taken while it checks; the toolchain's `.KEY.lock`, held shared while a check runs with it). Each removal is said,
//! and what the cache holds after; `land --cache` shows it entry by entry without changing it.
use std::fs::File;
use std::os::unix::fs::MetadataExt;
use std::os::unix::io::AsRawFd;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

crate::realises!(
    crate::ideas::P_48_EVERY_LIMIT_HAS_AN_OWNER,
    "a44ecadd70937dc6"
);
crate::realises!(
    crate::ideas::D_2026_12_09_LAND_IS_THE_RUST_ONE_AND_OWNS_ITS_CACHE,
    "d482659478e94274"
);

/// The limit when LAND_CACHE_LIMIT does not say. A check's target may grow to half of it before the repository's own
/// builds go (local.rs): lab-tools', the largest, is 12 GB from nothing and 21 GB after four landings (2026-12-28).
pub const LIMIT: &str = "60G";
/// The age when LAND_CACHE_DAYS does not say: two weeks, so a clone landed every week keeps its cargo target.
pub const DAYS: u64 = 14;

/// The cache's end: its size limit, as given, and the days after which an unused entry goes.
#[derive(Clone, Debug)]
pub struct Rules {
    pub limit: u64,
    pub limit_said: String,
    pub days: u64,
}

impl Rules {
    /// The rules from LAND_CACHE_LIMIT (bytes, or with K, M, G, T) and LAND_CACHE_DAYS; the defaults for what they
    /// do not say. A value that does not read is an error, said.
    pub fn read(limit: Option<&str>, days: Option<&str>) -> Result<Rules, String> {
        let limit_said = limit.unwrap_or(LIMIT).to_string();
        let limit = size(&limit_said).ok_or_else(|| {
            format!(
                "land: LAND_CACHE_LIMIT is '{limit_said}' - a size such as 8G, 500M or 1073741824"
            )
        })?;
        let days = match days {
            None => DAYS,
            Some(d) => d
                .parse()
                .map_err(|_| format!("land: LAND_CACHE_DAYS is '{d}' - a whole number of days"))?,
        };
        Ok(Rules {
            limit,
            limit_said,
            days,
        })
    }
}

/// A size: bytes, or a number with K, M, G or T (powers of 1024).
pub fn size(s: &str) -> Option<u64> {
    let s = s.trim();
    let (n, mult) = match s.chars().last()? {
        'K' | 'k' => (&s[..s.len() - 1], 1u64 << 10),
        'M' | 'm' => (&s[..s.len() - 1], 1 << 20),
        'G' | 'g' => (&s[..s.len() - 1], 1 << 30),
        'T' | 't' => (&s[..s.len() - 1], 1 << 40),
        _ => (s, 1),
    };
    n.parse::<u64>().ok()?.checked_mul(mult)
}

/// A size as a person reads it.
pub fn said_size(bytes: u64) -> String {
    let units = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut v = bytes as f64;
    let mut u = 0;
    while v >= 1024.0 && u + 1 < units.len() {
        v /= 1024.0;
        u += 1;
    }
    if u == 0 {
        format!("{bytes} B")
    } else {
        format!("{v:.1} {}", units[u])
    }
}

/// land's cache folder.
pub fn root() -> PathBuf {
    std::env::var_os("XDG_CACHE_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .unwrap_or_else(std::env::temp_dir)
        .join("land")
}

/// One thing the cache keeps: a clone's folder or a toolchain.
#[derive(Debug)]
pub struct Entry {
    pub path: PathBuf,
    /// Its path under the cache, as said.
    pub name: String,
    pub bytes: u64,
    pub used: SystemTime,
    lock: PathBuf,
}

impl Entry {
    fn days_unused(&self, now: SystemTime) -> u64 {
        let secs = now.duration_since(self.used).unwrap_or_default().as_secs();
        (secs + 43_200) / 86_400
    }
}

/// The lock a clone's folder is held by while a landing checks in it: beside the folder, never in it, so removing the
/// folder never removes the lock another landing waits on.
pub fn place_lock(place: &Path) -> PathBuf {
    let name = place.file_name().unwrap_or_default().to_string_lossy();
    place.with_file_name(format!(".{name}.lock"))
}

/// The lock a toolchain is held by while it is installed (alone) or used (shared).
pub fn toolchain_lock(toolchains: &Path, key: &str) -> PathBuf {
    toolchains.join(format!(".{key}.lock"))
}

/// Stamps `entry` as used now.
pub fn mark_used(entry: &Path) {
    let _ = std::fs::write(entry.join(".used"), "");
}

/// Takes the flock at `path` (made if missing): shared or alone, waiting or not. None when it is not to be had.
pub fn hold(path: &Path, shared: bool, wait: bool) -> Option<File> {
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p).ok()?;
    }
    let file = File::options().create(true).append(true).open(path).ok()?;
    let mut how = if shared { libc::LOCK_SH } else { libc::LOCK_EX };
    if !wait {
        how |= libc::LOCK_NB;
    }
    // SAFETY: flock on a file descriptor this File owns; it is let go when the File closes.
    (unsafe { libc::flock(file.as_raw_fd(), how) } == 0).then_some(file)
}

/// The disk the folder takes (du's count: blocks, a file linked twice once).
pub(super) fn bytes(p: &Path) -> u64 {
    let mut seen = std::collections::HashSet::new();
    let mut total = 0;
    let mut todo = vec![p.to_path_buf()];
    while let Some(d) = todo.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in rd.flatten() {
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() {
                todo.push(e.path());
            }
            if m.nlink() > 1 && !m.is_dir() && !seen.insert((m.dev(), m.ino())) {
                continue;
            }
            total += m.blocks() * 512;
        }
    }
    total
}

fn last_use(p: &Path) -> SystemTime {
    std::fs::metadata(p.join(".used"))
        .or_else(|_| std::fs::metadata(p))
        .and_then(|m| m.modified())
        .unwrap_or(SystemTime::UNIX_EPOCH)
}

/// The folders in `p`: their names and paths, dot-names included.
fn dirs(p: &Path) -> Vec<(String, PathBuf)> {
    let mut v: Vec<(String, PathBuf)> = std::fs::read_dir(p)
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                .map(|e| (e.file_name().to_string_lossy().to_string(), e.path()))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

/// The pin a toolchain folder belongs to: KEY itself, or the KEY of `.KEY.part-PID`, an install a killed land left.
fn pin_of(name: &str) -> Option<&str> {
    match name.strip_prefix('.') {
        Some(part) => part.split_once(".part-").map(|(key, _)| key),
        None => Some(name),
    }
}

/// What the cache at `root` keeps, the least lately used first.
pub fn entries(root: &Path) -> Vec<Entry> {
    let mut v = Vec::new();
    for (name, path) in dirs(root) {
        if name.starts_with('.') {
            continue;
        }
        if name == "toolchains" {
            for (dir, tc) in dirs(&path) {
                let Some(key) = pin_of(&dir) else { continue };
                v.push(Entry {
                    name: format!("toolchains/{dir}"),
                    bytes: bytes(&tc),
                    used: last_use(&tc),
                    lock: toolchain_lock(&path, key),
                    path: tc,
                });
            }
        } else {
            v.push(Entry {
                bytes: bytes(&path),
                used: last_use(&path),
                lock: place_lock(&path),
                name,
                path,
            });
        }
    }
    v.sort_by_key(|e| e.used);
    v
}

/// The line that says what the cache holds and its rules.
fn holds(root: &Path, left: &[&Entry], rules: &Rules) -> String {
    let total: u64 = left.iter().map(|e| e.bytes).sum();
    format!(
        "land: cache holds {} in {} entries at {} (limit {}, what is unused for {} days goes; land --cache shows it)",
        said_size(total),
        left.len(),
        root.display(),
        rules.limit_said,
        rules.days
    )
}

/// Removes `e` if no landing holds it and none used it since it was read: what was said of it.
fn remove(e: &Entry, why: &str) -> Result<String, String> {
    let Some(_held) = hold(&e.lock, false, false) else {
        return Err(format!(
            "land: cache: {} kept - in use by another landing",
            e.name
        ));
    };
    if last_use(&e.path) != e.used {
        return Err(format!(
            "land: cache: {} kept - used by another landing just now",
            e.name
        ));
    }
    std::fs::remove_dir_all(&e.path)
        .map(|_| {
            format!(
                "land: cache: {why}, removed {} ({})",
                e.name,
                said_size(e.bytes)
            )
        })
        .map_err(|err| format!("land: cache: {} could not be removed ({err})", e.name))
}

/// The landing's own entry, over the limit by itself: its cargo targets go, so the limit holds for it too and the
/// other clones' entries do not pay for it (2026-12-28: one clone at 36 GB of 8, every other one gone). The next
/// check there builds from nothing. A toolchain has no target and stays.
fn empty(e: &mut Entry, rules: &Rules) -> Option<String> {
    let mut targets = dirs(&e.path);
    targets.retain(|(name, _)| name == "target" || name.starts_with("target-"));
    if targets.is_empty() {
        return None;
    }
    let Some(_held) = hold(&e.lock, false, false) else {
        return Some(format!(
            "land: cache: {} kept - in use by another landing",
            e.name
        ));
    };
    let before = e.bytes;
    let mut failed = String::new();
    for (name, path) in targets {
        if let Err(err) = std::fs::remove_dir_all(&path) {
            failed = format!(" ({name} not wholly: {err})");
        }
    }
    e.bytes = bytes(&e.path);
    Some(format!(
        "land: cache: {} alone is over the limit of {} ({}), its cargo targets emptied{failed}",
        e.name,
        rules.limit_said,
        said_size(before)
    ))
}

/// Prunes the cache at `root` by `rules`: of what is in `keep` only the cargo targets go, and only when it is over
/// the limit alone; each line said, then what it holds.
pub fn prune(root: &Path, rules: &Rules, keep: &[PathBuf]) -> Vec<String> {
    let now = SystemTime::now();
    let max_age = Duration::from_secs(rules.days.saturating_mul(86_400));
    let mut said = Vec::new();
    let mut left = Vec::new();
    for mut e in entries(root) {
        let kept = keep.iter().any(|k| k == &e.path);
        if kept && e.bytes > rules.limit {
            said.extend(empty(&mut e, rules));
        }
        if !kept && now.duration_since(e.used).unwrap_or_default() > max_age {
            match remove(&e, &format!("unused for {} days", rules.days)) {
                Ok(s) => {
                    said.push(s);
                    continue;
                }
                Err(s) => said.push(s),
            }
        }
        left.push(e);
    }
    let mut total: u64 = left.iter().map(|e| e.bytes).sum();
    let mut kept = Vec::new();
    for e in &left {
        if total <= rules.limit || keep.iter().any(|k| k == &e.path) {
            kept.push(e);
            continue;
        }
        let why = format!(
            "over the limit of {} ({}), last used {} days ago",
            rules.limit_said,
            said_size(total),
            e.days_unused(now)
        );
        match remove(e, &why) {
            Ok(s) => {
                total -= e.bytes;
                said.push(s);
            }
            Err(s) => {
                said.push(s);
                kept.push(e);
            }
        }
    }
    said.push(holds(root, &kept, rules));
    said
}

/// The cache entry by entry, the least lately used first, and what it holds; nothing changed.
pub fn show(root: &Path, rules: &Rules) -> String {
    let now = SystemTime::now();
    let mut s = String::new();
    let all = entries(root);
    for e in &all {
        s.push_str(&format!(
            "  {}  {}, last used {} days ago\n",
            e.name,
            said_size(e.bytes),
            e.days_unused(now)
        ));
    }
    s.push_str(&holds(root, &all.iter().collect::<Vec<_>>(), rules));
    s.push('\n');
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_left_install_belongs_to_its_pin() {
        assert_eq!(
            pin_of("1.88.0-x86_64-unknown-linux-gnu-abcd1234"),
            Some("1.88.0-x86_64-unknown-linux-gnu-abcd1234")
        );
        assert_eq!(
            pin_of(".1.88.0-host-abcd.part-4242"),
            Some("1.88.0-host-abcd")
        );
        assert_eq!(pin_of(".lockless"), None);
    }

    #[test]
    fn the_lock_is_beside_the_folder() {
        assert_eq!(
            place_lock(Path::new("/c/land/w-0123")),
            Path::new("/c/land/.w-0123.lock")
        );
    }

    #[test]
    fn a_size_reads_with_its_unit() {
        assert_eq!(size("8G"), Some(8 << 30));
        assert_eq!(size("1M"), Some(1 << 20));
        assert_eq!(size("500"), Some(500));
        assert_eq!(size("lots"), None);
        assert_eq!(size(""), None);
    }

    #[test]
    fn the_rules_default_and_refuse_what_does_not_read() {
        let r = Rules::read(None, None).expect("the defaults");
        assert_eq!((r.limit, r.days), (60 << 30, 14));
        assert!(Rules::read(Some("much"), None).is_err());
        assert!(Rules::read(None, Some("two weeks")).is_err());
    }
}
