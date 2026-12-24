//! The toolchain a check runs with (backlog item land-honours-the-pin): the one the repository pins in
//! rust-toolchain.toml (or the older rust-toolchain), never just the one installed. This host has no rustup, so
//! land does the part of rustup it needs: when the installed rustc is not the pinned version it reads the channel's
//! manifest from Rust's dist server, fetches the packages the pin asks for (rustc, cargo, the host's rust-std, the
//! pin's components - rustfmt and clippy too under rustup's default profile - and its targets), checks each against
//! the manifest's sha256, and installs them by their own manifests into land's cache, once per pin and host, under a
//! lock of its own; the check then finds that toolchain first on its PATH. A pin that cannot be met - a moving
//! channel, a package missing, a fetch or a hash that fails, a tool not there after - refuses the landing.
use super::proc::{oneline, run};
use super::Stop;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs::File;
use std::path::{Path, PathBuf};

crate::realises!(
    crate::ideas::D_2026_12_09_LAND_FETCHES_THE_PINNED_TOOLCHAIN,
    "4e1133d34a2448a1"
);

/// Rust's dist server: the channel manifests and the packages they name.
pub const DIST: &str = "https://static.rust-lang.org";

/// One toolchain, named the way a pin can hold it: an exact version (1.88.0) or a dated channel
/// (nightly-2026-11-01). A moving channel (stable, 1.88) is no pin: what it names changes under it.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Channel(String);

