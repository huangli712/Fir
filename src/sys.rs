//
// Project : Fir (西湖)
// File    : src/sys.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : benchmark environment information
//

//!
//! Benchmark environment information.
//!

use std::process::Command;
use std::time::SystemTime;

use std::time::UNIX_EPOCH;

use std::fs::read_to_string;

/// The model name of the processor, or `unknown` on failure.
///
/// Reads `/proc/cpuinfo`, which exists on Linux only.
pub fn cpu_model() -> String {
    read_to_string("/proc/cpuinfo")
        .unwrap_or_default()
        .lines()
        .find(|l| l.starts_with("model name"))
        .and_then(|l| l.split(':').nth(1))
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "unknown".to_string())
}

/// The version line of the `rustc` on the path, or `unknown` on failure.
pub fn rustc_version() -> String {
    Command::new("rustc")
        .arg("--version")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".to_string())
}

/// The date of today in UTC as `YYYYMMDD`.
///
/// # Panics
/// Panics when the clock is before the unix epoch.
pub fn date_stamp() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_secs();
    date_stamp_from_unix(secs)
}

/// The date of the unix time `secs` in UTC as `YYYYMMDD`.
///
/// `secs` is the number of seconds since the unix epoch.
pub fn date_stamp_from_unix(secs: u64) -> String {
    let days = secs / 86400;
    // civil-from-days (Howard Hinnant's algorithm)
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}{m:02}{d:02}")
}

/// The peak resident set size of the process so far in KiB, the `VmHWM`
/// of Linux.
///
/// Returns `None` off Linux, when `/proc/self/status` is unreadable or
/// has no `VmHWM` line, or on a parse failure.
pub fn peak_rss_kib() -> Option<usize> {
    #[cfg(target_os = "linux")]
    {
        let status = read_to_string("/proc/self/status").ok()?;
        let line = status.lines().find(|line| line.starts_with("VmHWM:"))?;
        line.split_whitespace().nth(1)?.parse().ok()
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The civil-from-days table, with two leap days.
    #[test]
    fn date_stamp_from_unix_table() {
        let table = [
            (0u64, "19700101"),
            (951782400, "20000229"),
            (1709164800, "20240229"),
            (2000000000, "20330518"),
            (86399, "19700101"),
            (86400, "19700102"),
        ];
        for (secs, want) in table {
            assert_eq!(date_stamp_from_unix(secs), want, "{secs}");
        }
    }

    /// The stamp of today is eight digits with a plausible year.
    #[test]
    fn date_stamp_is_a_utc_date_today() {
        let stamp = date_stamp();
        assert_eq!(stamp.len(), 8);
        assert!(stamp.bytes().all(|b| b.is_ascii_digit()), "{stamp}");
        let year: u32 = stamp[..4].parse().unwrap();
        assert!((2020..=2100).contains(&year), "{stamp}");
    }

    /// Both strings are non-empty on Linux; the content is not asserted.
    #[cfg(target_os = "linux")]
    #[test]
    fn cpu_model_and_rustc_version_are_non_empty() {
        assert!(!cpu_model().is_empty());
        assert!(!rustc_version().is_empty());
    }

    /// The peak resident size is positive and never decreases.
    #[cfg(target_os = "linux")]
    #[test]
    fn peak_rss_kib_on_linux() {
        let first = peak_rss_kib().expect("VmHWM on Linux");
        assert!(first > 0);
        let second = peak_rss_kib().expect("VmHWM on Linux");
        assert!(second >= first);
    }
}
