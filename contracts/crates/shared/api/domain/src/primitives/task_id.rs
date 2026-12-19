//! Hash-addressed task identifier (`cl-<8 lowercase hex>`).

use std::fmt;

use crate::errors::CollieError;

/*
Purpose: Validated collision-resistant task identifier formatted as `cl-<8 hex>`.
*/
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TaskId(String);

impl TaskId {
    /*
    Purpose: Validates and wraps a task identifier string.
    Parameters:
    - `raw` - input of type `&str`
    Returns: `Result<TaskId, CollieError>`.
    Errors: Returns `Err` with a typed `CollieError` when input validation fails.
    */
    pub fn parse(raw: &str) -> Result<TaskId, CollieError> {
        let trimmed = raw.trim();
        let Some(suffix) = trimmed.strip_prefix("cl-") else {
            return Err(CollieError::invalid(format!(
                "task id '{trimmed}' must start with 'cl-'"
            )));
        };
        if !(4..=32).contains(&suffix.len())
            || !suffix
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return Err(CollieError::invalid(format!(
                "task id '{trimmed}' must contain 4..=32 lowercase alphanumeric or hyphen characters after 'cl-'"
            )));
        }
        Ok(TaskId(trimmed.to_owned()))
    }

    /*
    Purpose: Derives a deterministic 8-hex-character `TaskId` from a title, timestamp, and salt using FNV-1a 64-bit hashing.
    Parameters:
    - `title` - input of type `&str`
    - `created_ms` - input of type `u64`
    - `salt` - input of type `u64`
    Returns: `TaskId`.
    */
    pub fn generate(title: &str, created_ms: u64, salt: u64) -> TaskId {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        let prime: u64 = 0x0000_0100_0000_01b3;
        for byte in title.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(prime);
        }
        for byte in created_ms.to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(prime);
        }
        for byte in salt.to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(prime);
        }
        let short = (hash ^ (hash >> 32)) as u32;
        TaskId(format!("cl-{short:08x}"))
    }

    /*
    Purpose: Borrows the canonical string representation of this task id.
    Returns: `&str`.
    */
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TaskId {
    /*
    Purpose: Writes the canonical task identifier string.
    Parameters:
    - `f` - input of type `&mut fmt::Formatter<'_>`
    Returns: `fmt::Result`.
    */
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
