//! The flow's file: one entry a line, in their order, readable by its owner only. Every writer goes through here, one
//! at a time under a lock, and the clock is this machine's. The file is written whole and put in place at once, so a
//! reader sees the flow before a change or after it. It is kept in no version control: a text taken out must not
//! live on in a history.
use anyhow::{Context, Result};
use flow_core::Flow;
use std::fs::{DirBuilder, File, OpenOptions};
use std::io::Write;
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Store {
    dir: PathBuf,
}

impl Store {
    /// The flow kept in `dir`, made for its owner alone when it is not there.
    pub fn open(dir: &Path) -> Result<Store> {
        for d in [dir.join("data"), dir.join("read")] {
            DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(&d)
                .with_context(|| format!("cannot make {}", d.display()))?;
        }
        Ok(Store { dir: dir.into() })
    }

    /// The folder the flow is kept in where nothing else is said: `flow` in the user's data folder.
    pub fn home(
        flow_dir: Option<String>,
        data: Option<String>,
        home: Option<String>,
    ) -> Result<PathBuf> {
        if let Some(dir) = flow_dir {
            return Ok(dir.into());
        }
        let data = data.map(PathBuf::from);
        let data = data.or_else(|| home.map(|h| PathBuf::from(h).join(".local/share")));
        Ok(data.context("HOME is not set")?.join("flow"))
    }

    fn file(&self) -> PathBuf {
        self.dir.join("data/entries.json")
    }

    /// The flow as it stands. A line that is no entry stops the reading: the flow is never guessed at.
    pub fn flow(&self) -> Result<Flow> {
        let file = self.file();
        let text = match std::fs::read_to_string(&file) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e).with_context(|| file.display().to_string()),
        };
        let entries = text.lines().zip(1..).map(|(line, i)| {
            serde_json::from_str(line).with_context(|| format!("{}:{i}", file.display()))
        });
        Flow::of(entries.collect::<Result<_>>()?).with_context(|| file.display().to_string())
    }

    /// Changes the flow by `change`, given the flow and the time, with no other writer between; what `change` says.
    pub fn change<T>(&self, change: impl FnOnce(&mut Flow, String) -> Result<T>) -> Result<T> {
        let _held = self.lock()?;
        let mut flow = self.flow()?;
        let said = change(&mut flow, utc(SystemTime::now()))?;
        let mut text = String::new();
        for entry in flow.entries() {
            text += &serde_json::to_string(entry)?;
            text.push('\n');
        }
        self.put("data", "entries.json", &text)?;
        Ok(said)
    }

    /// What differs once the flow has changed: a waiting reader looks again only then.
    pub fn mark(&self) -> Option<(u64, i64, i64)> {
        let m = std::fs::metadata(self.file()).ok()?;
        Some((m.ino(), m.mtime(), m.mtime_nsec()))
    }

    /// What a reader kept of how far it had come; none, None.
    pub fn read_up_to(&self, reader: &str) -> Option<String> {
        let kept = std::fs::read_to_string(self.dir.join("read").join(reader)).ok()?;
        Some(kept.trim().to_string()).filter(|k| !k.is_empty())
    }

    pub fn mark_read(&self, reader: &str, to: &str) -> Result<()> {
        self.put("read", reader, &format!("{to}\n"))
    }

    /// A file whole or not at all, whatever ends the program or the machine: written beside it, then put in its place.
    fn put(&self, folder: &str, name: &str, text: &str) -> Result<()> {
        let folder = self.dir.join(folder);
        let new = folder.join(format!("{name}.new"));
        let mut file = self.private(&new)?;
        file.set_len(0)?;
        file.write_all(text.as_bytes())?;
        file.sync_data()?;
        std::fs::rename(new, folder.join(name))?;
        File::open(folder)?.sync_all()?;
        Ok(())
    }

    fn lock(&self) -> Result<File> {
        let file = self.private(&self.dir.join("lock"))?;
        // held until the file is closed, by whatever way the program ends
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } != 0 {
            return Err(std::io::Error::last_os_error()).context("the flow's lock");
        }
        Ok(file)
    }

    fn private(&self, path: &Path) -> Result<File> {
        let mut how = OpenOptions::new();
        how.create(true).truncate(false).write(true).mode(0o600);
        how.open(path).with_context(|| path.display().to_string())
    }
}

/// `2026-12-27T21:09:27Z`.
fn utc(time: SystemTime) -> String {
    let s = time
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    let (day, second) = (s.div_euclid(86_400), s.rem_euclid(86_400));
    // days to a date of the Gregorian calendar, its year begun in March (Howard Hinnant, civil_from_days)
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    let (hour, minute, second) = (second / 3_600, second / 60 % 60, second % 60);
    format!("{y:04}-{m:02}-{d:02}T{hour:02}:{minute:02}:{second:02}Z")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn times_are_utc() {
        for (seconds, said) in [
            (0, "1970-01-01T00:00:00Z"),
            (951_782_400, "2000-02-29T00:00:00Z"),
            (1_798_405_767, "2026-12-27T21:09:27Z"),
        ] {
            assert_eq!(utc(UNIX_EPOCH + Duration::from_secs(seconds)), said);
        }
    }
}