impl Channel {
    pub fn parse(s: &str) -> Result<Channel, String> {
        let digits = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
        let version = |v: &str| {
            let parts: Vec<&str> = v.split('.').collect();
            parts.len() == 3 && parts.iter().all(|p| digits(p))
        };
        let dated = ["nightly-", "beta-", "stable-"].iter().any(|m| {
            s.strip_prefix(m).is_some_and(|d| {
                let parts: Vec<&str> = d.split('-').collect();
                parts.len() == 3 && parts.iter().all(|p| digits(p))
            })
        });
        if version(s) || dated {
            Ok(Channel(s.to_string()))
        } else {
            Err(format!("land: the pin names the channel {s:?}, which is not one toolchain - pin an exact version (1.88.0) or a dated channel (nightly-2026-11-01); nothing landed"))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// What rust-toolchain.toml says: the channel, the components and targets asked besides rustc, cargo and rust-std.
#[derive(Debug, PartialEq, Eq)]
pub struct Pin {
    pub channel: Channel,
    pub components: Vec<String>,
    pub targets: Vec<String>,
}

#[derive(Deserialize)]
struct PinFile {
    toolchain: PinTable,
}

#[derive(Deserialize)]
struct PinTable {
    channel: Option<String>,
    profile: Option<String>,
    #[serde(default)]
    components: Vec<String>,
    #[serde(default)]
    targets: Vec<String>,
}

/// The pin in `dir`: rust-toolchain.toml, else the older one-line rust-toolchain; None when there is neither.
pub fn pin(dir: &Path) -> Result<Option<Pin>, Stop> {
    for name in ["rust-toolchain.toml", "rust-toolchain"] {
        let Ok(text) = std::fs::read_to_string(dir.join(name)) else {
            continue;
        };
        return parse_pin(&text).map(Some).map_err(|said| {
            Stop::refuse(if said.is_empty() {
                format!("land: {name} names no channel land can read - nothing landed")
            } else {
                said
            })
        });
    }
    Ok(None)
}

/// The pin, its components those rustup's profile adds (default: rustfmt and clippy; minimal: none); an Err with
/// no words when there is no channel to read.
fn parse_pin(text: &str) -> Result<Pin, String> {
    let (channel, profile, mut components, targets) = match toml::from_str::<PinFile>(text) {
        Ok(f) => (
            f.toolchain.channel.ok_or_else(String::new)?,
            f.toolchain.profile,
            f.toolchain.components,
            f.toolchain.targets,
        ),
        Err(_) => {
            let line = text.trim();
            if line.is_empty() || line.contains(char::is_whitespace) {
                return Err(String::new());
            }
            (line.to_string(), None, vec![], vec![])
        }
    };
    if profile.as_deref() != Some("minimal") {
        for c in ["rustfmt", "clippy"] {
            if !components.iter().any(|x| x == c) {
                components.push(c.into());
            }
        }
    }
    Ok(Pin {
        channel: Channel::parse(&channel)?,
        components,
        targets,
    })
}

/// The manifest of `channel` on `dist`: an exact version, or a dated channel's under its date.
pub fn manifest_url(dist: &str, channel: &Channel) -> String {
    let dist = dist.trim_end_matches('/');
    let c = channel.as_str();
    for moving in ["nightly", "beta", "stable"] {
        if let Some(date) = c.strip_prefix(&format!("{moving}-")) {
            return format!("{dist}/dist/{date}/channel-rust-{moving}.toml");
        }
    }
    format!("{dist}/dist/channel-rust-{c}.toml")
}

#[derive(Deserialize)]
struct Manifest {
    pkg: BTreeMap<String, Package>,
    #[serde(default)]
    renames: BTreeMap<String, Rename>,
}

#[derive(Deserialize)]
struct Package {
    #[serde(default)]
    target: BTreeMap<String, Target>,
}

#[derive(Deserialize)]
struct Target {
    available: bool,
    xz_url: Option<String>,
    xz_hash: Option<String>,
}

#[derive(Deserialize)]
struct Rename {
    to: String,
}

/// One package to fetch: its tarball and the sha256 the manifest gives it.
#[derive(Debug, PartialEq, Eq)]
pub struct Fetch {
    pub name: String,
    pub url: String,
    pub sha256: String,
}

/// The packages the pin asks of the manifest for `host`: rustc, cargo, rust-std for the host and each pinned
/// target, each pinned component (by its manifest name: rustfmt is rustfmt-preview). A package's URL on Rust's own
/// server is asked of `dist` instead, so a mirror serves the packages too. One the manifest does not carry for that
/// target refuses.
pub fn packages(manifest: &str, pin: &Pin, host: &str, dist: &str) -> Result<Vec<Fetch>, Stop> {
    let m: Manifest = toml::from_str(manifest).map_err(|e| {
        Stop::refuse(format!(
            "land: the manifest of {} is not one land can read ({}) - nothing landed",
            pin.channel.as_str(),
            oneline(&e.to_string())
        ))
    })?;
    let mut want: Vec<(String, String)> = ["rustc", "cargo", "rust-std"]
        .iter()
        .map(|p| (p.to_string(), host.to_string()))
        .collect();
    for c in &pin.components {
        let name = m.renames.get(c).map_or(c.clone(), |r| r.to.clone());
        if !want.iter().any(|(n, _)| *n == name) {
            want.push((name, host.to_string()));
        }
    }
    for t in &pin.targets {
        if t != host {
            want.push(("rust-std".into(), t.clone()));
        }
    }
    let dist = dist.trim_end_matches('/');
    let mut out = vec![];
    for (name, target) in want {
        let t = m
            .pkg
            .get(&name)
            .and_then(|p| p.target.get(&target).or_else(|| p.target.get("*")))
            .filter(|t| t.available);
        let (Some(url), Some(sha256)) = (
            t.and_then(|t| t.xz_url.clone()),
            t.and_then(|t| t.xz_hash.clone()),
        ) else {
            return Err(Stop::refuse(format!(
                "land: the pinned toolchain {} has no {name} for {target} - nothing landed",
                pin.channel.as_str()
            )));
        };
        let url = match url.strip_prefix(DIST) {
            Some(rest) => format!("{dist}{rest}"),
            None => url,
        };
        out.push(Fetch {
            name: format!("{name} ({target})"),
            url,
            sha256,
        });
    }
    Ok(out)
}

/// The tools the pin's components put in bin/, asked after an install: a component missing them refuses.
fn tools_of(pin: &Pin) -> Vec<&'static str> {
    let mut tools = vec!["rustc", "cargo"];
    for c in &pin.components {
        match c.as_str() {
            "rustfmt" => tools.push("cargo-fmt"),
            "clippy" => tools.push("cargo-clippy"),
            _ => {}
        }
    }
    tools
}

/// Where a pin is kept: its channel and host, and a hash of its components and targets, so a pin asking more
/// never gets a toolchain installed with less.
pub fn key(pin: &Pin, host: &str) -> String {
    use sha2::Digest;
    let mut parts: Vec<String> = pin.components.iter().map(|c| format!("c:{c}")).collect();
    parts.extend(pin.targets.iter().map(|t| format!("t:{t}")));
    parts.sort();
    let hash = sha2::Sha256::digest(parts.join(",").as_bytes());
    let short: String = hash.iter().take(4).map(|b| format!("{b:02x}")).collect();
    format!("{}-{host}-{short}", pin.channel.as_str())
}

/// The installed rustc, asked in the tree: its version line and its host triple.
fn installed(wt: &Path) -> Option<(String, String)> {
    let o = run("rustc", &["-vV"], wt);
    if !o.ok {
        return None;
    }
    let first = o.stdout.lines().next()?.to_string();
    let host = o
        .stdout
        .lines()
        .find_map(|l| l.strip_prefix("host: "))?
        .to_string();
    (!host.contains('/') && !host.contains("..")).then_some((first, host))
}

/// Whether the version line `rustc 1.88.0 (...)` is the exact version `channel` names.
pub fn is_channel(version_line: &str, channel: &Channel) -> bool {
    version_line.split_whitespace().nth(1) == Some(channel.as_str())
}

/// How the check runs: the folder to put first on PATH and the pin's key (none: the installed toolchain is the
/// pinned one, or there is no pin), and what Checked-with says of it.
pub struct Use {
    pub bin: Option<PathBuf>,
    pub key: String,
    pub said: String,
    /// The fetched toolchain's folder in the cache, held while this Use lives.
    pub home: Option<PathBuf>,
    _held: Option<File>,
}

/// The toolchain for the tree at `wt`, fetched into `cache` (land's own folder) when the installed one is not the
/// pin.
pub fn for_tree(wt: &Path, cache: &Path, dist: &str) -> Result<Use, Stop> {
    let Some(pin) = pin(wt)? else {
        return Ok(Use {
            bin: None,
            key: String::new(),
            said: String::new(),
            home: None,
            _held: None,
        });
    };
    let Some((line, host)) = installed(wt) else {
        return Err(Stop::refuse("land: the tree pins a Rust toolchain and no rustc is installed here to read the host from - nothing landed"));
    };
    if is_channel(&line, &pin.channel) {
        return Ok(Use {
            bin: None,
            key: String::new(),
            said: format!("{line}, the pin"),
            home: None,
            _held: None,
        });
    }
    let key = key(&pin, &host);
    let toolchains = cache.join("toolchains");
    let home = toolchains.join(&key);
    let held = held_installed(&pin, &host, dist, &toolchains, &key)?;
    super::cache::mark_used(&home);
    let bin = home.join("bin");
    for tool in tools_of(&pin) {
        if !bin.join(tool).is_file() {
            return Err(Stop::refuse(format!(
                "land: the pinned toolchain in {} has no {tool} - nothing landed",
                home.display()
            )));
        }
    }
    let o = run(&bin.join("rustc").to_string_lossy(), &["--version"], wt);
    if !o.ok {
        return Err(Stop::refuse(format!(
            "land: the pinned rustc in {} does not run ({}) - nothing landed",
            bin.display(),
            oneline(&o.both())
        )));
    }
    Ok(Use {
        said: format!("{}, the pin, fetched (installed: {line})", o.stdout.trim()),
        bin: Some(bin),
        home: Some(home),
        key,
        _held: Some(held),
    })
}

/// The pin installed and held shared, so the cache's pruning leaves it while the check runs with it. Installed
/// under the pin's lock taken alone: one installer at a time, none while another installs. A pruning that took it
/// between the two locks is seen, and it is installed again.
fn held_installed(
    pin: &Pin,
    host: &str,
    dist: &str,
    toolchains: &Path,
    key: &str,
) -> Result<File, Stop> {
    let path = super::cache::toolchain_lock(toolchains, key);
    let home = toolchains.join(key);
    let refused = || {
        Stop::refuse(format!(
            "land: the toolchain lock {} could not be taken - nothing landed",
            path.display()
        ))
    };
    for _ in 0..3 {
        // shared first: landings of other repositories with the same pin check side by side
        let shared = super::cache::hold(&path, true, true).ok_or_else(refused)?;
        if home.join(".installed").is_file() {
            return Ok(shared);
        }
        drop(shared);
        let _alone = super::cache::hold(&path, false, true).ok_or_else(refused)?;
        if !home.join(".installed").is_file() {
            install(pin, host, dist, &home)?;
        }
    }
    Err(Stop::refuse(format!(
        "land: the toolchain in {} was taken away three times while it was installed - nothing landed",
        home.display()
    )))
}

/// Fetches and installs the pin's packages into `home`, built aside and moved into place whole (the caller holds
/// the pin's lock; a folder there without .installed is a broken install's and is replaced).
fn install(pin: &Pin, host: &str, dist: &str, home: &Path) -> Result<(), Stop> {
    let url = manifest_url(dist, &pin.channel);
    println!(
        "land: the tree pins Rust {} and this host has another - fetching it from {url}",
        pin.channel.as_str()
    );
    let parent = home.parent().unwrap_or(home);
    let work = parent.join(format!(
        ".{}.part-{}",
        home.file_name().unwrap_or_default().to_string_lossy(),
        std::process::id()
    ));
    let done = fetch_and_unpack(pin, host, dist, &url, &work, home);
    let _ = std::fs::remove_dir_all(&work);
    done?;
    println!(
        "land: Rust {} installed in {}",
        pin.channel.as_str(),
        home.display()
    );
    Ok(())
}

fn fetch_and_unpack(
    pin: &Pin,
    host: &str,
    dist: &str,
    url: &str,
    work: &Path,
    home: &Path,
) -> Result<(), Stop> {
    let prefix = work.join("prefix");
    std::fs::create_dir_all(&prefix).map_err(io(work))?;
    let manifest = fetch_text(url, &work.join("manifest.toml"))?;
    for (i, f) in packages(&manifest, pin, host, dist)?.iter().enumerate() {
        let tarball = work.join(format!("{i}.tar.xz"));
        fetch(&f.url, &tarball)?;
        let got = sha256_of(&tarball)?;
        if got != f.sha256 {
            return Err(Stop::refuse(format!(
                "land: {} from {} has sha256 {got}, the manifest says {} - nothing landed",
                f.name, f.url, f.sha256
            )));
        }
        let unpacked = work.join(i.to_string());
        std::fs::create_dir_all(&unpacked).map_err(io(&unpacked))?;
        let o = run(
            "tar",
            &[
                "-xJf",
                &tarball.to_string_lossy(),
                "-C",
                &unpacked.to_string_lossy(),
                "--strip-components=1",
            ],
            work,
        );
        if !o.ok {
            return Err(Stop::refuse(format!(
                "land: {} would not unpack ({}) - nothing landed",
                f.name,
                oneline(&o.both())
            )));
        }
        install_package(&unpacked, &prefix)?;
    }
    std::fs::write(
        prefix.join(".installed"),
        format!("{}\n", pin.channel.as_str()),
    )
    .map_err(io(work))?;
    if home.exists() {
        std::fs::remove_dir_all(home).map_err(io(home))?;
    }
    std::fs::rename(&prefix, home).map_err(io(home))
}

fn io(p: &Path) -> impl Fn(std::io::Error) -> Stop + '_ {
    move |e| Stop::refuse(format!("land: {}: {e} - nothing landed", p.display()))
}

/// Whether `rel` stays below the folder it is joined to: plain names only, no `..`, no root.
fn plain(rel: &str) -> bool {
    !rel.is_empty()
        && Path::new(rel)
            .components()
            .all(|p| matches!(p, std::path::Component::Normal(_)))
}

/// A package the way its own installer lays it out: the `components` file names its components, each one's
/// manifest.in lists `file:PATH` and `dir:PATH` relative to the component's folder and to the prefix.
pub fn install_package(unpacked: &Path, prefix: &Path) -> Result<(), Stop> {
    let components = std::fs::read_to_string(unpacked.join("components")).map_err(io(unpacked))?;
    for c in components.lines().map(str::trim).filter(|c| !c.is_empty()) {
        if !plain(c) {
            return Err(Stop::refuse(format!(
                "land: a package names a component land will not follow: {c} - nothing landed"
            )));
        }
        let from = unpacked.join(c);
        let list = std::fs::read_to_string(from.join("manifest.in")).map_err(io(&from))?;
        for entry in list.lines() {
            let (kind, rel) = entry.split_once(':').unwrap_or(("", entry));
            if !plain(rel) {
                return Err(Stop::refuse(format!("land: {c}'s manifest.in has an entry land will not follow: {entry} - nothing landed")));
            }
            match kind {
                "file" => copy(&from.join(rel), &prefix.join(rel))?,
                "dir" => copy_dir(&from.join(rel), &prefix.join(rel))?,
                _ => return Err(Stop::refuse(format!("land: {c}'s manifest.in has an entry of no known kind: {entry} - nothing landed"))),
            }
        }
    }
    Ok(())
}

fn copy(from: &Path, to: &Path) -> Result<(), Stop> {
    if let Some(p) = to.parent() {
        std::fs::create_dir_all(p).map_err(io(p))?;
    }
    std::fs::copy(from, to).map(|_| ()).map_err(io(from))
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), Stop> {
    std::fs::create_dir_all(to).map_err(io(to))?;
    for e in std::fs::read_dir(from).map_err(io(from))? {
        let e = e.map_err(io(from))?;
        let ty = e.file_type().map_err(io(from))?;
        let target = to.join(e.file_name());
        if ty.is_dir() {
            copy_dir(&e.path(), &target)?;
        } else if ty.is_symlink() {
            let link = std::fs::read_link(e.path()).map_err(io(from))?;
            let _ = std::fs::remove_file(&target);
            std::os::unix::fs::symlink(link, &target).map_err(io(&target))?;
        } else {
            copy(&e.path(), &target)?;
        }
    }
    Ok(())
}

/// One fetch, given up when it stalls (under 1 KiB/s for a minute) after three tries.
fn fetch(url: &str, to: &Path) -> Result<(), Stop> {
    let o = run(
        "curl",
        &[
            "-fsSL",
            "--proto",
            "=https,file",
            "--retry",
            "3",
            "--connect-timeout",
            "30",
            "--speed-limit",
            "1024",
            "--speed-time",
            "60",
            "-o",
            &to.to_string_lossy(),
            url,
        ],
        Path::new("."),
    );
    if !o.ok {
        return Err(Stop::refuse(format!(
            "land: could not fetch {url} ({}) - nothing landed",
            oneline(&o.both())
        )));
    }
    Ok(())
}

fn fetch_text(url: &str, to: &Path) -> Result<String, Stop> {
    fetch(url, to)?;
    std::fs::read_to_string(to).map_err(io(to))
}

fn sha256_of(p: &Path) -> Result<String, Stop> {
    use sha2::Digest;
    let mut file = File::open(p).map_err(io(p))?;
    let mut hasher = sha2::Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = std::io::Read::read(&mut file, &mut buf).map_err(io(p))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cut from https://static.rust-lang.org/dist/channel-rust-1.88.0.toml (sha256 431b7c5c...5449, fetched
    /// 2026-12-09): rustc, cargo, rust-std and rustfmt-preview for x86_64-unknown-linux-gnu, rust-std for
    /// aarch64-unknown-linux-gnu, and the renames rustfmt and clippy.
    const MANIFEST: &str = include_str!("../../../tests/land/channel-rust-1.88.0.cut.toml");

    fn ch(s: &str) -> Channel {
        Channel::parse(s).unwrap()
    }

    #[test]
    fn a_pin_is_read_from_either_file_with_its_profile() {
        let p =
            parse_pin("[toolchain]\nchannel = \"1.88.0\"\ncomponents = [\"clippy\"]\n").unwrap();
        assert_eq!(p.channel, ch("1.88.0"));
        assert_eq!(p.components, ["clippy", "rustfmt"]);
        let minimal =
            parse_pin("[toolchain]\nchannel = \"1.88.0\"\nprofile = \"minimal\"\n").unwrap();
        assert!(minimal.components.is_empty());
        assert_eq!(
            parse_pin("nightly-2026-11-01\n").unwrap().channel,
            ch("nightly-2026-11-01")
        );
        assert_eq!(
            parse_pin("[toolchain]\nprofile = \"minimal\"\n").err(),
            Some(String::new())
        );
    }

    #[test]
    fn a_moving_channel_is_no_pin() {
        for moving in ["stable", "nightly", "1.88", "../../x", "1.88.0/.."] {
            assert!(Channel::parse(moving).is_err(), "{moving}");
        }
        assert!(parse_pin("[toolchain]\nchannel = \"stable\"\n")
            .unwrap_err()
            .contains("not one toolchain"));
    }

    #[test]
    fn the_manifest_is_found_by_the_channel() {
        assert_eq!(
            manifest_url(DIST, &ch("1.88.0")),
            "https://static.rust-lang.org/dist/channel-rust-1.88.0.toml"
        );
        assert_eq!(
            manifest_url("file:///d/", &ch("nightly-2026-11-01")),
            "file:///d/dist/2026-11-01/channel-rust-nightly.toml"
        );
    }

    #[test]
    fn the_pin_asks_its_packages_by_their_manifest_names_from_the_mirror() {
        let pin = Pin {
            channel: ch("1.88.0"),
            components: vec!["rustfmt".into()],
            targets: vec!["aarch64-unknown-linux-gnu".into()],
        };
        let list = packages(MANIFEST, &pin, "x86_64-unknown-linux-gnu", DIST).unwrap();
        let names: Vec<&str> = list.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "rustc (x86_64-unknown-linux-gnu)",
                "cargo (x86_64-unknown-linux-gnu)",
                "rust-std (x86_64-unknown-linux-gnu)",
                "rustfmt-preview (x86_64-unknown-linux-gnu)",
                "rust-std (aarch64-unknown-linux-gnu)",
            ]
        );
        assert_eq!(list[3].url, "https://static.rust-lang.org/dist/2025-06-26/rustfmt-1.88.0-x86_64-unknown-linux-gnu.tar.xz");
        assert_eq!(
            list[3].sha256,
            "55f4c150a865cae19cfa5f5f2b5eec84ed98dc3a1c1c406d4323c63d896c3f1d"
        );
        let mirrored = packages(MANIFEST, &pin, "x86_64-unknown-linux-gnu", "file:///m/").unwrap();
        assert_eq!(
            mirrored[3].url,
            "file:///m/dist/2025-06-26/rustfmt-1.88.0-x86_64-unknown-linux-gnu.tar.xz"
        );
    }

    #[test]
    fn a_package_the_manifest_lacks_refuses() {
        let pin = Pin {
            channel: ch("1.88.0"),
            components: vec!["miri".into()],
            targets: vec![],
        };
        let e = packages(MANIFEST, &pin, "x86_64-unknown-linux-gnu", DIST)
            .err()
            .unwrap();
        assert!(e.said.contains("has no miri-preview"), "{}", e.said);
    }

    #[test]
    fn a_pin_asking_more_is_kept_apart() {
        let pin = |components: &[&str]| Pin {
            channel: ch("1.88.0"),
            components: components.iter().map(|c| c.to_string()).collect(),
            targets: vec![],
        };
        let host = "x86_64-unknown-linux-gnu";
        assert_ne!(key(&pin(&[]), host), key(&pin(&["clippy"]), host));
        assert_eq!(
            key(&pin(&["clippy", "rustfmt"]), host),
            key(&pin(&["rustfmt", "clippy"]), host)
        );
        assert!(key(&pin(&[]), host).starts_with("1.88.0-x86_64-unknown-linux-gnu-"));
    }

    #[test]
    fn the_installed_rustc_is_the_pin_only_at_its_exact_version() {
        let pin = ch("1.88.0");
        assert!(is_channel("rustc 1.88.0 (6b00bc388 2025-06-23)", &pin));
        assert!(!is_channel(
            "rustc 1.100.1 (20ddd0171 2026-11-25) (Arch Linux rust 1:1.100.1-1)",
            &pin
        ));
    }

    /// The known case, from Rust's own dist server (network, ~250 MB, so asked for by name):
    /// `LAND_TOOLCHAIN_LIVE=DIR cargo test --lib -- --ignored a_real_pin`. 1.88.0 under rustup's default profile
    /// (rustfmt and clippy) is fetched into DIR and each of its tools answers with its version.
    #[test]
    #[ignore]
    fn a_real_pin_is_fetched_and_runs() {
        let cache =
            PathBuf::from(std::env::var("LAND_TOOLCHAIN_LIVE").expect("LAND_TOOLCHAIN_LIVE=DIR"));
        let tree = cache.join("tree");
        std::fs::create_dir_all(&tree).unwrap();
        std::fs::write(
            tree.join("rust-toolchain.toml"),
            "[toolchain]\nchannel = \"1.88.0\"\n",
        )
        .unwrap();
        let u = for_tree(&tree, &cache, DIST).unwrap_or_else(|s| panic!("{}", s.said));
        assert!(
            u.said
                .starts_with("rustc 1.88.0 (6b00bc388 2025-06-23), the pin"),
            "{}",
            u.said
        );
        let bin = u.bin.expect("fetched");
        for tool in ["cargo", "cargo-fmt", "cargo-clippy"] {
            let o = run(&bin.join(tool).to_string_lossy(), &["--version"], &tree);
            assert!(o.ok, "{tool}: {}", o.both());
        }
    }
}
