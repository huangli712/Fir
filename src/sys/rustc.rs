//
// Project : Fir (西湖)
// File    : src/sys/rustc.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the version of the rustc on the path
//

use std::process::Command;

/// The version line of the `rustc` on the path, or `unknown` on failure.
pub fn rustc_version() -> String {
    Command::new("rustc")
        .arg("--version")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".to_string())
}
