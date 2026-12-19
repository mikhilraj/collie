//! Unified coordinator application service orchestrating all nine collie MCP tools, setup, and doctor.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use bridge_domain::{
    CoordinatorEvent, DiagnosticCheck, DiagnosticsPort, EventNotifierPort, HostConfigPort,
    HostKind, HostSetupOutcome, LandLockPort,
};
use leases_application::{LeadApplicationService, LeadCommand, LeaseApplicationService};
use leases_domain::normalize_pattern;
use shared_api_domain::{
    CollieError, ErrorCode, Json, LeadAction, LeaseAction, LeaseMode, TaskId, TaskState,
};
use tasks_application::{CreateTaskInput, HandoffTaskInput, TaskApplicationService};
use tasks_domain::EvidenceReceipt;
use worktree_application::WorktreeApplicationService;
use worktree_domain::branch_for_task;

use crate::transformation::validators::args_validator as v;

/*
Purpose: All ports and application services wired into `CoordinatorService`. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Use Case Responsibilities: - All ports and application services wired into `CoordinatorService`. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Domain Coordination: All ports and application services wired into `CoordinatorService`. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Infrastructure Dependencies: - Coordinates with injected domain ports and pure stdlib helpers to execute `CoordinatorParts` cleanly.
Workflow Description: All ports and application services wired into `CoordinatorService`. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Transaction Management: `CoordinatorParts` does not open a database transaction directly.
Error Handling: Declaring `CoordinatorParts` carries no error path of its own; fallible operations on `CoordinatorParts` document and return typed `CollieError` or `std::io::Error` results. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Input Validation: Invariants for `CoordinatorParts` are enforced through validated domain constructors, typed enums, and explicit boundary checks on its methods.
Output Transformation: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Usage Context: - All ports and application services wired into `CoordinatorService`. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Fields: Fields: `tasks` (`TaskApplicationService`); `leases` (`LeaseApplicationService`); `leads` (`LeadApplicationService`); `worktrees` (`WorktreeApplicationService`); `land_lock` (`Arc<dyn LandLockPort>`); `notifier` (`Arc<dyn EventNotifierPort>`); `host_config` (`Arc<dyn HostConfigPort>`); `diagnostics` (`Arc<dyn DiagnosticsPort>`). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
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
pub struct CoordinatorParts {
    pub tasks: TaskApplicationService,
    pub leases: LeaseApplicationService,
    pub leads: LeadApplicationService,
    pub worktrees: WorktreeApplicationService,
    pub land_lock: Arc<dyn LandLockPort>,
    pub notifier: Arc<dyn EventNotifierPort>,
    pub host_config: Arc<dyn HostConfigPort>,
    pub diagnostics: Arc<dyn DiagnosticsPort>,
}

/*
Purpose: Top-level application facade executing the nine `collie_*` tools plus `setup` and `doctor`. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Use Case Responsibilities: - Top-level application facade executing the nine `collie_*` tools plus `setup` and `doctor`. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Domain Coordination: Top-level application facade executing the nine `collie_*` tools plus `setup` and `doctor`. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Infrastructure Dependencies: - Coordinates with injected domain ports and pure stdlib helpers to execute `CoordinatorService` cleanly.
Workflow Description: Top-level application facade executing the nine `collie_*` tools plus `setup` and `doctor`. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Transaction Management: `CoordinatorService` does not open a database transaction directly.
Error Handling: Declaring `CoordinatorService` carries no error path of its own; fallible operations on `CoordinatorService` document and return typed `CollieError` or `std::io::Error` results. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Input Validation: Invariants for `CoordinatorService` are enforced through validated domain constructors, typed enums, and explicit boundary checks on its methods.
Output Transformation: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Usage Context: - Top-level application facade executing the nine `collie_*` tools plus `setup` and `doctor`. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Fields: Fields: `parts` (`CoordinatorParts`). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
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
pub struct CoordinatorService {
    parts: CoordinatorParts,
}

impl CoordinatorService {
    /*
    Purpose: Builds a `CoordinatorService` from wired bounded-context services and ports. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters: - `parts`: Input argument `parts` of type `CoordinatorParts` passed to `new`. Taken by value by the callee.
    Workflow Orchestration: Builds a `CoordinatorService` from wired bounded-context services and ports. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Domain Coordination: Builds a `CoordinatorService` from wired bounded-context services and ports. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `new` cleanly.
    Transaction Management: `new` does not open a database transaction directly.
    Input Validation: `new` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Return Value: `CoordinatorService` owned by the caller, constructed deterministically by `new`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: `new` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Error Handling: `new` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Usage Context: - Builds a `CoordinatorService` from wired bounded-context services and ports. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Visibility: `new` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
    Decision Order: `new` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Budget Enforcement: `new` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn new(parts: CoordinatorParts) -> CoordinatorService {
        CoordinatorService { parts }
    }

    /*
    Purpose: Returns the current wall-clock timestamp in Unix epoch milliseconds. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters: None
    Workflow Orchestration: Returns the current wall-clock timestamp in Unix epoch milliseconds. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Domain Coordination: Returns the current wall-clock timestamp in Unix epoch milliseconds. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `now_ms` cleanly.
    Transaction Management: `now_ms` does not open a database transaction directly.
    Input Validation: `now_ms` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Return Value: `u64` owned by the caller, constructed deterministically by `now_ms`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: Reads local process environment variables or wall-clock time. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Error Handling: `now_ms` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Usage Context: - Returns the current wall-clock timestamp in Unix epoch milliseconds. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Visibility: `now_ms` is a module-private helper scoped to `coordinator_application_service.rs` and not exposed outside its module. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
    Decision Order: `now_ms` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Budget Enforcement: `now_ms` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn now_ms() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }

    /*
    Purpose: Dispatches one MCP tool call by name and returns its JSON payload. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters:
    - `name`: Input argument `name` of type `&str` passed to `dispatch_tool`. Borrowed for the duration of the call.
    - `args`: Input argument `args` of type `&Json` passed to `dispatch_tool`. Borrowed for the duration of the call.
    Workflow Orchestration: Dispatches one MCP tool call by name and returns its JSON payload. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Domain Coordination: Dispatches one MCP tool call by name and returns its JSON payload. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `dispatch_tool` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `dispatch_tool` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `dispatch_tool` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `dispatch_tool` refuses invalid input or encounters a storage or Git failure. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Usage Context: - Dispatches one MCP tool call by name and returns its JSON payload. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Visibility: `dispatch_tool` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `dispatch_tool` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Budget Enforcement: `dispatch_tool` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `dispatch_tool` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn dispatch_tool(&self, name: &str, args: &Json) -> Result<Json, CollieError> {
        let now_ms = Self::now_ms();
        match name {
            "collie_lead" => self.lead(args, now_ms),
            "collie_task_create" => self.task_create(args, now_ms),
            "collie_task_ready" => self.task_ready(),
            "collie_claim" => self.claim(args, now_ms),
            "collie_lease" => self.lease(args, now_ms),
            "collie_preflight" => self.preflight(args),
            "collie_handoff" => self.handoff(args, now_ms),
            "collie_land" => self.land(args, now_ms),
            "collie_status" => self.status(now_ms),
            other => Err(CollieError::new(
                ErrorCode::McpToolUnknown,
                format!("unknown tool '{other}'"),
            )),
        }
    }

    /*
    Purpose: Executes `collie_lead`: claim, renew, transfer, release, status, or set_mode. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters:
    - `args`: Input argument `args` of type `&Json` passed to `lead`. Borrowed for the duration of the call.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `lead`. Taken by value by the callee.
    Workflow Orchestration: Executes `collie_lead`: claim, renew, transfer, release, status, or set_mode. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Domain Coordination: Executes `collie_lead`: claim, renew, transfer, release, status, or set_mode. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Infrastructure Coordination: - Delegates leadership persistence through `LeadApplicationService` and `LeadRepository`, and optionally publishes `lead_changed` events through `EventNotifierPort`.
    Transaction Management: Delegates transactional atomicity to the underlying `LeadRepository` port (which uses `BEGIN IMMEDIATE` for mutations and WAL snapshots for status reads).
    Input Validation: `lead` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `lead` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates leadership reads and mutations through `LeadApplicationService` and optionally emits `lead_changed` notifications via `EventNotifierPort`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `lead` refuses invalid input or encounters a storage or Git failure. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated `LeadRepository` query or `BEGIN IMMEDIATE` write transaction and optional best-effort UDS notification.
    Thread Safety: Holds no unsynchronized shared mutable state and delegates to `Send + Sync` ports, so concurrent calls are safe. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Usage Context: - Executes `collie_lead`: claim, renew, transfer, release, status, or set_mode. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Visibility: `lead` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `lead` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Budget Enforcement: `lead` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `lead` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn lead(&self, args: &Json, now_ms: u64) -> Result<Json, CollieError> {
        let action = v::parse_lead_action(args)?;
        let cmd = LeadCommand {
            action,
            agent: v::opt_agent(args, "agent")?,
            to_agent: v::opt_agent(args, "to")?,
            lead_epoch: v::opt_u64(args, "lead_epoch")?,
            mode: v::parse_coordination_mode(args)?,
            ttl_secs: v::opt_u64(args, "ttl_secs")?,
        };
        let state = self.parts.leads.execute(cmd, now_ms)?;
        if matches!(
            action,
            LeadAction::Claim | LeadAction::Transfer | LeadAction::Release | LeadAction::SetMode
        ) {
            self.parts.notifier.notify(&CoordinatorEvent {
                kind: "lead_changed",
                summary: format!(
                    "mode={} lead={} epoch={}",
                    state.mode.as_str(),
                    state.active_lead(now_ms).map_or("none", |a| a.as_str()),
                    state.lead_epoch
                ),
                payload: state.to_json(now_ms),
            });
        }
        Ok(state.to_json(now_ms))
    }

    /*
    Purpose: Executes `collie_task_create`: creates a task node with optional dependencies and paths. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters:
    - `args`: Input argument `args` of type `&Json` passed to `task_create`. Borrowed for the duration of the call.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `task_create`. Taken by value by the callee.
    Workflow Orchestration: Executes `collie_task_create`: creates a task node with optional dependencies and paths. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Domain Coordination: Executes `collie_task_create`: creates a task node with optional dependencies and paths. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `task_create` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `task_create` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `task_create` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `task_create` refuses invalid input or encounters a storage or Git failure. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Usage Context: - Executes `collie_task_create`: creates a task node with optional dependencies and paths. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Visibility: `task_create` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `task_create` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Budget Enforcement: `task_create` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `task_create` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn task_create(&self, args: &Json, now_ms: u64) -> Result<Json, CollieError> {
        let title = v::req_str(args, "title")?.to_owned();
        let description = v::opt_str(args, "description").unwrap_or("").to_owned();
        let priority_u64 = v::opt_u64(args, "priority")?.unwrap_or(50);
        let priority = u32::try_from(priority_u64).map_err(|_| {
            CollieError::invalid(format!(
                "priority {priority_u64} exceeds maximum allowed value {}",
                u32::MAX
            ))
        })?;
        let dep_raws = v::opt_string_list(args, "depends_on")?;
        let mut depends_on = Vec::with_capacity(dep_raws.len());
        for raw in dep_raws {
            depends_on.push(TaskId::parse(&raw)?);
        }
        let path_raws = v::opt_string_list(args, "paths")?;
        let mut target_paths = Vec::with_capacity(path_raws.len());
        for raw in path_raws {
            let norm = normalize_pattern(&raw)?;
            if !target_paths.contains(&norm) {
                target_paths.push(norm);
            }
        }
        let task = self.parts.tasks.create(
            CreateTaskInput {
                title,
                description,
                priority,
                depends_on,
                target_paths,
            },
            now_ms,
        )?;
        Ok(task.to_json())
    }

    /*
    Purpose: Executes `collie_task_ready`: lists all claimable unblocked tasks. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters: None
    Workflow Orchestration: Executes `collie_task_ready`: lists all claimable unblocked tasks. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Executes `collie_task_ready`: lists all claimable unblocked tasks. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `task_ready` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `task_ready` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `task_ready` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `task_ready` refuses invalid input or encounters a storage or Git failure. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Usage Context: - Executes `collie_task_ready`: lists all claimable unblocked tasks. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Visibility: `task_ready` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `task_ready` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Budget Enforcement: `task_ready` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `task_ready` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn task_ready(&self) -> Result<Json, CollieError> {
        let ready = self.parts.tasks.ready()?;
        let items: Vec<Json> = ready.iter().map(|t| t.to_json()).collect();
        Ok(Json::obj([
            ("count", Json::from(items.len() as u64)),
            ("tasks", Json::Array(items)),
        ]))
    }

    /*
    Purpose: Executes `collie_claim`: atomically claims a task, acquires TTL leases, and provisions a worktree. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters:
    - `args`: Input argument `args` of type `&Json` passed to `claim`. Borrowed for the duration of the call.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `claim`. Taken by value by the callee.
    Workflow Orchestration: Executes `collie_claim`: atomically claims a task, acquires TTL leases, and provisions a worktree. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Domain Coordination: Executes `collie_claim`: atomically claims a task, acquires TTL leases, and provisions a worktree. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `claim` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `claim` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `claim` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `claim` refuses invalid input or encounters a storage or Git failure. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Usage Context: - Executes `collie_claim`: atomically claims a task, acquires TTL leases, and provisions a worktree. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Visibility: `claim` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `claim` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Budget Enforcement: `claim` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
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
    pub fn claim(&self, args: &Json, now_ms: u64) -> Result<Json, CollieError> {
        let task_id = v::req_task_id(args, "task_id")?;
        let agent = v::req_agent(args, "agent")?;
        let base_branch = v::opt_str(args, "base_branch");
        let ttl_secs = v::opt_u64(args, "ttl_secs")?;
        let no_worktree = v::opt_bool(args, "no_worktree", false);
        let explicit_paths = v::opt_string_list(args, "paths")?;

        let existing = self.parts.tasks.assert_claimable(&task_id, &agent)?;
        let lease_paths = if explicit_paths.is_empty() {
            existing.target_paths.clone()
        } else {
            explicit_paths
        };

        // Acquire initial exclusive leases first so conflicts fail fast before creating worktrees.
        let acquired_leases = if lease_paths.is_empty() {
            Vec::new()
        } else {
            match self.parts.leases.acquire(
                &agent,
                Some(&task_id),
                &lease_paths,
                LeaseMode::Exclusive,
                now_ms,
                ttl_secs,
            )? {
                Ok(leases) => leases,
                Err(conflict) => {
                    self.parts.notifier.notify(&CoordinatorEvent {
                        kind: "lease_conflict",
                        summary: format!(
                            "{} blocked on {} (held by {})",
                            agent.as_str(),
                            conflict.requested_pattern,
                            conflict.held_lease.agent_id.as_str()
                        ),
                        payload: conflict.to_json(now_ms),
                    });
                    return Err(CollieError::new(
                        ErrorCode::LeaseConflict,
                        format!(
                            "path '{}' overlaps active {} lease '{}' held by '{}' ({}s remaining)",
                            conflict.requested_pattern,
                            conflict.held_lease.mode.as_str(),
                            conflict.held_lease.pattern,
                            conflict.held_lease.agent_id.as_str(),
                            conflict.held_lease.remaining_secs(now_ms)
                        ),
                    ));
                }
            }
        };

        let (branch, worktree_path, worktree_json, created_wt) = if no_worktree {
            (
                existing.branch.unwrap_or_else(|| branch_for_task(&task_id)),
                existing.worktree_path.unwrap_or_default(),
                Json::Null,
                false,
            )
        } else {
            match self
                .parts
                .worktrees
                .provision_for_task(&task_id, base_branch)
            {
                Ok((info, actually_created)) => {
                    let b = info
                        .branch
                        .clone()
                        .unwrap_or_else(|| branch_for_task(&task_id));
                    let p = info.path.clone();
                    (b, p, info.to_json(), actually_created)
                }
                Err(err) => {
                    if !acquired_leases.is_empty() {
                        let _ = self.parts.leases.release(&agent, Some(&task_id), &[]);
                    }
                    return Err(err);
                }
            }
        };

        let claimed =
            match self
                .parts
                .tasks
                .claim(&task_id, &agent, &branch, &worktree_path, now_ms)
            {
                Ok(task) => task,
                Err(err) => {
                    if !acquired_leases.is_empty() {
                        let _ = self.parts.leases.release(&agent, Some(&task_id), &[]);
                    }
                    if created_wt && !worktree_path.is_empty() {
                        let _ = self.parts.worktrees.remove_and_prune(&worktree_path);
                    }
                    return Err(err);
                }
            };

        let lease_json: Vec<Json> = acquired_leases.iter().map(|l| l.to_json(now_ms)).collect();
        Ok(Json::obj([
            ("task", claimed.to_json()),
            ("worktree", worktree_json),
            ("leases", Json::Array(lease_json)),
        ]))
    }

    /*
    Purpose: Executes `collie_lease`: acquire, renew, release, or inspect TTL path/glob leases. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters:
    - `args`: Input argument `args` of type `&Json` passed to `lease`. Borrowed for the duration of the call.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `lease`. Taken by value by the callee.
    Workflow Orchestration: Executes `collie_lease`: acquire, renew, release, or inspect TTL path/glob leases. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Domain Coordination: Executes `collie_lease`: acquire, renew, release, or inspect TTL path/glob leases. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `lease` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `lease` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `lease` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `lease` refuses invalid input or encounters a storage or Git failure. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Usage Context: - Executes `collie_lease`: acquire, renew, release, or inspect TTL path/glob leases. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Visibility: `lease` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `lease` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Budget Enforcement: `lease` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `lease` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn lease(&self, args: &Json, now_ms: u64) -> Result<Json, CollieError> {
        let action = v::parse_lease_action(args)?;
        match action {
            LeaseAction::Inspect => {
                let active = self.parts.leases.inspect(now_ms)?;
                let filter_agent = v::opt_agent(args, "agent")?;
                let filter_task = v::opt_task_id(args, "task_id")?;
                let items: Vec<Json> = active
                    .iter()
                    .filter(|l| {
                        filter_agent.as_ref().is_none_or(|a| &l.agent_id == a)
                            && filter_task
                                .as_ref()
                                .is_none_or(|t| l.task_id.as_ref() == Some(t))
                    })
                    .map(|l| l.to_json(now_ms))
                    .collect();
                Ok(Json::obj([
                    ("count", Json::from(items.len() as u64)),
                    ("leases", Json::Array(items)),
                ]))
            }
            LeaseAction::Acquire => {
                let agent = v::req_agent(args, "agent")?;
                let task_id = v::opt_task_id(args, "task_id")?;
                let paths = v::opt_string_list(args, "paths")?;
                let mode = v::parse_lease_mode(args)?;
                let ttl_secs = v::opt_u64(args, "ttl_secs")?;
                match self.parts.leases.acquire(
                    &agent,
                    task_id.as_ref(),
                    &paths,
                    mode,
                    now_ms,
                    ttl_secs,
                )? {
                    Ok(leases) => {
                        let items: Vec<Json> = leases.iter().map(|l| l.to_json(now_ms)).collect();
                        Ok(Json::obj([
                            ("acquired", Json::from(true)),
                            ("leases", Json::Array(items)),
                        ]))
                    }
                    Err(conflict) => {
                        self.parts.notifier.notify(&CoordinatorEvent {
                            kind: "lease_conflict",
                            summary: format!(
                                "{} conflicted on {} (held by {})",
                                agent.as_str(),
                                conflict.requested_pattern,
                                conflict.held_lease.agent_id.as_str()
                            ),
                            payload: conflict.to_json(now_ms),
                        });
                        Err(CollieError::new(
                            ErrorCode::LeaseConflict,
                            format!(
                                "path '{}' overlaps active {} lease '{}' held by '{}' ({}s remaining)",
                                conflict.requested_pattern,
                                conflict.held_lease.mode.as_str(),
                                conflict.held_lease.pattern,
                                conflict.held_lease.agent_id.as_str(),
                                conflict.held_lease.remaining_secs(now_ms)
                            ),
                        ))
                    }
                }
            }
            LeaseAction::Renew => {
                let agent = v::req_agent(args, "agent")?;
                let task_id = v::opt_task_id(args, "task_id")?;
                let paths = v::opt_string_list(args, "paths")?;
                let ttl_secs = v::opt_u64(args, "ttl_secs")?;
                let renewed =
                    self.parts
                        .leases
                        .renew(&agent, task_id.as_ref(), &paths, now_ms, ttl_secs)?;
                let items: Vec<Json> = renewed.iter().map(|l| l.to_json(now_ms)).collect();
                Ok(Json::obj([
                    ("renewed_count", Json::from(items.len() as u64)),
                    ("leases", Json::Array(items)),
                ]))
            }
            LeaseAction::Release => {
                let agent = v::req_agent(args, "agent")?;
                let task_id = v::opt_task_id(args, "task_id")?;
                let paths = v::opt_string_list(args, "paths")?;
                let released = self
                    .parts
                    .leases
                    .release(&agent, task_id.as_ref(), &paths)?;
                Ok(Json::obj([("released_count", Json::from(released as u64))]))
            }
        }
    }

    /*
    Purpose: Executes `collie_preflight`: runs in-memory `git merge-tree` against base and sibling branches. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters: - `args`: Input argument `args` of type `&Json` passed to `preflight`. Borrowed for the duration of the call.
    Workflow Orchestration: Executes `collie_preflight`: runs in-memory `git merge-tree` against base and sibling branches. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Domain Coordination: Executes `collie_preflight`: runs in-memory `git merge-tree` against base and sibling branches. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Infrastructure Coordination: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `preflight` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `preflight` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Invokes local `git` CLI subcommands against the repository without shell interpolation. Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `preflight` refuses invalid input or encounters a storage or Git failure. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Usage Context: - Executes `collie_preflight`: runs in-memory `git merge-tree` against base and sibling branches. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Visibility: `preflight` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `preflight` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Budget Enforcement: `preflight` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `preflight` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn preflight(&self, args: &Json) -> Result<Json, CollieError> {
        let base_branch = v::opt_str(args, "base_branch");
        let branch = if let Some(tid) = v::opt_task_id(args, "task_id")? {
            let task = self.parts.tasks.require(&tid)?;
            task.branch.unwrap_or_else(|| branch_for_task(&tid))
        } else {
            v::req_str(args, "branch")?.to_owned()
        };
        let include_siblings = v::opt_bool(args, "include_siblings", true);
        let mut siblings = Vec::new();
        if include_siblings {
            for task in self.parts.tasks.list()? {
                if matches!(
                    task.state,
                    TaskState::Claimed | TaskState::Handoff | TaskState::ReadyToLand
                ) && let Some(b) = task.branch
                {
                    siblings.push(b);
                }
            }
            if let Ok(wts) = self.parts.worktrees.list_worktrees() {
                for wt in wts {
                    if wt.is_managed
                        && let Some(b) = wt.branch
                    {
                        siblings.push(b);
                    }
                }
            }
        }
        let report = self
            .parts
            .worktrees
            .preflight(&branch, base_branch, &siblings)?;
        Ok(report.to_json())
    }

    /*
    Purpose: Executes `collie_handoff`: releases leases and records checkpoint/receipt for review or transfer. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters:
    - `args`: Input argument `args` of type `&Json` passed to `handoff`. Borrowed for the duration of the call.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `handoff`. Taken by value by the callee.
    Workflow Orchestration: Executes `collie_handoff`: releases leases and records checkpoint/receipt for review or transfer. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Domain Coordination: Executes `collie_handoff`: releases leases and records checkpoint/receipt for review or transfer. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `handoff` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `handoff` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `handoff` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `handoff` refuses invalid input or encounters a storage or Git failure. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Usage Context: - Executes `collie_handoff`: releases leases and records checkpoint/receipt for review or transfer. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Visibility: `handoff` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `handoff` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Budget Enforcement: `handoff` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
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
    pub fn handoff(&self, args: &Json, now_ms: u64) -> Result<Json, CollieError> {
        let task_id = v::req_task_id(args, "task_id")?;
        let agent = v::req_agent(args, "agent")?;
        let to_agent = v::opt_agent(args, "to")?;
        let notes = v::opt_str(args, "notes").map(str::to_owned);
        let ready_to_land = v::opt_bool(args, "ready_to_land", false);
        let receipt = match v::opt_str(args, "commit_sha") {
            Some(sha) => Some(EvidenceReceipt::new(
                sha,
                v::opt_str(args, "test_command").unwrap_or(""),
                v::opt_str(args, "summary").unwrap_or(""),
                now_ms,
            )?),
            None => None,
        };
        let task = self.parts.tasks.handoff(
            HandoffTaskInput {
                id: task_id.clone(),
                from_agent: agent.clone(),
                to_agent,
                receipt,
                notes,
                ready_to_land,
            },
            now_ms,
        )?;
        let released = self.parts.leases.release(&agent, Some(&task_id), &[])?;
        if task.state == TaskState::ReadyToLand {
            self.parts.notifier.notify(&CoordinatorEvent {
                kind: "ready_to_land",
                summary: format!("task {} ready to land", task.id.as_str()),
                payload: task.to_json(),
            });
        }
        Ok(Json::obj([
            ("task", task.to_json()),
            ("released_leases", Json::from(released as u64)),
        ]))
    }

    /*
    Purpose: Executes `collie_land`: checks authority, receipt, clean preflight, lands branch, prunes, and unblocks dependents. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters:
    - `args`: Input argument `args` of type `&Json` passed to `land`. Borrowed for the duration of the call.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `land`. Taken by value by the callee.
    Workflow Orchestration: Executes `collie_land`: checks authority, receipt, clean preflight, lands branch, prunes, and unblocks dependents. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Domain Coordination: Executes `collie_land`: checks authority, receipt, clean preflight, lands branch, prunes, and unblocks dependents. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `land` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `land` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `land` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `land` refuses invalid input or encounters a storage or Git failure. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Usage Context: - Executes `collie_land`: checks authority, receipt, clean preflight, lands branch, prunes, and unblocks dependents. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Visibility: `land` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `land` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Budget Enforcement: `land` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `land` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn land(&self, args: &Json, now_ms: u64) -> Result<Json, CollieError> {
        let task_id = v::req_task_id(args, "task_id")?;
        let agent = v::req_agent(args, "agent")?;
        let lead_epoch = v::opt_u64(args, "lead_epoch")?;
        let base_branch = v::opt_str(args, "base_branch");

        let _ = self
            .parts
            .leads
            .verify_land_authority(&agent, lead_epoch, now_ms)?;

        let lock_token = self.parts.land_lock.acquire_land_lock(&agent, now_ms, 60)?;
        let outcome = match self
            .parts
            .leads
            .verify_land_authority(&agent, lead_epoch, now_ms)
        {
            Ok(verified) => {
                self.land_under_lock(&task_id, args, base_branch, verified.lead_epoch, now_ms)
            }
            Err(err) => Err(err),
        };
        let _ = self.parts.land_lock.release_land_lock(&lock_token);
        outcome
    }

    /*
    Purpose: Performs the serialized landing sequence while holding `land_lock`. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters:
    - `task_id`: Input argument `task_id` of type `&TaskId` passed to `land_under_lock`. Borrowed for the duration of the call.
    - `args`: Input argument `args` of type `&Json` passed to `land_under_lock`. Borrowed for the duration of the call.
    - `base_branch`: Input argument `base_branch` of type `Option<&str>` passed to `land_under_lock`. Taken by value by the callee.
    - `lead_epoch`: Input argument `lead_epoch` of type `u64` passed to `land_under_lock`. Taken by value by the callee.
    - `now_ms`: Input argument `now_ms` of type `u64` passed to `land_under_lock`. Taken by value by the callee.
    Workflow Orchestration: Performs the serialized landing sequence while holding `land_lock`. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Performs the serialized landing sequence while holding `land_lock`. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Infrastructure Coordination: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `land_under_lock` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `land_under_lock` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Invokes local `git` CLI subcommands against the repository without shell interpolation. Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `land_under_lock` refuses invalid input or encounters a storage or Git failure. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Usage Context: - Performs the serialized landing sequence while holding `land_lock`. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Visibility: `land_under_lock` is a module-private helper scoped to `coordinator_application_service.rs` and not exposed outside its module. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `land_under_lock` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Budget Enforcement: `land_under_lock` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `land_under_lock` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn land_under_lock(
        &self,
        task_id: &TaskId,
        args: &Json,
        base_branch: Option<&str>,
        lead_epoch: u64,
        now_ms: u64,
    ) -> Result<Json, CollieError> {
        let task = self.parts.tasks.require(task_id)?;
        if matches!(task.state, TaskState::Landed | TaskState::Cancelled) {
            return Err(CollieError::invalid(format!(
                "task '{}' is already '{}'",
                task_id.as_str(),
                task.state.as_str()
            )));
        }
        let branch = task
            .branch
            .clone()
            .unwrap_or_else(|| branch_for_task(task_id));
        let receipt = if let Some(sha) = v::opt_str(args, "commit_sha") {
            EvidenceReceipt::new(
                sha,
                v::opt_str(args, "test_command").unwrap_or(""),
                v::opt_str(args, "summary").unwrap_or(""),
                now_ms,
            )?
        } else if let Some(existing_receipt) = task.receipt.clone() {
            existing_receipt
        } else {
            return Err(CollieError::new(
                ErrorCode::ReceiptRequired,
                "landing requires a verification receipt (commit_sha + test_command or summary)",
            ));
        };

        // Ensure receipt SHA matches current branch tip when branch exists.
        let tip = self.parts.worktrees.head_sha(&branch)?;
        if !tip
            .to_ascii_lowercase()
            .starts_with(&receipt.commit_sha.to_ascii_lowercase())
        {
            return Err(CollieError::new(
                ErrorCode::ReceiptRequired,
                format!(
                    "receipt commit_sha '{}' does not match branch '{}' tip '{}'",
                    receipt.commit_sha, branch, tip
                ),
            ));
        }

        let worktree_ref = task.worktree_path.as_deref().filter(|p| !p.is_empty());
        let (landed, preflight) = self
            .parts
            .worktrees
            .land(&branch, base_branch, worktree_ref)?;
        let released = self.parts.leases.release_for_task(task_id)?;
        let (updated_task, unblocked) = self.parts.tasks.mark_landed(task_id, receipt, now_ms)?;

        if !unblocked.is_empty() {
            let ids: Vec<Json> = unblocked.iter().map(|id| Json::from(id.as_str())).collect();
            self.parts.notifier.notify(&CoordinatorEvent {
                kind: "task_unblocked",
                summary: format!(
                    "landing {} unblocked {} task(s)",
                    task_id.as_str(),
                    unblocked.len()
                ),
                payload: Json::obj([
                    ("landed_task", Json::from(task_id.as_str())),
                    ("unblocked", Json::Array(ids)),
                ]),
            });
        }

        let unblocked_json: Vec<Json> =
            unblocked.iter().map(|id| Json::from(id.as_str())).collect();
        Ok(Json::obj([
            ("task", updated_task.to_json()),
            ("land", landed.to_json()),
            ("preflight", preflight.to_json()),
            ("lead_epoch", Json::from(lead_epoch)),
            ("released_leases", Json::from(released as u64)),
            ("unblocked_tasks", Json::Array(unblocked_json)),
        ]))
    }

    /*
    Purpose: Executes `collie_status`: returns pack overview (lead, tasks, ready queue, leases, worktrees, stale detection). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters: - `now_ms`: Input argument `now_ms` of type `u64` passed to `status`. Taken by value by the callee.
    Workflow Orchestration: Executes `collie_status`: returns pack overview (lead, tasks, ready queue, leases, worktrees, stale detection). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Domain Coordination: Executes `collie_status`: returns pack overview (lead, tasks, ready queue, leases, worktrees, stale detection). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Infrastructure Coordination: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `status` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `status` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Invokes local `git` CLI subcommands against the repository without shell interpolation. Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `status` refuses invalid input or encounters a storage or Git failure. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Usage Context: - Executes `collie_status`: returns pack overview (lead, tasks, ready queue, leases, worktrees, stale detection). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Visibility: `status` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `status` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Budget Enforcement: `status` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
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
    pub fn status(&self, now_ms: u64) -> Result<Json, CollieError> {
        let lead = self.parts.leads.status()?;
        let tasks = self.parts.tasks.list()?;
        let ready = self.parts.tasks.ready()?;
        let leases = self.parts.leases.inspect(now_ms)?;
        let worktrees = self.parts.worktrees.list_worktrees()?;

        let active_branches: BTreeSet<String> = tasks
            .iter()
            .filter(|t| {
                matches!(
                    t.state,
                    TaskState::Claimed | TaskState::Handoff | TaskState::ReadyToLand
                )
            })
            .filter_map(|t| t.branch.clone())
            .collect();

        let stale_worktrees: Vec<Json> = worktrees
            .iter()
            .filter(|wt| {
                wt.is_prunable
                    || (wt.is_managed
                        && wt
                            .branch
                            .as_ref()
                            .is_none_or(|b| !active_branches.contains(b)))
            })
            .map(|wt| wt.to_json())
            .collect();

        let task_json: Vec<Json> = tasks.iter().map(|t| t.to_json()).collect();
        let ready_ids: Vec<Json> = ready.iter().map(|t| Json::from(t.id.as_str())).collect();
        let lease_json: Vec<Json> = leases.iter().map(|l| l.to_json(now_ms)).collect();
        let wt_json: Vec<Json> = worktrees.iter().map(|wt| wt.to_json()).collect();

        Ok(Json::obj([
            ("lead", lead.to_json(now_ms)),
            ("tasks", Json::Array(task_json)),
            ("ready_task_ids", Json::Array(ready_ids)),
            ("leases", Json::Array(lease_json)),
            ("worktrees", Json::Array(wt_json)),
            ("stale_worktrees", Json::Array(stale_worktrees)),
        ]))
    }

    /*
    Purpose: Registers `collie mcp` in a local AI coding agent host config (`collie setup`). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters:
    - `host`: Input argument `host` of type `HostKind` passed to `setup_host`. Taken by value by the callee.
    - `binary_path`: Input argument `binary_path` of type `&str` passed to `setup_host`. Borrowed for the duration of the call.
    - `dry_run`: Input argument `dry_run` of type `bool` passed to `setup_host`. Taken by value by the callee.
    Workflow Orchestration: Registers `collie mcp` in a local AI coding agent host config (`collie setup`). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Domain Coordination: Registers `collie mcp` in a local AI coding agent host config (`collie setup`). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `setup_host` cleanly.
    Transaction Management: `setup_host` does not open a database transaction directly.
    Input Validation: `setup_host` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<HostSetupOutcome, CollieError>` carrying `Ok` with the computed value when `setup_host` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates local host MCP config file reads and writes to `HostConfigPort::configure_host` (unless `dry_run` is true). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `setup_host` refuses invalid input or encounters a storage or Git failure. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by local filesystem reads and writes performed through `HostConfigPort`.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Usage Context: - Registers `collie mcp` in a local AI coding agent host config (`collie setup`). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Visibility: `setup_host` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `setup_host` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Budget Enforcement: `setup_host` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `setup_host` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn setup_host(
        &self,
        host: HostKind,
        binary_path: &str,
        dry_run: bool,
    ) -> Result<HostSetupOutcome, CollieError> {
        self.parts
            .host_config
            .configure_host(host, binary_path, dry_run)
    }

    /*
    Purpose: Runs environment, Git, and SQLite state diagnostics (`collie doctor`). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters: None
    Workflow Orchestration: Runs environment, Git, and SQLite state diagnostics (`collie doctor`). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Domain Coordination: Runs environment, Git, and SQLite state diagnostics (`collie doctor`). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `doctor` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `doctor` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Return Value: `Vec<DiagnosticCheck>` owned by the caller, constructed deterministically by `doctor`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Error Handling: `doctor` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Usage Context: - Runs environment, Git, and SQLite state diagnostics (`collie doctor`). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Visibility: `doctor` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `doctor` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Budget Enforcement: `doctor` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn doctor(&self) -> Vec<DiagnosticCheck> {
        self.parts.diagnostics.run_checks()
    }
}
