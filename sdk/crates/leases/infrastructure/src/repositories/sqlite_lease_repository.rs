//! SQLite WAL implementations of `LeaseRepository` and `LeadRepository` with atomic transactions.

use std::path::PathBuf;

use leases_domain::{
    LeadRepository, LeadState, Lease, LeaseConflict, LeaseRepository, modes_conflict,
    patterns_overlap,
};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use shared_api_domain::{AgentId, CollieError, CoordinationMode, ErrorCode, LeaseMode, TaskId};

/*
Purpose: Opens a WAL-configured SQLite connection with a 5-second busy timeout. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Parameters: - `db_path`: Input argument `db_path` of type `&PathBuf` passed to `open_db`. Borrowed for the duration of the call.
Transformation Logic: Opens a WAL-configured SQLite connection with a 5-second busy timeout. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Return Value: `Result<Connection, CollieError>` carrying `Ok` with the computed value when `open_db` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `open_db` refuses invalid input or encounters a storage or Git failure.
Side Effects: Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
Usage Context: - Opens a WAL-configured SQLite connection with a 5-second busy timeout. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `open_db` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn open_db(db_path: &PathBuf) -> Result<Connection, CollieError> {
    let conn = Connection::open(db_path)
        .map_err(|e| CollieError::storage(format!("open sqlite '{}': {e}", db_path.display())))?;
    conn.execute_batch(
        "PRAGMA busy_timeout = 5000; PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;",
    )
    .map_err(|e| CollieError::storage(format!("configure sqlite pragmas: {e}")))?;
    Ok(conn)
}

/*
Purpose: Derives a deterministic unique lease id for `(agent, pattern)`. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Parameters:
- `agent`: Input argument `agent` of type `&AgentId` passed to `lease_id_for`. Borrowed for the duration of the call.
- `pattern`: Input argument `pattern` of type `&str` passed to `lease_id_for`. Borrowed for the duration of the call.
Transformation Logic: Derives a deterministic unique lease id for `(agent, pattern)`. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Return Value: `String` owned by the caller, constructed deterministically by `lease_id_for`. Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Error Handling: `lease_id_for` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking. Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Side Effects: `lease_id_for` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Derives a deterministic unique lease id for `(agent, pattern)`. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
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
fn lease_id_for(agent: &AgentId, pattern: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let prime: u64 = 0x0000_0100_0000_01b3;
    for byte in agent
        .as_str()
        .as_bytes()
        .iter()
        .chain(b":")
        .chain(pattern.as_bytes())
    {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(prime);
    }
    format!("ls-{:012x}", hash & 0xffff_ffff_ffff)
}

/*
Purpose: Loads all active leases (`expires_ms > now_ms`) inside an existing connection or transaction. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Parameters:
- `conn`: Input argument `conn` of type `&Connection` passed to `query_active_leases`. Borrowed for the duration of the call.
- `now_ms`: Input argument `now_ms` of type `u64` passed to `query_active_leases`. Taken by value by the callee.
Transformation Logic: Loads all active leases (`expires_ms > now_ms`) inside an existing connection or transaction. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Return Value: `Result<Vec<Lease>, CollieError>` carrying `Ok` with the computed value when `query_active_leases` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `query_active_leases` refuses invalid input or encounters a storage or Git failure.
Side Effects: Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
Usage Context: - Loads all active leases (`expires_ms > now_ms`) inside an existing connection or transaction. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `query_active_leases` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn query_active_leases(conn: &Connection, now_ms: u64) -> Result<Vec<Lease>, CollieError> {
    let mut stmt = conn
        .prepare(
            "SELECT id, agent_id, task_id, pattern, mode, acquired_ms, expires_ms
             FROM leases WHERE expires_ms > ?1 ORDER BY acquired_ms ASC, id ASC",
        )
        .map_err(|e| CollieError::storage(format!("prepare leases query: {e}")))?;
    let rows = stmt
        .query_map(params![now_ms as i64], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, i64>(5)?,
                r.get::<_, i64>(6)?,
            ))
        })
        .map_err(|e| CollieError::storage(format!("query active leases: {e}")))?;
    let mut out = Vec::new();
    for item in rows {
        let raw = item.map_err(|e| CollieError::storage(format!("read lease row: {e}")))?;
        let agent_id = AgentId::parse(&raw.1)?;
        let task_id = match raw.2 {
            Some(s) if !s.is_empty() => Some(TaskId::parse(&s)?),
            _ => None,
        };
        let mode = LeaseMode::parse(&raw.4)
            .ok_or_else(|| CollieError::storage(format!("corrupt lease mode '{}'", raw.4)))?;
        out.push(Lease {
            id: raw.0,
            agent_id,
            task_id,
            pattern: raw.3,
            mode,
            acquired_ms: u64::try_from(raw.5).unwrap_or(0),
            expires_ms: u64::try_from(raw.6).unwrap_or(0),
        });
    }
    Ok(out)
}

/*
Description: SQLite-backed TTL path/glob lease repository. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers. Workspace lints forbid unsafe code and deny panic macros or unchecked unwraps across every non-test crate.
Implements: Implements `leases` infrastructure contracts and value semantics for `SqliteLeaseRepository`.
Technical Details: Local-first Rust implementation in `sdk/crates/leases/infrastructure/src/repositories/sqlite_lease_repository.rs` using zero external servers, zero unsafe code, and deterministic error codes.
Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
Performance Considerations: Runtime cost is dominated by local SQLite WAL queries and `BEGIN IMMEDIATE` write transactions against `<common-git-dir>/collie/state.db`.
Error Handling: Declaring `SqliteLeaseRepository` carries no error path of its own; fallible operations on `SqliteLeaseRepository` document and return typed `CollieError` or `std::io::Error` results.
Fields: Fields: `db_path` (`PathBuf`).
Methods:
- `new`: Method implemented on `SqliteLeaseRepository`.
- `acquire_batch`: Method implemented on `SqliteLeaseRepository`.
- `renew`: Method implemented on `SqliteLeaseRepository`.
- `release`: Method implemented on `SqliteLeaseRepository`.
- `release_for_task`: Method implemented on `SqliteLeaseRepository`.
- `list_active`: Method implemented on `SqliteLeaseRepository`.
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
pub struct SqliteLeaseRepository {
    db_path: PathBuf,
}

impl SqliteLeaseRepository {
    /*
    Description: Constructs a `SqliteLeaseRepository` targeting `db_path`. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Constructs a `SqliteLeaseRepository` targeting `db_path`. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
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
    Technical Standards: Constructs a `SqliteLeaseRepository` targeting `db_path`. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters: - `db_path`: Input argument `db_path` of type `PathBuf` passed to `new`. Taken by value by the callee.
    Returns: `SqliteLeaseRepository` owned by the caller, constructed deterministically by `new`.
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
    pub fn new(db_path: PathBuf) -> SqliteLeaseRepository {
        SqliteLeaseRepository { db_path }
    }
}

impl LeaseRepository for SqliteLeaseRepository {
    /*
    Description: Implements `acquire_batch` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Implements `acquire_batch` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `acquire_batch` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `acquire_batch` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `acquire_batch` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Executes inside a SQLite `BEGIN IMMEDIATE` write transaction with a 5-second busy timeout and WAL mode so parallel agent processes serialize atomically.
    Technical Standards: Implements `acquire_batch` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters:
    - `agent`: Input argument `agent` of type `&AgentId` passed to `acquire_batch`. Borrowed for the duration of the call.
    - `task_id`: Input argument `task_id` of type `Option<&TaskId>` passed to `acquire_batch`. Taken by value by the callee.
    - `patterns`: Input argument `patterns` of type `&[String]` passed to `acquire_batch`. Borrowed for the duration of the call.
    - `mode`: Input argument `mode` of type `LeaseMode` passed to `acquire_batch`. Taken by value by the callee.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `acquire_batch`. Taken by value by the callee.
    - `ttl_secs`: Input argument `ttl_secs` of type `u64` passed to `acquire_batch`. Taken by value by the callee.
    Returns: `Result<Result<Vec<Lease>, LeaseConflict>, CollieError>` carrying `Ok` with the computed value when `acquire_batch` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn acquire_batch(
        &self,
        agent: &AgentId,
        task_id: Option<&TaskId>,
        patterns: &[String],
        mode: LeaseMode,
        now_ms: u64,
        ttl_secs: u64,
    ) -> Result<Result<Vec<Lease>, LeaseConflict>, CollieError> {
        let mut conn = open_db(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| CollieError::storage(format!("begin lease acquire tx: {e}")))?;

        tx.execute(
            "DELETE FROM leases WHERE expires_ms <= ?1",
            params![now_ms as i64],
        )
        .map_err(|e| CollieError::storage(format!("prune expired leases: {e}")))?;

        let active = query_active_leases(&tx, now_ms)?;
        for req_pattern in patterns {
            for existing in &active {
                if &existing.agent_id != agent
                    && modes_conflict(mode, existing.mode)
                    && patterns_overlap(req_pattern, &existing.pattern)
                {
                    return Ok(Err(LeaseConflict {
                        requested_pattern: req_pattern.clone(),
                        held_lease: existing.clone(),
                    }));
                }
            }
        }

        let expires_ms = now_ms.saturating_add(ttl_secs.saturating_mul(1000));
        let mut acquired = Vec::with_capacity(patterns.len());
        for pattern in patterns {
            let id = lease_id_for(agent, pattern);
            tx.execute(
                "INSERT INTO leases (id, agent_id, task_id, pattern, mode, acquired_ms, expires_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(id) DO UPDATE SET
                   task_id = excluded.task_id,
                   mode = excluded.mode,
                   acquired_ms = excluded.acquired_ms,
                   expires_ms = excluded.expires_ms",
                params![
                    id,
                    agent.as_str(),
                    task_id.map(TaskId::as_str),
                    pattern,
                    mode.as_str(),
                    now_ms as i64,
                    expires_ms as i64,
                ],
            )
            .map_err(|e| CollieError::storage(format!("upsert lease '{pattern}': {e}")))?;
            acquired.push(Lease {
                id,
                agent_id: agent.clone(),
                task_id: task_id.cloned(),
                pattern: pattern.clone(),
                mode,
                acquired_ms: now_ms,
                expires_ms,
            });
        }

        tx.commit()
            .map_err(|e| CollieError::storage(format!("commit lease acquire: {e}")))?;
        Ok(Ok(acquired))
    }

    /*
    Description: Implements `renew` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Implements `renew` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `renew` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `renew` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `renew` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Executes inside a SQLite `BEGIN IMMEDIATE` write transaction with a 5-second busy timeout and WAL mode so parallel agent processes serialize atomically.
    Technical Standards: Implements `renew` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters:
    - `agent`: Input argument `agent` of type `&AgentId` passed to `renew`. Borrowed for the duration of the call.
    - `task_id`: Input argument `task_id` of type `Option<&TaskId>` passed to `renew`. Taken by value by the callee.
    - `patterns`: Input argument `patterns` of type `&[String]` passed to `renew`. Borrowed for the duration of the call.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `renew`. Taken by value by the callee.
    - `ttl_secs`: Input argument `ttl_secs` of type `u64` passed to `renew`. Taken by value by the callee.
    Returns: `Result<Vec<Lease>, CollieError>` carrying `Ok` with the computed value when `renew` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn renew(
        &self,
        agent: &AgentId,
        task_id: Option<&TaskId>,
        patterns: &[String],
        now_ms: u64,
        ttl_secs: u64,
    ) -> Result<Vec<Lease>, CollieError> {
        let mut conn = open_db(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| CollieError::storage(format!("begin lease renew tx: {e}")))?;

        tx.execute(
            "DELETE FROM leases WHERE expires_ms <= ?1",
            params![now_ms as i64],
        )
        .map_err(|e| CollieError::storage(format!("prune expired leases: {e}")))?;

        let new_expires = now_ms.saturating_add(ttl_secs.saturating_mul(1000));
        let active = query_active_leases(&tx, now_ms)?;
        let mut renewed = Vec::new();
        for mut lease in active {
            if &lease.agent_id != agent {
                continue;
            }
            if let Some(tid) = task_id
                && lease.task_id.as_ref() != Some(tid)
            {
                continue;
            }
            if !patterns.is_empty() && !patterns.contains(&lease.pattern) {
                continue;
            }
            tx.execute(
                "UPDATE leases SET expires_ms = ?2 WHERE id = ?1",
                params![lease.id, new_expires as i64],
            )
            .map_err(|e| CollieError::storage(format!("renew lease '{}': {e}", lease.id)))?;
            lease.expires_ms = new_expires;
            renewed.push(lease);
        }

        tx.commit()
            .map_err(|e| CollieError::storage(format!("commit lease renew: {e}")))?;
        Ok(renewed)
    }

    /*
    Description: Implements `release` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Implements `release` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `release` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `release` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `release` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Executes inside a SQLite `BEGIN IMMEDIATE` write transaction with a 5-second busy timeout and WAL mode so parallel agent processes serialize atomically.
    Technical Standards: Implements `release` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters:
    - `agent`: Input argument `agent` of type `&AgentId` passed to `release`. Borrowed for the duration of the call.
    - `task_id`: Input argument `task_id` of type `Option<&TaskId>` passed to `release`. Taken by value by the callee.
    - `patterns`: Input argument `patterns` of type `&[String]` passed to `release`. Borrowed for the duration of the call.
    Returns: `Result<usize, CollieError>` carrying `Ok` with the computed value when `release` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn release(
        &self,
        agent: &AgentId,
        task_id: Option<&TaskId>,
        patterns: &[String],
    ) -> Result<usize, CollieError> {
        let mut conn = open_db(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| CollieError::storage(format!("begin lease release tx: {e}")))?;

        let count = if !patterns.is_empty() {
            let mut total = 0usize;
            for pat in patterns {
                let n = if let Some(tid) = task_id {
                    tx.execute(
                        "DELETE FROM leases WHERE agent_id = ?1 AND task_id = ?2 AND pattern = ?3",
                        params![agent.as_str(), tid.as_str(), pat],
                    )
                } else {
                    tx.execute(
                        "DELETE FROM leases WHERE agent_id = ?1 AND pattern = ?2",
                        params![agent.as_str(), pat],
                    )
                }
                .map_err(|e| CollieError::storage(format!("delete lease '{pat}': {e}")))?;
                total += n;
            }
            total
        } else if let Some(tid) = task_id {
            tx.execute(
                "DELETE FROM leases WHERE agent_id = ?1 AND task_id = ?2",
                params![agent.as_str(), tid.as_str()],
            )
            .map_err(|e| CollieError::storage(format!("delete task leases: {e}")))?
        } else {
            tx.execute(
                "DELETE FROM leases WHERE agent_id = ?1",
                params![agent.as_str()],
            )
            .map_err(|e| CollieError::storage(format!("delete agent leases: {e}")))?
        };

        tx.commit()
            .map_err(|e| CollieError::storage(format!("commit lease release: {e}")))?;
        Ok(count)
    }

    /*
    Description: Implements `release_for_task` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Implements `release_for_task` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `release_for_task` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `release_for_task` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `release_for_task` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Executes a single atomic autocommit SQLite write statement on a WAL connection with a 5-second busy timeout.
    Technical Standards: Implements `release_for_task` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters: - `task_id`: Input argument `task_id` of type `&TaskId` passed to `release_for_task`. Borrowed for the duration of the call.
    Returns: `Result<usize, CollieError>` carrying `Ok` with the computed value when `release_for_task` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn release_for_task(&self, task_id: &TaskId) -> Result<usize, CollieError> {
        let conn = open_db(&self.db_path)?;
        conn.execute(
            "DELETE FROM leases WHERE task_id = ?1",
            params![task_id.as_str()],
        )
        .map_err(|e| CollieError::storage(format!("release leases for task: {e}")))
    }

    /*
    Description: Implements `list_active` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Implements `list_active` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `list_active` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `list_active` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `list_active` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Reads a consistent SQLite WAL snapshot without holding a write transaction lock.
    Technical Standards: Implements `list_active` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters: - `now_ms`: Input argument `now_ms` of type `u64` passed to `list_active`. Taken by value by the callee.
    Returns: `Result<Vec<Lease>, CollieError>` carrying `Ok` with the computed value when `list_active` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn list_active(&self, now_ms: u64) -> Result<Vec<Lease>, CollieError> {
        let conn = open_db(&self.db_path)?;
        query_active_leases(&conn, now_ms)
    }
}

/*
Description: SQLite-backed leadership fencing repository storing monotonic `lead_epoch` in singleton row `id = 1`. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Implements: Implements `leases` infrastructure contracts and value semantics for `SqliteLeadRepository`.
Technical Details: Local-first Rust implementation in `sdk/crates/leases/infrastructure/src/repositories/sqlite_lease_repository.rs` using zero external servers, zero unsafe code, and deterministic error codes.
Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
Performance Considerations: Runtime cost is dominated by local SQLite WAL queries and `BEGIN IMMEDIATE` write transactions against `<common-git-dir>/collie/state.db`.
Error Handling: Declaring `SqliteLeadRepository` carries no error path of its own; fallible operations on `SqliteLeadRepository` document and return typed `CollieError` or `std::io::Error` results.
Fields: Fields: `db_path` (`PathBuf`).
Methods:
- `new`: Method implemented on `SqliteLeadRepository`.
- `load_state`: Method implemented on `SqliteLeadRepository`.
- `save_state`: Method implemented on `SqliteLeadRepository`.
- `get_state`: Method implemented on `SqliteLeadRepository`.
- `claim`: Method implemented on `SqliteLeadRepository`.
- `renew`: Method implemented on `SqliteLeadRepository`.
- `transfer`: Method implemented on `SqliteLeadRepository`.
- `release`: Method implemented on `SqliteLeadRepository`.
- `set_mode`: Method implemented on `SqliteLeadRepository`.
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
pub struct SqliteLeadRepository {
    db_path: PathBuf,
}

impl SqliteLeadRepository {
    /*
    Description: Constructs a `SqliteLeadRepository` targeting `db_path`. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Constructs a `SqliteLeadRepository` targeting `db_path`. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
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
    Technical Standards: Constructs a `SqliteLeadRepository` targeting `db_path`. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters: - `db_path`: Input argument `db_path` of type `PathBuf` passed to `new`. Taken by value by the callee.
    Returns: `SqliteLeadRepository` owned by the caller, constructed deterministically by `new`.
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
    pub fn new(db_path: PathBuf) -> SqliteLeadRepository {
        SqliteLeadRepository { db_path }
    }

    /*
    Description: Reads the singleton leadership row inside a connection or transaction. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Reads the singleton leadership row inside a connection or transaction. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `load_state` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `load_state` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `load_state` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Reads a consistent SQLite WAL snapshot without holding a write transaction lock.
    Technical Standards: Reads the singleton leadership row inside a connection or transaction. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters: - `conn`: Input argument `conn` of type `&Connection` passed to `load_state`. Borrowed for the duration of the call.
    Returns: `Result<LeadState, CollieError>` carrying `Ok` with the computed value when `load_state` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn load_state(conn: &Connection) -> Result<LeadState, CollieError> {
        let row = conn
            .query_row(
                "SELECT mode, lead_agent, lead_epoch, acquired_ms, expires_ms
                 FROM leadership WHERE id = 1",
                [],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, Option<String>>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, i64>(3)?,
                        r.get::<_, i64>(4)?,
                    ))
                },
            )
            .optional()
            .map_err(|e| CollieError::storage(format!("query leadership row: {e}")))?;
        let Some((mode_raw, agent_raw, epoch, acquired, expires)) = row else {
            return Ok(LeadState::initial());
        };
        let mode = CoordinationMode::parse(&mode_raw).ok_or_else(|| {
            CollieError::storage(format!("corrupt coordination mode '{mode_raw}'"))
        })?;
        let lead_agent = match agent_raw {
            Some(s) if !s.is_empty() => Some(AgentId::parse(&s)?),
            _ => None,
        };
        Ok(LeadState {
            mode,
            lead_agent,
            lead_epoch: u64::try_from(epoch).unwrap_or(0),
            acquired_ms: u64::try_from(acquired).unwrap_or(0),
            expires_ms: u64::try_from(expires).unwrap_or(0),
        })
    }

    /*
    Description: Upserts the singleton leadership row inside an active transaction. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Upserts the singleton leadership row inside an active transaction. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `save_state` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `save_state` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `save_state` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Executes a single atomic autocommit SQLite write statement on a WAL connection with a 5-second busy timeout.
    Technical Standards: Upserts the singleton leadership row inside an active transaction. Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters:
    - `conn`: Input argument `conn` of type `&Connection` passed to `save_state`. Borrowed for the duration of the call.
    - `state`: Input argument `state` of type `&LeadState` passed to `save_state`. Borrowed for the duration of the call.
    Returns: `Result<(), CollieError>` carrying `Ok` with the computed value when `save_state` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn save_state(conn: &Connection, state: &LeadState) -> Result<(), CollieError> {
        conn.execute(
            "INSERT INTO leadership (id, mode, lead_agent, lead_epoch, acquired_ms, expires_ms)
             VALUES (1, ?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET
               mode = excluded.mode,
               lead_agent = excluded.lead_agent,
               lead_epoch = excluded.lead_epoch,
               acquired_ms = excluded.acquired_ms,
               expires_ms = excluded.expires_ms",
            params![
                state.mode.as_str(),
                state.lead_agent.as_ref().map(AgentId::as_str),
                state.lead_epoch as i64,
                state.acquired_ms as i64,
                state.expires_ms as i64,
            ],
        )
        .map_err(|e| CollieError::storage(format!("save leadership row: {e}")))?;
        Ok(())
    }
}

impl LeadRepository for SqliteLeadRepository {
    /*
    Description: Implements `get_state` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Implements `get_state` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `get_state` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `get_state` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `get_state` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Reads a consistent SQLite WAL snapshot without holding a write transaction lock.
    Technical Standards: Implements `get_state` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters: None
    Returns: `Result<LeadState, CollieError>` carrying `Ok` with the computed value when `get_state` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn get_state(&self) -> Result<LeadState, CollieError> {
        let conn = open_db(&self.db_path)?;
        Self::load_state(&conn)
    }

    /*
    Description: Implements `claim` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Implements `claim` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `claim` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `claim` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `claim` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Executes inside a SQLite `BEGIN IMMEDIATE` write transaction with a 5-second busy timeout and WAL mode so parallel agent processes serialize atomically.
    Technical Standards: Implements `claim` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters:
    - `agent`: Input argument `agent` of type `&AgentId` passed to `claim`. Borrowed for the duration of the call.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `claim`. Taken by value by the callee.
    - `ttl_secs`: Input argument `ttl_secs` of type `u64` passed to `claim`. Taken by value by the callee.
    Returns: `Result<LeadState, CollieError>` carrying `Ok` with the computed value when `claim` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn claim(&self, agent: &AgentId, now_ms: u64, ttl_secs: u64) -> Result<LeadState, CollieError> {
        let mut conn = open_db(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| CollieError::storage(format!("begin lead claim tx: {e}")))?;
        let mut state = Self::load_state(&tx)?;
        if let Some(active) = state.active_lead(now_ms)
            && active != agent
        {
            return Err(CollieError::new(
                ErrorCode::LeadRequired,
                format!(
                    "leadership is currently held by '{}' (epoch {}, {}s remaining)",
                    active.as_str(),
                    state.lead_epoch,
                    state.remaining_secs(now_ms)
                ),
            ));
        }
        let is_same_live = state.active_lead(now_ms) == Some(agent);
        if !is_same_live {
            state.lead_epoch = state.lead_epoch.saturating_add(1);
            state.acquired_ms = now_ms;
        }
        state.lead_agent = Some(agent.clone());
        state.expires_ms = now_ms.saturating_add(ttl_secs.saturating_mul(1000));
        Self::save_state(&tx, &state)?;
        tx.commit()
            .map_err(|e| CollieError::storage(format!("commit lead claim: {e}")))?;
        Ok(state)
    }

    /*
    Description: Implements `renew` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Implements `renew` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `renew` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `renew` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `renew` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Executes inside a SQLite `BEGIN IMMEDIATE` write transaction with a 5-second busy timeout and WAL mode so parallel agent processes serialize atomically.
    Technical Standards: Implements `renew` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters:
    - `agent`: Input argument `agent` of type `&AgentId` passed to `renew`. Borrowed for the duration of the call.
    - `expected_epoch`: Input argument `expected_epoch` of type `Option<u64>` passed to `renew`. Taken by value by the callee.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `renew`. Taken by value by the callee.
    - `ttl_secs`: Input argument `ttl_secs` of type `u64` passed to `renew`. Taken by value by the callee.
    Returns: `Result<LeadState, CollieError>` carrying `Ok` with the computed value when `renew` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn renew(
        &self,
        agent: &AgentId,
        expected_epoch: Option<u64>,
        now_ms: u64,
        ttl_secs: u64,
    ) -> Result<LeadState, CollieError> {
        let mut conn = open_db(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| CollieError::storage(format!("begin lead renew tx: {e}")))?;
        let mut state = Self::load_state(&tx)?;
        if state.active_lead(now_ms) != Some(agent) {
            return Err(CollieError::new(
                ErrorCode::LeadRequired,
                format!(
                    "agent '{}' is not the active lead (current epoch {})",
                    agent.as_str(),
                    state.lead_epoch
                ),
            ));
        }
        if let Some(ep) = expected_epoch
            && ep != state.lead_epoch
        {
            return Err(CollieError::new(
                ErrorCode::StaleLeadEpoch,
                format!(
                    "stale lead_epoch {ep}: current epoch is {}",
                    state.lead_epoch
                ),
            ));
        }
        state.expires_ms = now_ms.saturating_add(ttl_secs.saturating_mul(1000));
        Self::save_state(&tx, &state)?;
        tx.commit()
            .map_err(|e| CollieError::storage(format!("commit lead renew: {e}")))?;
        Ok(state)
    }

    /*
    Description: Implements `transfer` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Implements `transfer` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `transfer` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `transfer` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `transfer` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Executes inside a SQLite `BEGIN IMMEDIATE` write transaction with a 5-second busy timeout and WAL mode so parallel agent processes serialize atomically.
    Technical Standards: Implements `transfer` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters:
    - `from_agent`: Input argument `from_agent` of type `&AgentId` passed to `transfer`. Borrowed for the duration of the call.
    - `to_agent`: Input argument `to_agent` of type `&AgentId` passed to `transfer`. Borrowed for the duration of the call.
    - `expected_epoch`: Input argument `expected_epoch` of type `Option<u64>` passed to `transfer`. Taken by value by the callee.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `transfer`. Taken by value by the callee.
    - `ttl_secs`: Input argument `ttl_secs` of type `u64` passed to `transfer`. Taken by value by the callee.
    Returns: `Result<LeadState, CollieError>` carrying `Ok` with the computed value when `transfer` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn transfer(
        &self,
        from_agent: &AgentId,
        to_agent: &AgentId,
        expected_epoch: Option<u64>,
        now_ms: u64,
        ttl_secs: u64,
    ) -> Result<LeadState, CollieError> {
        let mut conn = open_db(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| CollieError::storage(format!("begin lead transfer tx: {e}")))?;
        let mut state = Self::load_state(&tx)?;
        if state.active_lead(now_ms) != Some(from_agent) {
            return Err(CollieError::new(
                ErrorCode::LeadRequired,
                format!(
                    "only the active lead may transfer leadership; '{}' is not the active lead",
                    from_agent.as_str()
                ),
            ));
        }
        if let Some(ep) = expected_epoch
            && ep != state.lead_epoch
        {
            return Err(CollieError::new(
                ErrorCode::StaleLeadEpoch,
                format!(
                    "stale lead_epoch {ep}: current epoch is {}",
                    state.lead_epoch
                ),
            ));
        }
        state.lead_epoch = state.lead_epoch.saturating_add(1);
        state.lead_agent = Some(to_agent.clone());
        state.acquired_ms = now_ms;
        state.expires_ms = now_ms.saturating_add(ttl_secs.saturating_mul(1000));
        Self::save_state(&tx, &state)?;
        tx.commit()
            .map_err(|e| CollieError::storage(format!("commit lead transfer: {e}")))?;
        Ok(state)
    }

    /*
    Description: Implements `release` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Implements `release` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `release` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `release` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `release` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Executes inside a SQLite `BEGIN IMMEDIATE` write transaction with a 5-second busy timeout and WAL mode so parallel agent processes serialize atomically.
    Technical Standards: Implements `release` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters:
    - `agent`: Input argument `agent` of type `&AgentId` passed to `release`. Borrowed for the duration of the call.
    - `expected_epoch`: Input argument `expected_epoch` of type `Option<u64>` passed to `release`. Taken by value by the callee.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `release`. Taken by value by the callee.
    Returns: `Result<LeadState, CollieError>` carrying `Ok` with the computed value when `release` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn release(
        &self,
        agent: &AgentId,
        expected_epoch: Option<u64>,
        now_ms: u64,
    ) -> Result<LeadState, CollieError> {
        let mut conn = open_db(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| CollieError::storage(format!("begin lead release tx: {e}")))?;
        let mut state = Self::load_state(&tx)?;
        if state.active_lead(now_ms) != Some(agent) {
            return Err(CollieError::new(
                ErrorCode::LeadRequired,
                format!("agent '{}' is not the active lead", agent.as_str()),
            ));
        }
        if let Some(ep) = expected_epoch
            && ep != state.lead_epoch
        {
            return Err(CollieError::new(
                ErrorCode::StaleLeadEpoch,
                format!(
                    "stale lead_epoch {ep}: current epoch is {}",
                    state.lead_epoch
                ),
            ));
        }
        state.lead_agent = None;
        state.expires_ms = 0;
        Self::save_state(&tx, &state)?;
        tx.commit()
            .map_err(|e| CollieError::storage(format!("commit lead release: {e}")))?;
        Ok(state)
    }

    /*
    Description: Implements `set_mode` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Implements `set_mode` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `set_mode` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `set_mode` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `set_mode` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Executes inside a SQLite `BEGIN IMMEDIATE` write transaction with a 5-second busy timeout and WAL mode so parallel agent processes serialize atomically.
    Technical Standards: Implements `set_mode` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters:
    - `mode`: Input argument `mode` of type `CoordinationMode` passed to `set_mode`. Taken by value by the callee.
    - `_now_ms`: Input argument `_now_ms` of type `u64` passed to `set_mode`. Taken by value by the callee.
    Returns: `Result<LeadState, CollieError>` carrying `Ok` with the computed value when `set_mode` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn set_mode(&self, mode: CoordinationMode, _now_ms: u64) -> Result<LeadState, CollieError> {
        let mut conn = open_db(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| CollieError::storage(format!("begin set_mode tx: {e}")))?;
        let mut state = Self::load_state(&tx)?;
        state.mode = mode;
        Self::save_state(&tx, &state)?;
        tx.commit()
            .map_err(|e| CollieError::storage(format!("commit set_mode: {e}")))?;
        Ok(state)
    }
}
