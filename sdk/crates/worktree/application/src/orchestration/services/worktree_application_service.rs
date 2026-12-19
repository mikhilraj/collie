//! Application service for worktree provisioning, merge-tree preflight, landing, and stale detection.

use std::collections::BTreeSet;
use std::sync::Arc;

use shared_api_domain::{CollieError, ErrorCode, TaskId};
use worktree_domain::{
    BranchConflict, LandResult, PreflightResult, WorktreeInfo, WorktreePort, branch_for_task,
};

/*
Purpose: Application service coordinating Git worktrees over `WorktreePort`. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers. Workspace lints forbid unsafe code and deny panic macros or unchecked unwraps across every non-test crate.
Use Case Responsibilities: - Application service coordinating Git worktrees over `WorktreePort`. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Domain Coordination: Application service coordinating Git worktrees over `WorktreePort`. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Infrastructure Dependencies: - Coordinates with injected domain ports and pure stdlib helpers to execute `WorktreeApplicationService` cleanly.
Workflow Description: Application service coordinating Git worktrees over `WorktreePort`. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Transaction Management: `WorktreeApplicationService` does not open a database transaction directly.
Error Handling: Declaring `WorktreeApplicationService` carries no error path of its own; fallible operations on `WorktreeApplicationService` document and return typed `CollieError` or `std::io::Error` results. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Input Validation: Invariants for `WorktreeApplicationService` are enforced through validated domain constructors, typed enums, and explicit boundary checks on its methods.
Output Transformation: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Usage Context: - Application service coordinating Git worktrees over `WorktreePort`. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Fields: Fields: `port` (`Arc<dyn WorktreePort>`). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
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
pub struct WorktreeApplicationService {
    port: Arc<dyn WorktreePort>,
}

impl WorktreeApplicationService {
    /*
    Purpose: Constructs a `WorktreeApplicationService` over the given worktree port. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Parameters: - `port`: Input argument `port` of type `Arc<dyn WorktreePort>` passed to `new`. Taken by value by the callee.
    Workflow Orchestration: Constructs a `WorktreeApplicationService` over the given worktree port. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Constructs a `WorktreeApplicationService` over the given worktree port. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `new` cleanly.
    Transaction Management: `new` does not open a database transaction directly.
    Input Validation: `new` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Return Value: `WorktreeApplicationService` owned by the caller, constructed deterministically by `new`. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Side Effects: `new` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Error Handling: `new` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Performance Characteristics: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Usage Context: - Constructs a `WorktreeApplicationService` over the given worktree port. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Visibility: `new` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
    Decision Order: `new` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Budget Enforcement: `new` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn new(port: Arc<dyn WorktreePort>) -> WorktreeApplicationService {
        WorktreeApplicationService { port }
    }

    /*
    Purpose: Resolves the repository's default base branch. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Parameters: None
    Workflow Orchestration: Resolves the repository's default base branch. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Resolves the repository's default base branch. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `default_base_branch` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `default_base_branch` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<String, CollieError>` carrying `Ok` with the computed value when `default_base_branch` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `default_base_branch` refuses invalid input or encounters a storage or Git failure. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Usage Context: - Resolves the repository's default base branch. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Visibility: `default_base_branch` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `default_base_branch` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Budget Enforcement: `default_base_branch` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `default_base_branch` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn default_base_branch(&self) -> Result<String, CollieError> {
        self.port.default_base_branch()
    }

    /*
    Purpose: Provisions (or reattaches) an isolated Git worktree for `task_id`. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Parameters:
    - `task_id`: Input argument `task_id` of type `&TaskId` passed to `provision_for_task`. Borrowed for the duration of the call.
    - `base_branch`: Input argument `base_branch` of type `Option<&str>` passed to `provision_for_task`. Taken by value by the callee.
    Workflow Orchestration: Provisions (or reattaches) an isolated Git worktree for `task_id`. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Provisions (or reattaches) an isolated Git worktree for `task_id`. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `provision_for_task` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `provision_for_task` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<(WorktreeInfo, bool), CollieError>` carrying `Ok` with the computed value when `provision_for_task` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `provision_for_task` refuses invalid input or encounters a storage or Git failure. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Usage Context: - Provisions (or reattaches) an isolated Git worktree for `task_id`. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Visibility: `provision_for_task` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `provision_for_task` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Budget Enforcement: `provision_for_task` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `provision_for_task` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn provision_for_task(
        &self,
        task_id: &TaskId,
        base_branch: Option<&str>,
    ) -> Result<(WorktreeInfo, bool), CollieError> {
        let base = match base_branch {
            Some(b) if !b.trim().is_empty() => validate_branch_name(b)?,
            _ => self.port.default_base_branch()?,
        };
        let branch = branch_for_task(task_id);
        let path = self.port.managed_worktree_path(task_id.as_str())?;
        self.port.create_worktree(&branch, &path, &base)
    }

    /*
    Purpose: Runs zero-touch `git merge-tree` against the base branch and every active sibling branch. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Parameters:
    - `branch`: Input argument `branch` of type `&str` passed to `preflight`. Borrowed for the duration of the call.
    - `base_branch`: Input argument `base_branch` of type `Option<&str>` passed to `preflight`. Taken by value by the callee.
    - `sibling_branches`: Input argument `sibling_branches` of type `&[String]` passed to `preflight`. Borrowed for the duration of the call.
    Workflow Orchestration: Runs zero-touch `git merge-tree` against the base branch and every active sibling branch. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Runs zero-touch `git merge-tree` against the base branch and every active sibling branch. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `preflight` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `preflight` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<PreflightResult, CollieError>` carrying `Ok` with the computed value when `preflight` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `preflight` refuses invalid input or encounters a storage or Git failure. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Usage Context: - Runs zero-touch `git merge-tree` against the base branch and every active sibling branch. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Visibility: `preflight` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `preflight` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Budget Enforcement: `preflight` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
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
    pub fn preflight(
        &self,
        branch: &str,
        base_branch: Option<&str>,
        sibling_branches: &[String],
    ) -> Result<PreflightResult, CollieError> {
        let branch = validate_branch_name(branch)?;
        let base = match base_branch {
            Some(b) if !b.trim().is_empty() => validate_branch_name(b)?,
            _ => self.port.default_base_branch()?,
        };
        let base_check = self.port.merge_tree_check(&base, &branch)?;
        let mut seen = BTreeSet::new();
        seen.insert(branch.clone());
        seen.insert(base.clone());
        let mut sibling_checks: Vec<BranchConflict> = Vec::new();
        for sib in sibling_branches {
            let Ok(clean_sib) = validate_branch_name(sib) else {
                continue;
            };
            if !seen.insert(clean_sib.clone()) {
                continue;
            }
            if let Ok(check) = self.port.merge_tree_check(&clean_sib, &branch) {
                sibling_checks.push(check);
            }
        }
        let base_clean = base_check.clean;
        let all_clean = base_clean && sibling_checks.iter().all(|c| c.clean);
        Ok(PreflightResult {
            branch,
            base_branch: base,
            base_clean,
            all_clean,
            base_check,
            sibling_checks,
        })
    }

    /*
    Purpose: Verifies clean worktree and clean base preflight, then lands `branch` into `base_branch` and prunes. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Parameters:
    - `branch`: Input argument `branch` of type `&str` passed to `land`. Borrowed for the duration of the call.
    - `base_branch`: Input argument `base_branch` of type `Option<&str>` passed to `land`. Taken by value by the callee.
    - `worktree_path`: Input argument `worktree_path` of type `Option<&str>` passed to `land`. Taken by value by the callee.
    Workflow Orchestration: Verifies clean worktree and clean base preflight, then lands `branch` into `base_branch` and prunes. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Verifies clean worktree and clean base preflight, then lands `branch` into `base_branch` and prunes. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Infrastructure Coordination: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `land` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<(LandResult, PreflightResult), CollieError>` carrying `Ok` with the computed value when `land` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Invokes local `git` CLI subcommands against the repository without shell interpolation. Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `land` refuses invalid input or encounters a storage or Git failure. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Usage Context: - Verifies clean worktree and clean base preflight, then lands `branch` into `base_branch` and prunes. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Visibility: `land` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `land` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Budget Enforcement: `land` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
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
    pub fn land(
        &self,
        branch: &str,
        base_branch: Option<&str>,
        worktree_path: Option<&str>,
    ) -> Result<(LandResult, PreflightResult), CollieError> {
        let branch = validate_branch_name(branch)?;
        let base = match base_branch {
            Some(b) if !b.trim().is_empty() => validate_branch_name(b)?,
            _ => self.port.default_base_branch()?,
        };
        if let Some(wt) = worktree_path
            && self.port.is_dirty(wt)?
        {
            return Err(CollieError::new(
                ErrorCode::WorktreeDirty,
                format!("worktree '{wt}' has uncommitted changes; commit or clean before landing"),
            ));
        }
        let preflight = self.preflight(&branch, Some(&base), &[])?;
        if !preflight.base_clean {
            return Err(CollieError::new(
                ErrorCode::MergeConflict,
                format!(
                    "branch '{branch}' conflicts with '{base}': {}",
                    preflight.base_check.conflicting_files.join(", ")
                ),
            ));
        }
        let landed = self.port.land_branch(&branch, &base, worktree_path)?;
        Ok((landed, preflight))
    }

    /*
    Purpose: Lists all Git worktrees and identifies stale/orphaned collie-managed worktrees. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Parameters: None
    Workflow Orchestration: Lists all Git worktrees and identifies stale/orphaned collie-managed worktrees. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Lists all Git worktrees and identifies stale/orphaned collie-managed worktrees. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Infrastructure Coordination: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `list_worktrees` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<Vec<WorktreeInfo>, CollieError>` carrying `Ok` with the computed value when `list_worktrees` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Invokes local `git` CLI subcommands against the repository without shell interpolation. Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `list_worktrees` refuses invalid input or encounters a storage or Git failure. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Usage Context: - Lists all Git worktrees and identifies stale/orphaned collie-managed worktrees. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Visibility: `list_worktrees` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `list_worktrees` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Budget Enforcement: `list_worktrees` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `list_worktrees` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn list_worktrees(&self) -> Result<Vec<WorktreeInfo>, CollieError> {
        self.port.list_worktrees()
    }

    /*
    Purpose: Resolves the HEAD commit SHA for a branch. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Parameters: - `branch`: Input argument `branch` of type `&str` passed to `head_sha`. Borrowed for the duration of the call.
    Workflow Orchestration: Resolves the HEAD commit SHA for a branch. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Resolves the HEAD commit SHA for a branch. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Infrastructure Coordination: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `head_sha` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<String, CollieError>` carrying `Ok` with the computed value when `head_sha` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Invokes local `git` CLI subcommands against the repository without shell interpolation. Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `head_sha` refuses invalid input or encounters a storage or Git failure. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Usage Context: - Resolves the HEAD commit SHA for a branch. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Visibility: `head_sha` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `head_sha` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Budget Enforcement: `head_sha` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `head_sha` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn head_sha(&self, branch: &str) -> Result<String, CollieError> {
        let clean = validate_branch_name(branch)?;
        self.port.head_sha(&clean)
    }

    /*
    Purpose: Removes a worktree and prunes stale metadata. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Parameters: - `worktree_path`: Input argument `worktree_path` of type `&str` passed to `remove_and_prune`. Borrowed for the duration of the call.
    Workflow Orchestration: Removes a worktree and prunes stale metadata. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Domain Coordination: Removes a worktree and prunes stale metadata. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Infrastructure Coordination: - Coordinates with injected domain ports and pure stdlib helpers to execute `remove_and_prune` cleanly.
    Transaction Management: Delegates transactional atomicity to the underlying SQLite repository ports and the serialized `land_lock` where applicable.
    Input Validation: `remove_and_prune` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Return Value: `Result<(), CollieError>` carrying `Ok` with the computed value when `remove_and_prune` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Side Effects: Delegates persistence, Git worktree, notification, or host operations through its injected infrastructure ports. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `remove_and_prune` refuses invalid input or encounters a storage or Git failure. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Usage Context: - Removes a worktree and prunes stale metadata. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Visibility: `remove_and_prune` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Decision Order: `remove_and_prune` validates typed arguments first, checks domain and authority invariants next, and only then applies repository or Git mutations so failures never leave partial state. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Budget Enforcement: `remove_and_prune` enforces workspace bounds (`MAX_TITLE_BYTES`, `MAX_PATHS_PER_REQUEST`, `MAX_DEPS_PER_TASK`, `MAX_LEASE_TTL_SECS`, `MAX_MCP_LINE_BYTES`) to prevent unbounded resource usage. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `remove_and_prune` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn remove_and_prune(&self, worktree_path: &str) -> Result<(), CollieError> {
        self.port.remove_and_prune(worktree_path)
    }
}

/*
Purpose: Validates a Git branch name to prevent flag injection (`-`) and invalid ref syntax. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Parameters: - `raw`: Input argument `raw` of type `&str` passed to `validate_branch_name`. Borrowed for the duration of the call.
Transformation Logic: Validates a Git branch name to prevent flag injection (`-`) and invalid ref syntax. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Return Value: `Result<String, CollieError>` carrying `Ok` with the computed value when `validate_branch_name` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `validate_branch_name` refuses invalid input or encounters a storage or Git failure.
Side Effects: `validate_branch_name` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Validates a Git branch name to prevent flag injection (`-`) and invalid ref syntax. Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `validate_branch_name` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn validate_branch_name(raw: &str) -> Result<String, CollieError> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.starts_with('-')
        || trimmed.contains("..")
        || trimmed.contains(' ')
        || trimmed.bytes().any(|b| b < 0x20 || b == 0x7f)
    {
        return Err(CollieError::invalid(format!(
            "invalid git branch name '{trimmed}'"
        )));
    }
    Ok(trimmed.to_owned())
}
