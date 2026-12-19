//! Pure path normalization, glob matching, and glob-to-glob overlap detection.

use shared_api_domain::{CollieError, LeaseMode};

/*
Purpose: Normalizes a repository-relative path or glob pattern and rejects traversal or `.git` targets. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Business Rules Applied: - Normalizes a repository-relative path or glob pattern and rejects traversal or `.git` targets. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Validation Steps: `normalize_pattern` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Parameters: - `raw`: Input argument `raw` of type `&str` passed to `normalize_pattern`. Borrowed for the duration of the call.
Returns: `Result<String, CollieError>` carrying `Ok` with the computed value when `normalize_pattern` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `normalize_pattern` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn normalize_pattern(raw: &str) -> Result<String, CollieError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(CollieError::invalid("lease path or glob cannot be empty"));
    }
    if trimmed.bytes().any(|b| b == 0 || b == b'\n' || b == b'\r') {
        return Err(CollieError::invalid(
            "lease path contains forbidden control characters",
        ));
    }
    let replaced = trimmed.replace('\\', "/");
    if replaced.starts_with('/')
        || (replaced.len() >= 2
            && replaced.as_bytes()[0].is_ascii_alphabetic()
            && replaced.as_bytes()[1] == b':')
    {
        return Err(CollieError::invalid(format!(
            "lease path '{trimmed}' must be repository-relative, not absolute"
        )));
    }
    let mut parts: Vec<&str> = Vec::new();
    for seg in replaced.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            return Err(CollieError::invalid(format!(
                "lease path '{trimmed}' cannot contain '..' traversal segments"
            )));
        }
        parts.push(seg);
    }
    if parts.is_empty() {
        return Err(CollieError::invalid(format!(
            "lease path '{trimmed}' resolves to empty path"
        )));
    }
    if parts.iter().any(|p| p.eq_ignore_ascii_case(".git")) {
        return Err(CollieError::invalid(
            "lease path cannot target internal '.git' metadata",
        ));
    }
    Ok(parts.join("/"))
}

/*
Purpose: Reports whether two single path segments (supporting `*` and `?`) can match a common segment. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Business Rules Applied: - Reports whether two single path segments (supporting `*` and `?`) can match a common segment. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Validation Steps: `segments_overlap` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Parameters:
- `a`: Input argument `a` of type `&str` passed to `segments_overlap`. Borrowed for the duration of the call.
- `b`: Input argument `b` of type `&str` passed to `segments_overlap`. Borrowed for the duration of the call.
Returns: `bool` owned by the caller, constructed deterministically by `segments_overlap`. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn segments_overlap(a: &str, b: &str) -> bool {
    let ac: Vec<char> = a.chars().collect();
    let bc: Vec<char> = b.chars().collect();
    let (m, n) = (ac.len(), bc.len());
    let mut dp = vec![vec![false; n + 1]; m + 1];
    dp[m][n] = true;
    for i in (0..=m).rev() {
        for j in (0..=n).rev() {
            if i == m && j == n {
                continue;
            }
            let mut ok = false;
            if i < m && ac[i] == '*' {
                ok |= dp[i + 1][j];
                if j < n {
                    ok |= dp[i][j + 1];
                }
            }
            if j < n && bc[j] == '*' {
                ok |= dp[i][j + 1];
                if i < m {
                    ok |= dp[i + 1][j];
                }
            }
            if i < m && j < n {
                let ca = ac[i];
                let cb = bc[j];
                if ca != '*' && cb != '*' && (ca == cb || ca == '?' || cb == '?') {
                    ok |= dp[i + 1][j + 1];
                }
            }
            dp[i][j] = ok;
        }
    }
    dp[0][0]
}

/*
Purpose: Reports whether a normalized pattern matches a concrete normalized path (including directory prefix). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Business Rules Applied: - Reports whether a normalized pattern matches a concrete normalized path (including directory prefix). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Validation Steps: `glob_matches` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Parameters:
- `pattern`: Input argument `pattern` of type `&str` passed to `glob_matches`. Borrowed for the duration of the call.
- `candidate`: Input argument `candidate` of type `&str` passed to `glob_matches`. Borrowed for the duration of the call.
Returns: `bool` owned by the caller, constructed deterministically by `glob_matches`. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn glob_matches(pattern: &str, candidate: &str) -> bool {
    let psegs: Vec<&str> = pattern.split('/').collect();
    let csegs: Vec<&str> = candidate.split('/').collect();
    let (m, n) = (psegs.len(), csegs.len());
    let mut dp = vec![vec![false; n + 1]; m + 1];
    dp[m][n] = true;
    for i in (0..=m).rev() {
        for j in (0..=n).rev() {
            if i == m && j == n {
                continue;
            }
            let mut ok = false;
            if i < m && psegs[i] == "**" {
                ok |= dp[i + 1][j];
                if j < n {
                    ok |= dp[i][j + 1];
                }
            } else if i < m && j < n && segments_overlap(psegs[i], csegs[j]) {
                ok |= dp[i + 1][j + 1];
            }
            dp[i][j] = ok;
        }
    }
    if dp[0][0] {
        return true;
    }
    // Directory-prefix lease (e.g. `src/router` covers `src/router/mod.rs`).
    if !pattern.contains(['*', '?']) && candidate.starts_with(pattern) {
        return candidate.as_bytes().get(pattern.len()) == Some(&b'/');
    }
    false
}

/*
Purpose: Reports whether two normalized paths or globs can match a common file or subtree. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Business Rules Applied: - Reports whether two normalized paths or globs can match a common file or subtree. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Validation Steps: `patterns_overlap` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Parameters:
- `a`: Input argument `a` of type `&str` passed to `patterns_overlap`. Borrowed for the duration of the call.
- `b`: Input argument `b` of type `&str` passed to `patterns_overlap`. Borrowed for the duration of the call.
Returns: `bool` owned by the caller, constructed deterministically by `patterns_overlap`. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn patterns_overlap(a: &str, b: &str) -> bool {
    if a == b || glob_matches(a, b) || glob_matches(b, a) {
        return true;
    }
    // Treat plain directory prefixes as covering their subtree (`dir` <-> `dir/**`).
    let a_segs: Vec<&str> = a.split('/').collect();
    let b_segs: Vec<&str> = b.split('/').collect();
    if seg_lists_overlap(&a_segs, &b_segs) {
        return true;
    }
    if !a.contains(['*', '?']) {
        let mut a_sub = a_segs.clone();
        a_sub.push("**");
        if seg_lists_overlap(&a_sub, &b_segs) {
            return true;
        }
    }
    if !b.contains(['*', '?']) {
        let mut b_sub = b_segs;
        b_sub.push("**");
        if seg_lists_overlap(&a_segs, &b_sub) {
            return true;
        }
    }
    false
}

/*
Purpose: Dynamic-programming intersection check over two segment lists with `**` wildcards. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Business Rules Applied: - Dynamic-programming intersection check over two segment lists with `**` wildcards. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Validation Steps: `seg_lists_overlap` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Parameters:
- `a`: Input argument `a` of type `&[&str]` passed to `seg_lists_overlap`. Borrowed for the duration of the call.
- `b`: Input argument `b` of type `&[&str]` passed to `seg_lists_overlap`. Borrowed for the duration of the call.
Returns: `bool` owned by the caller, constructed deterministically by `seg_lists_overlap`. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn seg_lists_overlap(a: &[&str], b: &[&str]) -> bool {
    let (m, n) = (a.len(), b.len());
    let mut dp = vec![vec![false; n + 1]; m + 1];
    dp[m][n] = true;
    for i in (0..=m).rev() {
        for j in (0..=n).rev() {
            if i == m && j == n {
                continue;
            }
            let mut ok = false;
            if i < m && a[i] == "**" {
                ok |= dp[i + 1][j];
                if j < n {
                    ok |= dp[i][j + 1];
                }
            }
            if j < n && b[j] == "**" {
                ok |= dp[i][j + 1];
                if i < m {
                    ok |= dp[i + 1][j];
                }
            }
            if i < m && j < n && a[i] != "**" && b[j] != "**" && segments_overlap(a[i], b[j]) {
                ok |= dp[i + 1][j + 1];
            }
            dp[i][j] = ok;
        }
    }
    dp[0][0]
}

/*
Purpose: Reports whether two lease modes conflict when held by different agents over overlapping paths. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Business Rules Applied: - Reports whether two lease modes conflict when held by different agents over overlapping paths. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Validation Steps: `modes_conflict` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Parameters:
- `requested`: Input argument `requested` of type `LeaseMode` passed to `modes_conflict`. Taken by value by the callee.
- `existing`: Input argument `existing` of type `LeaseMode` passed to `modes_conflict`. Taken by value by the callee.
Returns: `bool` owned by the caller, constructed deterministically by `modes_conflict`. Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn modes_conflict(requested: LeaseMode, existing: LeaseMode) -> bool {
    matches!(requested, LeaseMode::Exclusive) || matches!(existing, LeaseMode::Exclusive)
}
