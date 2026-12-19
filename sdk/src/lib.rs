//! Composition root wiring collie's bounded contexts over a Git repository's shared `.git/collie/state.db`.

use std::path::PathBuf;
use std::sync::Arc;

use bridge_application::{CoordinatorParts, CoordinatorService};
use bridge_infrastructure::{EchoNotifierAdapter, HostSetupAdapter, SqliteStore};
use leases_application::{LeadApplicationService, LeaseApplicationService};
use leases_infrastructure::{SqliteLeadRepository, SqliteLeaseRepository};
use shared_api_domain::CollieError;
use shared_api_domain::identity::{STATE_DB_FILE, STATE_DIR_NAME};
use tasks_application::TaskApplicationService;
use tasks_infrastructure::SqliteTaskRepository;
use worktree_application::WorktreeApplicationService;
use worktree_domain::WorktreePort;
use worktree_infrastructure::GitCliWorktreeAdapter;

pub use bridge_presentation::{CliApi, GlobalArgs, McpApi, help_text, parse_global_args};
pub use shared_api_domain::{CollieError as Error, ErrorCode, Json};

/*
Purpose: Builds a `HostSetupAdapter` usable both inside and outside a Git repository. Belongs to the sdk root module (top-level collie binary composition root wiring all bounded contexts). Part of the sdk root crate implementing top-level collie binary composition root wiring all bounded contexts for parallel coding agents.
Parameters: - `repo_dir`: Input argument `repo_dir` of type `PathBuf` passed to `build_host_setup`. Taken by value by the callee.
Transformation Logic: Builds a `HostSetupAdapter` usable both inside and outside a Git repository. Belongs to the sdk root module (top-level collie binary composition root wiring all bounded contexts).
Return Value: `HostSetupAdapter` owned by the caller, constructed deterministically by `build_host_setup`. Part of the sdk root crate implementing top-level collie binary composition root wiring all bounded contexts for parallel coding agents.
Error Handling: `build_host_setup` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking. Part of the sdk root crate implementing top-level collie binary composition root wiring all bounded contexts for parallel coding agents.
Side Effects: Invokes local `git` CLI subcommands against the repository without shell interpolation.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Builds a `HostSetupAdapter` usable both inside and outside a Git repository. Belongs to the sdk root module (top-level collie binary composition root wiring all bounded contexts).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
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
pub fn build_host_setup(repo_dir: PathBuf) -> HostSetupAdapter {
    let worktree_adapter = GitCliWorktreeAdapter::new(repo_dir.clone());
    let db_path = worktree_adapter
        .common_git_dir()
        .ok()
        .map(|dir| PathBuf::from(dir).join(STATE_DIR_NAME).join(STATE_DB_FILE));
    HostSetupAdapter::new(repo_dir, db_path)
}

/*
Purpose: Wires a full `CoordinatorService` rooted at `repo_dir`, bootstrapping `<common-git-dir>/collie/state.db`. Belongs to the sdk root module (top-level collie binary composition root wiring all bounded contexts). Part of the sdk root crate implementing top-level collie binary composition root wiring all bounded contexts for parallel coding agents.
Parameters: - `repo_dir`: Input argument `repo_dir` of type `PathBuf` passed to `build_coordinator`. Taken by value by the callee.
Transformation Logic: Wires a full `CoordinatorService` rooted at `repo_dir`, bootstrapping `<common-git-dir>/collie/state.db`. Belongs to the sdk root module (top-level collie binary composition root wiring all bounded contexts). Part of the sdk root crate implementing top-level collie binary composition root wiring all bounded contexts for parallel coding agents.
Return Value: `Result<CoordinatorService, CollieError>` carrying `Ok` with the computed value when `build_coordinator` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `build_coordinator` refuses invalid input or encounters a storage or Git failure.
Side Effects: Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`. Invokes local `git` CLI subcommands against the repository without shell interpolation.
Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
Usage Context: - Wires a full `CoordinatorService` rooted at `repo_dir`, bootstrapping `<common-git-dir>/collie/state.db`. Belongs to the sdk root module (top-level collie binary composition root wiring all bounded contexts).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `build_coordinator` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn build_coordinator(repo_dir: PathBuf) -> Result<CoordinatorService, CollieError> {
    let worktree_adapter = Arc::new(GitCliWorktreeAdapter::new(repo_dir.clone()));
    let common_git_dir = PathBuf::from(worktree_adapter.common_git_dir()?);
    let primary_root = PathBuf::from(worktree_adapter.primary_root()?);
    let db_path = common_git_dir.join(STATE_DIR_NAME).join(STATE_DB_FILE);

    let store = Arc::new(SqliteStore::bootstrap(db_path.clone())?);
    let task_repo = Arc::new(SqliteTaskRepository::new(db_path.clone()));
    let lease_repo = Arc::new(SqliteLeaseRepository::new(db_path.clone()));
    let lead_repo = Arc::new(SqliteLeadRepository::new(db_path.clone()));
    let notifier = Arc::new(EchoNotifierAdapter::new(primary_root));
    let host_adapter = Arc::new(HostSetupAdapter::new(repo_dir, Some(db_path)));

    Ok(CoordinatorService::new(CoordinatorParts {
        tasks: TaskApplicationService::new(task_repo),
        leases: LeaseApplicationService::new(lease_repo),
        leads: LeadApplicationService::new(lead_repo),
        worktrees: WorktreeApplicationService::new(worktree_adapter),
        land_lock: store,
        notifier,
        host_config: host_adapter.clone(),
        diagnostics: host_adapter,
    }))
}
