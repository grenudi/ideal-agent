//! land's cache has an owner and an end (practice 48; item land-replaces-the-shell, 2026-12-09: ~/.cache/land held
//! 4.1 GB - a cargo target per clone, fetched toolchains - and nothing ever took any of it away). land owns it: each
//! landing by the local route prunes it - what was not used for LAND_CACHE_DAYS goes, then, while it is over
//! LAND_CACHE_LIMIT, what was used least lately - never what another landing holds, never what this one used - and
//! says what it holds after; `land --cache` shows it without changing it.
use crate::world::{commit_file, git, write, Landed, Repo, World};
use std::path::Path;
use std::time::{Duration, SystemTime};

/// A cache entry of `kb` KiB at `rel` under land's cache, last used `days` ago.
fn entry(world: &World, rel: &str, kb: usize, days: u64) {
    let at = world.cache.join("land").join(rel);
    write(&at.join("target/blob"), &"x".repeat(kb * 1024));
    let used = at.join(".used");
    write(&used, "");
    let when = SystemTime::now() - Duration::from_secs(days * 86_400);
    std::fs::File::options()
        .write(true)
        .open(&used)
        .and_then(|f| f.set_modified(when))
        .expect("the stamp's time");
}

fn present(world: &World, rel: &str) -> bool {
    world.cache.join("land").join(rel).exists()
}

/// A local landing of a fresh repository, with the cache's rules given.
fn landing(world: &World, env: &[(&str, &str)]) -> Landed {
    let r = Repo::new(world, "repo");
    commit_file(&r.w, "Makefile", "land-check:\n\ttrue\n", "chore: init");
    git(&r.w, &["push", "-q", "origin", "main"]);
    git(&r.w, &["checkout", "-q", "-b", "one"]);
    commit_file(&r.w, "a", "a\n", "feat: a");
    let mut run = world
        .land(&r.w)
        .env("FAKE_DIR", &r.fake)
        .env("FAKE_BARE", &r.bare)
        .env("FAKE_BRANCH", "one")
        .env("LAND_RELEASE", "0")
        .args(&["--route", "local", "."]);
    for (k, v) in env {
        run = run.env(k, v);
    }
    let l = run.go();
    assert_eq!(l.rc, 0, "the landing failed: {}", l.all());
    l
}

pub fn what_is_unused_past_its_age_goes() {
    let world = World::new("local");
    entry(&world, "old-0123456789ab", 4, 30);
    entry(
        &world,
        "toolchains/1.0.0-x86_64-test-linux-0123456789ab",
        4,
        30,
    );
    entry(&world, "recent-0123456789ab", 4, 2);
    let l = landing(&world, &[("LAND_CACHE_DAYS", "14")]);
    assert!(
        !present(&world, "old-0123456789ab"),
        "a clone's folder unused for 30 days was kept: {}",
        l.all()
    );
    assert!(
        !present(&world, "toolchains/1.0.0-x86_64-test-linux-0123456789ab"),
        "a toolchain unused for 30 days was kept"
    );
    assert!(
        present(&world, "recent-0123456789ab"),
        "a folder used 2 days ago went"
    );
    assert!(
        l.said(&["land: cache: ", "unused for 14 days", "old-0123456789ab"]),
        "the pruning is not said: {}",
        l.all()
    );
    assert!(
        l.said(&["land: cache holds "]),
        "what the cache holds after is not said: {}",
        l.all()
    );
}

pub fn over_the_limit_the_least_used_goes() {
    let world = World::new("local");
    entry(&world, "older-0123456789ab", 600, 3);
    entry(&world, "newer-0123456789ab", 600, 1);
    let l = landing(&world, &[("LAND_CACHE_LIMIT", "1M")]);
    assert!(
        !present(&world, "older-0123456789ab"),
        "over the limit, the least used was kept: {}",
        l.all()
    );
    assert!(
        present(&world, "newer-0123456789ab"),
        "more went than the limit asked: {}",
        l.all()
    );
    let own = std::fs::read_dir(world.cache.join("land"))
        .expect("the cache")
        .flatten()
        .any(|e| e.file_name().to_string_lossy().starts_with("w-"));
    assert!(own, "the landing's own folder went");
    assert!(
        l.said(&[
            "land: cache: ",
            "over the limit of 1M",
            "older-0123456789ab"
        ]),
        "the pruning is not said: {}",
        l.all()
    );
}

