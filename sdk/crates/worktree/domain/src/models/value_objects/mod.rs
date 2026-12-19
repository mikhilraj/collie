//! Worktree value object exports.

/*
Module Purpose: Implements `worktree_info` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Value Object Pattern: Implements `worktree_info` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Contains:
- `branch_for_task`: Derives the canonical collie branch name for a task (`collie/<task-id>`).
- `WorktreeInfo`: Metadata for a Git worktree discovered via `git worktree list --porcelain`.
- `BranchConflict`: Result of a single in-memory `git merge-tree --write-tree` dry-run between two branches.
- `PreflightResult`: Aggregate result of running preflight against the base branch and active sibling worktrees.
- `LandResult`: Outcome of landing a task branch into the base branch and pruning its worktree.
Immutability Contract: Implements `worktree_info` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Equality Semantics: Implements `worktree_info` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Validation Strategy: Implements `worktree_info` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Usage Examples: Implements `worktree_info` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Domain Context: Implements `worktree_info` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Related Modules:
- Organizes `worktree_info` declarations inside the worktree domain crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight) under one clean module boundary.
- Keeps `worktree_info` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod worktree_info;

pub use worktree_info::{
    BranchConflict, LandResult, PreflightResult, WorktreeInfo, branch_for_task,
};
