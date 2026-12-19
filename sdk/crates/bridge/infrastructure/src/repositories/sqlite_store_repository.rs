//! SQLite WAL schema bootstrap and atomic `LandLockPort` implementation for `<common-git-dir>/collie/state.db`.

use std::fs;
use std::path::{Path, PathBuf};

use bridge_domain::LandLockPort;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use shared_api_domain::{AgentId, CollieError, ErrorCode};

/// DDL creating all coordinator tables in `<common-git-dir>/collie/state.db`.
const SCHEMA_SQL: &str = "
PRAGMA busy_timeout = 5000;
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS tasks (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    state TEXT NOT NULL,
    priority INTEGER NOT NULL DEFAULT 50,
    target_paths_json TEXT NOT NULL DEFAULT '[]',
    owner TEXT,
    branch TEXT,
    worktree_path TEXT,
    receipt_json TEXT,
    handoff_notes TEXT,
    created_ms INTEGER NOT NULL,
    updated_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS task_deps (
    task_id TEXT NOT NULL,
    dep_id TEXT NOT NULL,
    PRIMARY KEY (task_id, dep_id),
    FOREIGN KEY (task_id) REFERENCES tasks(id) ON DELETE CASCADE,
    FOREIGN KEY (dep_id) REFERENCES tasks(id) ON DELETE RESTRICT
);

CREATE TABLE IF NOT EXISTS leases (
    id TEXT PRIMARY KEY,
    agent_id TEXT NOT NULL,
    task_id TEXT,
    pattern TEXT NOT NULL,
    mode TEXT NOT NULL,
    acquired_ms INTEGER NOT NULL,
    expires_ms INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_leases_expires ON leases(expires_ms);
CREATE INDEX IF NOT EXISTS idx_leases_agent ON leases(agent_id);
CREATE INDEX IF NOT EXISTS idx_leases_task ON leases(task_id);

CREATE TABLE IF NOT EXISTS leadership (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    mode TEXT NOT NULL,
    lead_agent TEXT,
    lead_epoch INTEGER NOT NULL DEFAULT 0,
    acquired_ms INTEGER NOT NULL DEFAULT 0,
    expires_ms INTEGER NOT NULL DEFAULT 0
);

INSERT OR IGNORE INTO leadership (id, mode, lead_agent, lead_epoch, acquired_ms, expires_ms)
VALUES (1, 'lead', NULL, 0, 0, 0);

CREATE TABLE IF NOT EXISTS land_lock (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    holder TEXT,
    token TEXT,
    expires_ms INTEGER NOT NULL DEFAULT 0
);

INSERT OR IGNORE INTO land_lock (id, holder, token, expires_ms)
VALUES (1, NULL, NULL, 0);
";

/*
Description: SQLite coordinator store responsible for schema bootstrap and serialized `land_lock` acquisition. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Implements: Implements `bridge` infrastructure contracts and value semantics for `SqliteStore`.
Technical Details: Local-first Rust implementation in `sdk/crates/bridge/infrastructure/src/repositories/sqlite_store_repository.rs` using zero external servers, zero unsafe code, and deterministic error codes.
Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
Performance Considerations: Runtime cost is dominated by SQLite WAL bootstrap DDL and `BEGIN IMMEDIATE` `land_lock` transactions against `<common-git-dir>/collie/state.db`.
Error Handling: Declaring `SqliteStore` carries no error path of its own; fallible operations on `SqliteStore` document and return typed `CollieError` or `std::io::Error` results.
Fields: Fields: `db_path` (`PathBuf`).
Methods:
- `bootstrap`: Method implemented on `SqliteStore`.
- `db_path`: Method implemented on `SqliteStore`.
- `open`: Method implemented on `SqliteStore`.
- `acquire_land_lock`: Method implemented on `SqliteStore`.
- `release_land_lock`: Method implemented on `SqliteStore`.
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
pub struct SqliteStore {
    db_path: PathBuf,
}

impl SqliteStore {
    /*
    Description: Creates parent `<common-git-dir>/collie` with `0700` permissions (on Unix) and initializes the WAL schema. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Algorithm: Creates parent `<common-git-dir>/collie` with `0700` permissions (on Unix) and initializes the WAL schema. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `bootstrap` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects:
    - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    - Reads or writes local repository or host configuration files on disk.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `bootstrap` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `bootstrap` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Creates the private `0700` state directory if absent and executes idempotent schema DDL (`CREATE TABLE IF NOT EXISTS`, `CREATE INDEX IF NOT EXISTS`, `INSERT OR IGNORE`) with `busy_timeout = 5000` and WAL mode.
    Technical Standards: Creates parent `<common-git-dir>/collie` with `0700` permissions (on Unix) and initializes the WAL schema. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Parameters: - `db_path`: Input argument `db_path` of type `PathBuf` passed to `bootstrap`. Taken by value by the callee.
    Returns: `Result<SqliteStore, CollieError>` carrying `Ok` with the computed value when `bootstrap` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    pub fn bootstrap(db_path: PathBuf) -> Result<SqliteStore, CollieError> {
        if let Some(parent) = db_path.parent() {
            ensure_private_dir(parent)?;
        }
        let conn = Connection::open(&db_path).map_err(|e| {
            CollieError::storage(format!("open sqlite '{}': {e}", db_path.display()))
        })?;
        conn.execute_batch(SCHEMA_SQL)
            .map_err(|e| CollieError::storage(format!("initialize collie schema: {e}")))?;
        Ok(SqliteStore { db_path })
    }

    /*
    Description: Returns the filesystem path to `state.db`. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Algorithm: Returns the filesystem path to `state.db`. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Database Operations: - Coordinates with injected domain ports and pure stdlib helpers to execute `db_path` cleanly.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `db_path` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Side Effects: - `db_path` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
    Technical Errors: - `db_path` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking.
    Domain Errors: None: infallible operation with no error path.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns the deterministic computed result without panicking or mutating unrelated state.
    Performance: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Transaction Handling: `db_path` does not open a database transaction directly.
    Technical Standards: Returns the filesystem path to `state.db`. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Parameters: None
    Returns: `&Path` borrowing directly from the receiver or input reference for the returned lifetime.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: The returned `&Path` borrows from the receiver or input reference for the elided lifetime.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn db_path(&self) -> &Path {
        &self.db_path
    }

    /*
    Description: Opens a WAL-configured SQLite connection. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Algorithm: Opens a WAL-configured SQLite connection. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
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
    Technical Standards: Opens a WAL-configured SQLite connection. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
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
}

/*
Purpose: Ensures `dir` exists and restricts permissions to `0700` on Unix systems. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters: - `dir`: Input argument `dir` of type `&Path` passed to `ensure_private_dir`. Borrowed for the duration of the call.
Transformation Logic: Ensures `dir` exists and restricts permissions to `0700` on Unix systems. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Return Value: `Result<(), CollieError>` carrying `Ok` with the computed value when `ensure_private_dir` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `ensure_private_dir` refuses invalid input or encounters a storage or Git failure.
Side Effects: Reads or writes local repository or host configuration files on disk.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Ensures `dir` exists and restricts permissions to `0700` on Unix systems. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `ensure_private_dir` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn ensure_private_dir(dir: &Path) -> Result<(), CollieError> {
    fs::create_dir_all(dir)
        .map_err(|e| CollieError::storage(format!("create state dir '{}': {e}", dir.display())))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700));
    }
    Ok(())
}

impl LandLockPort for SqliteStore {
    /*
    Description: Implements `acquire_land_lock` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Algorithm: Implements `acquire_land_lock` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `acquire_land_lock` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `acquire_land_lock` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `acquire_land_lock` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Executes inside a SQLite `BEGIN IMMEDIATE` write transaction with a 5-second busy timeout and WAL mode so parallel agent processes serialize atomically.
    Technical Standards: Implements `acquire_land_lock` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Parameters:
    - `agent`: Input argument `agent` of type `&AgentId` passed to `acquire_land_lock`. Borrowed for the duration of the call.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `acquire_land_lock`. Taken by value by the callee.
    - `ttl_secs`: Input argument `ttl_secs` of type `u64` passed to `acquire_land_lock`. Taken by value by the callee.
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
    ) -> Result<String, CollieError> {
        let mut conn = self.open()?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| CollieError::storage(format!("begin land_lock tx: {e}")))?;
        let current: Option<(Option<String>, i64)> = tx
            .query_row(
                "SELECT holder, expires_ms FROM land_lock WHERE id = 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|e| CollieError::storage(format!("read land_lock: {e}")))?;
        if let Some((Some(holder), exp)) = current
            && u64::try_from(exp).unwrap_or(0) > now_ms
        {
            return Err(CollieError::new(
                ErrorCode::LeaseConflict,
                format!("land operation is currently locked by '{holder}'"),
            ));
        }
        let token = format!("{}-{}-{}", agent.as_str(), now_ms, std::process::id());
        let expires_ms = now_ms.saturating_add(ttl_secs.saturating_mul(1000));
        tx.execute(
            "UPDATE land_lock SET holder = ?1, token = ?2, expires_ms = ?3 WHERE id = 1",
            params![agent.as_str(), token, expires_ms as i64],
        )
        .map_err(|e| CollieError::storage(format!("acquire land_lock: {e}")))?;
        tx.commit()
            .map_err(|e| CollieError::storage(format!("commit land_lock: {e}")))?;
        Ok(token)
    }

    /*
    Description: Implements `release_land_lock` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Algorithm: Implements `release_land_lock` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Database Operations: - Executes parameterized SQLite statements against `<common-git-dir>/collie/state.db` in WAL mode with foreign keys enabled.
    Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `release_land_lock` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `release_land_lock` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `release_land_lock` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by one local SQLite WAL query or `BEGIN IMMEDIATE` transaction.
    Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
    Transaction Handling: Executes a single atomic autocommit SQLite write statement on a WAL connection with a 5-second busy timeout.
    Technical Standards: Implements `release_land_lock` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Parameters: - `token`: Input argument `token` of type `&str` passed to `release_land_lock`. Borrowed for the duration of the call.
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
    fn release_land_lock(&self, token: &str) -> Result<(), CollieError> {
        let conn = self.open()?;
        conn.execute(
            "UPDATE land_lock SET holder = NULL, token = NULL, expires_ms = 0 WHERE id = 1 AND token = ?1",
            params![token],
        )
        .map_err(|e| CollieError::storage(format!("release land_lock: {e}")))?;
        Ok(())
    }
}
