//! Repository port for persisting and atomically claiming task DAG nodes.

use shared_api_domain::{AgentId, CollieError, TaskId};

use crate::models::entities::Task;

/*
Description: Persistence port for the task DAG store. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
Persistence Rules: Persistence port for the task DAG store. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
Contract Guarantees: - Persistence port for the task DAG store. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Implementation Responsibilities: - Persistence port for the task DAG store. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Usage Context: - Persistence port for the task DAG store. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Methods:
- `insert`: Method implemented on `TaskRepository`.
- `get`: Method implemented on `TaskRepository`.
- `list`: Method implemented on `TaskRepository`.
- `update`: Method implemented on `TaskRepository`.
- `claim_atomically`: Method implemented on `TaskRepository`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: Individual methods on `TaskRepository` declare their own borrowed parameters and lifetime relationships.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub trait TaskRepository: Send + Sync {
    /*
    Description: Persists a new task node and its dependency edges. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Algorithm: Persists a new task node and its dependency edges. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Persistence Rules: Persists a new task node and its dependency edges. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Validation Steps: - `insert` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Side Effects: - Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Persistence Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `insert` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Persistence Impact: Persists a new task node and its dependency edges. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Persistence Standards: Persists a new task node and its dependency edges. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Parameters: - `task`: Input argument `task` of type `&Task` passed to `insert`. Borrowed for the duration of the call. Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Returns: `Result<(), CollieError>` carrying `Ok` with the computed value when `insert` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `insert` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn insert(&self, task: &Task) -> Result<(), CollieError>;

    /*
    Description: Loads one task by identifier, returning `None` if absent. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Algorithm: Loads one task by identifier, returning `None` if absent. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Persistence Rules: Loads one task by identifier, returning `None` if absent. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Validation Steps: - `get` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Side Effects: - Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Persistence Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `get` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Persistence Impact: Loads one task by identifier, returning `None` if absent. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Persistence Standards: Loads one task by identifier, returning `None` if absent. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Parameters: - `id`: Input argument `id` of type `&TaskId` passed to `get`. Borrowed for the duration of the call. Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Returns: `Result<Option<Task>, CollieError>` carrying `Ok` with the computed value when `get` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `get` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn get(&self, id: &TaskId) -> Result<Option<Task>, CollieError>;

    /*
    Description: Lists every task in the repository ordered by priority descending then creation time. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Algorithm: Lists every task in the repository ordered by priority descending then creation time. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Persistence Rules: Lists every task in the repository ordered by priority descending then creation time. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Validation Steps: - `list` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Side Effects: - Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Persistence Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `list` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Persistence Impact: Lists every task in the repository ordered by priority descending then creation time. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Persistence Standards: Lists every task in the repository ordered by priority descending then creation time. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Parameters: None
    Returns: `Result<Vec<Task>, CollieError>` carrying `Ok` with the computed value when `list` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `list` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn list(&self) -> Result<Vec<Task>, CollieError>;

    /*
    Description: Replaces an existing task record atomically. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Algorithm: Replaces an existing task record atomically. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Persistence Rules: Replaces an existing task record atomically. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Validation Steps: - `update` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Side Effects: - Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Persistence Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `update` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Persistence Impact: Replaces an existing task record atomically. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Persistence Standards: Replaces an existing task record atomically. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Parameters: - `task`: Input argument `task` of type `&Task` passed to `update`. Borrowed for the duration of the call. Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Returns: `Result<(), CollieError>` carrying `Ok` with the computed value when `update` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `update` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn update(&self, task: &Task) -> Result<(), CollieError>;

    /*
    Description: Atomically verifies readiness and transitions a claimable task to `Claimed`. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Algorithm: Atomically verifies readiness and transitions a claimable task to `Claimed`. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Persistence Rules: Atomically verifies readiness and transitions a claimable task to `Claimed`. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Validation Steps: - `claim_atomically` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Side Effects: - Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Persistence Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `claim_atomically` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Persistence Impact: Atomically verifies readiness and transitions a claimable task to `Claimed`. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Persistence Standards: Atomically verifies readiness and transitions a claimable task to `Claimed`. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Parameters:
    - `id`: Input argument `id` of type `&TaskId` passed to `claim_atomically`. Borrowed for the duration of the call. Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    - `agent`: Input argument `agent` of type `&AgentId` passed to `claim_atomically`. Borrowed for the duration of the call. Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    - `branch`: Input argument `branch` of type `&str` passed to `claim_atomically`. Borrowed for the duration of the call. Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    - `worktree_path`: Input argument `worktree_path` of type `&str` passed to `claim_atomically`. Borrowed for the duration of the call. Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `claim_atomically`. Taken by value by the callee. Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Returns: `Result<Task, CollieError>` carrying `Ok` with the computed value when `claim_atomically` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `claim_atomically` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn claim_atomically(
        &self,
        id: &TaskId,
        agent: &AgentId,
        branch: &str,
        worktree_path: &str,
        now_ms: u64,
    ) -> Result<Task, CollieError>;
}
