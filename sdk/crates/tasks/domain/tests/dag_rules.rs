//! Unit tests for pure task DAG cycle detection, readiness checks, and evidence receipts.

use std::collections::BTreeMap;

use shared_api_domain::{ErrorCode, TaskId, TaskState};
use tasks_domain::{EvidenceReceipt, Task, is_ready, unmet_dependencies, validate_dependencies};

fn sample_task(id: &str, state: TaskState, deps: &[&str]) -> Task {
    Task {
        id: TaskId::parse(id)
            .ok()
            .unwrap_or_else(|| TaskId::generate(id, 1, 0)),
        title: format!("Task {id}"),
        description: String::new(),
        state,
        priority: 50,
        depends_on: deps.iter().filter_map(|d| TaskId::parse(d).ok()).collect(),
        target_paths: Vec::new(),
        owner: None,
        branch: None,
        worktree_path: None,
        receipt: None,
        handoff_notes: None,
        created_ms: 1,
        updated_ms: 1,
    }
}

#[test]
fn dag_rejects_self_missing_and_transitive_cycles() {
    let a = sample_task("cl-aaaa0001", TaskState::Open, &[]);
    let b = sample_task("cl-bbbb0002", TaskState::Open, &["cl-aaaa0001"]);
    let existing = vec![a.clone(), b.clone()];

    // Self-cycle
    let err = validate_dependencies(&a.id, std::slice::from_ref(&a.id), &existing);
    assert_eq!(err.err().map(|e| e.code), Some(ErrorCode::CycleDetected));

    // Missing prerequisite
    let missing = TaskId::parse("cl-99999999").ok();
    assert!(missing.is_some());
    if let Some(m) = missing {
        let err = validate_dependencies(&TaskId::generate("new", 2, 0), &[m], &existing);
        assert_eq!(err.err().map(|e| e.code), Some(ErrorCode::TaskNotFound));
    }

    // Transitive cycle: making A depend on B when B -> A
    let err = validate_dependencies(&a.id, std::slice::from_ref(&b.id), &existing);
    assert_eq!(err.err().map(|e| e.code), Some(ErrorCode::CycleDetected));

    // Valid edge: new task depending on B
    let c_id = TaskId::generate("valid-c", 3, 0);
    assert!(validate_dependencies(&c_id, std::slice::from_ref(&b.id), &existing).is_ok());
}

#[test]
fn readiness_unblocks_only_when_every_prerequisite_is_landed() {
    let mut a = sample_task("cl-aaaa0001", TaskState::Claimed, &[]);
    let b = sample_task("cl-bbbb0002", TaskState::Open, &["cl-aaaa0001"]);

    let mut map = BTreeMap::new();
    map.insert(a.id.as_str().to_owned(), a.clone());
    map.insert(b.id.as_str().to_owned(), b.clone());
    assert!(!is_ready(&b, &map));
    assert_eq!(unmet_dependencies(&b, &map).len(), 1);

    a.state = TaskState::Landed;
    map.insert(a.id.as_str().to_owned(), a);
    assert!(is_ready(&b, &map));
    assert!(unmet_dependencies(&b, &map).is_empty());
}

#[test]
fn evidence_receipt_validates_hex_sha_and_summary() {
    assert!(EvidenceReceipt::new("short", "cargo test", "ok", 1).is_err());
    assert!(EvidenceReceipt::new("zzzzzzz", "cargo test", "ok", 1).is_err());
    assert!(EvidenceReceipt::new("abcdef1", "", "", 1).is_err());
    let ok = EvidenceReceipt::new("ABCDEF1234", "cargo test", "42 passed", 99);
    assert!(ok.is_ok());
    if let Ok(r) = ok {
        assert_eq!(r.commit_sha, "abcdef1234");
    }
}
