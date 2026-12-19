//! Repository ports for atomic TTL lease and fenced leadership persistence.

use shared_api_domain::{AgentId, CollieError, CoordinationMode, LeaseMode, TaskId};

use crate::models::entities::{LeadState, Lease, LeaseConflict};

/*
Description: Persistence port for path/glob TTL leases. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
Persistence Rules: Persistence port for path/glob TTL leases. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
Contract Guarantees: - Persistence port for path/glob TTL leases. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Implementation Responsibilities: - Persistence port for path/glob TTL leases. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Usage Context: - Persistence port for path/glob TTL leases. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Methods:
- `acquire_batch`: Method implemented on `LeaseRepository`.
- `renew`: Method implemented on `LeaseRepository`.
- `release`: Method implemented on `LeaseRepository`.
- `release_for_task`: Method implemented on `LeaseRepository`.
- `list_active`: Method implemented on `LeaseRepository`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: Individual methods on `LeaseRepository` declare their own borrowed parameters and lifetime relationships.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub trait LeaseRepository: Send + Sync {
    /*
    Description: Atomically prunes expired leases, checks overlap conflicts, and acquires all requested patterns. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Atomically prunes expired leases, checks overlap conflicts, and acquires all requested patterns. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Rules: Atomically prunes expired leases, checks overlap conflicts, and acquires all requested patterns. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Validation Steps: - `acquire_batch` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Side Effects: - Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Persistence Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `acquire_batch` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Persistence Impact: Atomically prunes expired leases, checks overlap conflicts, and acquires all requested patterns. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Standards: Atomically prunes expired leases, checks overlap conflicts, and acquires all requested patterns. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters:
    - `agent`: Input argument `agent` of type `&AgentId` passed to `acquire_batch`. Borrowed for the duration of the call. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `task_id`: Input argument `task_id` of type `Option<&TaskId>` passed to `acquire_batch`. Taken by value by the callee. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `patterns`: Input argument `patterns` of type `&[String]` passed to `acquire_batch`. Borrowed for the duration of the call. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `mode`: Input argument `mode` of type `LeaseMode` passed to `acquire_batch`. Taken by value by the callee. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `acquire_batch`. Taken by value by the callee. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `ttl_secs`: Input argument `ttl_secs` of type `u64` passed to `acquire_batch`. Taken by value by the callee. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Returns: `Result<Result<Vec<Lease>, LeaseConflict>, CollieError>` carrying `Ok` with the computed value when `acquire_batch` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `acquire_batch` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn acquire_batch(
        &self,
        agent: &AgentId,
        task_id: Option<&TaskId>,
        patterns: &[String],
        mode: LeaseMode,
        now_ms: u64,
        ttl_secs: u64,
    ) -> Result<Result<Vec<Lease>, LeaseConflict>, CollieError>;

    /*
    Description: Renews active leases held by `agent` (filtered by optional patterns or task id). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Renews active leases held by `agent` (filtered by optional patterns or task id). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Rules: Renews active leases held by `agent` (filtered by optional patterns or task id). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Validation Steps: - `renew` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Side Effects: - Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Persistence Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `renew` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Persistence Impact: Renews active leases held by `agent` (filtered by optional patterns or task id). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Standards: Renews active leases held by `agent` (filtered by optional patterns or task id). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters:
    - `agent`: Input argument `agent` of type `&AgentId` passed to `renew`. Borrowed for the duration of the call. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `task_id`: Input argument `task_id` of type `Option<&TaskId>` passed to `renew`. Taken by value by the callee. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `patterns`: Input argument `patterns` of type `&[String]` passed to `renew`. Borrowed for the duration of the call. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `renew`. Taken by value by the callee. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `ttl_secs`: Input argument `ttl_secs` of type `u64` passed to `renew`. Taken by value by the callee. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Returns: `Result<Vec<Lease>, CollieError>` carrying `Ok` with the computed value when `renew` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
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
    fn renew(
        &self,
        agent: &AgentId,
        task_id: Option<&TaskId>,
        patterns: &[String],
        now_ms: u64,
        ttl_secs: u64,
    ) -> Result<Vec<Lease>, CollieError>;

    /*
    Description: Releases leases held by `agent` (all, or filtered by task id / patterns). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Releases leases held by `agent` (all, or filtered by task id / patterns). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Rules: Releases leases held by `agent` (all, or filtered by task id / patterns). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Validation Steps: - `release` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Side Effects: - Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Persistence Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `release` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Persistence Impact: Releases leases held by `agent` (all, or filtered by task id / patterns). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Standards: Releases leases held by `agent` (all, or filtered by task id / patterns). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters:
    - `agent`: Input argument `agent` of type `&AgentId` passed to `release`. Borrowed for the duration of the call. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `task_id`: Input argument `task_id` of type `Option<&TaskId>` passed to `release`. Taken by value by the callee. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `patterns`: Input argument `patterns` of type `&[String]` passed to `release`. Borrowed for the duration of the call. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Returns: `Result<usize, CollieError>` carrying `Ok` with the computed value when `release` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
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
    fn release(
        &self,
        agent: &AgentId,
        task_id: Option<&TaskId>,
        patterns: &[String],
    ) -> Result<usize, CollieError>;

    /*
    Description: Releases every lease attached to a given task regardless of owner. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Releases every lease attached to a given task regardless of owner. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Rules: Releases every lease attached to a given task regardless of owner. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Validation Steps: - `release_for_task` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Side Effects: - Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Persistence Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `release_for_task` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Persistence Impact: Releases every lease attached to a given task regardless of owner. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Standards: Releases every lease attached to a given task regardless of owner. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters: - `task_id`: Input argument `task_id` of type `&TaskId` passed to `release_for_task`. Borrowed for the duration of the call. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Returns: `Result<usize, CollieError>` carrying `Ok` with the computed value when `release_for_task` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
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
    fn release_for_task(&self, task_id: &TaskId) -> Result<usize, CollieError>;

    /*
    Description: Lists all active (unexpired) leases at `now_ms`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Lists all active (unexpired) leases at `now_ms`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Rules: Lists all active (unexpired) leases at `now_ms`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Validation Steps: - `list_active` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Side Effects: - Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Persistence Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `list_active` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Persistence Impact: Lists all active (unexpired) leases at `now_ms`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Standards: Lists all active (unexpired) leases at `now_ms`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters: - `now_ms`: Input argument `now_ms` of type `u64` passed to `list_active`. Taken by value by the callee. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Returns: `Result<Vec<Lease>, CollieError>` carrying `Ok` with the computed value when `list_active` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `list_active` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn list_active(&self, now_ms: u64) -> Result<Vec<Lease>, CollieError>;
}

/*
Description: Persistence port for lease-backed leadership and monotonic `lead_epoch` fencing. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
Persistence Rules: Persistence port for lease-backed leadership and monotonic `lead_epoch` fencing. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
Contract Guarantees: - Persistence port for lease-backed leadership and monotonic `lead_epoch` fencing. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Implementation Responsibilities: - Persistence port for lease-backed leadership and monotonic `lead_epoch` fencing. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Usage Context: - Persistence port for lease-backed leadership and monotonic `lead_epoch` fencing. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Methods:
- `get_state`: Method implemented on `LeadRepository`.
- `claim`: Method implemented on `LeadRepository`.
- `renew`: Method implemented on `LeadRepository`.
- `transfer`: Method implemented on `LeadRepository`.
- `release`: Method implemented on `LeadRepository`.
- `set_mode`: Method implemented on `LeadRepository`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: Individual methods on `LeadRepository` declare their own borrowed parameters and lifetime relationships.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub trait LeadRepository: Send + Sync {
    /*
    Description: Reads the current leadership state. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Reads the current leadership state. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Rules: Reads the current leadership state. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Validation Steps: - `get_state` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Side Effects: - Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Persistence Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `get_state` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Persistence Impact: Reads the current leadership state. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Standards: Reads the current leadership state. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters: None
    Returns: `Result<LeadState, CollieError>` carrying `Ok` with the computed value when `get_state` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `get_state` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn get_state(&self) -> Result<LeadState, CollieError>;

    /*
    Description: Atomically claims leadership if vacant or expired, incrementing `lead_epoch`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Atomically claims leadership if vacant or expired, incrementing `lead_epoch`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Rules: Atomically claims leadership if vacant or expired, incrementing `lead_epoch`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Validation Steps: - `claim` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Side Effects: - Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Persistence Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `claim` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Persistence Impact: Atomically claims leadership if vacant or expired, incrementing `lead_epoch`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Standards: Atomically claims leadership if vacant or expired, incrementing `lead_epoch`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters:
    - `agent`: Input argument `agent` of type `&AgentId` passed to `claim`. Borrowed for the duration of the call. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `claim`. Taken by value by the callee. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `ttl_secs`: Input argument `ttl_secs` of type `u64` passed to `claim`. Taken by value by the callee. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Returns: `Result<LeadState, CollieError>` carrying `Ok` with the computed value when `claim` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `claim` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn claim(&self, agent: &AgentId, now_ms: u64, ttl_secs: u64) -> Result<LeadState, CollieError>;

    /*
    Description: Renews leadership TTL for the active lead with matching `lead_epoch`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Renews leadership TTL for the active lead with matching `lead_epoch`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Rules: Renews leadership TTL for the active lead with matching `lead_epoch`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Validation Steps: - `renew` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Side Effects: - Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Persistence Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `renew` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Persistence Impact: Renews leadership TTL for the active lead with matching `lead_epoch`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Standards: Renews leadership TTL for the active lead with matching `lead_epoch`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters:
    - `agent`: Input argument `agent` of type `&AgentId` passed to `renew`. Borrowed for the duration of the call. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `expected_epoch`: Input argument `expected_epoch` of type `Option<u64>` passed to `renew`. Taken by value by the callee. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `renew`. Taken by value by the callee. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `ttl_secs`: Input argument `ttl_secs` of type `u64` passed to `renew`. Taken by value by the callee. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Returns: `Result<LeadState, CollieError>` carrying `Ok` with the computed value when `renew` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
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
    fn renew(
        &self,
        agent: &AgentId,
        expected_epoch: Option<u64>,
        now_ms: u64,
        ttl_secs: u64,
    ) -> Result<LeadState, CollieError>;

    /*
    Description: Voluntarily transfers leadership to `to_agent`, incrementing `lead_epoch`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Voluntarily transfers leadership to `to_agent`, incrementing `lead_epoch`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Rules: Voluntarily transfers leadership to `to_agent`, incrementing `lead_epoch`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Validation Steps: - `transfer` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Side Effects: - Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Persistence Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `transfer` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Persistence Impact: Voluntarily transfers leadership to `to_agent`, incrementing `lead_epoch`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Standards: Voluntarily transfers leadership to `to_agent`, incrementing `lead_epoch`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters:
    - `from_agent`: Input argument `from_agent` of type `&AgentId` passed to `transfer`. Borrowed for the duration of the call. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `to_agent`: Input argument `to_agent` of type `&AgentId` passed to `transfer`. Borrowed for the duration of the call. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `expected_epoch`: Input argument `expected_epoch` of type `Option<u64>` passed to `transfer`. Taken by value by the callee. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `transfer`. Taken by value by the callee. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `ttl_secs`: Input argument `ttl_secs` of type `u64` passed to `transfer`. Taken by value by the callee. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Returns: `Result<LeadState, CollieError>` carrying `Ok` with the computed value when `transfer` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `transfer` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn transfer(
        &self,
        from_agent: &AgentId,
        to_agent: &AgentId,
        expected_epoch: Option<u64>,
        now_ms: u64,
        ttl_secs: u64,
    ) -> Result<LeadState, CollieError>;

    /*
    Description: Releases leadership held by `agent`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Releases leadership held by `agent`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Rules: Releases leadership held by `agent`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Validation Steps: - `release` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Side Effects: - Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Persistence Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `release` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Persistence Impact: Releases leadership held by `agent`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Standards: Releases leadership held by `agent`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters:
    - `agent`: Input argument `agent` of type `&AgentId` passed to `release`. Borrowed for the duration of the call. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `expected_epoch`: Input argument `expected_epoch` of type `Option<u64>` passed to `release`. Taken by value by the callee. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `release`. Taken by value by the callee. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Returns: `Result<LeadState, CollieError>` carrying `Ok` with the computed value when `release` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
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
    fn release(
        &self,
        agent: &AgentId,
        expected_epoch: Option<u64>,
        now_ms: u64,
    ) -> Result<LeadState, CollieError>;

    /*
    Description: Switches coordination mode between `lead` and `peer`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Switches coordination mode between `lead` and `peer`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Rules: Switches coordination mode between `lead` and `peer`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Validation Steps: - `set_mode` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Side Effects: - Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Persistence Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `set_mode` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Persistence Impact: Switches coordination mode between `lead` and `peer`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Persistence Standards: Switches coordination mode between `lead` and `peer`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters:
    - `mode`: Input argument `mode` of type `CoordinationMode` passed to `set_mode`. Taken by value by the callee. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `set_mode`. Taken by value by the callee. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Returns: `Result<LeadState, CollieError>` carrying `Ok` with the computed value when `set_mode` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `set_mode` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn set_mode(&self, mode: CoordinationMode, now_ms: u64) -> Result<LeadState, CollieError>;
}
