//
// Project : Fir (西湖)
// File    : src/toml/path.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : dotted key paths
//

/// Joins a parent path and a key into one dotted path.
///
/// `parent` is the dotted path of the parent and `key` the last key.
pub fn join_path(parent: &str, key: &str) -> String {
    if parent.is_empty() {
        key.to_string()
    } else {
        format!("{parent}.{key}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A dotted path is joined below a parent and bare at the root.
    #[test]
    fn join_path_joins_below_a_parent_and_bare_at_the_root() {
        assert_eq!(join_path("", "nt"), "nt");
        assert_eq!(join_path("solver", "nt"), "solver.nt");
    }
}
