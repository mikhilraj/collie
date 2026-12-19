//! Actions supported by the `collie_lead` tool and CLI command.

/*
Purpose: Enumerates leadership lifecycle actions handled by the coordinator.
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LeadAction {
    Claim,
    Renew,
    Transfer,
    Release,
    Status,
    SetMode,
}

impl LeadAction {
    /*
    Purpose: Returns the wire spelling of this leadership action.
    Returns: `&'static str`.
    */
    pub fn as_str(self) -> &'static str {
        match self {
            LeadAction::Claim => "claim",
            LeadAction::Renew => "renew",
            LeadAction::Transfer => "transfer",
            LeadAction::Release => "release",
            LeadAction::Status => "status",
            LeadAction::SetMode => "set_mode",
        }
    }

    /*
    Purpose: Parses a wire leadership action string.
    Parameters:
    - `value` - input of type `&str`
    Returns: `Option<LeadAction>`.
    */
    pub fn parse(value: &str) -> Option<LeadAction> {
        match value.trim().to_ascii_lowercase().as_str() {
            "claim" => Some(LeadAction::Claim),
            "renew" | "heartbeat" => Some(LeadAction::Renew),
            "transfer" => Some(LeadAction::Transfer),
            "release" => Some(LeadAction::Release),
            "status" | "inspect" => Some(LeadAction::Status),
            "set_mode" | "mode" => Some(LeadAction::SetMode),
            _ => None,
        }
    }
}
