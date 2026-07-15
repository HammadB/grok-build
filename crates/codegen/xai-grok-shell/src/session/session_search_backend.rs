//! Shell adapter for the model-facing session search tool.

use std::path::{Path, PathBuf};

use xai_grok_tools::types::session_search_backend::{
    SessionSearchBackend, SessionSearchResponse, SessionSearchResult,
};

pub(crate) struct ShellSessionSearchBackend {
    root_dir: PathBuf,
    cwd: String,
}

impl ShellSessionSearchBackend {
    pub(crate) fn new(cwd: &Path) -> Self {
        Self::with_root(crate::util::grok_home::grok_home(), cwd)
    }

    fn with_root(root_dir: PathBuf, cwd: &Path) -> Self {
        Self {
            root_dir,
            cwd: cwd.to_string_lossy().into_owned(),
        }
    }

    fn request(
        &self,
        query: &str,
        limit: usize,
        offset: usize,
    ) -> crate::session::storage::search::SessionSearchRequest {
        crate::session::storage::search::SessionSearchRequest {
            query: query.to_string(),
            cwd: Some(self.cwd.clone()),
            limit: limit.clamp(1, 20),
            offset,
            include_content: true,
        }
    }
}

#[async_trait::async_trait]
impl SessionSearchBackend for ShellSessionSearchBackend {
    async fn search(
        &self,
        query: &str,
        limit: usize,
        offset: usize,
    ) -> Result<SessionSearchResponse, Box<dyn std::error::Error + Send + Sync>> {
        let request = self.request(query, limit, offset);
        let response =
            crate::session::storage::search::execute_search(&self.root_dir, &request).await?;

        Ok(SessionSearchResponse {
            results: response
                .results
                .into_iter()
                .map(|row| SessionSearchResult {
                    session_id: row.session_id,
                    title: row.title,
                    updated_at: chrono::DateTime::from_timestamp(row.updated_at_unix, 0)
                        .map(|timestamp| timestamp.to_rfc3339())
                        .unwrap_or_default(),
                    score: row.score,
                    matched_fields: row.matched_fields,
                    snippet: row.snippet,
                })
                .collect(),
            next_offset: response.next_offset,
            total_estimate: response.total_estimate,
            bootstrapping: response.bootstrapping,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_is_always_workspace_scoped_and_requests_snippets() {
        let backend = ShellSessionSearchBackend::with_root(
            PathBuf::from("/tmp/grok-home"),
            Path::new("/workspace/current"),
        );
        let request = backend.request("needle", 999, 4);

        assert_eq!(request.cwd.as_deref(), Some("/workspace/current"));
        assert_eq!(request.limit, 20);
        assert_eq!(request.offset, 4);
        assert!(request.include_content);
    }
}
