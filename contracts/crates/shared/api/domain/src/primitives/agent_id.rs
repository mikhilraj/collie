//! Validated coding-agent identifier used for leases, claims, and leadership.

use std::fmt;

use crate::constants::limits::MAX_AGENT_ID_BYTES;
use crate::errors::CollieError;

/*
Purpose: Non-empty, safe agent identifier (letters, digits, hyphens, underscores, dots).
*/
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AgentId(String);

impl AgentId {
    /*
    Purpose: Validates and wraps a raw agent identifier.
    Parameters:
    - `raw` - input of type `&str`
    Returns: `Result<AgentId, CollieError>`.
    Errors: Returns `Err` with a typed `CollieError` when input validation fails.
    */
    pub fn parse(raw: &str) -> Result<AgentId, CollieError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.len() > MAX_AGENT_ID_BYTES {
            return Err(CollieError::invalid(format!(
                "agent id must be 1..={MAX_AGENT_ID_BYTES} bytes"
            )));
        }
        if !trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        {
            return Err(CollieError::invalid(format!(
                "agent id '{trimmed}' contains invalid characters"
            )));
        }
        if trimmed.starts_with('-') || trimmed == "." || trimmed == ".." {
            return Err(CollieError::invalid(format!(
                "agent id '{trimmed}' is not allowed"
            )));
        }
        Ok(AgentId(trimmed.to_owned()))
    }

    /*
    Purpose: Borrows the canonical string slice of this agent id.
    Returns: `&str`.
    */
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for AgentId {
    /*
    Purpose: Writes the agent identifier string.
    Parameters:
    - `f` - input of type `&mut fmt::Formatter<'_>`
    Returns: `fmt::Result`.
    */
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
