---
name: Session Search Tool
overview: Expose the existing FTS session index as a read-only `session_search` model tool, scoped strictly to the current workspace. Reuse the established memory-backend injection pattern; no FTS schema or indexing changes are required.
todos:
  - id: tool-contract
    content: Define the backend contract, bounded tool schema, formatter, and unit tests in xai-grok-tools
    status: completed
  - id: register-tool
    content: Add the tool kind/input taxonomy and register the backend-driven tool through AgentBuilder and SessionContext
    status: completed
  - id: wire-shell
    content: Implement the workspace-scoped shell adapter and preserve it across spawn and agent rebuild paths
    status: completed
  - id: verify-search
    content: Add scope/integration tests and run targeted checks for affected crates
    status: completed
isProject: false
---

# Add Session Search Tool

## Design
- Add a backend-neutral `SessionSearchBackend` trait and result types in [`crates/codegen/xai-grok-tools/src/types/`](crates/codegen/xai-grok-tools/src/types/), following `MemoryBackend`. The backend receives the session CWD internally, so the tool cannot request cross-workspace history.
- Add `session_search` under [`crates/codegen/xai-grok-tools/src/implementations/`](crates/codegen/xai-grok-tools/src/implementations/) with input `{ query, limit?, offset? }`. Default to 10 results, cap at 20, always request short snippets, and cap the formatted output at the standard tool-output limit.
- Return title, session ID, timestamp, score, matched fields, and snippet; include a retry note when the existing index reports `bootstrapping`. Never expose full transcripts.

## Registration and execution
- Add a distinct read-only `ToolKind::SessionSearch`, `ToolInput` variant, taxonomy label, and read-capability mappings in [`crates/codegen/xai-grok-tools/src/types/tool.rs`](crates/codegen/xai-grok-tools/src/types/tool.rs), [`crates/codegen/xai-grok-tools/src/types/tool_io.rs`](crates/codegen/xai-grok-tools/src/types/tool_io.rs), [`crates/codegen/xai-grok-tools/src/tool_taxonomy.rs`](crates/codegen/xai-grok-tools/src/tool_taxonomy.rs), and [`crates/codegen/xai-grok-workspace/src/capability.rs`](crates/codegen/xai-grok-workspace/src/capability.rs).
- Extend `SessionContext` and `AgentBuilder` with an optional backend, register the tool whenever that backend is present, and preserve the backend through agent rebuilds. Primary wiring points are [`crates/codegen/xai-grok-tools/src/registry/types.rs`](crates/codegen/xai-grok-tools/src/registry/types.rs), [`crates/codegen/xai-grok-agent/src/builder.rs`](crates/codegen/xai-grok-agent/src/builder.rs), and [`crates/codegen/xai-grok-shell/src/session/agent_rebuild.rs`](crates/codegen/xai-grok-shell/src/session/agent_rebuild.rs).
- Implement the shell backend as a thin adapter around `execute_search(grok_home(), ...)` in [`crates/codegen/xai-grok-shell/src/session/storage/search.rs`](crates/codegen/xai-grok-shell/src/session/storage/search.rs), always passing `cwd: Some(current_session_cwd)`. Construct it during session spawn in [`crates/codegen/xai-grok-shell/src/session/acp_session_impl/spawn.rs`](crates/codegen/xai-grok-shell/src/session/acp_session_impl/spawn.rs).

## Verification
- Unit-test input limits, output formatting, bootstrap messaging, workspace-scope enforcement, and graceful backend failures with a mock backend.
- Add builder tests proving the tool is registered only when the backend exists and remains allowed in read-only capability mode.
- Add one shell integration test proving the adapter returns only matching-CWD sessions through the existing FTS index.
- Run targeted formatting, checks, and tests for `xai-grok-tools`, `xai-grok-agent`, `xai-grok-workspace`, and `xai-grok-shell`.

## Scope
- No SQLite migration, reindexing change, global-search option, transcript-loading tool, or custom pager rendering in v1.
- Expected size: medium, roughly 10–15 production/test files, with most changes being registration plumbing rather than search logic.