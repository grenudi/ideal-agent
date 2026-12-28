//! The world a case lands in: a scratch folder with a home (a fake token in it), a cache, a bin of fakes in front of
//! PATH, git repositories made in it, and one landing through scripts/land with what it said.
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

/// What every case shares, set once before any case runs: the committer git writes (the shell tests exported it),
/// and the real git, which the fake git and the fakes' own git calls run.
pub fn once() {
    for k in ["GIT_AUTHOR_NAME", "GIT_COMMITTER_NAME"] {
        std::env::set_var(k, "t");
    }
    for k in ["GIT_AUTHOR_EMAIL", "GIT_COMMITTER_EMAIL"] {
        std::env::set_var(k, "t@t");
    }
    let git = on_path("git").expect("git is on PATH");
    std::env::set_var("FAKE_REAL_GIT", git);
}

/// The first `name` on PATH.
pub fn on_path(name: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|d| d.join(name))
        .find(|p| p.is_file())
}

/// A scratch folder for one case; removed when the case ends unless KEEP is set.
pub struct World {
    pub root: PathBuf,
    pub home: PathBuf,
    pub bin: PathBuf,
    pub cache: PathBuf,
    /// Which of fakes.rs's `gh` answers this case.
    gh: &'static str,
}

impl World {
    pub fn new(gh: &'static str) -> World {
        static N: AtomicUsize = AtomicUsize::new(0);
        let name = std::thread::current()
            .name()
            .unwrap_or("case")
            .replace("::", "-");
        let root = std::env::temp_dir().join(format!(
            "land-test-{}-{}-{name}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&root);
        let w = World {
            home: root.join("home"),
            bin: root.join("bin"),
            cache: root.join("cache"),
            root,
            gh,
        };
        write(
            &w.home.join(".config/ideal-agent/token"),
            "ghp_FAKE_land_test_0123456789\n",
        );
        std::fs::create_dir_all(&w.bin).expect("bin");
        w.fake("gh");
        w.fake("sleep");
        w
    }

    /// A folder in the world.
    pub fn at(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }

    /// Puts the fake `tool` (fakes.rs) in front of PATH.
    pub fn fake(&self, tool: &str) {
        let exe = std::env::current_exe().expect("the test program");
        let link = self.bin.join(tool);
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(exe, link).expect("a fake on PATH");
    }

    /// Takes the fake `tool` away.
    pub fn unfake(&self, tool: &str) {
        std::fs::remove_file(self.bin.join(tool)).expect("the fake was there");
    }

    /// `sh scripts/land` in `dir`, on this world's home, cache and fakes.
    pub fn land(&self, dir: &Path) -> Run {
        self.land_traced(dir, &[])
    }

    /// The same, the shell given `flags` (-x: traced).
    pub fn land_traced(&self, dir: &Path, flags: &[&str]) -> Run {
        let shim = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/land");
        let mut cmd = Command::new("sh");
        cmd.args(flags).arg(shim).current_dir(dir);
        for (k, _) in std::env::vars() {
            if k.starts_with("LAND_") || k.starts_with("FAKE_") && k != "FAKE_REAL_GIT" {
                cmd.env_remove(k);
            }
        }
        cmd.env_remove("LAND")
            .env_remove("GH_TOKEN")
            .env("LAND_BIN", env!("CARGO_BIN_EXE_land"))
            .env("HOME", &self.home)
            .env("XDG_CACHE_HOME", &self.cache)
            .env("AGENT_NAME", "tester.abc123")
            // the disk the tests run on may be full: only the test of the floor sets one
            .env("LAND_CACHE_FLOOR", "0")
            .env("FAKE_GH", self.gh);
        Run {
            cmd,
            bin: self.bin.clone(),
            tail: std::env::var("PATH").unwrap_or_default(),
        }
    }
}

impl Drop for World {
    fn drop(&mut self) {
        if std::env::var_os("KEEP").is_none() {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }
}

/// One landing about to run.
pub struct Run {
    cmd: Command,
    bin: PathBuf,
    tail: String,
}

impl Run {
    pub fn env(mut self, k: &str, v: impl AsRef<std::ffi::OsStr>) -> Run {
        self.cmd.env(k, v);
        self
    }

    pub fn args(mut self, a: &[&str]) -> Run {
        self.cmd.args(a);
        self
    }

    /// PATH after the fakes (the shell test's `PATH="$t/bin:/usr/bin:/bin"`).
    pub fn path_after(mut self, tail: &str) -> Run {
        self.tail = tail.into();
        self
    }

    pub fn go(self) -> Landed {
        self.go_until("", || {})
    }

    /// The same, `then` called while it runs, when a line of its output first holds `at` - for a line it says before
    /// it waits. Never said: `then` is not called. An empty `at` calls it at the first line, if there is one.
    pub fn go_until(mut self, at: &str, then: impl FnOnce()) -> Landed {
        use std::io::{BufRead, BufReader, Read};
        self.cmd
            .env("PATH", format!("{}:{}", self.bin.display(), self.tail))
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        let mut child = self.cmd.spawn().expect("sh starts");
        let mut stderr = child.stderr.take().expect("its stderr");
        let errors = std::thread::spawn(move || {
            let mut b = Vec::new();
            let _ = stderr.read_to_end(&mut b);
            String::from_utf8_lossy(&b).into_owned()
        });
        let mut lines = BufReader::new(child.stdout.take().expect("its stdout"));
        let mut then = Some(then);
        let (mut out, mut line) = (String::new(), Vec::new());
        while lines.read_until(b'\n', &mut line).expect("its output") > 0 {
            let said = String::from_utf8_lossy(&line);
            out.push_str(&said);
            if said.contains(at) {
                if let Some(then) = then.take() {
                    then();
                }
            }
            line.clear();
        }
        Landed {
            rc: child.wait().expect("land ends").code().unwrap_or(-1),
            out,
            err: errors.join().expect("its stderr is read"),
        }
    }
}

/// What a landing said, and how it ended.
pub struct Landed {
    pub rc: i32,
    pub out: String,
    pub err: String,
}

impl Landed {
    pub fn all(&self) -> String {
        format!("{}{}", self.out, self.err)
    }

    /// A line of its output holds `parts` in this order (grep's `A.*B`).
    pub fn said(&self, parts: &[&str]) -> bool {
        said_in(&self.all(), parts)
    }

    /// A line of its output is `line` whole (grep's `^line$`).
    pub fn said_line(&self, line: &str) -> bool {
        self.all().lines().any(|l| l == line)
    }

    /// How many lines hold `part`.
    pub fn count(&self, part: &str) -> usize {
        self.all().lines().filter(|l| l.contains(part)).count()
    }
}

/// A line of `text` holds `parts` in this order.
pub fn said_in(text: &str, parts: &[&str]) -> bool {
    text.lines().any(|l| {
        let mut rest = l;
        parts.iter().all(|p| match rest.find(p) {
            Some(i) => {
                rest = &rest[i + p.len()..];
                true
            }
            None => false,
        })
    })
}

/// git in `dir`, which must succeed: its output, trimmed.
pub fn git(dir: &Path, args: &[&str]) -> String {
    let o = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git starts");
    assert!(
        o.status.success(),
        "git {} in {} failed: {}",
        args.join(" "),
        dir.display(),
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

/// git in `dir`: whether it succeeded.
pub fn git_ok(dir: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git starts")
        .status
        .success()
}

/// `prog` in `dir`, which must succeed.
pub fn run(dir: &Path, prog: &str, args: &[&str]) {
    let o = Command::new(prog)
        .args(args)
        .current_dir(dir)
        .output()
        .expect("starts");
    assert!(
        o.status.success(),
        "{prog} {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&o.stderr)
    );
}

pub fn write(p: &Path, text: &str) {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).expect("a folder");
    }
    std::fs::write(p, text).expect("a file");
}

pub fn append(p: &Path, text: &str) {
    write(p, &format!("{}{text}", read(p)));
}

/// Holds the flock at `path` (made if missing) until the file is dropped: another landing's hold, as land takes it.
pub fn hold(path: &Path) -> std::fs::File {
    use std::os::unix::io::AsRawFd;
    let f = std::fs::File::options()
        .create(true)
        .append(true)
        .open(path)
        .expect("the lock file");
    // SAFETY: flock on a file descriptor this File owns; let go when it closes.
    assert_eq!(
        unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX) },
        0,
        "the lock"
    );
    f
}

/// The file's text; empty when there is none.
pub fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_default()
}

