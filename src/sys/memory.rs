//
// Project : Fir (西湖)
// File    : src/sys/memory.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the peak resident set size of the process
//

use std::fs::read_to_string;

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
