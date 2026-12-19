//! Bridge infrastructure adapter exports.

/*
Purpose: Implements `echo_notifier_adapter` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
External Service: Implements `echo_notifier_adapter` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Implements: - `EchoNotifierAdapter`: Best-effort event notifier that posts coordination events when `ECHO_SOCKET` is set.
Integration Approach: Implements `echo_notifier_adapter` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Contents: - `EchoNotifierAdapter`: Best-effort event notifier that posts coordination events when `ECHO_SOCKET` is set.
Performance Considerations: - `EchoNotifierAdapter`: Best-effort event notifier that posts coordination events when `ECHO_SOCKET` is set.
Error Handling: The `echo_notifier_adapter` module declaration itself carries no error path; fallible operations defined inside it return typed `CollieError` or `std::io::Error` values.
Serialization Strategy: Implements `echo_notifier_adapter` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Authentication & Security: Implements `echo_notifier_adapter` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Dependencies:
- Organizes `echo_notifier_adapter` declarations inside the bridge infrastructure crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `echo_notifier_adapter` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Related Modules:
- Organizes `echo_notifier_adapter` declarations inside the bridge infrastructure crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `echo_notifier_adapter` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod echo_notifier_adapter;
/*
Purpose: Implements `host_setup_adapter` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
External Service: Implements `host_setup_adapter` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Implements:
- `HostSetupAdapter`: Adapter configuring local coding agent hosts and running environment diagnostics.
- `merge_json_mcp_config`: Merges a `collie` entry into a JSON `mcpServers` config file while preserving existing keys.
- `merge_codex_toml_config`: Merges a `[mcp_servers.collie]` block into Codex's TOML config without clobbering existing entries.
- `parse_git_version_ok`: Parses `git version X.Y...` and verifies Git >= 2.38 (required for `git merge-tree --write-tree`).
Integration Approach: Implements `host_setup_adapter` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Contents:
- `HostSetupAdapter`: Adapter configuring local coding agent hosts and running environment diagnostics.
- `merge_json_mcp_config`: Merges a `collie` entry into a JSON `mcpServers` config file while preserving existing keys.
- `merge_codex_toml_config`: Merges a `[mcp_servers.collie]` block into Codex's TOML config without clobbering existing entries.
- `parse_git_version_ok`: Parses `git version X.Y...` and verifies Git >= 2.38 (required for `git merge-tree --write-tree`).
Performance Considerations:
- `HostSetupAdapter`: Adapter configuring local coding agent hosts and running environment diagnostics.
- `merge_json_mcp_config`: Merges a `collie` entry into a JSON `mcpServers` config file while preserving existing keys.
- `merge_codex_toml_config`: Merges a `[mcp_servers.collie]` block into Codex's TOML config without clobbering existing entries.
- `parse_git_version_ok`: Parses `git version X.Y...` and verifies Git >= 2.38 (required for `git merge-tree --write-tree`).
Error Handling: The `host_setup_adapter` module declaration itself carries no error path; fallible operations defined inside it return typed `CollieError` or `std::io::Error` values.
Serialization Strategy: Implements `host_setup_adapter` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Authentication & Security: Implements `host_setup_adapter` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Dependencies:
- Organizes `host_setup_adapter` declarations inside the bridge infrastructure crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `host_setup_adapter` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Related Modules:
- Organizes `host_setup_adapter` declarations inside the bridge infrastructure crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `host_setup_adapter` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod host_setup_adapter;

pub use echo_notifier_adapter::EchoNotifierAdapter;
pub use host_setup_adapter::HostSetupAdapter;