pub fn executable(p: &Path, text: &str) {
    use std::os::unix::fs::PermissionsExt;
    write(p, text);
    std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755)).expect("mode");
}

/// Rewrites the file's text.
pub fn edit(p: &Path, f: impl FnOnce(&str) -> String) {
    let t = read(p);
    write(p, &f(&t));
}

/// The text with each line that is `from` whole made `to` (sed's s/^from$/to/).
pub fn line_swap(text: &str, from: &str, to: &str) -> String {
    each_line(text, |l| if l == from { to.into() } else { l.into() })
}

/// The text with each line made by `f`, its line ends kept.
pub fn each_line(text: &str, f: impl Fn(&str) -> String) -> String {
    text.split_inclusive('\n')
        .map(|l| match l.strip_suffix('\n') {
            Some(body) => format!("{}\n", f(body)),
            None => f(l),
        })
        .collect()
}

/// A commit of `file` holding `text` in `dir`.
pub fn commit_file(dir: &Path, file: &str, text: &str, message: &str) {
    write(&dir.join(file), text);
    git(dir, &["add", file]);
    git(dir, &["commit", "-q", "-m", message]);
}

/// A bare origin (main) and a clone `w` of it on main, under `s` (the shell tests' scenario start).
pub struct Repo {
    pub s: PathBuf,
    pub bare: PathBuf,
    pub w: PathBuf,
    pub fake: PathBuf,
}

impl Repo {
    pub fn new(world: &World, name: &str) -> Repo {
        let s = world.at(name);
        let r = Repo {
            bare: s.join("origin.git"),
            w: s.join("w"),
            fake: s.join("fake"),
            s,
        };
        std::fs::create_dir_all(&r.fake).expect("fake");
        git(&r.s, &["init", "-q", "--bare", "-b", "main", "origin.git"]);
        git(&r.s, &["clone", "-q", "origin.git", "w"]);
        git_ok(&r.w, &["checkout", "-q", "-b", "main"]);
        r
    }

    /// A second clone of origin, `o`.
    pub fn other(&self) -> PathBuf {
        git(&self.s, &["clone", "-q", "origin.git", "o"]);
        self.s.join("o")
    }

    /// Origin's main.
    pub fn main_at(&self) -> String {
        git(&self.bare, &["rev-parse", "refs/heads/main"])
    }

    /// A file the fake gh wrote, its lines.
    pub fn fake_lines(&self, name: &str) -> Vec<String> {
        read(&self.fake.join(name))
            .lines()
            .map(String::from)
            .collect()
    }
}
