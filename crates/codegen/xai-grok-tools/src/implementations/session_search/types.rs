use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Input for the workspace-scoped `session_search` tool.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct SessionSearchInput {
    /// Full-text query. Specific terms, filenames, errors, and feature names work best.
    pub query: String,
    /// Maximum results to return. Defaults to 10 and is capped at 20.
    #[serde(default)]
    pub limit: Option<usize>,
    /// Pagination offset. Defaults to 0.
    #[serde(default)]
    pub offset: Option<usize>,
}
