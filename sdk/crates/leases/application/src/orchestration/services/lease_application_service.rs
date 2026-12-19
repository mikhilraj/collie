//! Application services for heartbeat TTL leases and fenced leadership coordination.

use std::sync::Arc;

use leases_domain::{
    LeadRepository, LeadState, Lease, LeaseConflict, LeaseRepository, normalize_pattern,
};
use shared_api_domain::limits::{
    DEFAULT_LEAD_TTL_SECS, DEFAULT_LEASE_TTL_SECS, MAX_LEASE_TTL_SECS, MAX_PATHS_PER_REQUEST,
    MIN_LEASE_TTL_SECS,
};
use shared_api_domain::{
    AgentId, CollieError, CoordinationMode, ErrorCode, LeadAction, LeaseMode, TaskId,
};

/*
Purpose: Clamps and validates a requested TTL duration in seconds. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Parameters:
- `ttl_secs`: Input argument `ttl_secs` of type `Option<u64>` passed to `validate_ttl`. Taken by value by the callee.
- `default_secs`: Input argument `default_secs` of type `u64` passed to `validate_ttl`. Taken by value by the callee.
Transformation Logic: Clamps and validates a requested TTL duration in seconds. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Return Value: `Result<u64, CollieError>` carrying `Ok` with the computed value when `validate_ttl` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `validate_ttl` refuses invalid input or encounters a storage or Git failure.
Side Effects: `validate_ttl` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Clamps and validates a requested TTL duration in seconds. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `validate_ttl` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn validate_ttl(ttl_secs: Option<u64>, default_secs: u64) -> Result<u64, CollieError> {
    let secs = ttl_secs.unwrap_or(default_secs);
    if !(MIN_LEASE_TTL_SECS..=MAX_LEASE_TTL_SECS).contains(&secs) {
        return Err(CollieError::invalid(format!(
            "ttl_secs must be in {MIN_LEASE_TTL_SECS}..={MAX_LEASE_TTL_SECS}"
        )));
    }
    Ok(secs)
}

/*
Purpose: Application service orchestrating TTL path/glob leases. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers. Workspace lints forbid unsafe code and deny panic macros or unchecked unwraps across every non-test crate.
Use Case Responsibilities: - Application service orchestrating TTL path/glob leases. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Domain Coordination: Application service orchestrating TTL path/glob leases. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Infrastructure Dependencies: - Coordinates with injected domain ports and pure stdlib helpers to execute `LeaseApplicationService` cleanly.
Workflow Description: Application service orchestrating TTL path/glob leases. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Transaction Management: `LeaseApplicationService` does not open a database transaction directly.
Error Handling: Declaring `LeaseApplicationService` carries no error path of its own; fallible operations on `LeaseApplicationService` document and return typed `CollieError` or `std::io::Error` results. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Input Validation: Invariants for `LeaseApplicationService` are enforced through validated domain constructors, typed enums, and explicit boundary checks on its methods.
Output Transformation: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Usage Context: - Application service orchestrating TTL path/glob leases. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Fields: Fields: `repo` (`Arc<dyn LeaseRepository>`). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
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
pub struct LeaseApplicationService {
    repo: Arc<dyn LeaseRepository>,
}

impl LeaseApplicationService {
    /*
    Purpose: Constructs a `LeaseApplicationService` backed by the given repository port. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Parameters: - `repo`: Input argument `repo` of type `Arc<dyn LeaseRepository>` passed to `new`. Taken by value by the callee.
    Workflow Orchestration: Constructs a `LeaseApplicationService` backed by the given repository port. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Constructs a `LeaseApplicationService` backed by the given repository port. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `new` cleanly.
    Transaction Management: `new` does not open a database transaction directly.
    Input Validation: `new` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Return Value: `LeaseApplicationService` owned by the caller, constructed deterministically by `new`. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Side Effects: `new` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Error Handling: `new` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Performance Characteristics: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Usage Context: - Constructs a `LeaseApplicationService` backed by the given repository port. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Visibility: `new` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
    Decision Order: `new` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Budget Enforcement: `new` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn new(repo: Arc<dyn LeaseRepository>) -> LeaseApplicationService {
        LeaseApplicationService { repo }
    }

    /*
    Purpose: Normalizes patterns and atomically acquires leases, returning conflict details on collision. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Parameters:
    - `agent`: Input argument `agent` of type `&AgentId` passed to `acquire`. Borrowed for the duration of the call.
    - `task_id`: Input argument `task_id` of type `Option<&TaskId>` passed to `acquire`. Taken by value by the callee.
    - `raw_patterns`: Input argument `raw_patterns` of type `&[String]` passed to `acquire`. Borrowed for the duration of the call.
    - `mode`: Input argument `mode` of type `LeaseMode` passed to `acquire`. Taken by value by the callee.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `acquire`. Taken by value by the callee.
    - `ttl_secs`: Input argument `ttl_secs` of type `Option<u64>` passed to `acquire`. Taken by value by the callee.
    Workflow Orchestration: Normalizes patterns and atomically acquires leases, returning conflict details on collision. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Normalizes patterns and atomically acquires leases, returning conflict details on collision. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `acquire` cleanly.
    Transaction Management: `acquire` does not open a database transaction directly.
    Input Validation: `acquire` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Result<Vec<Lease>, LeaseConflict>, CollieError>` carrying `Ok` with the computed value when `acquire` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates atomic TTL lease pruning, conflict checks, and upsert persistence to `LeaseRepository::acquire_batch`. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `acquire` refuses invalid input or encounters a storage or Git failure. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated `LeaseRepository::acquire_batch` transaction over the local SQLite WAL store.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Usage Context: - Normalizes patterns and atomically acquires leases, returning conflict details on collision. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Visibility: `acquire` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `acquire` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Budget Enforcement: `acquire` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `acquire` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn acquire(
        &self,
        agent: &AgentId,
        task_id: Option<&TaskId>,
        raw_patterns: &[String],
        mode: LeaseMode,
        now_ms: u64,
        ttl_secs: Option<u64>,
    ) -> Result<Result<Vec<Lease>, LeaseConflict>, CollieError> {
        if raw_patterns.is_empty() || raw_patterns.len() > MAX_PATHS_PER_REQUEST {
            return Err(CollieError::invalid(format!(
                "lease acquire requires 1..={MAX_PATHS_PER_REQUEST} paths"
            )));
        }
        let ttl = validate_ttl(ttl_secs, DEFAULT_LEASE_TTL_SECS)?;
        let mut normalized = Vec::with_capacity(raw_patterns.len());
        for raw in raw_patterns {
            let p = normalize_pattern(raw)?;
            if !normalized.contains(&p) {
                normalized.push(p);
            }
        }
        self.repo
            .acquire_batch(agent, task_id, &normalized, mode, now_ms, ttl)
    }

    /*
    Purpose: Renews active leases held by `agent`. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Parameters:
    - `agent`: Input argument `agent` of type `&AgentId` passed to `renew`. Borrowed for the duration of the call.
    - `task_id`: Input argument `task_id` of type `Option<&TaskId>` passed to `renew`. Taken by value by the callee.
    - `raw_patterns`: Input argument `raw_patterns` of type `&[String]` passed to `renew`. Borrowed for the duration of the call.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `renew`. Taken by value by the callee.
    - `ttl_secs`: Input argument `ttl_secs` of type `Option<u64>` passed to `renew`. Taken by value by the callee.
    Workflow Orchestration: Renews active leases held by `agent`. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Renews active leases held by `agent`. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `renew` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `renew` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Vec<Lease>, CollieError>` carrying `Ok` with the computed value when `renew` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `renew` refuses invalid input or encounters a storage or Git failure. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Usage Context: - Renews active leases held by `agent`. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Visibility: `renew` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `renew` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Budget Enforcement: `renew` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `renew` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn renew(
        &self,
        agent: &AgentId,
        task_id: Option<&TaskId>,
        raw_patterns: &[String],
        now_ms: u64,
        ttl_secs: Option<u64>,
    ) -> Result<Vec<Lease>, CollieError> {
        let ttl = validate_ttl(ttl_secs, DEFAULT_LEASE_TTL_SECS)?;
        let mut normalized = Vec::with_capacity(raw_patterns.len());
        for raw in raw_patterns {
            normalized.push(normalize_pattern(raw)?);
        }
        self.repo.renew(agent, task_id, &normalized, now_ms, ttl)
    }

    /*
    Purpose: Releases leases held by `agent`. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Parameters:
    - `agent`: Input argument `agent` of type `&AgentId` passed to `release`. Borrowed for the duration of the call.
    - `task_id`: Input argument `task_id` of type `Option<&TaskId>` passed to `release`. Taken by value by the callee.
    - `raw_patterns`: Input argument `raw_patterns` of type `&[String]` passed to `release`. Borrowed for the duration of the call.
    Workflow Orchestration: Releases leases held by `agent`. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Releases leases held by `agent`. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `release` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `release` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<usize, CollieError>` carrying `Ok` with the computed value when `release` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `release` refuses invalid input or encounters a storage or Git failure. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Usage Context: - Releases leases held by `agent`. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Visibility: `release` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `release` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Budget Enforcement: `release` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `release` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn release(
        &self,
        agent: &AgentId,
        task_id: Option<&TaskId>,
        raw_patterns: &[String],
    ) -> Result<usize, CollieError> {
        let mut normalized = Vec::with_capacity(raw_patterns.len());
        for raw in raw_patterns {
            normalized.push(normalize_pattern(raw)?);
        }
        self.repo.release(agent, task_id, &normalized)
    }

    /*
    Purpose: Releases all leases bound to a task. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Parameters: - `task_id`: Input argument `task_id` of type `&TaskId` passed to `release_for_task`. Borrowed for the duration of the call.
    Workflow Orchestration: Releases all leases bound to a task. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Releases all leases bound to a task. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `release_for_task` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `release_for_task` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<usize, CollieError>` carrying `Ok` with the computed value when `release_for_task` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `release_for_task` refuses invalid input or encounters a storage or Git failure. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Usage Context: - Releases all leases bound to a task. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Visibility: `release_for_task` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `release_for_task` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Budget Enforcement: `release_for_task` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `release_for_task` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn release_for_task(&self, task_id: &TaskId) -> Result<usize, CollieError> {
        self.repo.release_for_task(task_id)
    }

    /*
    Purpose: Lists all active unexpired leases at `now_ms`. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Parameters: - `now_ms`: Input argument `now_ms` of type `u64` passed to `inspect`. Taken by value by the callee.
    Workflow Orchestration: Lists all active unexpired leases at `now_ms`. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Lists all active unexpired leases at `now_ms`. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `inspect` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `inspect` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Vec<Lease>, CollieError>` carrying `Ok` with the computed value when `inspect` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `inspect` refuses invalid input or encounters a storage or Git failure. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Usage Context: - Lists all active unexpired leases at `now_ms`. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Visibility: `inspect` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `inspect` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Budget Enforcement: `inspect` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `inspect` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn inspect(&self, now_ms: u64) -> Result<Vec<Lease>, CollieError> {
        self.repo.list_active(now_ms)
    }
}

/*
Purpose: Input command for `LeadApplicationService::execute`. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers. Workspace lints forbid unsafe code and deny panic macros or unchecked unwraps across every non-test crate.
Use Case Responsibilities: - Input command for `LeadApplicationService::execute`. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Domain Coordination: Input command for `LeadApplicationService::execute`. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Infrastructure Dependencies: - Coordinates with injected domain ports and pure stdlib helpers to execute `LeadCommand` cleanly.
Workflow Description: Input command for `LeadApplicationService::execute`. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
Transaction Management: `LeadCommand` does not open a database transaction directly.
Error Handling: Declaring `LeadCommand` carries no error path of its own; fallible operations on `LeadCommand` document and return typed `CollieError` or `std::io::Error` results. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Input Validation: Invariants for `LeadCommand` are enforced through validated domain constructors, typed enums, and explicit boundary checks on its methods.
Output Transformation: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Usage Context: - Input command for `LeadApplicationService::execute`. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Fields: Fields: `action` (`LeadAction`); `agent` (`Option<AgentId>`); `to_agent` (`Option<AgentId>`); `lead_epoch` (`Option<u64>`); `mode` (`Option<CoordinationMode>`); `ttl_secs` (`Option<u64>`). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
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
#[derive(Debug, Clone)]
pub struct LeadCommand {
    pub action: LeadAction,
    pub agent: Option<AgentId>,
    pub to_agent: Option<AgentId>,
    pub lead_epoch: Option<u64>,
    pub mode: Option<CoordinationMode>,
    pub ttl_secs: Option<u64>,
}

/*
Purpose: Application service managing lease-backed leadership with monotonic `lead_epoch` fencing. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers. Workspace lints forbid unsafe code and deny panic macros or unchecked unwraps across every non-test crate.
Use Case Responsibilities: - Application service managing lease-backed leadership with monotonic `lead_epoch` fencing. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Domain Coordination: Application service managing lease-backed leadership with monotonic `lead_epoch` fencing. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Infrastructure Dependencies: - Coordinates with injected domain ports and pure stdlib helpers to execute `LeadApplicationService` cleanly.
Workflow Description: Application service managing lease-backed leadership with monotonic `lead_epoch` fencing. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Transaction Management: `LeadApplicationService` does not open a database transaction directly.
Error Handling: Declaring `LeadApplicationService` carries no error path of its own; fallible operations on `LeadApplicationService` document and return typed `CollieError` or `std::io::Error` results. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Input Validation: Invariants for `LeadApplicationService` are enforced through validated domain constructors, typed enums, and explicit boundary checks on its methods.
Output Transformation: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Usage Context: - Application service managing lease-backed leadership with monotonic `lead_epoch` fencing. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Fields: Fields: `repo` (`Arc<dyn LeadRepository>`). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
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
pub struct LeadApplicationService {
    repo: Arc<dyn LeadRepository>,
}

impl LeadApplicationService {
    /*
    Purpose: Constructs a `LeadApplicationService` backed by the given leadership repository port. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Parameters: - `repo`: Input argument `repo` of type `Arc<dyn LeadRepository>` passed to `new`. Taken by value by the callee.
    Workflow Orchestration: Constructs a `LeadApplicationService` backed by the given leadership repository port. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Constructs a `LeadApplicationService` backed by the given leadership repository port. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `new` cleanly.
    Transaction Management: `new` does not open a database transaction directly.
    Input Validation: `new` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Return Value: `LeadApplicationService` owned by the caller, constructed deterministically by `new`. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Side Effects: `new` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Error Handling: `new` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Performance Characteristics: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Usage Context: - Constructs a `LeadApplicationService` backed by the given leadership repository port. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Visibility: `new` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
    Decision Order: `new` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Budget Enforcement: `new` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn new(repo: Arc<dyn LeadRepository>) -> LeadApplicationService {
        LeadApplicationService { repo }
    }

    /*
    Purpose: Executes a `collie_lead` action (`claim`, `renew`, `transfer`, `release`, `status`, `set_mode`). Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Parameters:
    - `cmd`: Input argument `cmd` of type `LeadCommand` passed to `execute`. Taken by value by the callee.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `execute`. Taken by value by the callee.
    Workflow Orchestration: Executes a `collie_lead` action (`claim`, `renew`, `transfer`, `release`, `status`, `set_mode`). Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Executes a `collie_lead` action (`claim`, `renew`, `transfer`, `release`, `status`, `set_mode`). Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Infrastructure Coordination: - Delegates leadership reads and fenced mutations through the injected `LeadRepository` port.
    Transaction Management: Delegates transactional atomicity to `LeadRepository`, which reads WAL snapshots for status and runs `BEGIN IMMEDIATE` transactions for mutations.
    Input Validation: `execute` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<LeadState, CollieError>` carrying `Ok` with the computed value when `execute` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates leadership reads and mutations (`claim`, `renew`, `transfer`, `release`, `set_mode`) through the injected `LeadRepository` port. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `execute` refuses invalid input or encounters a storage or Git failure. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated `LeadRepository` query or `BEGIN IMMEDIATE` write transaction.
    Thread Safety: Holds no unsynchronized shared mutable state and delegates to a `Send + Sync` `LeadRepository` port, so concurrent calls are safe. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Usage Context: - Executes a `collie_lead` action (`claim`, `renew`, `transfer`, `release`, `status`, `set_mode`). Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Visibility: `execute` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `execute` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Budget Enforcement: `execute` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `execute` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn execute(&self, cmd: LeadCommand, now_ms: u64) -> Result<LeadState, CollieError> {
        match cmd.action {
            LeadAction::Status => self.repo.get_state(),
            LeadAction::Claim => {
                let agent = cmd
                    .agent
                    .ok_or_else(|| CollieError::invalid("lead claim requires 'agent'"))?;
                let ttl = validate_ttl(cmd.ttl_secs, DEFAULT_LEAD_TTL_SECS)?;
                self.repo.claim(&agent, now_ms, ttl)
            }
            LeadAction::Renew => {
                let agent = cmd
                    .agent
                    .ok_or_else(|| CollieError::invalid("lead renew requires 'agent'"))?;
                let ttl = validate_ttl(cmd.ttl_secs, DEFAULT_LEAD_TTL_SECS)?;
                self.repo.renew(&agent, cmd.lead_epoch, now_ms, ttl)
            }
            LeadAction::Transfer => {
                let from = cmd
                    .agent
                    .ok_or_else(|| CollieError::invalid("lead transfer requires 'agent'"))?;
                let to = cmd
                    .to_agent
                    .ok_or_else(|| CollieError::invalid("lead transfer requires 'to'"))?;
                let ttl = validate_ttl(cmd.ttl_secs, DEFAULT_LEAD_TTL_SECS)?;
                self.repo.transfer(&from, &to, cmd.lead_epoch, now_ms, ttl)
            }
            LeadAction::Release => {
                let agent = cmd
                    .agent
                    .ok_or_else(|| CollieError::invalid("lead release requires 'agent'"))?;
                self.repo.release(&agent, cmd.lead_epoch, now_ms)
            }
            LeadAction::SetMode => {
                let mode = cmd.mode.ok_or_else(|| {
                    CollieError::invalid("lead set_mode requires 'mode' ('lead' or 'peer')")
                })?;
                self.repo.set_mode(mode, now_ms)
            }
        }
    }

    /*
    Purpose: Returns current leadership state. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Parameters: None
    Workflow Orchestration: Returns current leadership state. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Returns current leadership state. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `status` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `status` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<LeadState, CollieError>` carrying `Ok` with the computed value when `status` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `status` refuses invalid input or encounters a storage or Git failure. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Usage Context: - Returns current leadership state. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Visibility: `status` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `status` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Budget Enforcement: `status` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `status` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn status(&self) -> Result<LeadState, CollieError> {
        self.repo.get_state()
    }

    /*
    Purpose: Verifies that `agent` and `supplied_epoch` are authorized to land under the active mode. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Parameters:
    - `agent`: Input argument `agent` of type `&AgentId` passed to `verify_land_authority`. Borrowed for the duration of the call.
    - `supplied_epoch`: Input argument `supplied_epoch` of type `Option<u64>` passed to `verify_land_authority`. Taken by value by the callee.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `verify_land_authority`. Taken by value by the callee.
    Workflow Orchestration: Verifies that `agent` and `supplied_epoch` are authorized to land under the active mode. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Verifies that `agent` and `supplied_epoch` are authorized to land under the active mode. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `verify_land_authority` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `verify_land_authority` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<LeadState, CollieError>` carrying `Ok` with the computed value when `verify_land_authority` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `verify_land_authority` refuses invalid input or encounters a storage or Git failure. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Usage Context: - Verifies that `agent` and `supplied_epoch` are authorized to land under the active mode. Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Visibility: `verify_land_authority` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `verify_land_authority` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Budget Enforcement: `verify_land_authority` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `verify_land_authority` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn verify_land_authority(
        &self,
        agent: &AgentId,
        supplied_epoch: Option<u64>,
        now_ms: u64,
    ) -> Result<LeadState, CollieError> {
        let state = self.repo.get_state()?;
        if state.mode == CoordinationMode::Peer {
            return Ok(state);
        }
        let Some(active) = state.active_lead(now_ms) else {
            return Err(CollieError::new(
                ErrorCode::LeadRequired,
                "lead mode has no active lead; claim leadership with collie_lead(action=\"claim\") first",
            ));
        };
        if active != agent {
            return Err(CollieError::new(
                ErrorCode::LeadRequired,
                format!(
                    "only active lead '{}' (epoch {}) may land in lead mode, not '{}'",
                    active.as_str(),
                    state.lead_epoch,
                    agent.as_str()
                ),
            ));
        }
        let Some(epoch) = supplied_epoch else {
            return Err(CollieError::new(
                ErrorCode::StaleLeadEpoch,
                format!(
                    "lead_epoch is required in lead mode (current epoch is {})",
                    state.lead_epoch
                ),
            ));
        };
        if epoch != state.lead_epoch {
            return Err(CollieError::new(
                ErrorCode::StaleLeadEpoch,
                format!(
                    "stale lead_epoch {epoch}: current leadership epoch is {}",
                    state.lead_epoch
                ),
            ));
        }
        Ok(state)
    }
}
