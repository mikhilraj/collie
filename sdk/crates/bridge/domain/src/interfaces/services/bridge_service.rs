//! Bridge infrastructure ports: optional echo notifier, host setup, diagnostics, and serialized land lock.

use shared_api_domain::{AgentId, CollieError};

use crate::models::value_objects::{CoordinatorEvent, DiagnosticCheck, HostKind, HostSetupOutcome};

/*
Description: Port for emitting best-effort notifications when `ECHO_SOCKET` is configured. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Business Rules: Port for emitting best-effort notifications when `ECHO_SOCKET` is configured. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Contract Guarantees: - Port for emitting best-effort notifications when `ECHO_SOCKET` is configured. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Implementation Responsibilities: - Port for emitting best-effort notifications when `ECHO_SOCKET` is configured. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Usage Context: - Port for emitting best-effort notifications when `ECHO_SOCKET` is configured. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Methods: - `notify`: Method implemented on `EventNotifierPort`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: Individual methods on `EventNotifierPort` declare their own borrowed parameters and lifetime relationships.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub trait EventNotifierPort: Send + Sync {
    /*
    Description: Publishes an event if an event bus is configured; silently no-ops otherwise. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Algorithm: Publishes an event if an event bus is configured; silently no-ops otherwise. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Business Rules Applied: Publishes an event if an event bus is configured; silently no-ops otherwise. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Validation Steps: `notify` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error. Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Domain Errors: None: infallible operation with no error path.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns the deterministic computed result without panicking or mutating unrelated state.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns the deterministic computed result without panicking or mutating unrelated state.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Publishes an event if an event bus is configured; silently no-ops otherwise. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Domain Standards: Publishes an event if an event bus is configured; silently no-ops otherwise. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Parameters: - `event`: Input argument `event` of type `&CoordinatorEvent` passed to `notify`. Borrowed for the duration of the call. Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Returns: None: returns unit `()` upon completion.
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
    fn notify(&self, event: &CoordinatorEvent);
}

/*
Description: Port for registering `collie mcp` inside local agent host config files. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Business Rules: Port for registering `collie mcp` inside local agent host config files. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Contract Guarantees: - Port for registering `collie mcp` inside local agent host config files. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Implementation Responsibilities: - Port for registering `collie mcp` inside local agent host config files. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Usage Context: - Port for registering `collie mcp` inside local agent host config files. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Methods: - `configure_host`: Method implemented on `HostConfigPort`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: Individual methods on `HostConfigPort` declare their own borrowed parameters and lifetime relationships.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub trait HostConfigPort: Send + Sync {
    /*
    Description: Writes or updates the `collie` stdio MCP server entry for the requested host. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Algorithm: Writes or updates the `collie` stdio MCP server entry for the requested host. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Business Rules Applied: Writes or updates the `collie` stdio MCP server entry for the requested host. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Validation Steps: `configure_host` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Domain Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `configure_host` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Writes or updates the `collie` stdio MCP server entry for the requested host. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Domain Standards: Writes or updates the `collie` stdio MCP server entry for the requested host. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Parameters:
    - `host`: Input argument `host` of type `HostKind` passed to `configure_host`. Taken by value by the callee. Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    - `binary_path`: Input argument `binary_path` of type `&str` passed to `configure_host`. Borrowed for the duration of the call. Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    - `dry_run`: Input argument `dry_run` of type `bool` passed to `configure_host`. Taken by value by the callee. Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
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
    ) -> Result<HostSetupOutcome, CollieError>;
}

/*
Description: Port for running environment and repository diagnostics (`collie doctor`). Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Business Rules: Port for running environment and repository diagnostics (`collie doctor`). Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Contract Guarantees: - Port for running environment and repository diagnostics (`collie doctor`). Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Implementation Responsibilities: - Port for running environment and repository diagnostics (`collie doctor`). Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Usage Context: - Port for running environment and repository diagnostics (`collie doctor`). Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Methods: - `run_checks`: Method implemented on `DiagnosticsPort`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: Individual methods on `DiagnosticsPort` declare their own borrowed parameters and lifetime relationships.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub trait DiagnosticsPort: Send + Sync {
    /*
    Description: Checks `git` availability/version (>= 2.38), repository common-dir, and SQLite state health. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Algorithm: Checks `git` availability/version (>= 2.38), repository common-dir, and SQLite state health. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Business Rules Applied: Checks `git` availability/version (>= 2.38), repository common-dir, and SQLite state health. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Validation Steps: `run_checks` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error. Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Domain Errors: None: infallible operation with no error path.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns the deterministic computed result without panicking or mutating unrelated state.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns the deterministic computed result without panicking or mutating unrelated state.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Checks `git` availability/version (>= 2.38), repository common-dir, and SQLite state health. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Domain Standards: Checks `git` availability/version (>= 2.38), repository common-dir, and SQLite state health. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Parameters: None
    Returns: `Vec<DiagnosticCheck>` owned by the caller, constructed deterministically by `run_checks`. Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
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
    fn run_checks(&self) -> Vec<DiagnosticCheck>;
}

/*
Description: Port providing an atomic database-backed lock serializing concurrent `collie_land` operations. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Business Rules: Port providing an atomic database-backed lock serializing concurrent `collie_land` operations. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Contract Guarantees: - Port providing an atomic database-backed lock serializing concurrent `collie_land` operations. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Implementation Responsibilities: - Port providing an atomic database-backed lock serializing concurrent `collie_land` operations. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Usage Context: - Port providing an atomic database-backed lock serializing concurrent `collie_land` operations. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Methods:
- `acquire_land_lock`: Method implemented on `LandLockPort`.
- `release_land_lock`: Method implemented on `LandLockPort`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: Individual methods on `LandLockPort` declare their own borrowed parameters and lifetime relationships.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub trait LandLockPort: Send + Sync {
    /*
    Description: Acquires the exclusive land lock for `agent` with a short safety TTL, returning a token. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Algorithm: Acquires the exclusive land lock for `agent` with a short safety TTL, returning a token. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Business Rules Applied: Acquires the exclusive land lock for `agent` with a short safety TTL, returning a token. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Validation Steps: `acquire_land_lock` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Domain Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `acquire_land_lock` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Acquires the exclusive land lock for `agent` with a short safety TTL, returning a token. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Domain Standards: Acquires the exclusive land lock for `agent` with a short safety TTL, returning a token. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Parameters:
    - `agent`: Input argument `agent` of type `&AgentId` passed to `acquire_land_lock`. Borrowed for the duration of the call. Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `acquire_land_lock`. Taken by value by the callee. Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    - `ttl_secs`: Input argument `ttl_secs` of type `u64` passed to `acquire_land_lock`. Taken by value by the callee. Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Returns: `Result<String, CollieError>` carrying `Ok` with the computed value when `acquire_land_lock` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn acquire_land_lock(
        &self,
        agent: &AgentId,
        now_ms: u64,
        ttl_secs: u64,
    ) -> Result<String, CollieError>;

    /*
    Description: Releases the exclusive land lock matching `token`. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Algorithm: Releases the exclusive land lock matching `token`. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Business Rules Applied: Releases the exclusive land lock matching `token`. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Validation Steps: `release_land_lock` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Domain Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `release_land_lock` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Releases the exclusive land lock matching `token`. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Domain Standards: Releases the exclusive land lock matching `token`. Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Parameters: - `token`: Input argument `token` of type `&str` passed to `release_land_lock`. Borrowed for the duration of the call. Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Returns: `Result<(), CollieError>` carrying `Ok` with the computed value when `release_land_lock` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn release_land_lock(&self, token: &str) -> Result<(), CollieError>;
}
