//
// Project : Fir (西湖)
// File    : src/sys/date.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : date stamps in UTC
//

use std::time::SystemTime;

use std::time::UNIX_EPOCH;

/// The date of today in UTC as `YYYYMMDD`, or `unknown` when the clock is
/// before the unix epoch.
pub fn date_stamp() -> String {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(since) => date_stamp_from_unix(since.as_secs()),
        Err(_) => "unknown".to_string(),
    }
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
}
