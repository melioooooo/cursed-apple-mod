//! A small log file for bug reports: `cursed-apple-mod.log` in the cache
//! folder. Over 512 KB at launch it becomes `.log.old`, so at most ~1 MB
//! is ever kept.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX: u64 = 512 * 1024;

/// Log file path, and the last line written (repeats are skipped).
static LOG: Mutex<Option<(PathBuf, String)>> = Mutex::new(None);

pub fn path(cache: &Path) -> PathBuf {
    cache.join("cursed-apple-mod.log")
}

/// Start logging into `cache`; panics are logged too before the app stops.
pub fn init(cache: &Path) {
    let file = path(cache);
    if std::fs::metadata(&file).is_ok_and(|m| m.len() > MAX) {
        let _ = std::fs::rename(&file, file.with_extension("log.old"));
    }
    let _ = std::fs::create_dir_all(cache);
    *LOG.lock().unwrap_or_else(|e| e.into_inner()) = Some((file, String::new()));

    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        line(&format!("PANIC {info}"));
        default(info);
    }));
}

/// Append one timestamped line. Never fails: a log must not break the app.
pub fn line(text: &str) {
    let mut log = LOG.lock().unwrap_or_else(|e| e.into_inner());
    let Some((file, last)) = log.as_mut() else {
        return;
    };
    if last == text {
        return;
    }
    text.clone_into(last);
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    if let Ok(mut out) = OpenOptions::new().create(true).append(true).open(file) {
        let _ = writeln!(out, "{} {text}", stamp(secs));
    }
}

/// `2026-12-15 17:32:01Z` from Unix seconds (UTC, civil calendar).
fn stamp(secs: u64) -> String {
    let (days, rest) = ((secs / 86_400) as i64, secs % 86_400);
    // Howard Hinnant's days-to-date.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02}Z",
        rest / 3600,
        rest / 60 % 60,
        rest % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stamps_utc_dates() {
        assert_eq!(stamp(0), "1970-01-01 00:00:00Z");
        assert_eq!(stamp(951_782_400), "2000-02-29 00:00:00Z");
        assert_eq!(stamp(1_797_355_921), "2026-12-15 17:32:01Z");
    }

    #[test]
    fn writes_skips_repeats_and_rotates() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(path(tmp.path()), vec![b'x'; MAX as usize + 1]).unwrap();
        init(tmp.path());
        line("hello");
        line("hello");
        line("world");
        let text = std::fs::read_to_string(path(tmp.path())).unwrap();
        assert_eq!(text.lines().count(), 2, "{text}");
        assert!(text.contains(" hello\n") && text.ends_with(" world\n"));
        assert!(path(tmp.path()).with_extension("log.old").exists());
    }
}
