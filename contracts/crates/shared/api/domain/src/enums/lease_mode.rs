//! Access mode for path and glob TTL leases.

/*
Purpose: Distinguishes exclusive write leases from shared read watches over paths and globs.
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LeaseMode {
    Exclusive,
    Shared,
}

impl LeaseMode {
    /*
    Purpose: Returns the wire string for this lease mode.
    Returns: `&'static str`.
    */
    pub fn as_str(self) -> &'static str {
        match self {
            LeaseMode::Exclusive => "exclusive",
            LeaseMode::Shared => "shared",
        }
    }

    /*
    Purpose: Parses a wire lease mode string.
    Parameters:
    - `value` - input of type `&str`
    Returns: `Option<LeaseMode>`.
    */
    pub fn parse(value: &str) -> Option<LeaseMode> {
        match value.trim().to_ascii_lowercase().as_str() {
            "exclusive" | "write" => Some(LeaseMode::Exclusive),
            "shared" | "read" | "watch" => Some(LeaseMode::Shared),
            _ => None,
        }
    }
}
