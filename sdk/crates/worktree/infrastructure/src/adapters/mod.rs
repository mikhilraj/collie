//! Git CLI worktree adapter exports.

/*
Purpose: Implements `git_cli_worktree_adapter` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
External Service: Implements `git_cli_worktree_adapter` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Implements:
- `GitCliWorktreeAdapter`: Git CLI implementation of `WorktreePort` scoped to a repository working directory.
- `parse_merge_tree_conflicts`: Parses `git merge-tree --write-tree` conflict output into sorted unique conflicting paths and messages.
- `reject_leading_dash`: Rejects empty values or leading hyphens to prevent Git CLI option injection.
Integration Approach: Implements `git_cli_worktree_adapter` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Contents:
- `GitCliWorktreeAdapter`: Git CLI implementation of `WorktreePort` scoped to a repository working directory.
- `parse_merge_tree_conflicts`: Parses `git merge-tree --write-tree` conflict output into sorted unique conflicting paths and messages.
- `reject_leading_dash`: Rejects empty values or leading hyphens to prevent Git CLI option injection.
Performance Considerations:
- `GitCliWorktreeAdapter`: Git CLI implementation of `WorktreePort` scoped to a repository working directory.
- `parse_merge_tree_conflicts`: Parses `git merge-tree --write-tree` conflict output into sorted unique conflicting paths and messages.
- `reject_leading_dash`: Rejects empty values or leading hyphens to prevent Git CLI option injection.
Error Handling: The `git_cli_worktree_adapter` module declaration itself carries no error path; fallible operations defined inside it return typed `CollieError` or `std::io::Error` values.
Serialization Strategy: Implements `git_cli_worktree_adapter` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Authentication & Security: Implements `git_cli_worktree_adapter` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Dependencies:
- Organizes `git_cli_worktree_adapter` declarations inside the worktree infrastructure crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight) under one clean module boundary.
- Keeps `git_cli_worktree_adapter` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Related Modules:
- Organizes `git_cli_worktree_adapter` declarations inside the worktree infrastructure crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight) under one clean module boundary.
- Keeps `git_cli_worktree_adapter` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod git_cli_worktree_adapter;

pub use git_cli_worktree_adapter::GitCliWorktreeAdapter;
