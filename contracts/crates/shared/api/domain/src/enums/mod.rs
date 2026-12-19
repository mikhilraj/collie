//! Shared closed-set enumerations for collie.

/*
Purpose: Implements `coordination_mode`.
*/
pub mod coordination_mode;
/*
Purpose: Implements `lead_action`.
*/
pub mod lead_action;
/*
Purpose: Implements `lease_action`.
*/
pub mod lease_action;
/*
Purpose: Implements `lease_mode`.
*/
pub mod lease_mode;
/*
Purpose: Implements `task_state`.
*/
pub mod task_state;

pub use coordination_mode::CoordinationMode;
pub use lead_action::LeadAction;
pub use lease_action::LeaseAction;
pub use lease_mode::LeaseMode;
pub use task_state::TaskState;
