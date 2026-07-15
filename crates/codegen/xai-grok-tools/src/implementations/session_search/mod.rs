pub mod tool;
pub mod types;

pub use tool::SessionSearchTool;
pub use types::SessionSearchInput;

pub const SESSION_SEARCH_TOOL_NAME: &str = "session_search";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_name_matches_registered_id() {
        assert_eq!(
            xai_tool_runtime::Tool::id(&SessionSearchTool).to_string(),
            SESSION_SEARCH_TOOL_NAME
        );
    }
}
