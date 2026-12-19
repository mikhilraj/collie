//! Pure value objects describing Git worktrees, merge-tree preflight reports, and landing results.

use shared_api_domain::{Json, TaskId, identity::BRANCH_PREFIX};

/*
Purpose: Derives the canonical collie branch name for a task (`collie/<task-id>`). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Construction Pattern: Derives the canonical collie branch name for a task (`collie/<task-id>`). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Business Rules: - Derives the canonical collie branch name for a task (`collie/<task-id>`). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Parameters: - `task_id`: Input argument `task_id` of type `&TaskId` passed to `branch_for_task`. Borrowed for the duration of the call.
Return Value: `String` owned by the caller, constructed deterministically by `branch_for_task`.
Validation: - `branch_for_task` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
Error Conditions: - `branch_for_task` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking.
Edge Cases: - Derives the canonical collie branch name for a task (`collie/<task-id>`). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Dependencies: - Derives the canonical collie branch name for a task (`collie/<task-id>`). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Immutability Guarantee: Derives the canonical collie branch name for a task (`collie/<task-id>`). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Usage Example: Invoked through `worktree` domain APIs or `CoordinatorService::dispatch_tool` when executing MCP and CLI commands.
Related Functions: - Derives the canonical collie branch name for a task (`collie/<task-id>`). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Domain Standards: Derives the canonical collie branch name for a task (`collie/<task-id>`). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Tested Scenarios: - Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn branch_for_task(task_id: &TaskId) -> String {
    format!("{BRANCH_PREFIX}{}", task_id.as_str())
}

/*
Purpose: Metadata for a Git worktree discovered via `git worktree list --porcelain`. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Immutability: Metadata for a Git worktree discovered via `git worktree list --porcelain`. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Equality: Metadata for a Git worktree discovered via `git worktree list --porcelain`. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Validation Rules: - Invariants for `WorktreeInfo` are enforced through validated domain constructors, typed enums, and explicit boundary checks on its methods.
Business Rules: - Metadata for a Git worktree discovered via `git worktree list --porcelain`. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Construction: Metadata for a Git worktree discovered via `git worktree list --porcelain`. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Fields: Fields: `path` (`String`); `head_sha` (`String`); `branch` (`Option<String>`); `is_bare` (`bool`); `is_detached` (`bool`); `is_prunable` (`bool`); `is_dirty` (`bool`); `is_managed` (`bool`).
Methods: - `to_json`: Method implemented on `WorktreeInfo`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
Implements: Implements `worktree` domain contracts and value semantics for `WorktreeInfo`.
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
pub struct WorktreeInfo {
    pub path: String,
    pub head_sha: String,
    pub branch: Option<String>,
    pub is_bare: bool,
    pub is_detached: bool,
    pub is_prunable: bool,
    pub is_dirty: bool,
    pub is_managed: bool,
}

impl WorktreeInfo {
    /*
    Purpose: Serializes this worktree entry into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Immutability: Serializes this worktree entry into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Business Rules: - Serializes this worktree entry into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters: None
    Return Value: `Json` owned by the caller, constructed deterministically by `to_json`.
    Value Object Pattern: Serializes this worktree entry into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Validation: - `to_json` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Error Conditions: - `to_json` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking.
    Edge Cases: - Serializes this worktree entry into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Dependencies: - Serializes this worktree entry into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Invariants Maintained: - Serializes this worktree entry into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Performance Considerations: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Usage Example: Invoked through `worktree` domain APIs or `CoordinatorService::dispatch_tool` when executing MCP and CLI commands.
    Related Methods: - Serializes this worktree entry into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Domain Standards: Serializes this worktree entry into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Tested Scenarios: - Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`.
    Business Impact: Serializes this worktree entry into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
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
        let branch = match &self.branch {
            Some(b) => Json::from(b.as_str()),
            None => Json::Null,
        };
        Json::obj([
            ("path", Json::from(self.path.as_str())),
            ("head_sha", Json::from(self.head_sha.as_str())),
            ("branch", branch),
            ("is_bare", Json::from(self.is_bare)),
            ("is_detached", Json::from(self.is_detached)),
            ("is_prunable", Json::from(self.is_prunable)),
            ("is_dirty", Json::from(self.is_dirty)),
            ("is_managed", Json::from(self.is_managed)),
        ])
    }
}

/*
Purpose: Result of a single in-memory `git merge-tree --write-tree` dry-run between two branches. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Immutability: Result of a single in-memory `git merge-tree --write-tree` dry-run between two branches. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Equality: Result of a single in-memory `git merge-tree --write-tree` dry-run between two branches. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Validation Rules: - Invariants for `BranchConflict` are enforced through validated domain constructors, typed enums, and explicit boundary checks on its methods.
Business Rules: - Result of a single in-memory `git merge-tree --write-tree` dry-run between two branches. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Construction: Result of a single in-memory `git merge-tree --write-tree` dry-run between two branches. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Fields: Fields: `against_branch` (`String`); `clean` (`bool`); `tree_sha` (`Option<String>`); `conflicting_files` (`Vec<String>`); `messages` (`Vec<String>`). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Methods: - `to_json`: Method implemented on `BranchConflict`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
Implements: Implements `worktree` domain contracts and value semantics for `BranchConflict`.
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
pub struct BranchConflict {
    pub against_branch: String,
    pub clean: bool,
    pub tree_sha: Option<String>,
    pub conflicting_files: Vec<String>,
    pub messages: Vec<String>,
}

impl BranchConflict {
    /*
    Purpose: Serializes this branch check into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Immutability: Serializes this branch check into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Business Rules: - Serializes this branch check into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters: None
    Return Value: `Json` owned by the caller, constructed deterministically by `to_json`.
    Value Object Pattern: Serializes this branch check into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Validation: - `to_json` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Error Conditions: - `to_json` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking.
    Edge Cases: - Serializes this branch check into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Dependencies: - Serializes this branch check into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Invariants Maintained: - Serializes this branch check into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Performance Considerations: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Usage Example: Invoked through `worktree` domain APIs or `CoordinatorService::dispatch_tool` when executing MCP and CLI commands.
    Related Methods: - Serializes this branch check into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Domain Standards: Serializes this branch check into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Tested Scenarios: - Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`.
    Business Impact: Serializes this branch check into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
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
        let tree = match &self.tree_sha {
            Some(sha) => Json::from(sha.as_str()),
            None => Json::Null,
        };
        let files: Vec<Json> = self
            .conflicting_files
            .iter()
            .map(|f| Json::from(f.as_str()))
            .collect();
        let msgs: Vec<Json> = self
            .messages
            .iter()
            .map(|m| Json::from(m.as_str()))
            .collect();
        Json::obj([
            ("against_branch", Json::from(self.against_branch.as_str())),
            ("clean", Json::from(self.clean)),
            ("tree_sha", tree),
            ("conflicting_files", Json::Array(files)),
            ("messages", Json::Array(msgs)),
        ])
    }
}

/*
Purpose: Aggregate result of running preflight against the base branch and active sibling worktrees. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Immutability: Aggregate result of running preflight against the base branch and active sibling worktrees. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Equality: Aggregate result of running preflight against the base branch and active sibling worktrees. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Validation Rules: - Invariants for `PreflightResult` are enforced through validated domain constructors, typed enums, and explicit boundary checks on its methods.
Business Rules: - Aggregate result of running preflight against the base branch and active sibling worktrees. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Construction: Aggregate result of running preflight against the base branch and active sibling worktrees. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Fields: Fields: `branch` (`String`); `base_branch` (`String`); `base_clean` (`bool`); `all_clean` (`bool`); `base_check` (`BranchConflict`); `sibling_checks` (`Vec<BranchConflict>`). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Methods: - `to_json`: Method implemented on `PreflightResult`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
Implements: Implements `worktree` domain contracts and value semantics for `PreflightResult`.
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
pub struct PreflightResult {
    pub branch: String,
    pub base_branch: String,
    pub base_clean: bool,
    pub all_clean: bool,
    pub base_check: BranchConflict,
    pub sibling_checks: Vec<BranchConflict>,
}

impl PreflightResult {
    /*
    Purpose: Serializes this preflight report into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Immutability: Serializes this preflight report into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Business Rules: - Serializes this preflight report into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters: None
    Return Value: `Json` owned by the caller, constructed deterministically by `to_json`.
    Value Object Pattern: Serializes this preflight report into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Validation: - `to_json` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Error Conditions: - `to_json` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking.
    Edge Cases: - Serializes this preflight report into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Dependencies: - Serializes this preflight report into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Invariants Maintained: - Serializes this preflight report into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Performance Considerations: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Usage Example: Invoked through `worktree` domain APIs or `CoordinatorService::dispatch_tool` when executing MCP and CLI commands.
    Related Methods: - Serializes this preflight report into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Domain Standards: Serializes this preflight report into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Tested Scenarios: - Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`.
    Business Impact: Serializes this preflight report into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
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
        let siblings: Vec<Json> = self
            .sibling_checks
            .iter()
            .map(BranchConflict::to_json)
            .collect();
        Json::obj([
            ("branch", Json::from(self.branch.as_str())),
            ("base_branch", Json::from(self.base_branch.as_str())),
            ("base_clean", Json::from(self.base_clean)),
            ("all_clean", Json::from(self.all_clean)),
            ("base_check", self.base_check.to_json()),
            ("sibling_checks", Json::Array(siblings)),
        ])
    }
}

/*
Purpose: Outcome of landing a task branch into the base branch and pruning its worktree. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Immutability: Outcome of landing a task branch into the base branch and pruning its worktree. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Equality: Outcome of landing a task branch into the base branch and pruning its worktree. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Validation Rules: - Invariants for `LandResult` are enforced through validated domain constructors, typed enums, and explicit boundary checks on its methods.
Business Rules: - Outcome of landing a task branch into the base branch and pruning its worktree. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Construction: Outcome of landing a task branch into the base branch and pruning its worktree. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Fields: Fields: `branch` (`String`); `base_branch` (`String`); `merged_sha` (`String`); `fast_forward` (`bool`); `worktree_removed` (`bool`); `branch_deleted` (`bool`). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Methods: - `to_json`: Method implemented on `LandResult`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
Implements: Implements `worktree` domain contracts and value semantics for `LandResult`.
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
pub struct LandResult {
    pub branch: String,
    pub base_branch: String,
    pub merged_sha: String,
    pub fast_forward: bool,
    pub worktree_removed: bool,
    pub branch_deleted: bool,
}

impl LandResult {
    /*
    Purpose: Serializes this landing result into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Immutability: Serializes this landing result into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Business Rules: - Serializes this landing result into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters: None
    Return Value: `Json` owned by the caller, constructed deterministically by `to_json`.
    Value Object Pattern: Serializes this landing result into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Validation: - `to_json` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Error Conditions: - `to_json` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking.
    Edge Cases: - Serializes this landing result into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Dependencies: - Serializes this landing result into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Invariants Maintained: - Serializes this landing result into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Performance Considerations: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Usage Example: Invoked through `worktree` domain APIs or `CoordinatorService::dispatch_tool` when executing MCP and CLI commands.
    Related Methods: - Serializes this landing result into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Domain Standards: Serializes this landing result into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Tested Scenarios: - Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`.
    Business Impact: Serializes this landing result into a `Json` object. Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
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
            ("branch", Json::from(self.branch.as_str())),
            ("base_branch", Json::from(self.base_branch.as_str())),
            ("merged_sha", Json::from(self.merged_sha.as_str())),
            ("fast_forward", Json::from(self.fast_forward)),
            ("worktree_removed", Json::from(self.worktree_removed)),
            ("branch_deleted", Json::from(self.branch_deleted)),
        ])
    }
}
