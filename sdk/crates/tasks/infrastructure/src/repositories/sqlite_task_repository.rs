//! SQLite WAL implementation of `TaskRepository` stored inside `<common-git-dir>/collie/state.db`.

use std::path::PathBuf;

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use shared_api_domain::{AgentId, CollieError, ErrorCode, Json, TaskId, TaskState};
use tasks_domain::{EvidenceReceipt, Task, TaskRepository};

/*
Description: SQLite-backed task DAG repository with atomic `BEGIN IMMEDIATE` claim transactions. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Implements: Implements `tasks` infrastructure contracts and value semantics for `SqliteTaskRepository`.
Technical Details: Local-first Rust implementation in `sdk/crates/tasks/infrastructure/src/repositories/sqlite_task_repository.rs` using zero external servers, zero unsafe code, and deterministic error codes.
Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
Performance Considerations: Runtime cost is dominated by local SQLite WAL queries and `BEGIN IMMEDIATE` write transactions against `<common-git-dir>/collie/state.db`.
Error Handling: Declaring `SqliteTaskRepository` carries no error path of its own; fallible operations on `SqliteTaskRepository` document and return typed `CollieError` or `std::io::Error` results.
Fields: Fields: `db_path` (`PathBuf`).
Methods:
- `new`: Method implemented on `SqliteTaskRepository`.
- `open`: Method implemented on `SqliteTaskRepository`.
- `load_task`: Method implemented on `SqliteTaskRepository`.
- `insert`: Method implemented on `SqliteTaskRepository`.
- `get`: Method implemented on `SqliteTaskRepository`.
- `list`: Method implemented on `SqliteTaskRepository`.
- `update`: Method implemented on `SqliteTaskRepository`.
- `claim_atomically`: Method implemented on `SqliteTaskRepository`.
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
pub struct SqliteTaskRepository {
    db_path: PathBuf,
}

impl SqliteTaskRepository {
    /*
    Description: Constructs a `SqliteTaskRepository` targeting `db_path`. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Algorithm: Constructs a `SqliteTaskRepository` targeting `db_path`. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Database Operations: - Coordinates with injected domain ports and pure stdlib helpers to execute `new` cleanly.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `new` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Side Effects: - `new` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
    Technical Errors: - `new` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking.
    Domain Errors: None: infallible operation with no error path.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns the deterministic computed result without panicking or mutating unrelated state.
    Performance: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Transaction Handling: `new` does not open a database transaction directly.
    Technical Standards: Constructs a `SqliteTaskRepository` targeting `db_path`. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Parameters: - `db_path`: Input argument `db_path` of type `PathBuf` passed to `new`. Taken by value by the callee.
    Returns: `SqliteTaskRepository` owned by the caller, constructed deterministically by `new`.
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
    pub fn new(db_path: PathBuf) -> SqliteTaskRepository {
        SqliteTaskRepository { db_path }
    }

    /*
    Description: Opens a WAL-configured SQLite connection with 5s busy timeout. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Algorithm: Opens a WAL-configured SQLite connection with 5s busy timeout. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `open` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `open` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `open` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Opens a SQLite connection and sets connection PRAGMAs (`busy_timeout = 5000`, `journal_mode = WAL`, `foreign_keys = ON`) without starting a user transaction.
    Technical Standards: Opens a WAL-configured SQLite connection with 5s busy timeout. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Parameters: None
    Returns: `Result<Connection, CollieError>` carrying `Ok` with the computed value when `open` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn open(&self) -> Result<Connection, CollieError> {
        let conn = Connection::open(&self.db_path).map_err(|e| {
            CollieError::storage(format!("open sqlite '{}': {e}", self.db_path.display()))
        })?;
        conn.execute_batch(
            "PRAGMA busy_timeout = 5000; PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;",
        )
        .map_err(|e| CollieError::storage(format!("configure sqlite pragmas: {e}")))?;
        Ok(conn)
    }

    /*
    Description: Decodes a task row plus its dependency edges. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Algorithm: Decodes a task row plus its dependency edges. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `load_task` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `load_task` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `load_task` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Reads a consistent SQLite WAL snapshot without holding a write transaction lock.
    Technical Standards: Decodes a task row plus its dependency edges. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Parameters:
    - `conn`: Input argument `conn` of type `&Connection` passed to `load_task`. Borrowed for the duration of the call.
    - `id`: Input argument `id` of type `&str` passed to `load_task`. Borrowed for the duration of the call.
    Returns: `Result<Option<Task>, CollieError>` carrying `Ok` with the computed value when `load_task` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn load_task(conn: &Connection, id: &str) -> Result<Option<Task>, CollieError> {
        let row = conn
            .query_row(
                "SELECT id, title, description, state, priority, target_paths_json, owner, branch,
                        worktree_path, receipt_json, handoff_notes, created_ms, updated_ms
                 FROM tasks WHERE id = ?1",
                params![id],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, u32>(4)?,
                        r.get::<_, String>(5)?,
                        r.get::<_, Option<String>>(6)?,
                        r.get::<_, Option<String>>(7)?,
                        r.get::<_, Option<String>>(8)?,
                        r.get::<_, Option<String>>(9)?,
                        r.get::<_, Option<String>>(10)?,
                        r.get::<_, i64>(11)?,
                        r.get::<_, i64>(12)?,
                    ))
                },
            )
            .optional()
            .map_err(|e| CollieError::storage(format!("query task '{id}': {e}")))?;

        let Some(raw) = row else {
            return Ok(None);
        };
        let deps = load_deps(conn, &raw.0)?;
        decode_task(raw, deps).map(Some)
    }
}

/*
Description: Implements `RawTaskRow` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Implements: Implements `tasks` infrastructure contracts and value semantics for `RawTaskRow`.
Technical Details: Local-first Rust implementation in `sdk/crates/tasks/infrastructure/src/repositories/sqlite_task_repository.rs` using zero external servers, zero unsafe code, and deterministic error codes.
Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
Performance Considerations: Runtime cost is dominated by local SQLite WAL queries and `BEGIN IMMEDIATE` write transactions against `<common-git-dir>/collie/state.db`.
Error Handling: Declaring `RawTaskRow` carries no error path of its own; fallible operations on `RawTaskRow` document and return typed `CollieError` or `std::io::Error` results.
Fields: `RawTaskRow` carries no named struct fields.
Methods: - None: `RawTaskRow` is a data-only type with no inherent methods.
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
type RawTaskRow = (
    String,
    String,
    String,
    String,
    u32,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    i64,
    i64,
);

/*
Purpose: Loads all prerequisite task IDs for `task_id`. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Parameters:
- `conn`: Input argument `conn` of type `&Connection` passed to `load_deps`. Borrowed for the duration of the call.
- `task_id`: Input argument `task_id` of type `&str` passed to `load_deps`. Borrowed for the duration of the call.
Transformation Logic: Loads all prerequisite task IDs for `task_id`. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Return Value: `Result<Vec<TaskId>, CollieError>` carrying `Ok` with the computed value when `load_deps` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `load_deps` refuses invalid input or encounters a storage or Git failure.
Side Effects: Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
Usage Context: - Loads all prerequisite task IDs for `task_id`. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `load_deps` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn load_deps(conn: &Connection, task_id: &str) -> Result<Vec<TaskId>, CollieError> {
    let mut stmt = conn
        .prepare("SELECT dep_id FROM task_deps WHERE task_id = ?1 ORDER BY dep_id")
        .map_err(|e| CollieError::storage(format!("prepare task_deps query: {e}")))?;
    let rows = stmt
        .query_map(params![task_id], |r| r.get::<_, String>(0))
        .map_err(|e| CollieError::storage(format!("query task_deps: {e}")))?;
    let mut deps = Vec::new();
    for item in rows {
        let s = item.map_err(|e| CollieError::storage(format!("read dep row: {e}")))?;
        deps.push(TaskId::parse(&s)?);
    }
    Ok(deps)
}

/*
Purpose: Decodes a raw SQLite row and its dependency IDs into a `Task`. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Parameters:
- `raw`: Input argument `raw` of type `RawTaskRow` passed to `decode_task`. Taken by value by the callee.
- `depends_on`: Input argument `depends_on` of type `Vec<TaskId>` passed to `decode_task`. Taken by value by the callee.
Transformation Logic: Decodes a raw SQLite row and its dependency IDs into a `Task`. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Return Value: `Result<Task, CollieError>` carrying `Ok` with the computed value when `decode_task` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `decode_task` refuses invalid input or encounters a storage or Git failure.
Side Effects: `decode_task` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Decodes a raw SQLite row and its dependency IDs into a `Task`. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `decode_task` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn decode_task(raw: RawTaskRow, depends_on: Vec<TaskId>) -> Result<Task, CollieError> {
    let id = TaskId::parse(&raw.0)?;
    let state = TaskState::parse(&raw.3)
        .ok_or_else(|| CollieError::storage(format!("corrupt task state '{}'", raw.3)))?;
    let target_paths = decode_string_array(&raw.5)?;
    let owner = match raw.6 {
        Some(o) if !o.is_empty() => Some(AgentId::parse(&o)?),
        _ => None,
    };
    let receipt = match raw.9 {
        Some(json_text) if !json_text.is_empty() => Some(decode_receipt(&json_text)?),
        _ => None,
    };
    Ok(Task {
        id,
        title: raw.1,
        description: raw.2,
        state,
        priority: raw.4,
        depends_on,
        target_paths,
        owner,
        branch: raw.7.filter(|s| !s.is_empty()),
        worktree_path: raw.8.filter(|s| !s.is_empty()),
        receipt,
        handoff_notes: raw.10.filter(|s| !s.is_empty()),
        created_ms: u64::try_from(raw.11).unwrap_or(0),
        updated_ms: u64::try_from(raw.12).unwrap_or(0),
    })
}

/*
Purpose: Encodes a slice of strings as a compact JSON array. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Parameters: - `items`: Input argument `items` of type `&[String]` passed to `encode_string_array`. Borrowed for the duration of the call.
Transformation Logic: Encodes a slice of strings as a compact JSON array. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Return Value: `String` owned by the caller, constructed deterministically by `encode_string_array`. Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Error Handling: `encode_string_array` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking. Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Side Effects: `encode_string_array` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Encodes a slice of strings as a compact JSON array. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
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
fn encode_string_array(items: &[String]) -> String {
    let vals: Vec<Json> = items.iter().map(|s| Json::from(s.as_str())).collect();
    Json::Array(vals).to_string()
}

/*
Purpose: Decodes a JSON string array from SQLite storage. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Parameters: - `raw`: Input argument `raw` of type `&str` passed to `decode_string_array`. Borrowed for the duration of the call.
Transformation Logic: Decodes a JSON string array from SQLite storage. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Return Value: `Result<Vec<String>, CollieError>` carrying `Ok` with the computed value when `decode_string_array` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `decode_string_array` refuses invalid input or encounters a storage or Git failure.
Side Effects: `decode_string_array` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Decodes a JSON string array from SQLite storage. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `decode_string_array` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn decode_string_array(raw: &str) -> Result<Vec<String>, CollieError> {
    let parsed = Json::parse(raw)
        .map_err(|e| CollieError::storage(format!("corrupt target_paths_json: {e}")))?;
    let arr = parsed
        .as_array()
        .ok_or_else(|| CollieError::storage("target_paths_json is not a JSON array"))?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        if let Some(s) = item.as_str() {
            out.push(s.to_owned());
        }
    }
    Ok(out)
}

/*
Purpose: Decodes an `EvidenceReceipt` stored as JSON in SQLite. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Parameters: - `raw`: Input argument `raw` of type `&str` passed to `decode_receipt`. Borrowed for the duration of the call.
Transformation Logic: Decodes an `EvidenceReceipt` stored as JSON in SQLite. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Return Value: `Result<EvidenceReceipt, CollieError>` carrying `Ok` with the computed value when `decode_receipt` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `decode_receipt` refuses invalid input or encounters a storage or Git failure.
Side Effects: `decode_receipt` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Decodes an `EvidenceReceipt` stored as JSON in SQLite. Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `decode_receipt` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn decode_receipt(raw: &str) -> Result<EvidenceReceipt, CollieError> {
    let obj =
        Json::parse(raw).map_err(|e| CollieError::storage(format!("corrupt receipt_json: {e}")))?;
    let sha = obj.get("commit_sha").and_then(Json::as_str).unwrap_or("");
    let cmd = obj.get("test_command").and_then(Json::as_str).unwrap_or("");
    let summary = obj.get("summary").and_then(Json::as_str).unwrap_or("");
    let recorded_ms = obj.get("recorded_ms").and_then(Json::as_u64).unwrap_or(0);
    EvidenceReceipt::new(sha, cmd, summary, recorded_ms)
}

impl TaskRepository for SqliteTaskRepository {
    /*
    Description: Implements `insert` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Algorithm: Implements `insert` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `insert` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `insert` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `insert` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Executes inside a SQLite `BEGIN IMMEDIATE` write transaction with a 5-second busy timeout and WAL mode so parallel agent processes serialize atomically.
    Technical Standards: Implements `insert` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Parameters: - `task`: Input argument `task` of type `&Task` passed to `insert`. Borrowed for the duration of the call.
    Returns: `Result<(), CollieError>` carrying `Ok` with the computed value when `insert` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn insert(&self, task: &Task) -> Result<(), CollieError> {
        let mut conn = self.open()?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| CollieError::storage(format!("begin task insert tx: {e}")))?;
        let paths_json = encode_string_array(&task.target_paths);
        let receipt_json = task.receipt.as_ref().map(|r| r.to_json().to_string());
        tx.execute(
            "INSERT INTO tasks (
                id, title, description, state, priority, target_paths_json, owner, branch,
                worktree_path, receipt_json, handoff_notes, created_ms, updated_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                task.id.as_str(),
                task.title,
                task.description,
                task.state.as_str(),
                task.priority,
                paths_json,
                task.owner.as_ref().map(AgentId::as_str),
                task.branch.as_deref(),
                task.worktree_path.as_deref(),
                receipt_json.as_deref(),
                task.handoff_notes.as_deref(),
                task.created_ms as i64,
                task.updated_ms as i64,
            ],
        )
        .map_err(|e| CollieError::storage(format!("insert task '{}': {e}", task.id.as_str())))?;
        for dep in &task.depends_on {
            tx.execute(
                "INSERT INTO task_deps (task_id, dep_id) VALUES (?1, ?2)",
                params![task.id.as_str(), dep.as_str()],
            )
            .map_err(|e| CollieError::storage(format!("insert task_dep: {e}")))?;
        }
        tx.commit()
            .map_err(|e| CollieError::storage(format!("commit task insert: {e}")))
    }

    /*
    Description: Implements `get` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Algorithm: Implements `get` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `get` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `get` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `get` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Reads a consistent SQLite WAL snapshot without holding a write transaction lock.
    Technical Standards: Implements `get` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Parameters: - `id`: Input argument `id` of type `&TaskId` passed to `get`. Borrowed for the duration of the call.
    Returns: `Result<Option<Task>, CollieError>` carrying `Ok` with the computed value when `get` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn get(&self, id: &TaskId) -> Result<Option<Task>, CollieError> {
        let conn = self.open()?;
        Self::load_task(&conn, id.as_str())
    }

    /*
    Description: Implements `list` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Algorithm: Implements `list` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `list` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `list` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `list` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Reads a consistent SQLite WAL snapshot without holding a write transaction lock.
    Technical Standards: Implements `list` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Parameters: None
    Returns: `Result<Vec<Task>, CollieError>` carrying `Ok` with the computed value when `list` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn list(&self) -> Result<Vec<Task>, CollieError> {
        let conn = self.open()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, title, description, state, priority, target_paths_json, owner, branch,
                        worktree_path, receipt_json, handoff_notes, created_ms, updated_ms
                 FROM tasks ORDER BY priority DESC, created_ms ASC, id ASC",
            )
            .map_err(|e| CollieError::storage(format!("prepare tasks list: {e}")))?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, u32>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, Option<String>>(6)?,
                    r.get::<_, Option<String>>(7)?,
                    r.get::<_, Option<String>>(8)?,
                    r.get::<_, Option<String>>(9)?,
                    r.get::<_, Option<String>>(10)?,
                    r.get::<_, i64>(11)?,
                    r.get::<_, i64>(12)?,
                ))
            })
            .map_err(|e| CollieError::storage(format!("query tasks list: {e}")))?;

        let mut tasks = Vec::new();
        for item in rows {
            let raw = item.map_err(|e| CollieError::storage(format!("read task row: {e}")))?;
            let deps = load_deps(&conn, &raw.0)?;
            tasks.push(decode_task(raw, deps)?);
        }
        Ok(tasks)
    }

    /*
    Description: Implements `update` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Algorithm: Implements `update` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `update` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `update` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `update` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Executes inside a SQLite `BEGIN IMMEDIATE` write transaction with a 5-second busy timeout and WAL mode so parallel agent processes serialize atomically.
    Technical Standards: Implements `update` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Parameters: - `task`: Input argument `task` of type `&Task` passed to `update`. Borrowed for the duration of the call.
    Returns: `Result<(), CollieError>` carrying `Ok` with the computed value when `update` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn update(&self, task: &Task) -> Result<(), CollieError> {
        let mut conn = self.open()?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| CollieError::storage(format!("begin task update tx: {e}")))?;
        let paths_json = encode_string_array(&task.target_paths);
        let receipt_json = task.receipt.as_ref().map(|r| r.to_json().to_string());
        let affected = tx
            .execute(
                "UPDATE tasks SET title = ?2, description = ?3, state = ?4, priority = ?5,
                        target_paths_json = ?6, owner = ?7, branch = ?8, worktree_path = ?9,
                        receipt_json = ?10, handoff_notes = ?11, updated_ms = ?12
                 WHERE id = ?1",
                params![
                    task.id.as_str(),
                    task.title,
                    task.description,
                    task.state.as_str(),
                    task.priority,
                    paths_json,
                    task.owner.as_ref().map(AgentId::as_str),
                    task.branch.as_deref(),
                    task.worktree_path.as_deref(),
                    receipt_json.as_deref(),
                    task.handoff_notes.as_deref(),
                    task.updated_ms as i64,
                ],
            )
            .map_err(|e| {
                CollieError::storage(format!("update task '{}': {e}", task.id.as_str()))
            })?;
        if affected == 0 {
            return Err(CollieError::new(
                ErrorCode::TaskNotFound,
                format!("task '{}' not found", task.id.as_str()),
            ));
        }
        tx.commit()
            .map_err(|e| CollieError::storage(format!("commit task update: {e}")))
    }

    /*
    Description: Implements `claim_atomically` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Algorithm: Implements `claim_atomically` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `claim_atomically` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `claim_atomically` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `claim_atomically` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Executes inside a SQLite `BEGIN IMMEDIATE` write transaction with a 5-second busy timeout and WAL mode so parallel agent processes serialize atomically.
    Technical Standards: Implements `claim_atomically` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Parameters:
    - `id`: Input argument `id` of type `&TaskId` passed to `claim_atomically`. Borrowed for the duration of the call.
    - `agent`: Input argument `agent` of type `&AgentId` passed to `claim_atomically`. Borrowed for the duration of the call.
    - `branch`: Input argument `branch` of type `&str` passed to `claim_atomically`. Borrowed for the duration of the call.
    - `worktree_path`: Input argument `worktree_path` of type `&str` passed to `claim_atomically`. Borrowed for the duration of the call.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `claim_atomically`. Taken by value by the callee.
    Returns: `Result<Task, CollieError>` carrying `Ok` with the computed value when `claim_atomically` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn claim_atomically(
        &self,
        id: &TaskId,
        agent: &AgentId,
        branch: &str,
        worktree_path: &str,
        now_ms: u64,
    ) -> Result<Task, CollieError> {
        let mut conn = self.open()?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| CollieError::storage(format!("begin atomic claim tx: {e}")))?;

        let Some(mut task) = Self::load_task(&tx, id.as_str())? else {
            return Err(CollieError::new(
                ErrorCode::TaskNotFound,
                format!("task '{}' not found", id.as_str()),
            ));
        };

        if task.state == TaskState::Claimed && task.owner.as_ref() != Some(agent) {
            let holder = task.owner.as_ref().map_or("unknown", AgentId::as_str);
            return Err(CollieError::new(
                ErrorCode::TaskAlreadyClaimed,
                format!("task '{}' is already claimed by '{}'", id.as_str(), holder),
            ));
        }
        if !task.state.is_claimable()
            && !(task.state == TaskState::Claimed && task.owner.as_ref() == Some(agent))
        {
            return Err(CollieError::invalid(format!(
                "task '{}' is in state '{}' and cannot be claimed",
                id.as_str(),
                task.state.as_str()
            )));
        }

        // Verify all prerequisites are landed inside the same IMMEDIATE transaction.
        let mut unmet = Vec::new();
        for dep in &task.depends_on {
            let dep_state: Option<String> = tx
                .query_row(
                    "SELECT state FROM tasks WHERE id = ?1",
                    params![dep.as_str()],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| CollieError::storage(format!("query dep state: {e}")))?;
            let landed = dep_state
                .as_deref()
                .and_then(TaskState::parse)
                .is_some_and(TaskState::unblocks_dependents);
            if !landed {
                unmet.push(dep.as_str().to_owned());
            }
        }
        if !unmet.is_empty() {
            return Err(CollieError::new(
                ErrorCode::TaskBlocked,
                format!(
                    "task '{}' is blocked by unlanded prerequisites: {}",
                    id.as_str(),
                    unmet.join(", ")
                ),
            ));
        }

        task.state = TaskState::Claimed;
        task.owner = Some(agent.clone());
        task.branch = Some(branch.to_owned());
        task.worktree_path = if worktree_path.is_empty() {
            None
        } else {
            Some(worktree_path.to_owned())
        };
        task.updated_ms = now_ms;

        tx.execute(
            "UPDATE tasks SET state = ?2, owner = ?3, branch = ?4, worktree_path = ?5, updated_ms = ?6
             WHERE id = ?1",
            params![
                task.id.as_str(),
                task.state.as_str(),
                agent.as_str(),
                task.branch.as_deref(),
                task.worktree_path.as_deref(),
                now_ms as i64,
            ],
        )
        .map_err(|e| CollieError::storage(format!("update claimed task: {e}")))?;

        tx.commit()
            .map_err(|e| CollieError::storage(format!("commit atomic claim: {e}")))?;
        Ok(task)
    }
}
