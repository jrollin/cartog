//! How much of the machine's other indexed projects a server exposes.

use serde::Serialize;

/// How a user turns code access on; a repository's own config cannot.
pub(crate) const ENABLE_CODE_ACCESS: &str =
    "enable the cartog plugin's \"federated\" option, or start `cartog serve --federated`";

/// Resolved by the binary from the flag, the environment and `[mcp] federated`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Federation {
    /// This project only.
    #[default]
    Off,
    /// Project listing and symbol search by name. What a repository's own config can enable.
    Names,
    /// Also `project` on the read tools and semantic search: other projects' code.
    Full,
}

impl Federation {
    /// Whether the cross-project tools are exposed at all.
    #[must_use]
    pub fn lists_projects(self) -> bool {
        self != Self::Off
    }

    /// Whether other projects' source code can reach the session.
    #[must_use]
    pub fn reads_code(self) -> bool {
        self == Self::Full
    }
}
