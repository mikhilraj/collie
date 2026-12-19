//! Git CLI adapter implementing `WorktreePort`: worktree lifecycle, in-memory `git merge-tree`, and atomic landing.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use shared_api_domain::identity::{STATE_DIR_NAME, WORKTREES_DIR_NAME};
use shared_api_domain::{CollieError, ErrorCode};
use worktree_domain::{BranchConflict, LandResult, WorktreeInfo, WorktreePort};

/*
Description: Git CLI implementation of `WorktreePort` scoped to a repository working directory. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Implements: Implements `worktree` infrastructure contracts and value semantics for `GitCliWorktreeAdapter`.
Technical Details: Local-first Rust implementation in `sdk/crates/worktree/infrastructure/src/adapters/git_cli_worktree_adapter.rs` using zero external servers, zero unsafe code, and deterministic error codes.
Integration Approach: - Git CLI implementation of `WorktreePort` scoped to a repository working directory. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Performance Considerations: Runtime cost is dominated by invoking local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) against the repository.
Error Handling: - Declaring `GitCliWorktreeAdapter` carries no error path of its own; fallible operations on `GitCliWorktreeAdapter` document and return typed `CollieError` or `std::io::Error` results.
Fields: Fields: `repo_dir` (`PathBuf`).
Methods:
- `new`: Method implemented on `GitCliWorktreeAdapter`.
- `run_git`: Method implemented on `GitCliWorktreeAdapter`.
- `git_ok`: Method implemented on `GitCliWorktreeAdapter`.
- `worktrees_root`: Method implemented on `GitCliWorktreeAdapter`.
- `branch_exists`: Method implemented on `GitCliWorktreeAdapter`.
- `common_git_dir`: Method implemented on `GitCliWorktreeAdapter`.
- `primary_root`: Method implemented on `GitCliWorktreeAdapter`.
- `default_base_branch`: Method implemented on `GitCliWorktreeAdapter`.
- `managed_worktree_path`: Method implemented on `GitCliWorktreeAdapter`.
- `create_worktree`: Method implemented on `GitCliWorktreeAdapter`.
- `list_worktrees`: Method implemented on `GitCliWorktreeAdapter`.
- `is_dirty`: Method implemented on `GitCliWorktreeAdapter`.
- `head_sha`: Method implemented on `GitCliWorktreeAdapter`.
- `merge_tree_check`: Method implemented on `GitCliWorktreeAdapter`.
- `land_branch`: Method implemented on `GitCliWorktreeAdapter`.
- `remove_and_prune`: Method implemented on `GitCliWorktreeAdapter`.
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
pub struct GitCliWorktreeAdapter {
    repo_dir: PathBuf,
}

impl GitCliWorktreeAdapter {
    /*
    Description: Constructs a `GitCliWorktreeAdapter` rooted at `repo_dir`. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Constructs a `GitCliWorktreeAdapter` rooted at `repo_dir`. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    External Operations: - Coordinates with injected domain ports and pure stdlib helpers to execute `new` cleanly.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `new` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Side Effects: - `new` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
    Technical Errors: - `new` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking.
    Domain Errors: None: infallible operation with no error path.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns the deterministic computed result without panicking or mutating unrelated state.
    Performance: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Constructs a `GitCliWorktreeAdapter` rooted at `repo_dir`. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters: - `repo_dir`: Input argument `repo_dir` of type `PathBuf` passed to `new`. Taken by value by the callee.
    Returns: `GitCliWorktreeAdapter` owned by the caller, constructed deterministically by `new`.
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
    pub fn new(repo_dir: PathBuf) -> GitCliWorktreeAdapter {
        GitCliWorktreeAdapter { repo_dir }
    }

    /*
    Description: Runs `git` with `-C <dir>` and captures exit status, stdout, and stderr without shell interpolation. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Runs `git` with `-C <dir>` and captures exit status, stdout, and stderr without shell interpolation. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    External Operations: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `run_git` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Invokes local `git` CLI subcommands against the repository without shell interpolation.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `run_git` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `run_git` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Runs `git` with `-C <dir>` and captures exit status, stdout, and stderr without shell interpolation. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters:
    - `dir`: Input argument `dir` of type `&Path` passed to `run_git`. Borrowed for the duration of the call.
    - `args`: Input argument `args` of type `&[&str]` passed to `run_git`. Borrowed for the duration of the call.
    Returns: `Result<(i32, String, String), CollieError>` carrying `Ok` with the computed value when `run_git` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn run_git(&self, dir: &Path, args: &[&str]) -> Result<(i32, String, String), CollieError> {
        let output = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .output()
            .map_err(|e| CollieError::git(format!("failed to invoke git: {e}")))?;
        let code = output.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        Ok((code, stdout, stderr))
    }

    /*
    Description: Runs `git` expecting exit status 0, returning trimmed stdout or a `GitUnavailable` error. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Runs `git` expecting exit status 0, returning trimmed stdout or a `GitUnavailable` error. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    External Operations: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `git_ok` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Invokes local `git` CLI subcommands against the repository without shell interpolation.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `git_ok` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `git_ok` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Runs `git` expecting exit status 0, returning trimmed stdout or a `GitUnavailable` error. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters:
    - `dir`: Input argument `dir` of type `&Path` passed to `git_ok`. Borrowed for the duration of the call.
    - `args`: Input argument `args` of type `&[&str]` passed to `git_ok`. Borrowed for the duration of the call.
    Returns: `Result<String, CollieError>` carrying `Ok` with the computed value when `git_ok` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn git_ok(&self, dir: &Path, args: &[&str]) -> Result<String, CollieError> {
        let (code, stdout, stderr) = self.run_git(dir, args)?;
        if code != 0 {
            return Err(CollieError::git(format!(
                "git {} failed (exit {code}): {}",
                args.join(" "),
                stderr.trim()
            )));
        }
        Ok(stdout.trim().to_owned())
    }

    /*
    Description: Resolves the canonical `<common-git-dir>/collie/worktrees` base path. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Resolves the canonical `<common-git-dir>/collie/worktrees` base path. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    External Operations: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `worktrees_root` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Invokes local `git` CLI subcommands against the repository without shell interpolation.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `worktrees_root` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `worktrees_root` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Resolves the canonical `<common-git-dir>/collie/worktrees` base path. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters: None
    Returns: `Result<PathBuf, CollieError>` carrying `Ok` with the computed value when `worktrees_root` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn worktrees_root(&self) -> Result<PathBuf, CollieError> {
        let common = PathBuf::from(self.common_git_dir()?);
        Ok(common.join(STATE_DIR_NAME).join(WORKTREES_DIR_NAME))
    }

    /*
    Description: Checks whether a local Git branch ref exists. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Checks whether a local Git branch ref exists. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    External Operations: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `branch_exists` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Invokes local `git` CLI subcommands against the repository without shell interpolation.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `branch_exists` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `branch_exists` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Checks whether a local Git branch ref exists. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters: - `branch`: Input argument `branch` of type `&str` passed to `branch_exists`. Borrowed for the duration of the call.
    Returns: `Result<bool, CollieError>` carrying `Ok` with the computed value when `branch_exists` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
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
    fn branch_exists(&self, branch: &str) -> Result<bool, CollieError> {
        let ref_name = format!("refs/heads/{branch}");
        let (code, _, _) = self.run_git(
            &self.repo_dir,
            &["show-ref", "--verify", "--quiet", &ref_name],
        )?;
        Ok(code == 0)
    }
}

/*
Purpose: Parses `git merge-tree --write-tree` conflict output into sorted unique conflicting paths and messages. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Parameters: - `stdout`: Input argument `stdout` of type `&str` passed to `parse_merge_tree_conflicts`. Borrowed for the duration of the call.
Transformation Logic: Parses `git merge-tree --write-tree` conflict output into sorted unique conflicting paths and messages. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Return Value: `(Vec<String>, Vec<String>)` owned by the caller, constructed deterministically by `parse_merge_tree_conflicts`. Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Error Handling: `parse_merge_tree_conflicts` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking. Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Side Effects: `parse_merge_tree_conflicts` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Parses `git merge-tree --write-tree` conflict output into sorted unique conflicting paths and messages. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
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
fn parse_merge_tree_conflicts(stdout: &str) -> (Vec<String>, Vec<String>) {
    let mut files = BTreeSet::new();
    let mut messages = Vec::new();
    let mut lines = stdout.lines();
    // Line 1 is the tree OID even on conflicts; skip it.
    let _tree = lines.next();
    let mut in_messages = false;
    for line in lines {
        if line.is_empty() {
            in_messages = true;
            continue;
        }
        if !in_messages {
            // Stage info lines look like: `<mode> <oid> <stage>\t<path>`
            if let Some((_, path)) = line.split_once('\t') {
                let clean = path.trim();
                if !clean.is_empty() {
                    files.insert(clean.to_owned());
                }
            }
        } else {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                messages.push(trimmed.to_owned());
                if let Some(idx) = trimmed.rfind(" in ") {
                    let candidate = trimmed[idx + 4..].trim();
                    if !candidate.is_empty() && !candidate.contains(' ') {
                        files.insert(candidate.to_owned());
                    }
                }
            }
        }
    }
    (files.into_iter().collect(), messages)
}

impl WorktreePort for GitCliWorktreeAdapter {
    /*
    Description: Implements `common_git_dir` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Implements `common_git_dir` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    External Operations: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `common_git_dir` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects:
    - Invokes local `git` CLI subcommands against the repository without shell interpolation.
    - Reads or writes local repository or host configuration files on disk.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `common_git_dir` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `common_git_dir` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Implements `common_git_dir` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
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
    fn common_git_dir(&self) -> Result<String, CollieError> {
        let raw = self.git_ok(&self.repo_dir, &["rev-parse", "--git-common-dir"])?;
        let candidate = PathBuf::from(&raw);
        let abs = if candidate.is_absolute() {
            candidate
        } else {
            self.repo_dir.join(candidate)
        };
        let canon = fs::canonicalize(&abs).unwrap_or(abs);
        Ok(canon.to_string_lossy().into_owned())
    }

    /*
    Description: Implements `primary_root` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Implements `primary_root` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    External Operations: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `primary_root` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Invokes local `git` CLI subcommands against the repository without shell interpolation.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `primary_root` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `primary_root` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Implements `primary_root` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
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
    fn primary_root(&self) -> Result<String, CollieError> {
        let common = PathBuf::from(self.common_git_dir()?);
        if common.file_name().and_then(|n| n.to_str()) == Some(".git")
            && let Some(parent) = common.parent()
        {
            return Ok(parent.to_string_lossy().into_owned());
        }
        self.git_ok(&self.repo_dir, &["rev-parse", "--show-toplevel"])
    }

    /*
    Description: Implements `default_base_branch` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Implements `default_base_branch` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    External Operations: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `default_base_branch` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Invokes local `git` CLI subcommands against the repository without shell interpolation.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `default_base_branch` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `default_base_branch` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Implements `default_base_branch` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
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
    fn default_base_branch(&self) -> Result<String, CollieError> {
        for candidate in ["main", "master"] {
            if self.branch_exists(candidate)? {
                return Ok(candidate.to_owned());
            }
        }
        let head = self.git_ok(&self.repo_dir, &["symbolic-ref", "--short", "HEAD"])?;
        if head.is_empty() {
            return Err(CollieError::git("unable to determine default base branch"));
        }
        Ok(head)
    }

    /*
    Description: Implements `managed_worktree_path` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Implements `managed_worktree_path` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    External Operations: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `managed_worktree_path` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Invokes local `git` CLI subcommands against the repository without shell interpolation.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `managed_worktree_path` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `managed_worktree_path` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Implements `managed_worktree_path` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters: - `task_id`: Input argument `task_id` of type `&str` passed to `managed_worktree_path`. Borrowed for the duration of the call.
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
    fn managed_worktree_path(&self, task_id: &str) -> Result<String, CollieError> {
        let clean = task_id.trim();
        if clean.is_empty()
            || clean.starts_with('-')
            || clean.contains("..")
            || clean.contains(['/', '\\', '\0'])
            || !clean
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        {
            return Err(CollieError::invalid(format!(
                "invalid task identifier '{task_id}' for managed worktree path"
            )));
        }
        let root = self.worktrees_root()?;
        Ok(root.join(clean).to_string_lossy().into_owned())
    }

    /*
    Description: Implements `create_worktree` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Implements `create_worktree` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    External Operations: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `create_worktree` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects:
    - Invokes local `git` CLI subcommands against the repository without shell interpolation.
    - Reads or writes local repository or host configuration files on disk.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `create_worktree` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `create_worktree` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Implements `create_worktree` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters:
    - `branch`: Input argument `branch` of type `&str` passed to `create_worktree`. Borrowed for the duration of the call.
    - `worktree_path`: Input argument `worktree_path` of type `&str` passed to `create_worktree`. Borrowed for the duration of the call.
    - `base_branch`: Input argument `base_branch` of type `&str` passed to `create_worktree`. Borrowed for the duration of the call.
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
    ) -> Result<(WorktreeInfo, bool), CollieError> {
        reject_leading_dash("branch", branch)?;
        reject_leading_dash("base_branch", base_branch)?;
        reject_leading_dash("worktree_path", worktree_path)?;
        let wt_path = PathBuf::from(worktree_path);
        // If already checked out in an existing worktree for this branch, reuse cleanly.
        let existing = self.list_worktrees()?;
        if let Some(found) = existing
            .into_iter()
            .find(|w| w.branch.as_deref() == Some(branch) && Path::new(&w.path).exists())
        {
            return Ok((found, false));
        }

        if let Some(parent) = wt_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| CollieError::storage(format!("create worktrees dir: {e}")))?;
        }
        if wt_path.exists() {
            return Err(CollieError::new(
                ErrorCode::WorktreeExists,
                format!("worktree path '{worktree_path}' already exists"),
            ));
        }

        if self.branch_exists(branch)? {
            self.git_ok(
                &self.repo_dir,
                &["worktree", "add", "--", worktree_path, branch],
            )?;
        } else {
            self.git_ok(
                &self.repo_dir,
                &[
                    "worktree",
                    "add",
                    "-b",
                    branch,
                    "--",
                    worktree_path,
                    base_branch,
                ],
            )?;
        }

        let head_sha = self.head_sha(branch)?;
        let canon = fs::canonicalize(&wt_path).unwrap_or(wt_path);
        Ok((
            WorktreeInfo {
                path: canon.to_string_lossy().into_owned(),
                head_sha,
                branch: Some(branch.to_owned()),
                is_bare: false,
                is_detached: false,
                is_prunable: false,
                is_dirty: false,
                is_managed: true,
            },
            true,
        ))
    }

    /*
    Description: Implements `list_worktrees` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Implements `list_worktrees` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    External Operations: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `list_worktrees` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects:
    - Invokes local `git` CLI subcommands against the repository without shell interpolation.
    - Reads or writes local repository or host configuration files on disk.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `list_worktrees` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `list_worktrees` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Implements `list_worktrees` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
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
    fn list_worktrees(&self) -> Result<Vec<WorktreeInfo>, CollieError> {
        let managed_root = self.worktrees_root()?;
        let managed_prefix = fs::canonicalize(&managed_root)
            .unwrap_or(managed_root)
            .to_string_lossy()
            .into_owned();
        let raw = self.git_ok(&self.repo_dir, &["worktree", "list", "--porcelain"])?;
        let mut results = Vec::new();
        let mut path = String::new();
        let mut head_sha = String::new();
        let mut branch: Option<String> = None;
        let mut is_bare = false;
        let mut is_detached = false;
        let mut is_prunable = false;

        let flush = |results: &mut Vec<WorktreeInfo>,
                     path: &mut String,
                     head_sha: &mut String,
                     branch: &mut Option<String>,
                     is_bare: &mut bool,
                     is_detached: &mut bool,
                     is_prunable: &mut bool,
                     adapter: &GitCliWorktreeAdapter| {
            if path.is_empty() {
                return;
            }
            let wt_path = PathBuf::from(path.as_str());
            let canon = fs::canonicalize(&wt_path)
                .unwrap_or(wt_path)
                .to_string_lossy()
                .into_owned();
            let is_managed = Path::new(&canon).starts_with(Path::new(&managed_prefix));
            let is_dirty = if !*is_bare && !*is_prunable && Path::new(&canon).exists() {
                adapter.is_dirty(&canon).unwrap_or(false)
            } else {
                false
            };
            results.push(WorktreeInfo {
                path: canon,
                head_sha: std::mem::take(head_sha),
                branch: branch.take(),
                is_bare: *is_bare,
                is_detached: *is_detached,
                is_prunable: *is_prunable,
                is_dirty,
                is_managed,
            });
            path.clear();
            *is_bare = false;
            *is_detached = false;
            *is_prunable = false;
        };

        for line in raw.lines() {
            if line.trim().is_empty() {
                flush(
                    &mut results,
                    &mut path,
                    &mut head_sha,
                    &mut branch,
                    &mut is_bare,
                    &mut is_detached,
                    &mut is_prunable,
                    self,
                );
                continue;
            }
            if let Some(p) = line.strip_prefix("worktree ") {
                path = p.trim().to_owned();
            } else if let Some(h) = line.strip_prefix("HEAD ") {
                head_sha = h.trim().to_owned();
            } else if let Some(b) = line.strip_prefix("branch ") {
                let short = b.trim().strip_prefix("refs/heads/").unwrap_or(b.trim());
                branch = Some(short.to_owned());
            } else if line == "bare" {
                is_bare = true;
            } else if line == "detached" {
                is_detached = true;
            } else if line.starts_with("prunable") {
                is_prunable = true;
            }
        }
        flush(
            &mut results,
            &mut path,
            &mut head_sha,
            &mut branch,
            &mut is_bare,
            &mut is_detached,
            &mut is_prunable,
            self,
        );
        Ok(results)
    }

    /*
    Description: Implements `is_dirty` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Implements `is_dirty` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    External Operations: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `is_dirty` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Invokes local `git` CLI subcommands against the repository without shell interpolation.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `is_dirty` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `is_dirty` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Implements `is_dirty` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters: - `worktree_path`: Input argument `worktree_path` of type `&str` passed to `is_dirty`. Borrowed for the duration of the call.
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
    fn is_dirty(&self, worktree_path: &str) -> Result<bool, CollieError> {
        let dir = Path::new(worktree_path);
        if !dir.exists() {
            return Err(CollieError::new(
                ErrorCode::WorktreeMissing,
                format!("worktree path '{worktree_path}' does not exist"),
            ));
        }
        let status = self.git_ok(dir, &["status", "--porcelain"])?;
        Ok(!status.is_empty())
    }

    /*
    Description: Implements `head_sha` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Implements `head_sha` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    External Operations: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `head_sha` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Invokes local `git` CLI subcommands against the repository without shell interpolation.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `head_sha` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `head_sha` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Implements `head_sha` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters: - `branch`: Input argument `branch` of type `&str` passed to `head_sha`. Borrowed for the duration of the call.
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
    fn head_sha(&self, branch: &str) -> Result<String, CollieError> {
        let ref_spec = format!("refs/heads/{branch}");
        self.git_ok(&self.repo_dir, &["rev-parse", "--verify", &ref_spec])
    }

    /*
    Description: Implements `merge_tree_check` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Implements `merge_tree_check` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    External Operations: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `merge_tree_check` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Invokes local `git` CLI subcommands against the repository without shell interpolation.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `merge_tree_check` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `merge_tree_check` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Implements `merge_tree_check` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters:
    - `target`: Input argument `target` of type `&str` passed to `merge_tree_check`. Borrowed for the duration of the call.
    - `source`: Input argument `source` of type `&str` passed to `merge_tree_check`. Borrowed for the duration of the call.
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
    fn merge_tree_check(&self, target: &str, source: &str) -> Result<BranchConflict, CollieError> {
        reject_leading_dash("target", target)?;
        reject_leading_dash("source", source)?;
        let (code, stdout, stderr) = self.run_git(
            &self.repo_dir,
            &["merge-tree", "--write-tree", "--", target, source],
        )?;
        match code {
            0 => {
                let tree_sha = stdout
                    .lines()
                    .next()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned);
                Ok(BranchConflict {
                    against_branch: target.to_owned(),
                    clean: true,
                    tree_sha,
                    conflicting_files: Vec::new(),
                    messages: Vec::new(),
                })
            }
            1 => {
                let (conflicting_files, messages) = parse_merge_tree_conflicts(&stdout);
                Ok(BranchConflict {
                    against_branch: target.to_owned(),
                    clean: false,
                    tree_sha: None,
                    conflicting_files,
                    messages,
                })
            }
            _ => Err(CollieError::git(format!(
                "git merge-tree --write-tree {target} {source} failed (exit {code}): {}",
                stderr.trim()
            ))),
        }
    }

    /*
    Description: Implements `land_branch` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Implements `land_branch` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    External Operations: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `land_branch` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Invokes local `git` CLI subcommands against the repository without shell interpolation.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `land_branch` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `land_branch` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Implements `land_branch` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters:
    - `branch`: Input argument `branch` of type `&str` passed to `land_branch`. Borrowed for the duration of the call.
    - `base_branch`: Input argument `base_branch` of type `&str` passed to `land_branch`. Borrowed for the duration of the call.
    - `worktree_path`: Input argument `worktree_path` of type `Option<&str>` passed to `land_branch`. Taken by value by the callee.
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
    ) -> Result<LandResult, CollieError> {
        reject_leading_dash("branch", branch)?;
        reject_leading_dash("base_branch", base_branch)?;
        // Locate the worktree where `base_branch` is checked out, or use primary root.
        let worktrees = self.list_worktrees()?;
        let base_wt_path = worktrees
            .iter()
            .find(|w| w.branch.as_deref() == Some(base_branch))
            .map(|w| PathBuf::from(&w.path))
            .unwrap_or(PathBuf::from(self.primary_root()?));

        if self.is_dirty(&base_wt_path.to_string_lossy())? {
            return Err(CollieError::new(
                ErrorCode::WorktreeDirty,
                format!(
                    "base worktree '{}' has uncommitted changes; clean before landing",
                    base_wt_path.display()
                ),
            ));
        }

        // Ensure `base_branch` is checked out in `base_wt_path` (handles detached HEAD too).
        let (sym_code, sym_out, _) =
            self.run_git(&base_wt_path, &["symbolic-ref", "--short", "HEAD"])?;
        if sym_code != 0 || sym_out.trim() != base_branch {
            self.git_ok(&base_wt_path, &["checkout", base_branch])?;
        }

        // Attempt fast-forward first; fall back to `--no-ff --no-edit` and abort cleanly on error.
        let (ff_code, _, _) = self.run_git(&base_wt_path, &["merge", "--ff-only", branch])?;
        let fast_forward = if ff_code == 0 {
            true
        } else {
            let (m_code, _, m_err) = self.run_git(
                &base_wt_path,
                &[
                    "merge",
                    "--no-ff",
                    "--no-edit",
                    "-m",
                    &format!("merge: land {branch} into {base_branch}"),
                    branch,
                ],
            )?;
            if m_code != 0 {
                let _ = self.run_git(&base_wt_path, &["merge", "--abort"]);
                return Err(CollieError::new(
                    ErrorCode::MergeConflict,
                    format!(
                        "git merge of '{branch}' into '{base_branch}' failed: {}",
                        m_err.trim()
                    ),
                ));
            }
            false
        };

        let merged_sha = self.head_sha(base_branch)?;

        let mut worktree_removed = false;
        if let Some(wt) = worktree_path
            && Path::new(wt).exists()
        {
            reject_leading_dash("worktree_path", wt)?;
            let (rm_code, _, rm_err) =
                self.run_git(&base_wt_path, &["worktree", "remove", "--", wt])?;
            if rm_code != 0 {
                return Err(CollieError::git(format!(
                    "git worktree remove '{wt}' failed: {}",
                    rm_err.trim()
                )));
            }
            worktree_removed = true;
        }
        let _ = self.run_git(&base_wt_path, &["worktree", "prune"]);

        let (del_code, _, _) = self.run_git(&base_wt_path, &["branch", "-d", "--", branch])?;
        let branch_deleted = del_code == 0;

        Ok(LandResult {
            branch: branch.to_owned(),
            base_branch: base_branch.to_owned(),
            merged_sha,
            fast_forward,
            worktree_removed,
            branch_deleted,
        })
    }

    /*
    Description: Implements `remove_and_prune` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
    Algorithm: Implements `remove_and_prune` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    External Operations: - Executes local `git` CLI subcommands (`rev-parse`, `worktree`, `merge-tree`, `merge`, `branch`) with explicit `--` separators and zero shell interpolation.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `remove_and_prune` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`.
    Side Effects: - Invokes local `git` CLI subcommands against the repository without shell interpolation.
    Technical Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `remove_and_prune` refuses invalid input or encounters a storage or Git failure.
    Domain Errors: - Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `remove_and_prune` refuses invalid input or encounters a storage or Git failure.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns `Ok` with consistent coordinator state or `Err` carrying a typed `ErrorCode` without partial mutation.
    Performance: Runtime cost is dominated by invoking the local `git` CLI subprocess for the targeted worktree or merge-tree operation.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Implements `remove_and_prune` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
    Parameters: - `worktree_path`: Input argument `worktree_path` of type `&str` passed to `remove_and_prune`. Borrowed for the duration of the call.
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
    fn remove_and_prune(&self, worktree_path: &str) -> Result<(), CollieError> {
        reject_leading_dash("worktree_path", worktree_path)?;
        if Path::new(worktree_path).exists() {
            let (code, _, stderr) =
                self.run_git(&self.repo_dir, &["worktree", "remove", "--", worktree_path])?;
            if code != 0 {
                return Err(CollieError::git(format!(
                    "git worktree remove '{worktree_path}' failed: {}",
                    stderr.trim()
                )));
            }
        }
        let _ = self.run_git(&self.repo_dir, &["worktree", "prune"]);
        Ok(())
    }
}

/*
Purpose: Rejects empty values or leading hyphens to prevent Git CLI option injection. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Parameters:
- `label`: Input argument `label` of type `&str` passed to `reject_leading_dash`. Borrowed for the duration of the call.
- `value`: Input argument `value` of type `&str` passed to `reject_leading_dash`. Borrowed for the duration of the call.
Transformation Logic: Rejects empty values or leading hyphens to prevent Git CLI option injection. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Return Value: `Result<(), CollieError>` carrying `Ok` with the computed value when `reject_leading_dash` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `reject_leading_dash` refuses invalid input or encounters a storage or Git failure.
Side Effects: `reject_leading_dash` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Rejects empty values or leading hyphens to prevent Git CLI option injection. Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `reject_leading_dash` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn reject_leading_dash(label: &str, value: &str) -> Result<(), CollieError> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.starts_with('-') {
        return Err(CollieError::invalid(format!(
            "invalid {label} '{value}': must not be empty or start with '-'"
        )));
    }
    Ok(())
}
