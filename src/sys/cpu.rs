//
// Project : Fir (西湖)
// File    : src/sys/cpu.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the model name of the processor
//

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

#[cfg(test)]
mod tests {
    use super::*;

    use crate::sys::rustc::rustc_version;

    /// Both strings are non-empty on Linux; the content is not asserted.
    #[cfg(target_os = "linux")]
    #[test]
    fn cpu_model_and_rustc_version_are_non_empty() {
        assert!(!cpu_model().is_empty());
        assert!(!rustc_version().is_empty());
    }
}
