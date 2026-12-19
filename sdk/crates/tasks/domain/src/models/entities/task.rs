//! Task aggregate and verification receipt models for collie.

use shared_api_domain::{AgentId, CollieError, ErrorCode, Json, TaskId, TaskState};

/*
Purpose: Verification receipt required before landing a task branch into base. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Identity: Verification receipt required before landing a task branch into base. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Belongs To: Verification receipt required before landing a task branch into base. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Business Rules: - Verification receipt required before landing a task branch into base. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Invariants: - Verification receipt required before landing a task branch into base. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Lifecycle: Verification receipt required before landing a task branch into base. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Fields: Fields: `commit_sha` (`String`); `test_command` (`String`); `summary` (`String`); `recorded_ms` (`u64`). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Methods:
- `new`: Method implemented on `EvidenceReceipt`.
- `to_json`: Method implemented on `EvidenceReceipt`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
Implements: Implements `tasks` domain contracts and value semantics for `EvidenceReceipt`.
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
pub struct EvidenceReceipt {
    pub commit_sha: String,
    pub test_command: String,
    pub summary: String,
    pub recorded_ms: u64,
}

impl EvidenceReceipt {
    /*
    Purpose: Validates and builds an `EvidenceReceipt`. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Algorithm: Validates and builds an `EvidenceReceipt`. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Business Rules Applied: - Validates and builds an `EvidenceReceipt`. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Validation Steps: - `new` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - `new` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `new` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Validates and builds an `EvidenceReceipt`. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Parameters:
    - `commit_sha`: Input argument `commit_sha` of type `&str` passed to `new`. Borrowed for the duration of the call.
    - `test_command`: Input argument `test_command` of type `&str` passed to `new`. Borrowed for the duration of the call.
    - `summary`: Input argument `summary` of type `&str` passed to `new`. Borrowed for the duration of the call.
    - `recorded_ms`: Input argument `recorded_ms` of type `u64` passed to `new`. Taken by value by the callee.
    Returns: `Result<EvidenceReceipt, CollieError>` carrying `Ok` with the computed value when `new` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    pub fn new(
        commit_sha: &str,
        test_command: &str,
        summary: &str,
        recorded_ms: u64,
    ) -> Result<EvidenceReceipt, CollieError> {
        let sha = commit_sha.trim();
        if !(7..=40).contains(&sha.len()) || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(CollieError::invalid(format!(
                "commit_sha '{sha}' must be 7..=40 hexadecimal characters"
            )));
        }
        let cmd = test_command.trim();
        let sum = summary.trim();
        if cmd.is_empty() && sum.is_empty() {
            return Err(CollieError::new(
                ErrorCode::ReceiptRequired,
                "receipt requires a non-empty test_command or summary",
            ));
        }
        Ok(EvidenceReceipt {
            commit_sha: sha.to_ascii_lowercase(),
            test_command: cmd.to_owned(),
            summary: sum.to_owned(),
            recorded_ms,
        })
    }

    /*
    Purpose: Serializes this receipt into a `Json` object. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Algorithm: Serializes this receipt into a `Json` object. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Business Rules Applied: - Serializes this receipt into a `Json` object. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Validation Steps: - `to_json` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Side Effects: - `to_json` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
    Domain Errors: None: infallible operation with no error path.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns the deterministic computed result without panicking or mutating unrelated state.
    Performance: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Serializes this receipt into a `Json` object. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Parameters: None
    Returns: `Json` owned by the caller, constructed deterministically by `to_json`.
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
    pub fn to_json(&self) -> Json {
        Json::obj([
            ("commit_sha", Json::from(self.commit_sha.as_str())),
            ("test_command", Json::from(self.test_command.as_str())),
            ("summary", Json::from(self.summary.as_str())),
            ("recorded_ms", Json::from(self.recorded_ms)),
        ])
    }
}

/*
Purpose: Task node tracked in the dependency-aware coordinator DAG. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Identity: Task node tracked in the dependency-aware coordinator DAG. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Belongs To: Task node tracked in the dependency-aware coordinator DAG. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Business Rules: - Task node tracked in the dependency-aware coordinator DAG. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Invariants: - Task node tracked in the dependency-aware coordinator DAG. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Lifecycle: Task node tracked in the dependency-aware coordinator DAG. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Fields: Fields: `id` (`TaskId`); `title` (`String`); `description` (`String`); `state` (`TaskState`); `priority` (`u32`); `depends_on` (`Vec<TaskId>`); `target_paths` (`Vec<String>`); `owner` (`Option<AgentId>`); `branch` (`Option<String>`); `worktree_path` (`Option<String>`); `receipt` (`Option<EvidenceReceipt>`); `handoff_notes` (`Option<String>`); `created_ms` (`u64`); `updated_ms` (`u64`).
Methods: - `to_json`: Method implemented on `Task`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
Implements: Implements `tasks` domain contracts and value semantics for `Task`.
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
pub struct Task {
    pub id: TaskId,
    pub title: String,
    pub description: String,
    pub state: TaskState,
    pub priority: u32,
    pub depends_on: Vec<TaskId>,
    pub target_paths: Vec<String>,
    pub owner: Option<AgentId>,
    pub branch: Option<String>,
    pub worktree_path: Option<String>,
    pub receipt: Option<EvidenceReceipt>,
    pub handoff_notes: Option<String>,
    pub created_ms: u64,
    pub updated_ms: u64,
}

impl Task {
    /*
    Purpose: Serializes this task into a wire-stable `Json` object. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Algorithm: Serializes this task into a wire-stable `Json` object. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Business Rules Applied: - Serializes this task into a wire-stable `Json` object. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Validation Steps: - `to_json` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Side Effects: - `to_json` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
    Domain Errors: None: infallible operation with no error path.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns the deterministic computed result without panicking or mutating unrelated state.
    Performance: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Serializes this task into a wire-stable `Json` object. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Parameters: None
    Returns: `Json` owned by the caller, constructed deterministically by `to_json`.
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
    pub fn to_json(&self) -> Json {
        let deps: Vec<Json> = self
            .depends_on
            .iter()
            .map(|id| Json::from(id.as_str()))
            .collect();
        let paths: Vec<Json> = self
            .target_paths
            .iter()
            .map(|p| Json::from(p.as_str()))
            .collect();
        let owner = match &self.owner {
            Some(agent) => Json::from(agent.as_str()),
            None => Json::Null,
        };
        let branch = match &self.branch {
            Some(name) => Json::from(name.as_str()),
            None => Json::Null,
        };
        let worktree = match &self.worktree_path {
            Some(path) => Json::from(path.as_str()),
            None => Json::Null,
        };
        let receipt = match &self.receipt {
            Some(r) => r.to_json(),
            None => Json::Null,
        };
        let notes = match &self.handoff_notes {
            Some(n) => Json::from(n.as_str()),
            None => Json::Null,
        };
        Json::obj([
            ("id", Json::from(self.id.as_str())),
            ("title", Json::from(self.title.as_str())),
            ("description", Json::from(self.description.as_str())),
            ("state", Json::from(self.state.as_str())),
            ("priority", Json::from(u64::from(self.priority))),
            ("depends_on", Json::Array(deps)),
            ("target_paths", Json::Array(paths)),
            ("owner", owner),
            ("branch", branch),
            ("worktree_path", worktree),
            ("receipt", receipt),
            ("handoff_notes", notes),
            ("created_ms", Json::from(self.created_ms)),
            ("updated_ms", Json::from(self.updated_ms)),
        ])
    }
}
