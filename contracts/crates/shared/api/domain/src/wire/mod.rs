//! Zero-dependency JSON wire codec for MCP and CLI payloads.

/*
Purpose: Implements `json`.
*/
pub mod json;

pub use json::{Json, JsonError};
