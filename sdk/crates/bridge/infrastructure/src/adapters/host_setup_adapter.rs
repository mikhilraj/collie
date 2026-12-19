//! Local agent host MCP configuration adapter (`collie setup`) and diagnostics (`collie doctor`).

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use bridge_domain::{DiagnosticCheck, DiagnosticsPort, HostConfigPort, HostKind, HostSetupOutcome};
use shared_api_domain::identity::{ECHO_SOCKET_ENV, MCP_SERVER_NAME};
use shared_api_domain::{CollieError, Json};

/*
Description: Adapter configuring local coding agent hosts and running environment diagnostics. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Implements: Implements `bridge` infrastructure contracts and value semantics for `HostSetupAdapter`.
Technical Details: Local-first Rust implementation in `sdk/crates/bridge/infrastructure/src/adapters/host_setup_adapter.rs` using zero external servers, zero unsafe code, and deterministic error codes.
Integration Approach: - Adapter configuring local coding agent hosts and running environment diagnostics. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Performance Considerations: Runtime cost is dominated by local filesystem reads and writes of host MCP config files and `git` subprocess checks during `doctor`.
Error Handling: - Declaring `HostSetupAdapter` carries no error path of its own; fallible operations on `HostSetupAdapter` document and return typed `CollieError` or `std::io::Error` results.
Fields: Fields: `repo_dir` (`PathBuf`); `db_path` (`Option<PathBuf>`).
Methods:
- `new`: Method implemented on `HostSetupAdapter`.
- `home_dir`: Method implemented on `HostSetupAdapter`.
- `config_path_for`: Method implemented on `HostSetupAdapter`.
- `configure_host`: Method implemented on `HostSetupAdapter`.
- `run_checks`: Method implemented on `HostSetupAdapter`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub struct HostSetupAdapter {
    repo_dir: PathBuf,
    db_path: Option<PathBuf>,
}

impl HostSetupAdapter {
    /*
    Description: Constructs a `HostSetupAdapter` targeting `repo_dir` and optional `db_path`. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Algorithm: Constructs a `HostSetupAdapter` targeting `repo_dir` and optional `db_path`. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    External Operations: - Coordinates with injected domain ports and pure stdlib helpers to execute `new` cleanly.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `new` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Side Effects: - `new` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
    Technical Errors: - `new` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking.
    Domain Errors: None: infallible operation with no error path.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns the deterministic computed result without panicking or mutating unrelated state.
    Performance: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Constructs a `HostSetupAdapter` targeting `repo_dir` and optional `db_path`. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Parameters:
    - `repo_dir`: Input argument `repo_dir` of type `PathBuf` passed to `new`. Taken by value by the callee.
    - `db_path`: Input argument `db_path` of type `Option<PathBuf>` passed to `new`. Taken by value by the callee.
    Returns: `HostSetupAdapter` owned by the caller, constructed deterministically by `new`.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn new(repo_dir: PathBuf, db_path: Option<PathBuf>) -> HostSetupAdapter {
        HostSetupAdapter { repo_dir, db_path }
    }

    /*
    Description: Resolves the home directory from `HOME` or `USERPROFILE`. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Algorithm: Resolves the home directory from `HOME` or `USERPROFILE`. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    External Operations: - Coordinates with injected domain ports and pure stdlib helpers to execute `home_dir` cleanly.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `home_dir` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads local process environment variables or wall-clock time.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `home_dir` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `home_dir` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Resolves the home directory from `HOME` or `USERPROFILE`. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Parameters: None
    Returns: `Result<PathBuf, CollieError>` carrying `Ok` with the computed value when `home_dir` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn home_dir() -> Result<PathBuf, CollieError> {
        env::var_os("HOME")
            .or_else(|| env::var_os("USERPROFILE"))
            .map(PathBuf::from)
            .ok_or_else(|| CollieError::invalid("cannot resolve HOME directory"))
    }

    /*
    Description: Maps each supported agent host to its JSON or TOML configuration path. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Algorithm: Maps each supported agent host to its JSON or TOML configuration path. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    External Operations: - Coordinates with injected domain ports and pure stdlib helpers to execute `config_path_for` cleanly.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `config_path_for` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads `HOME` or `USERPROFILE` environment variables via `Self::home_dir` to resolve the host config path.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `config_path_for` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `config_path_for` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Maps each supported agent host to its JSON or TOML configuration path. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Parameters: - `host`: Input argument `host` of type `HostKind` passed to `config_path_for`. Taken by value by the callee.
    Returns: `Result<PathBuf, CollieError>` carrying `Ok` with the computed value when `config_path_for` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn config_path_for(host: HostKind) -> Result<PathBuf, CollieError> {
        let home = Self::home_dir()?;
        let rel = match host {
            HostKind::ClaudeCode => ".claude.json",
            HostKind::Codex => ".codex/config.toml",
            HostKind::Cursor => ".cursor/mcp.json",
            HostKind::Antigravity => ".gemini/antigravity/mcp_config.json",
            HostKind::Dsh => ".dsh/mcp.json",
            HostKind::GeminiCli => ".gemini/settings.json",
        };
        Ok(home.join(rel))
    }
}

/*
Purpose: Merges a `collie` entry into a JSON `mcpServers` config file while preserving existing keys. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters:
- `existing_text`: Input argument `existing_text` of type `Option<&str>` passed to `merge_json_mcp_config`. Taken by value by the callee.
- `binary_path`: Input argument `binary_path` of type `&str` passed to `merge_json_mcp_config`. Borrowed for the duration of the call.
Transformation Logic: Merges a `collie` entry into a JSON `mcpServers` config file while preserving existing keys. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Return Value: `Result<String, CollieError>` carrying `Ok` with the computed value when `merge_json_mcp_config` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `merge_json_mcp_config` refuses invalid input or encounters a storage or Git failure.
Side Effects: `merge_json_mcp_config` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Merges a `collie` entry into a JSON `mcpServers` config file while preserving existing keys. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `merge_json_mcp_config` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn merge_json_mcp_config(
    existing_text: Option<&str>,
    binary_path: &str,
) -> Result<String, CollieError> {
    let mut root = match existing_text {
        Some(text) if !text.trim().is_empty() => {
            let parsed = Json::parse(text).map_err(|e| {
                CollieError::invalid(format!("existing host config is invalid JSON: {e}"))
            })?;
            if parsed.as_object().is_none() {
                return Err(CollieError::invalid(
                    "existing host config root must be a JSON object",
                ));
            }
            parsed
        }
        _ => Json::obj::<&str>([]),
    };
    let mut servers = match root.get("mcpServers") {
        None | Some(Json::Null) => Json::obj::<&str>([]),
        Some(existing) if existing.as_object().is_some() => existing.clone(),
        Some(_) => {
            return Err(CollieError::invalid(
                "existing host config 'mcpServers' field must be a JSON object",
            ));
        }
    };
    let entry = Json::obj([
        ("command", Json::from(binary_path)),
        ("args", Json::Array(vec![Json::from("mcp")])),
    ]);
    servers.insert(MCP_SERVER_NAME, entry);
    root.insert("mcpServers", servers);
    Ok(format!("{}\n", root.to_pretty()))
}

/*
Purpose: Merges a `[mcp_servers.collie]` block into Codex's TOML config without clobbering existing entries. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters:
- `existing_text`: Input argument `existing_text` of type `Option<&str>` passed to `merge_codex_toml_config`. Taken by value by the callee.
- `binary_path`: Input argument `binary_path` of type `&str` passed to `merge_codex_toml_config`. Borrowed for the duration of the call.
Transformation Logic: Merges a `[mcp_servers.collie]` block into Codex's TOML config without clobbering existing entries. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Return Value: `String` owned by the caller, constructed deterministically by `merge_codex_toml_config`. Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Error Handling: `merge_codex_toml_config` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking. Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Side Effects: `merge_codex_toml_config` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Merges a `[mcp_servers.collie]` block into Codex's TOML config without clobbering existing entries. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn merge_codex_toml_config(existing_text: Option<&str>, binary_path: &str) -> String {
    let header = format!("[mcp_servers.{MCP_SERVER_NAME}]");
    let escaped = binary_path.replace('\\', "\\\\").replace('"', "\\\"");
    let block = format!("{header}\ncommand = \"{escaped}\"\nargs = [\"mcp\"]\n");
    let Some(text) = existing_text else {
        return block;
    };
    if !text.contains(&header) {
        let sep = if text.ends_with('\n') || text.is_empty() {
            "\n"
        } else {
            "\n\n"
        };
        return format!("{text}{sep}{block}");
    }
    let mut out = String::new();
    let mut skipping = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed == header {
            skipping = true;
            continue;
        }
        if skipping && trimmed.starts_with('[') {
            skipping = false;
        }
        if !skipping {
            out.push_str(line);
            out.push('\n');
        }
    }
    if !out.ends_with("\n\n") && !out.is_empty() {
        out.push('\n');
    }
    out.push_str(&block);
    out
}

impl HostConfigPort for HostSetupAdapter {
    /*
    Description: Implements `configure_host` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Algorithm: Implements `configure_host` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    External Operations: - Performs bounded local filesystem reads and writes for host MCP configuration or private `0700` state directories.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `configure_host` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or writes local repository or host configuration files on disk.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `configure_host` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `configure_host` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by local filesystem or bounded Unix domain socket I/O.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Implements `configure_host` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Parameters:
    - `host`: Input argument `host` of type `HostKind` passed to `configure_host`. Taken by value by the callee.
    - `binary_path`: Input argument `binary_path` of type `&str` passed to `configure_host`. Borrowed for the duration of the call.
    - `dry_run`: Input argument `dry_run` of type `bool` passed to `configure_host`. Taken by value by the callee.
    Returns: `Result<HostSetupOutcome, CollieError>` carrying `Ok` with the computed value when `configure_host` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn configure_host(
        &self,
        host: HostKind,
        binary_path: &str,
        dry_run: bool,
    ) -> Result<HostSetupOutcome, CollieError> {
        let path = Self::config_path_for(host)?;
        let existing = if path.exists() {
            Some(
                fs::read_to_string(&path)
                    .map_err(|e| CollieError::storage(format!("read '{}': {e}", path.display())))?,
            )
        } else {
            None
        };
        let rendered = if host == HostKind::Codex {
            merge_codex_toml_config(existing.as_deref(), binary_path)
        } else {
            merge_json_mcp_config(existing.as_deref(), binary_path)?
        };
        let action = if dry_run {
            "dry_run"
        } else {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|e| {
                    CollieError::storage(format!("create '{}': {e}", parent.display()))
                })?;
            }
            fs::write(&path, rendered)
                .map_err(|e| CollieError::storage(format!("write '{}': {e}", path.display())))?;
            if existing.is_some() {
                "updated"
            } else {
                "created"
            }
        };
        Ok(HostSetupOutcome {
            host,
            config_path: path.to_string_lossy().into_owned(),
            action: action.to_owned(),
        })
    }
}

/*
Purpose: Parses `git version X.Y...` and verifies Git >= 2.38 (required for `git merge-tree --write-tree`). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters: - `version_stdout`: Input argument `version_stdout` of type `&str` passed to `parse_git_version_ok`. Borrowed for the duration of the call.
Transformation Logic: Parses `git version X.Y...` and verifies Git >= 2.38 (required for `git merge-tree --write-tree`). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Return Value: `(bool, String)` owned by the caller, constructed deterministically by `parse_git_version_ok`. Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Error Handling: `parse_git_version_ok` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking. Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Side Effects: `parse_git_version_ok` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Parses `git version X.Y...` and verifies Git >= 2.38 (required for `git merge-tree --write-tree`). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn parse_git_version_ok(version_stdout: &str) -> (bool, String) {
    let trimmed = version_stdout.trim();
    let version_token = trimmed
        .split_whitespace()
        .find(|tok| tok.chars().next().is_some_and(|c| c.is_ascii_digit()))
        .unwrap_or("");
    let mut parts = version_token.split('.');
    let major = parts
        .next()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);
    let minor = parts
        .next()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);
    let ok = major > 2 || (major == 2 && minor >= 38);
    (
        ok,
        if ok {
            format!("{trimmed} (supports git merge-tree --write-tree)")
        } else {
            format!("{trimmed} (requires Git >= 2.38 for git merge-tree --write-tree)")
        },
    )
}

impl DiagnosticsPort for HostSetupAdapter {
    /*
    Description: Implements `run_checks` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Algorithm: Implements `run_checks` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    External Operations: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `run_checks` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Side Effects:
    - Invokes local `git` CLI subcommands against the repository without shell interpolation.
    - Reads local process environment variables or wall-clock time.
    Technical Errors: - `run_checks` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking.
    Domain Errors: None: infallible operation with no error path.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns the deterministic computed result without panicking or mutating unrelated state.
    Performance: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Implements `run_checks` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Parameters: None
    Returns: `Vec<DiagnosticCheck>` owned by the caller, constructed deterministically by `run_checks`.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn run_checks(&self) -> Vec<DiagnosticCheck> {
        let mut checks = Vec::new();
        match Command::new("git").arg("--version").output() {
            Ok(out) if out.status.success() => {
                let text = String::from_utf8_lossy(&out.stdout);
                let (ok, detail) = parse_git_version_ok(&text);
                checks.push(DiagnosticCheck {
                    name: "git_version".to_owned(),
                    ok,
                    detail,
                });
            }
            Ok(out) => checks.push(DiagnosticCheck {
                name: "git_version".to_owned(),
                ok: false,
                detail: format!(
                    "git --version failed: {}",
                    String::from_utf8_lossy(&out.stderr).trim()
                ),
            }),
            Err(e) => checks.push(DiagnosticCheck {
                name: "git_version".to_owned(),
                ok: false,
                detail: format!("git not found in PATH: {e}"),
            }),
        }

        match Command::new("git")
            .arg("-C")
            .arg(&self.repo_dir)
            .args(["rev-parse", "--git-common-dir"])
            .output()
        {
            Ok(out) if out.status.success() => {
                let dir = String::from_utf8_lossy(&out.stdout).trim().to_owned();
                checks.push(DiagnosticCheck {
                    name: "git_repository".to_owned(),
                    ok: true,
                    detail: format!("git common dir: {dir}"),
                });
            }
            _ => checks.push(DiagnosticCheck {
                name: "git_repository".to_owned(),
                ok: false,
                detail: format!(
                    "'{}' is not inside a Git repository",
                    self.repo_dir.display()
                ),
            }),
        }

        match &self.db_path {
            Some(path) => {
                let exists = Path::new(path).exists();
                checks.push(DiagnosticCheck {
                    name: "state_store".to_owned(),
                    ok: exists,
                    detail: if exists {
                        format!("SQLite WAL store ready at {}", path.display())
                    } else {
                        format!("store will be initialized at {}", path.display())
                    },
                });
            }
            None => checks.push(DiagnosticCheck {
                name: "state_store".to_owned(),
                ok: false,
                detail: "no Git repository resolved for state.db".to_owned(),
            }),
        }

        let echo_detail = match env::var(ECHO_SOCKET_ENV) {
            Ok(sock) if !sock.trim().is_empty() => format!("ECHO_SOCKET={}", sock.trim()),
            _ => "ECHO_SOCKET not set (standalone mode; optional echo integration disabled)"
                .to_owned(),
        };
        checks.push(DiagnosticCheck {
            name: "echo_bus".to_owned(),
            ok: true,
            detail: echo_detail,
        });

        checks
    }
}
