//! Actions supported by the `collie_lease` tool and CLI command.

/*
Purpose: Enumerates TTL lease lifecycle actions handled by the coordinator.
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LeaseAction {
    Acquire,
    Renew,
    Release,
    Inspect,
}

impl LeaseAction {
    /*
    Purpose: Returns the wire spelling of this lease action.
    Returns: `&'static str`.
    */
    pub fn as_str(self) -> &'static str {
        match self {
            LeaseAction::Acquire => "acquire",
            LeaseAction::Renew => "renew",
            LeaseAction::Release => "release",
            LeaseAction::Inspect => "inspect",
        }
    }

    /*
    Purpose: Parses a wire lease action string.
    Parameters:
    - `value` - input of type `&str`
    Returns: `Option<LeaseAction>`.
    */
    pub fn parse(value: &str) -> Option<LeaseAction> {
        match value.trim().to_ascii_lowercase().as_str() {
            "acquire" | "claim" => Some(LeaseAction::Acquire),
            "renew" | "heartbeat" => Some(LeaseAction::Renew),
            "release" => Some(LeaseAction::Release),
            "inspect" | "list" | "status" => Some(LeaseAction::Inspect),
            _ => None,
        }
    }
}
