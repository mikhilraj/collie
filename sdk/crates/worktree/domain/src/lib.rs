//! Pure Git worktree domain crate for collie.

/*
Module Title: Worktree Domain Interfaces
Module Description: Implements `interfaces` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Groups the `interfaces` declarations inside the worktree domain crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Domain Responsibility:
- Organizes `interfaces` declarations inside the worktree domain crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight) under one clean module boundary.
- Keeps `interfaces` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Key Constants: - `interfaces`: Submodule of the worktree domain crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Cross-Cutting Usage:
- Organizes `interfaces` declarations inside the worktree domain crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight) under one clean module boundary.
- Keeps `interfaces` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Business Rules:
- Organizes `interfaces` declarations inside the worktree domain crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight) under one clean module boundary.
- Keeps `interfaces` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Usage Guidelines: Implements `interfaces` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Architecture Layer: Domain layer
Bounded Context: Worktree context
Team: Coordinator maintainers
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod interfaces;
/*
Module Title: Worktree Domain Models
Module Description: Implements `models` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Groups the `models` declarations inside the worktree domain crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Domain Responsibility:
- Organizes `models` declarations inside the worktree domain crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight) under one clean module boundary.
- Keeps `models` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Key Constants: - `models`: Submodule of the worktree domain crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Cross-Cutting Usage:
- Organizes `models` declarations inside the worktree domain crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight) under one clean module boundary.
- Keeps `models` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Business Rules:
- Organizes `models` declarations inside the worktree domain crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight) under one clean module boundary.
- Keeps `models` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Usage Guidelines: Implements `models` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree domain module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Architecture Layer: Domain layer
Bounded Context: Worktree context
Team: Coordinator maintainers
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod models;

pub use interfaces::services::WorktreePort;
pub use models::value_objects::{
    BranchConflict, LandResult, PreflightResult, WorktreeInfo, branch_for_task,
};