/// The disk short of room: the cache gives, whatever its limit (lab-machine's owner, 2026-12-28). A floor of the
/// whole disk is never met.
pub fn short_of_room_the_cache_gives() {
    let world = World::new("local");
    entry(&world, "other-0123456789ab", 600, 2);
    let l = landing(&world, &[("LAND_CACHE_FLOOR", "100%")]);
    assert!(
        !present(&world, "other-0123456789ab"),
        "an entry was kept on a disk short of room: {}",
        l.all()
    );
    assert!(
        l.said(&["to leave 100% of the disk free", "other-0123456789ab"]),
        "why it went is not said: {}",
        l.all()
    );
}

/// 2026-12-28: one clone's entry had grown to 36 GB of 8, kept because each landing had just used it, while every
/// other clone's went for it. Over the limit alone, its own targets go and the others stay.
pub fn the_landings_own_entry_is_held_to_the_limit() {
    let world = World::new("local");
    entry(&world, "other-0123456789ab", 100, 1);
    // the check itself leaves 2 MB in the target land gives it
    let r = Repo::new(&world, "big");
    let check = "land-check:\n\tmkdir -p $$CARGO_TARGET_DIR && head -c 2000000 /dev/urandom > $$CARGO_TARGET_DIR/blob\n";
    commit_file(&r.w, "Makefile", check, "chore: init");
    git(&r.w, &["push", "-q", "origin", "main"]);
    git(&r.w, &["checkout", "-q", "-b", "one"]);
    commit_file(&r.w, "a", "a\n", "feat: a");
    let l = world
        .land(&r.w)
        .env("FAKE_DIR", &r.fake)
        .env("FAKE_BARE", &r.bare)
        .env("FAKE_BRANCH", "one")
        .env("LAND_RELEASE", "0")
        .env("LAND_CACHE_LIMIT", "1M")
        .args(&["--route", "local", "."])
        .go();
    assert_eq!(l.rc, 0, "the landing failed: {}", l.all());
    assert!(
        l.said(&[
            "land: cache: w-",
            "alone is over the limit of 1M",
            "emptied"
        ]),
        "its own entry over the limit is not said: {}",
        l.all()
    );
    let own = std::fs::read_dir(world.cache.join("land"))
        .expect("the cache")
        .flatten()
        .find(|e| e.file_name().to_string_lossy().starts_with("w-"))
        .expect("the landing's own folder")
        .path();
    assert!(!own.join("target-lean").exists(), "its target was kept");
    assert!(
        present(&world, "other-0123456789ab"),
        "another clone's entry went for this one's size: {}",
        l.all()
    );
}

pub fn an_entry_in_use_stays() {
    let world = World::new("local");
    entry(&world, "busy-0123456789ab", 4, 30);
    // another landing's hold: the lock beside the folder, taken here before land starts, let go after
    let held = crate::world::hold(&world.cache.join("land/.busy-0123456789ab.lock"));
    let l = landing(&world, &[("LAND_CACHE_DAYS", "14")]);
    drop(held);
    assert!(
        present(&world, "busy-0123456789ab"),
        "a folder another landing holds went: {}",
        l.all()
    );
    assert!(
        l.said(&["busy-0123456789ab", "in use"]),
        "the kept folder is not said: {}",
        l.all()
    );
}

pub fn the_cache_is_shown() {
    let world = World::new("refuse");
    entry(&world, "old-0123456789ab", 64, 30);
    entry(
        &world,
        "toolchains/1.0.0-x86_64-test-linux-0123456789ab",
        64,
        5,
    );
    let l = world
        .land(Path::new(&world.root))
        .env("LAND_CACHE_LIMIT", "8G")
        .args(&["--cache"])
        .go();
    assert_eq!(l.rc, 0, "land --cache exited {}: {}", l.rc, l.all());
    assert!(
        l.said(&["old-0123456789ab", "last used 30 days ago"]),
        "an entry is not shown: {}",
        l.all()
    );
    assert!(
        l.said(&[
            "toolchains/1.0.0-x86_64-test-linux-0123456789ab",
            "5 days ago"
        ]),
        "a toolchain is not shown: {}",
        l.all()
    );
    assert!(
        l.said(&[
            "land: cache holds ",
            "in 2 entries",
            "limit 8G",
            "unused for 14 days"
        ]),
        "no total: {}",
        l.all()
    );
    assert!(
        present(&world, "old-0123456789ab"),
        "land --cache changed the cache"
    );
}
