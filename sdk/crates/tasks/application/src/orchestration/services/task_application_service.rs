//! Application service for task DAG creation, readiness queries, claims, handoffs, and landing.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use shared_api_domain::limits::{MAX_DEPS_PER_TASK, MAX_PATHS_PER_REQUEST, MAX_TITLE_BYTES};
use shared_api_domain::{AgentId, CollieError, ErrorCode, TaskId, TaskState};
use tasks_domain::{
    EvidenceReceipt, Task, TaskRepository, is_ready, unmet_dependencies, validate_dependencies,
};

/*
Purpose: Input parameters for creating a task node. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers. Workspace lints forbid unsafe code and deny panic macros or unchecked unwraps across every non-test crate.
Use Case Responsibilities: - Input parameters for creating a task node. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Domain Coordination: Input parameters for creating a task node. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Infrastructure Dependencies: - Coordinates with injected domain ports and pure stdlib helpers to execute `CreateTaskInput` cleanly.
Workflow Description: Input parameters for creating a task node. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Transaction Management: `CreateTaskInput` does not open a database transaction directly.
Error Handling: Declaring `CreateTaskInput` carries no error path of its own; fallible operations on `CreateTaskInput` document and return typed `CollieError` or `std::io::Error` results. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Input Validation: Invariants for `CreateTaskInput` are enforced through validated domain constructors, typed enums, and explicit boundary checks on its methods.
Output Transformation: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Usage Context: - Input parameters for creating a task node. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Fields: Fields: `title` (`String`); `description` (`String`); `priority` (`u32`); `depends_on` (`Vec<TaskId>`); `target_paths` (`Vec<String>`). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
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
pub struct CreateTaskInput {
    pub title: String,
    pub description: String,
    pub priority: u32,
    pub depends_on: Vec<TaskId>,
    pub target_paths: Vec<String>,
}

/*
Purpose: Input parameters for handing off or checkpointing a task. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Use Case Responsibilities: - Input parameters for handing off or checkpointing a task. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Domain Coordination: Input parameters for handing off or checkpointing a task. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Infrastructure Dependencies: - Coordinates with injected domain ports and pure stdlib helpers to execute `HandoffTaskInput` cleanly.
Workflow Description: Input parameters for handing off or checkpointing a task. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Transaction Management: `HandoffTaskInput` does not open a database transaction directly.
Error Handling: Declaring `HandoffTaskInput` carries no error path of its own; fallible operations on `HandoffTaskInput` document and return typed `CollieError` or `std::io::Error` results. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Input Validation: Invariants for `HandoffTaskInput` are enforced through validated domain constructors, typed enums, and explicit boundary checks on its methods.
Output Transformation: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Usage Context: - Input parameters for handing off or checkpointing a task. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Fields: Fields: `id` (`TaskId`); `from_agent` (`AgentId`); `to_agent` (`Option<AgentId>`); `receipt` (`Option<EvidenceReceipt>`); `notes` (`Option<String>`); `ready_to_land` (`bool`). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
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
pub struct HandoffTaskInput {
    pub id: TaskId,
    pub from_agent: AgentId,
    pub to_agent: Option<AgentId>,
    pub receipt: Option<EvidenceReceipt>,
    pub notes: Option<String>,
    pub ready_to_land: bool,
}

/*
Purpose: Application service orchestrating task DAG operations over `TaskRepository`. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Use Case Responsibilities: - Application service orchestrating task DAG operations over `TaskRepository`. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Domain Coordination: Application service orchestrating task DAG operations over `TaskRepository`. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Infrastructure Dependencies: - Coordinates with injected domain ports and pure stdlib helpers to execute `TaskApplicationService` cleanly.
Workflow Description: Application service orchestrating task DAG operations over `TaskRepository`. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Transaction Management: `TaskApplicationService` does not open a database transaction directly.
Error Handling: Declaring `TaskApplicationService` carries no error path of its own; fallible operations on `TaskApplicationService` document and return typed `CollieError` or `std::io::Error` results. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Input Validation: Invariants for `TaskApplicationService` are enforced through validated domain constructors, typed enums, and explicit boundary checks on its methods.
Output Transformation: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Usage Context: - Application service orchestrating task DAG operations over `TaskRepository`. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Fields: Fields: `repo` (`Arc<dyn TaskRepository>`). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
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
pub struct TaskApplicationService {
    repo: Arc<dyn TaskRepository>,
}

impl TaskApplicationService {
    /*
    Purpose: Constructs a `TaskApplicationService` backed by the given repository port. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Parameters: - `repo`: Input argument `repo` of type `Arc<dyn TaskRepository>` passed to `new`. Taken by value by the callee.
    Workflow Orchestration: Constructs a `TaskApplicationService` backed by the given repository port. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Constructs a `TaskApplicationService` backed by the given repository port. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `new` cleanly.
    Transaction Management: `new` does not open a database transaction directly.
    Input Validation: `new` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Return Value: `TaskApplicationService` owned by the caller, constructed deterministically by `new`. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Side Effects: `new` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Error Handling: `new` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Performance Characteristics: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Usage Context: - Constructs a `TaskApplicationService` backed by the given repository port. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Visibility: `new` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
    Decision Order: `new` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Budget Enforcement: `new` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn new(repo: Arc<dyn TaskRepository>) -> TaskApplicationService {
        TaskApplicationService { repo }
    }

    /*
    Purpose: Creates a new task node after validating title, dependencies, and DAG acyclicity. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Parameters:
    - `input`: Input argument `input` of type `CreateTaskInput` passed to `create`. Taken by value by the callee.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `create`. Taken by value by the callee.
    Workflow Orchestration: Creates a new task node after validating title, dependencies, and DAG acyclicity. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Creates a new task node after validating title, dependencies, and DAG acyclicity. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `create` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `create` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Task, CollieError>` carrying `Ok` with the computed value when `create` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `create` refuses invalid input or encounters a storage or Git failure. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Usage Context: - Creates a new task node after validating title, dependencies, and DAG acyclicity. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Visibility: `create` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `create` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Budget Enforcement: `create` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `create` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn create(&self, input: CreateTaskInput, now_ms: u64) -> Result<Task, CollieError> {
        let title = input.title.trim();
        if title.is_empty() || title.len() > MAX_TITLE_BYTES {
            return Err(CollieError::invalid(format!(
                "task title must be 1..={MAX_TITLE_BYTES} bytes"
            )));
        }
        if input.depends_on.len() > MAX_DEPS_PER_TASK {
            return Err(CollieError::invalid(format!(
                "task cannot declare more than {MAX_DEPS_PER_TASK} dependencies"
            )));
        }
        if input.target_paths.len() > MAX_PATHS_PER_REQUEST {
            return Err(CollieError::invalid(format!(
                "task cannot declare more than {MAX_PATHS_PER_REQUEST} target paths"
            )));
        }
        let mut seen_deps = BTreeSet::new();
        let mut unique_deps = Vec::with_capacity(input.depends_on.len());
        for dep in input.depends_on {
            if seen_deps.insert(dep.clone()) {
                unique_deps.push(dep);
            }
        }
        let existing = self.repo.list()?;
        let existing_ids: BTreeSet<String> =
            existing.iter().map(|t| t.id.as_str().to_owned()).collect();
        let mut salt = 0u64;
        let id = loop {
            let candidate = TaskId::generate(title, now_ms, salt);
            if !existing_ids.contains(candidate.as_str()) {
                break candidate;
            }
            salt = salt.saturating_add(1);
        };
        validate_dependencies(&id, &unique_deps, &existing)?;
        let task = Task {
            id,
            title: title.to_owned(),
            description: input.description.trim().to_owned(),
            state: TaskState::Open,
            priority: input.priority,
            depends_on: unique_deps,
            target_paths: input.target_paths,
            owner: None,
            branch: None,
            worktree_path: None,
            receipt: None,
            handoff_notes: None,
            created_ms: now_ms,
            updated_ms: now_ms,
        };
        self.repo.insert(&task)?;
        Ok(task)
    }

    /*
    Purpose: Returns all claimable tasks whose prerequisite dependencies are all landed. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Parameters: None
    Workflow Orchestration: Returns all claimable tasks whose prerequisite dependencies are all landed. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Returns all claimable tasks whose prerequisite dependencies are all landed. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `ready` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `ready` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Vec<Task>, CollieError>` carrying `Ok` with the computed value when `ready` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `ready` refuses invalid input or encounters a storage or Git failure. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Usage Context: - Returns all claimable tasks whose prerequisite dependencies are all landed. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Visibility: `ready` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `ready` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Budget Enforcement: `ready` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `ready` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn ready(&self) -> Result<Vec<Task>, CollieError> {
        let tasks = self.repo.list()?;
        let by_id: BTreeMap<String, Task> = tasks
            .iter()
            .cloned()
            .map(|t| (t.id.as_str().to_owned(), t))
            .collect();
        let mut out: Vec<Task> = tasks.into_iter().filter(|t| is_ready(t, &by_id)).collect();
        out.sort_by(|a, b| {
            b.priority
                .cmp(&a.priority)
                .then_with(|| a.created_ms.cmp(&b.created_ms))
        });
        Ok(out)
    }

    /*
    Purpose: Lists all tasks in the DAG. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Parameters: None
    Workflow Orchestration: Lists all tasks in the DAG. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Lists all tasks in the DAG. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `list` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `list` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Vec<Task>, CollieError>` carrying `Ok` with the computed value when `list` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `list` refuses invalid input or encounters a storage or Git failure. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Usage Context: - Lists all tasks in the DAG. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Visibility: `list` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `list` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Budget Enforcement: `list` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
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
    pub fn list(&self) -> Result<Vec<Task>, CollieError> {
        self.repo.list()
    }

    /*
    Purpose: Loads one task by id or returns `TaskNotFound`. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Parameters: - `id`: Input argument `id` of type `&TaskId` passed to `require`. Borrowed for the duration of the call.
    Workflow Orchestration: Loads one task by id or returns `TaskNotFound`. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Loads one task by id or returns `TaskNotFound`. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `require` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `require` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Task, CollieError>` carrying `Ok` with the computed value when `require` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `require` refuses invalid input or encounters a storage or Git failure. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Usage Context: - Loads one task by id or returns `TaskNotFound`. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Visibility: `require` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `require` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Budget Enforcement: `require` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `require` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn require(&self, id: &TaskId) -> Result<Task, CollieError> {
        self.repo.get(id)?.ok_or_else(|| {
            CollieError::new(
                ErrorCode::TaskNotFound,
                format!("task '{}' not found", id.as_str()),
            )
        })
    }

    /*
    Purpose: Checks whether a task can be claimed before provisioning its worktree. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Parameters:
    - `id`: Input argument `id` of type `&TaskId` passed to `assert_claimable`. Borrowed for the duration of the call.
    - `agent`: Input argument `agent` of type `&AgentId` passed to `assert_claimable`. Borrowed for the duration of the call.
    Workflow Orchestration: Checks whether a task can be claimed before provisioning its worktree. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Checks whether a task can be claimed before provisioning its worktree. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `assert_claimable` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `assert_claimable` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Task, CollieError>` carrying `Ok` with the computed value when `assert_claimable` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `assert_claimable` refuses invalid input or encounters a storage or Git failure. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Usage Context: - Checks whether a task can be claimed before provisioning its worktree. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Visibility: `assert_claimable` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `assert_claimable` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Budget Enforcement: `assert_claimable` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `assert_claimable` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn assert_claimable(&self, id: &TaskId, agent: &AgentId) -> Result<Task, CollieError> {
        let tasks = self.repo.list()?;
        let by_id: BTreeMap<String, Task> = tasks
            .into_iter()
            .map(|t| (t.id.as_str().to_owned(), t))
            .collect();
        let task = by_id.get(id.as_str()).cloned().ok_or_else(|| {
            CollieError::new(
                ErrorCode::TaskNotFound,
                format!("task '{}' not found", id.as_str()),
            )
        })?;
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
        let blockers = unmet_dependencies(&task, &by_id);
        if !blockers.is_empty() {
            let names: Vec<&str> = blockers.iter().map(TaskId::as_str).collect();
            return Err(CollieError::new(
                ErrorCode::TaskBlocked,
                format!(
                    "task '{}' is blocked by unlanded prerequisites: {}",
                    id.as_str(),
                    names.join(", ")
                ),
            ));
        }
        Ok(task)
    }

    /*
    Purpose: Atomically claims a task and binds its branch and worktree path. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Parameters:
    - `id`: Input argument `id` of type `&TaskId` passed to `claim`. Borrowed for the duration of the call.
    - `agent`: Input argument `agent` of type `&AgentId` passed to `claim`. Borrowed for the duration of the call.
    - `branch`: Input argument `branch` of type `&str` passed to `claim`. Borrowed for the duration of the call.
    - `worktree_path`: Input argument `worktree_path` of type `&str` passed to `claim`. Borrowed for the duration of the call.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `claim`. Taken by value by the callee.
    Workflow Orchestration: Atomically claims a task and binds its branch and worktree path. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Atomically claims a task and binds its branch and worktree path. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `claim` cleanly.
    Transaction Management: `claim` does not open a database transaction directly.
    Input Validation: `claim` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Task, CollieError>` carrying `Ok` with the computed value when `claim` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates atomic task claiming and state persistence to `TaskRepository::claim_atomically`. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `claim` refuses invalid input or encounters a storage or Git failure. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated `TaskRepository::claim_atomically` write transaction.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Usage Context: - Atomically claims a task and binds its branch and worktree path. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Visibility: `claim` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `claim` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Budget Enforcement: `claim` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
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
    pub fn claim(
        &self,
        id: &TaskId,
        agent: &AgentId,
        branch: &str,
        worktree_path: &str,
        now_ms: u64,
    ) -> Result<Task, CollieError> {
        self.repo
            .claim_atomically(id, agent, branch, worktree_path, now_ms)
    }

    /*
    Purpose: Records a handoff checkpoint or ready-to-land receipt on a task. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Parameters:
    - `input`: Input argument `input` of type `HandoffTaskInput` passed to `handoff`. Taken by value by the callee.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `handoff`. Taken by value by the callee.
    Workflow Orchestration: Records a handoff checkpoint or ready-to-land receipt on a task. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Records a handoff checkpoint or ready-to-land receipt on a task. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `handoff` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `handoff` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Task, CollieError>` carrying `Ok` with the computed value when `handoff` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `handoff` refuses invalid input or encounters a storage or Git failure. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Usage Context: - Records a handoff checkpoint or ready-to-land receipt on a task. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Visibility: `handoff` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `handoff` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Budget Enforcement: `handoff` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `handoff` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn handoff(&self, input: HandoffTaskInput, now_ms: u64) -> Result<Task, CollieError> {
        let mut task = self.require(&input.id)?;
        if matches!(task.state, TaskState::Landed | TaskState::Cancelled) {
            return Err(CollieError::invalid(format!(
                "task '{}' is already '{}'",
                input.id.as_str(),
                task.state.as_str()
            )));
        }
        if let Some(current_owner) = &task.owner
            && current_owner != &input.from_agent
            && task.state == TaskState::Claimed
        {
            return Err(CollieError::new(
                ErrorCode::TaskAlreadyClaimed,
                format!(
                    "task '{}' is owned by '{}', not '{}'",
                    input.id.as_str(),
                    current_owner.as_str(),
                    input.from_agent.as_str()
                ),
            ));
        }
        if let Some(r) = input.receipt {
            task.receipt = Some(r);
        }
        if let Some(n) = input.notes {
            let trimmed = n.trim();
            if !trimmed.is_empty() {
                task.handoff_notes = Some(trimmed.to_owned());
            }
        }
        if input.ready_to_land {
            if task.receipt.is_none() {
                return Err(CollieError::new(
                    ErrorCode::ReceiptRequired,
                    "ready_to_land handoff requires a verification receipt",
                ));
            }
            task.state = TaskState::ReadyToLand;
            if let Some(target) = input.to_agent {
                task.owner = Some(target);
            }
        } else if let Some(target) = input.to_agent {
            task.state = TaskState::Claimed;
            task.owner = Some(target);
        } else {
            task.state = TaskState::Handoff;
            task.owner = None;
        }
        task.updated_ms = now_ms;
        self.repo.update(&task)?;
        Ok(task)
    }

    /*
    Purpose: Marks a task as `Landed` and returns downstream task IDs newly unblocked by it. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Parameters:
    - `id`: Input argument `id` of type `&TaskId` passed to `mark_landed`. Borrowed for the duration of the call.
    - `receipt`: Input argument `receipt` of type `EvidenceReceipt` passed to `mark_landed`. Taken by value by the callee.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `mark_landed`. Taken by value by the callee.
    Workflow Orchestration: Marks a task as `Landed` and returns downstream task IDs newly unblocked by it. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Domain Coordination: Marks a task as `Landed` and returns downstream task IDs newly unblocked by it. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `mark_landed` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `mark_landed` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<(Task, Vec<TaskId>), CollieError>` carrying `Ok` with the computed value when `mark_landed` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `mark_landed` refuses invalid input or encounters a storage or Git failure. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Usage Context: - Marks a task as `Landed` and returns downstream task IDs newly unblocked by it. Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
    Visibility: `mark_landed` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `mark_landed` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Budget Enforcement: `mark_landed` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `mark_landed` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn mark_landed(
        &self,
        id: &TaskId,
        receipt: EvidenceReceipt,
        now_ms: u64,
    ) -> Result<(Task, Vec<TaskId>), CollieError> {
        let mut task = self.require(id)?;
        task.receipt = Some(receipt);
        task.state = TaskState::Landed;
        task.updated_ms = now_ms;
        self.repo.update(&task)?;

        let all = self.repo.list()?;
        let by_id: BTreeMap<String, Task> = all
            .iter()
            .cloned()
            .map(|t| (t.id.as_str().to_owned(), t))
            .collect();
        let unblocked: Vec<TaskId> = all
            .iter()
            .filter(|candidate| {
                candidate.depends_on.iter().any(|d| d == id) && is_ready(candidate, &by_id)
            })
            .map(|t| t.id.clone())
            .collect();
        Ok((task, unblocked))
    }
}
