//! Shared validated domain primitives.

/*
Purpose: Implements `agent_id`.
*/
pub mod agent_id;
/*
Purpose: Implements `task_id`.
*/
pub mod task_id;

pub use agent_id::AgentId;
pub use task_id::TaskId;
