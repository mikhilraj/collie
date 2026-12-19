//! Unit tests for path normalization, glob overlap matching, and lease mode conflicts.

use leases_domain::{glob_matches, modes_conflict, normalize_pattern, patterns_overlap};
use shared_api_domain::LeaseMode;

#[test]
fn normalize_rejects_traversal_absolute_and_git_paths() {
    assert_eq!(
        normalize_pattern("./src//router/lib.rs").ok().as_deref(),
        Some("src/router/lib.rs")
    );
    assert_eq!(
        normalize_pattern(r"sdk\crates\router\**").ok().as_deref(),
        Some("sdk/crates/router/**")
    );

    for bad in [
        "",
        "   ",
        "/etc/passwd",
        "../outside.rs",
        "src/../../escape.rs",
        ".git/config",
        ".git",
        ".GIT/config",
        "sub/.git/HEAD",
        "C:/Windows/System32",
        "src/bad\0file.rs",
        "src/bad\nfile.rs",
    ] {
        assert!(
            normalize_pattern(bad).is_err(),
            "expected rejection for {bad:?}"
        );
    }
}

#[test]
fn glob_overlap_detects_exact_prefix_wildcard_and_disjoint_scopes() {
    assert!(glob_matches(
        "sdk/crates/router/**",
        "sdk/crates/router/src/lib.rs"
    ));
    assert!(glob_matches(
        "sdk/crates/router",
        "sdk/crates/router/src/lib.rs"
    ));
    assert!(!glob_matches(
        "sdk/crates/router",
        "sdk/crates/router_extra/lib.rs"
    ));

    assert!(patterns_overlap(
        "sdk/crates/router/**",
        "sdk/crates/*/src/lib.rs"
    ));
    assert!(patterns_overlap(
        "sdk/crates/router/src/lib.rs",
        "sdk/crates/router/**"
    ));
    assert!(patterns_overlap(
        "sdk/crates/router",
        "sdk/crates/router/src/*.rs"
    ));
    assert!(patterns_overlap("Cargo.toml", "Cargo.toml"));
    assert!(patterns_overlap("src/?.rs", "src/a.rs"));
    assert!(patterns_overlap("src/caf?.rs", "src/café.rs"));
    assert!(!patterns_overlap("src/caf?.rs", "src/caféx.rs"));

    assert!(!patterns_overlap(
        "sdk/crates/router/**",
        "sdk/crates/mailbox/**"
    ));
    assert!(!patterns_overlap("Cargo.toml", "README.md"));
    assert!(!patterns_overlap("src/a.rs", "src/b.rs"));
}

#[test]
fn exclusive_and_shared_conflict_matrix_matches_rules() {
    assert!(modes_conflict(LeaseMode::Exclusive, LeaseMode::Exclusive));
    assert!(modes_conflict(LeaseMode::Exclusive, LeaseMode::Shared));
    assert!(modes_conflict(LeaseMode::Shared, LeaseMode::Exclusive));
    assert!(!modes_conflict(LeaseMode::Shared, LeaseMode::Shared));
}
