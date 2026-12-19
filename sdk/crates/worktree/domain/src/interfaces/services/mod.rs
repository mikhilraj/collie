//! Worktree port service exports.

/*
Module Purpose: Implements `worktree_service` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Contract Philosophy: Implements `worktree_service` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Key Contracts: - `WorktreePort`: Infrastructure port for Git repository, worktree, and merge-tree operations.
Implementation Location: Implements `worktree_service` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Usage Patterns: Implements `worktree_service` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Design Principles: Implements `worktree_service` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree domain crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Related Modules:
- Organizes `worktree_service` declarations inside the worktree domain crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight) under one clean module boundary.
- Keeps `worktree_service` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod worktree_service;

pub use worktree_service::WorktreePort;
