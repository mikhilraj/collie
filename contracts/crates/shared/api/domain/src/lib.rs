//! Shared zero-dependency contracts crate for collie.

/*
Purpose: Implements `constants`.
*/
pub mod constants;
/*
Purpose: Implements `enums`.
*/
pub mod enums;
/*
Purpose: Implements `errors`.
*/
pub mod errors;
/*
Purpose: Implements `primitives`.
*/
pub mod primitives;
/*
Purpose: Implements `wire`.
*/
pub mod wire;

pub use constants::{identity, limits, mcp_tools};
pub use enums::{CoordinationMode, LeadAction, LeaseAction, LeaseMode, TaskState};
pub use errors::{CollieError, ErrorCode};
pub use primitives::{AgentId, TaskId};
pub use wire::{Json, JsonError};
