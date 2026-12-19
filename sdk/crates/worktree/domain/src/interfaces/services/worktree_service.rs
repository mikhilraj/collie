//! Port trait abstracting Git worktree lifecycle and in-memory `git merge-tree` dry-runs.

use shared_api_domain::CollieError;

use crate::models::value_objects::{BranchConflict, LandResult, WorktreeInfo};

/*
Description: Infrastructure port for Git repository, worktree, and merge-tree operations. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
Business Rules: Infrastructure port for Git repository, worktree, and merge-tree operations. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
Contract Guarantees: - Infrastructure port for Git repository, worktree, and merge-tree operations. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Implementation Responsibilities: - Infrastructure port for Git repository, worktree, and merge-tree operations. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Usage Context: - Infrastructure port for Git repository, worktree, and merge-tree operations. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Methods:
- `common_git_dir`: Method implemented on `WorktreePort`.
- `primary_root`: Method implemented on `WorktreePort`.
- `default_base_branch`: Method implemented on `WorktreePort`.
- `managed_worktree_path`: Method implemented on `WorktreePort`.
- `create_worktree`: Method implemented on `WorktreePort`.
- `list_worktrees`: Method implemented on `WorktreePort`.
- `is_dirty`: Method implemented on `WorktreePort`.
- `head_sha`: Method implemented on `WorktreePort`.
- `merge_tree_check`: Method implemented on `WorktreePort`.
- `land_branch`: Method implemented on `WorktreePort`.
- `remove_and_prune`: Method implemented on `WorktreePort`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: Individual methods on `WorktreePort` declare their own borrowed parameters and lifetime relationships.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub trait WorktreePort: Send + Sync {
    /*
    Description: Resolves the shared git common directory (`git rev-parse --git-common-dir`). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Resolves the shared git common directory (`git rev-parse --git-common-dir`). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Business Rules Applied: Resolves the shared git common directory (`git rev-parse --git-common-dir`). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Validation Steps: `common_git_dir` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Side Effects: Invokes local `git` CLI subcommands against the repository without shell interpolation. Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Domain Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `common_git_dir` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Resolves the shared git common directory (`git rev-parse --git-common-dir`). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Domain Standards: Resolves the shared git common directory (`git rev-parse --git-common-dir`). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters: None
    Returns: `Result<String, CollieError>` carrying `Ok` with the computed value when `common_git_dir` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn common_git_dir(&self) -> Result<String, CollieError>;

    /*
    Description: Resolves the top-level root path of the primary working tree. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Resolves the top-level root path of the primary working tree. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Business Rules Applied: Resolves the top-level root path of the primary working tree. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Validation Steps: `primary_root` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Side Effects: Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Domain Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `primary_root` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Resolves the top-level root path of the primary working tree. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Domain Standards: Resolves the top-level root path of the primary working tree. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters: None
    Returns: `Result<String, CollieError>` carrying `Ok` with the computed value when `primary_root` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn primary_root(&self) -> Result<String, CollieError>;

    /*
    Description: Resolves the default base branch name (`main`, `master`, or current HEAD branch). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Resolves the default base branch name (`main`, `master`, or current HEAD branch). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Business Rules Applied: Resolves the default base branch name (`main`, `master`, or current HEAD branch). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Validation Steps: `default_base_branch` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Side Effects: Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Domain Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `default_base_branch` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Resolves the default base branch name (`main`, `master`, or current HEAD branch). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Domain Standards: Resolves the default base branch name (`main`, `master`, or current HEAD branch). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters: None
    Returns: `Result<String, CollieError>` carrying `Ok` with the computed value when `default_base_branch` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn default_base_branch(&self) -> Result<String, CollieError>;

    /*
    Description: Returns the managed worktree directory path for a given task id. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Returns the managed worktree directory path for a given task id. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Business Rules Applied: Returns the managed worktree directory path for a given task id. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Validation Steps: `managed_worktree_path` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Side Effects: Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Domain Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `managed_worktree_path` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Returns the managed worktree directory path for a given task id. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Domain Standards: Returns the managed worktree directory path for a given task id. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters: - `task_id`: Input argument `task_id` of type `&str` passed to `managed_worktree_path`. Borrowed for the duration of the call. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Returns: `Result<String, CollieError>` carrying `Ok` with the computed value when `managed_worktree_path` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn managed_worktree_path(&self, task_id: &str) -> Result<String, CollieError>;

    /*
    Description: Creates a new isolated worktree and branch based on `base_branch` (or reuses existing). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Creates a new isolated worktree and branch based on `base_branch` (or reuses existing). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Business Rules Applied: Creates a new isolated worktree and branch based on `base_branch` (or reuses existing). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Validation Steps: `create_worktree` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Side Effects: Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Domain Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `create_worktree` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Creates a new isolated worktree and branch based on `base_branch` (or reuses existing). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Domain Standards: Creates a new isolated worktree and branch based on `base_branch` (or reuses existing). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters:
    - `branch`: Input argument `branch` of type `&str` passed to `create_worktree`. Borrowed for the duration of the call. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    - `worktree_path`: Input argument `worktree_path` of type `&str` passed to `create_worktree`. Borrowed for the duration of the call. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    - `base_branch`: Input argument `base_branch` of type `&str` passed to `create_worktree`. Borrowed for the duration of the call. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Returns: `Result<(WorktreeInfo, bool), CollieError>` carrying `Ok` with the computed value when `create_worktree` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn create_worktree(
        &self,
        branch: &str,
        worktree_path: &str,
        base_branch: &str,
    ) -> Result<(WorktreeInfo, bool), CollieError>;

    /*
    Description: Lists all Git worktrees and marks managed/dirty/prunable state. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Lists all Git worktrees and marks managed/dirty/prunable state. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Business Rules Applied: Lists all Git worktrees and marks managed/dirty/prunable state. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Validation Steps: `list_worktrees` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Side Effects: Invokes local `git` CLI subcommands against the repository without shell interpolation. Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Domain Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `list_worktrees` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Lists all Git worktrees and marks managed/dirty/prunable state. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Domain Standards: Lists all Git worktrees and marks managed/dirty/prunable state. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters: None
    Returns: `Result<Vec<WorktreeInfo>, CollieError>` carrying `Ok` with the computed value when `list_worktrees` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn list_worktrees(&self) -> Result<Vec<WorktreeInfo>, CollieError>;

    /*
    Description: Reports whether the worktree at `worktree_path` has uncommitted tracked or untracked changes. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Reports whether the worktree at `worktree_path` has uncommitted tracked or untracked changes. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Business Rules Applied: Reports whether the worktree at `worktree_path` has uncommitted tracked or untracked changes. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Validation Steps: `is_dirty` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Side Effects: Invokes local `git` CLI subcommands against the repository without shell interpolation. Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Domain Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `is_dirty` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Reports whether the worktree at `worktree_path` has uncommitted tracked or untracked changes. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Domain Standards: Reports whether the worktree at `worktree_path` has uncommitted tracked or untracked changes. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters: - `worktree_path`: Input argument `worktree_path` of type `&str` passed to `is_dirty`. Borrowed for the duration of the call. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Returns: `Result<bool, CollieError>` carrying `Ok` with the computed value when `is_dirty` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn is_dirty(&self, worktree_path: &str) -> Result<bool, CollieError>;

    /*
    Description: Returns the current HEAD commit SHA of `branch`. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Returns the current HEAD commit SHA of `branch`. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Business Rules Applied: Returns the current HEAD commit SHA of `branch`. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Validation Steps: `head_sha` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Side Effects: Invokes local `git` CLI subcommands against the repository without shell interpolation. Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Domain Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `head_sha` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Returns the current HEAD commit SHA of `branch`. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Domain Standards: Returns the current HEAD commit SHA of `branch`. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters: - `branch`: Input argument `branch` of type `&str` passed to `head_sha`. Borrowed for the duration of the call. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Returns: `Result<String, CollieError>` carrying `Ok` with the computed value when `head_sha` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn head_sha(&self, branch: &str) -> Result<String, CollieError>;

    /*
    Description: Runs zero-touch in-memory `git merge-tree --write-tree <target> <source>`. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Runs zero-touch in-memory `git merge-tree --write-tree <target> <source>`. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Business Rules Applied: Runs zero-touch in-memory `git merge-tree --write-tree <target> <source>`. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Validation Steps: `merge_tree_check` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Side Effects: Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Domain Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `merge_tree_check` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Runs zero-touch in-memory `git merge-tree --write-tree <target> <source>`. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Domain Standards: Runs zero-touch in-memory `git merge-tree --write-tree <target> <source>`. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters:
    - `target`: Input argument `target` of type `&str` passed to `merge_tree_check`. Borrowed for the duration of the call. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    - `source`: Input argument `source` of type `&str` passed to `merge_tree_check`. Borrowed for the duration of the call. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Returns: `Result<BranchConflict, CollieError>` carrying `Ok` with the computed value when `merge_tree_check` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn merge_tree_check(&self, target: &str, source: &str) -> Result<BranchConflict, CollieError>;

    /*
    Description: Lands `branch` into `base_branch` cleanly (fast-forward if possible, else `--no-ff`), then removes worktree and deletes branch. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Lands `branch` into `base_branch` cleanly (fast-forward if possible, else `--no-ff`), then removes worktree and deletes branch. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Business Rules Applied: Lands `branch` into `base_branch` cleanly (fast-forward if possible, else `--no-ff`), then removes worktree and deletes branch. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Validation Steps: `land_branch` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Side Effects: Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Domain Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `land_branch` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Lands `branch` into `base_branch` cleanly (fast-forward if possible, else `--no-ff`), then removes worktree and deletes branch. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Domain Standards: Lands `branch` into `base_branch` cleanly (fast-forward if possible, else `--no-ff`), then removes worktree and deletes branch. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters:
    - `branch`: Input argument `branch` of type `&str` passed to `land_branch`. Borrowed for the duration of the call. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    - `base_branch`: Input argument `base_branch` of type `&str` passed to `land_branch`. Borrowed for the duration of the call. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    - `worktree_path`: Input argument `worktree_path` of type `Option<&str>` passed to `land_branch`. Taken by value by the callee. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Returns: `Result<LandResult, CollieError>` carrying `Ok` with the computed value when `land_branch` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn land_branch(
        &self,
        branch: &str,
        base_branch: &str,
        worktree_path: Option<&str>,
    ) -> Result<LandResult, CollieError>;

    /*
    Description: Removes a worktree and prunes stale Git worktree administrative metadata. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Removes a worktree and prunes stale Git worktree administrative metadata. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Business Rules Applied: Removes a worktree and prunes stale Git worktree administrative metadata. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Validation Steps: `remove_and_prune` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Side Effects: Delegated to the concrete infrastructure adapter implementing this port (SQLite WAL, Git CLI, filesystem, or Unix socket).
    Domain Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `remove_and_prune` refuses invalid input or encounters a storage or Git failure.
    Pre-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Post-conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Removes a worktree and prunes stale Git worktree administrative metadata. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Domain Standards: Removes a worktree and prunes stale Git worktree administrative metadata. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters: - `worktree_path`: Input argument `worktree_path` of type `&str` passed to `remove_and_prune`. Borrowed for the duration of the call. Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Returns: `Result<(), CollieError>` carrying `Ok` with the computed value when `remove_and_prune` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn remove_and_prune(&self, worktree_path: &str) -> Result<(), CollieError>;
}
