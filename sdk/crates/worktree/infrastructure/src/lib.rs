//! Worktree infrastructure crate implementing Git CLI worktree and merge-tree operations.

/*
Purpose: Implements `adapters` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree infrastructure module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree infrastructure crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
Actors: - `adapters`: Submodule of the worktree infrastructure crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Message Types: - `adapters`: Submodule of the worktree infrastructure crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod adapters;

pub use adapters::GitCliWorktreeAdapter;
