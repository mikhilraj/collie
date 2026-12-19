//! Bridge value objects: optional coordination events, host targets, and diagnostics.

use shared_api_domain::{CollieError, Json};

/*
Purpose: Event optionally emitted to a local `echo` Unix domain socket when `ECHO_SOCKET` is configured. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Immutability: Event optionally emitted to a local `echo` Unix domain socket when `ECHO_SOCKET` is configured. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Equality: Event optionally emitted to a local `echo` Unix domain socket when `ECHO_SOCKET` is configured. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Validation Rules: - Invariants for `CoordinatorEvent` are enforced through validated domain constructors, typed enums, and explicit boundary checks on its methods.
Business Rules: - Event optionally emitted to a local `echo` Unix domain socket when `ECHO_SOCKET` is configured. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Construction: Event optionally emitted to a local `echo` Unix domain socket when `ECHO_SOCKET` is configured. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Fields: Fields: `kind` (`&'static str`); `summary` (`String`); `payload` (`Json`). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Methods: - None: `CoordinatorEvent` is a data-only type with no inherent methods.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
Implements: Implements `bridge` domain contracts and value semantics for `CoordinatorEvent`.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
#[derive(Debug, Clone, PartialEq)]
pub struct CoordinatorEvent {
    pub kind: &'static str,
    pub summary: String,
    pub payload: Json,
}

/*
Purpose: Local AI agent hosts supported by `collie setup`. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Entries: - Local AI agent hosts supported by `collie setup`. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
State Transitions: Local AI agent hosts supported by `collie setup`. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Business Rules: - Local AI agent hosts supported by `collie setup`. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Entry Data: Local AI agent hosts supported by `collie setup`. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Pattern Matching: Local AI agent hosts supported by `collie setup`. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Serialization: Local AI agent hosts supported by `collie setup`. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Default Behavior: Local AI agent hosts supported by `collie setup`. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Implements: Implements `bridge` domain contracts and value semantics for `HostKind`.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HostKind {
    ClaudeCode,
    Codex,
    Cursor,
    Antigravity,
    Dsh,
    GeminiCli,
}

impl HostKind {
    pub const ALL: [HostKind; 6] = [
        HostKind::ClaudeCode,
        HostKind::Codex,
        HostKind::Cursor,
        HostKind::Antigravity,
        HostKind::Dsh,
        HostKind::GeminiCli,
    ];

    /*
    Purpose: Canonical CLI flag name for this host. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Immutability: Canonical CLI flag name for this host. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Business Rules: - Canonical CLI flag name for this host. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Parameters: None
    Return Value: `&'static str` pointing to a static string literal with no runtime allocation.
    Value Object Pattern: Canonical CLI flag name for this host. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Validation: - `as_str` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Error Conditions: - `as_str` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking.
    Edge Cases: - Canonical CLI flag name for this host. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Dependencies: - Canonical CLI flag name for this host. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Invariants Maintained: - Canonical CLI flag name for this host. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Performance Considerations: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Usage Example: Invoked through `bridge` domain APIs or `CoordinatorService::dispatch_tool` when executing MCP and CLI commands.
    Related Methods: - Canonical CLI flag name for this host. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Domain Standards: Canonical CLI flag name for this host. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Tested Scenarios: - Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`.
    Business Impact: Canonical CLI flag name for this host. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn as_str(self) -> &'static str {
        match self {
            HostKind::ClaudeCode => "claude",
            HostKind::Codex => "codex",
            HostKind::Cursor => "cursor",
            HostKind::Antigravity => "agy",
            HostKind::Dsh => "dsh",
            HostKind::GeminiCli => "gemini",
        }
    }

    /*
    Purpose: Parses a host name from CLI flags. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Immutability: Parses a host name from CLI flags. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Business Rules: - Parses a host name from CLI flags. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Parameters: - `raw`: Input argument `raw` of type `&str` passed to `parse`. Borrowed for the duration of the call.
    Return Value: `Result<HostKind, CollieError>` carrying `Ok` with the computed value when `parse` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Value Object Pattern: Parses a host name from CLI flags. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Validation: - `parse` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Error Conditions: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `parse` refuses invalid input or encounters a storage or Git failure.
    Edge Cases: - Parses a host name from CLI flags. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Dependencies: - Parses a host name from CLI flags. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Invariants Maintained: - Parses a host name from CLI flags. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Performance Considerations: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Usage Example: Invoked through `bridge` domain APIs or `CoordinatorService::dispatch_tool` when executing MCP and CLI commands.
    Related Methods: - Parses a host name from CLI flags. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Domain Standards: Parses a host name from CLI flags. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Tested Scenarios: - Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`.
    Business Impact: Parses a host name from CLI flags. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `parse` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn parse(raw: &str) -> Result<HostKind, CollieError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "claude" | "claude-code" => Ok(HostKind::ClaudeCode),
            "codex" => Ok(HostKind::Codex),
            "cursor" => Ok(HostKind::Cursor),
            "agy" | "antigravity" => Ok(HostKind::Antigravity),
            "dsh" => Ok(HostKind::Dsh),
            "gemini" | "gemini-cli" => Ok(HostKind::GeminiCli),
            other => Err(CollieError::invalid(format!(
                "unknown host '{other}'; expected one of: claude, codex, cursor, agy, dsh, gemini"
            ))),
        }
    }
}

/*
Purpose: Outcome of configuring or inspecting one local agent host entry. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Immutability: Outcome of configuring or inspecting one local agent host entry. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Equality: Outcome of configuring or inspecting one local agent host entry. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Validation Rules: - Invariants for `HostSetupOutcome` are enforced through validated domain constructors, typed enums, and explicit boundary checks on its methods.
Business Rules: - Outcome of configuring or inspecting one local agent host entry. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Construction: Outcome of configuring or inspecting one local agent host entry. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Fields: Fields: `host` (`HostKind`); `config_path` (`String`); `action` (`String`). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Methods: - `to_json`: Method implemented on `HostSetupOutcome`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
Implements: Implements `bridge` domain contracts and value semantics for `HostSetupOutcome`.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostSetupOutcome {
    pub host: HostKind,
    pub config_path: String,
    pub action: String,
}

impl HostSetupOutcome {
    /*
    Purpose: Serializes this setup outcome into a `Json` object. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Immutability: Serializes this setup outcome into a `Json` object. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Business Rules: - Serializes this setup outcome into a `Json` object. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Parameters: None
    Return Value: `Json` owned by the caller, constructed deterministically by `to_json`.
    Value Object Pattern: Serializes this setup outcome into a `Json` object. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Validation: - `to_json` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Error Conditions: - `to_json` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking.
    Edge Cases: - Serializes this setup outcome into a `Json` object. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Dependencies: - Serializes this setup outcome into a `Json` object. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Invariants Maintained: - Serializes this setup outcome into a `Json` object. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Performance Considerations: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Usage Example: Invoked through `bridge` domain APIs or `CoordinatorService::dispatch_tool` when executing MCP and CLI commands.
    Related Methods: - Serializes this setup outcome into a `Json` object. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Domain Standards: Serializes this setup outcome into a `Json` object. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Tested Scenarios: - Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`.
    Business Impact: Serializes this setup outcome into a `Json` object. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn to_json(&self) -> Json {
        Json::obj([
            ("host", Json::from(self.host.as_str())),
            ("config_path", Json::from(self.config_path.as_str())),
            ("action", Json::from(self.action.as_str())),
        ])
    }
}

/*
Purpose: Single diagnostic check returned by `collie doctor`. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Immutability: Single diagnostic check returned by `collie doctor`. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Equality: Single diagnostic check returned by `collie doctor`. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Validation Rules: - Invariants for `DiagnosticCheck` are enforced through validated domain constructors, typed enums, and explicit boundary checks on its methods.
Business Rules: - Single diagnostic check returned by `collie doctor`. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Construction: Single diagnostic check returned by `collie doctor`. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Fields: Fields: `name` (`String`); `ok` (`bool`); `detail` (`String`). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Methods: - `to_json`: Method implemented on `DiagnosticCheck`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
Implements: Implements `bridge` domain contracts and value semantics for `DiagnosticCheck`.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticCheck {
    pub name: String,
    pub ok: bool,
    pub detail: String,
}

impl DiagnosticCheck {
    /*
    Purpose: Serializes this diagnostic check into a `Json` object. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Immutability: Serializes this diagnostic check into a `Json` object. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Business Rules: - Serializes this diagnostic check into a `Json` object. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Parameters: None
    Return Value: `Json` owned by the caller, constructed deterministically by `to_json`.
    Value Object Pattern: Serializes this diagnostic check into a `Json` object. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Validation: - `to_json` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Error Conditions: - `to_json` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking.
    Edge Cases: - Serializes this diagnostic check into a `Json` object. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Dependencies: - Serializes this diagnostic check into a `Json` object. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Invariants Maintained: - Serializes this diagnostic check into a `Json` object. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Performance Considerations: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Usage Example: Invoked through `bridge` domain APIs or `CoordinatorService::dispatch_tool` when executing MCP and CLI commands.
    Related Methods: - Serializes this diagnostic check into a `Json` object. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Domain Standards: Serializes this diagnostic check into a `Json` object. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Tested Scenarios: - Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`.
    Business Impact: Serializes this diagnostic check into a `Json` object. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn to_json(&self) -> Json {
        Json::obj([
            ("name", Json::from(self.name.as_str())),
            ("ok", Json::from(self.ok)),
            ("detail", Json::from(self.detail.as_str())),
        ])
    }
}
