//! Pack coordination mode: lease-backed lead mode or serialized peer mode.

/*
Purpose: Selects whether landing and reassignment require an active fenced lead or run in leaderless peer mode.
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CoordinationMode {
    Lead,
    Peer,
}

impl CoordinationMode {
    /*
    Purpose: Returns the wire name of this coordination mode.
    Returns: `&'static str`.
    */
    pub fn as_str(self) -> &'static str {
        match self {
            CoordinationMode::Lead => "lead",
            CoordinationMode::Peer => "peer",
        }
    }

    /*
    Purpose: Parses a wire coordination mode name.
    Parameters:
    - `value` - input of type `&str`
    Returns: `Option<CoordinationMode>`.
    */
    pub fn parse(value: &str) -> Option<CoordinationMode> {
        match value.trim().to_ascii_lowercase().as_str() {
            "lead" => Some(CoordinationMode::Lead),
            "peer" => Some(CoordinationMode::Peer),
            _ => None,
        }
    }
}
