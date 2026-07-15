//! Backend-neutral contract for searching prior sessions.
//!
//! The concrete shell implementation owns the workspace scope. Callers can
//! choose a query and pagination only; they cannot request another workspace.

/// A single session search hit.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionSearchResult {
    pub session_id: String,
    pub title: String,
    /// RFC 3339 timestamp, or an empty string when the stored timestamp is invalid.
    pub updated_at: String,
    /// FTS relevance score (higher is more relevant).
    pub score: f32,
    pub matched_fields: Vec<String>,
    pub snippet: Option<String>,
}

/// A page of workspace-scoped session search results.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionSearchResponse {
    pub results: Vec<SessionSearchResult>,
    pub next_offset: Option<usize>,
    pub total_estimate: Option<usize>,
    /// True while the existing session index is still bootstrapping.
    pub bootstrapping: bool,
}

/// Read-only interface used by the model-facing `session_search` tool.
#[async_trait::async_trait]
pub trait SessionSearchBackend: Send + Sync {
    /// Search sessions in the workspace captured by this backend.
    async fn search(
        &self,
        query: &str,
        limit: usize,
        offset: usize,
    ) -> Result<SessionSearchResponse, Box<dyn std::error::Error + Send + Sync>>;
}
