//
// Project : Fir (西湖)
// File    : src/sys/rustc.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the version of the rustc on the path
//

use std::process::Command;

/// The version line of the `rustc` on the path, or `unknown` when the
/// command fails or prints nothing.
pub fn rustc_version() -> String {
    let version = Command::new("rustc")
        .arg("--version")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    if version.is_empty() {
        "unknown".to_string()
    } else {
        version
    }
}
