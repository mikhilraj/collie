//! Coordinator error type and stable error-code registry.

use std::fmt;

/*
Purpose: Closed set of stable error codes returned by collie CLI and MCP tools.
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorCode {
    StaleLeadEpoch,
    LeadRequired,
    LeaseConflict,
    TaskNotFound,
    TaskBlocked,
    TaskAlreadyClaimed,
    CycleDetected,
    MergeConflict,
    WorktreeExists,
    WorktreeMissing,
    WorktreeDirty,
    ReceiptRequired,
    GitUnavailable,
    InvalidInput,
    McpToolUnknown,
    StorageError,
    Internal,
}

impl ErrorCode {
    pub const ALL: [ErrorCode; 17] = [
        ErrorCode::StaleLeadEpoch,
        ErrorCode::LeadRequired,
        ErrorCode::LeaseConflict,
        ErrorCode::TaskNotFound,
        ErrorCode::TaskBlocked,
        ErrorCode::TaskAlreadyClaimed,
        ErrorCode::CycleDetected,
        ErrorCode::MergeConflict,
        ErrorCode::WorktreeExists,
        ErrorCode::WorktreeMissing,
        ErrorCode::WorktreeDirty,
        ErrorCode::ReceiptRequired,
        ErrorCode::GitUnavailable,
        ErrorCode::InvalidInput,
        ErrorCode::McpToolUnknown,
        ErrorCode::StorageError,
        ErrorCode::Internal,
    ];

    /*
    Purpose: Returns the SCREAMING_SNAKE_CASE wire identifier for this error code.
    Returns: `&'static str`.
    */
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorCode::StaleLeadEpoch => "STALE_LEAD_EPOCH",
            ErrorCode::LeadRequired => "LEAD_REQUIRED",
            ErrorCode::LeaseConflict => "LEASE_CONFLICT",
            ErrorCode::TaskNotFound => "TASK_NOT_FOUND",
            ErrorCode::TaskBlocked => "TASK_BLOCKED",
            ErrorCode::TaskAlreadyClaimed => "TASK_ALREADY_CLAIMED",
            ErrorCode::CycleDetected => "CYCLE_DETECTED",
            ErrorCode::MergeConflict => "MERGE_CONFLICT",
            ErrorCode::WorktreeExists => "WORKTREE_EXISTS",
            ErrorCode::WorktreeMissing => "WORKTREE_MISSING",
            ErrorCode::WorktreeDirty => "WORKTREE_DIRTY",
            ErrorCode::ReceiptRequired => "RECEIPT_REQUIRED",
            ErrorCode::GitUnavailable => "GIT_UNAVAILABLE",
            ErrorCode::InvalidInput => "INVALID_INPUT",
            ErrorCode::McpToolUnknown => "MCP_TOOL_UNKNOWN",
            ErrorCode::StorageError => "STORAGE_ERROR",
            ErrorCode::Internal => "INTERNAL",
        }
    }

    /*
    Purpose: Parses a wire error code string into an `ErrorCode`.
    Parameters:
    - `value` - input of type `&str`
    Returns: `Option<ErrorCode>`.
    */
    pub fn parse(value: &str) -> Option<ErrorCode> {
        ErrorCode::ALL.into_iter().find(|c| c.as_str() == value)
    }
}

/*
Purpose: Structured failure carrying a stable `ErrorCode` and human-readable explanation.
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollieError {
    pub code: ErrorCode,
    pub message: String,
}

impl CollieError {
    /*
    Purpose: Builds a `CollieError` from a code and message.
    Parameters:
    - `code` - input of type `ErrorCode`
    - `message` - input of type `impl Into<String>`
    Returns: `CollieError`.
    */
    pub fn new(code: ErrorCode, message: impl Into<String>) -> CollieError {
        CollieError {
            code,
            message: message.into(),
        }
    }

    /*
    Purpose: Convenience constructor for `ErrorCode::InvalidInput`.
    Parameters:
    - `message` - input of type `impl Into<String>`
    Returns: `CollieError`.
    */
    pub fn invalid(message: impl Into<String>) -> CollieError {
        CollieError::new(ErrorCode::InvalidInput, message)
    }

    /*
    Purpose: Convenience constructor for `ErrorCode::StorageError`.
    Parameters:
    - `message` - input of type `impl Into<String>`
    Returns: `CollieError`.
    */
    pub fn storage(message: impl Into<String>) -> CollieError {
        CollieError::new(ErrorCode::StorageError, message)
    }

    /*
    Purpose: Convenience constructor for `ErrorCode::GitUnavailable`.
    Parameters:
    - `message` - input of type `impl Into<String>`
    Returns: `CollieError`.
    */
    pub fn git(message: impl Into<String>) -> CollieError {
        CollieError::new(ErrorCode::GitUnavailable, message)
    }
}

impl fmt::Display for CollieError {
    /*
    Purpose: Formats the error as `CODE: message`.
    Parameters:
    - `f` - input of type `&mut fmt::Formatter<'_>`
    Returns: `fmt::Result`.
    */
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code.as_str(), self.message)
    }
}

impl std::error::Error for CollieError {}
