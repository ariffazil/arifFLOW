//! Adversarial FQ tests (WS5, 2026-11-22).
//!
//! These attack the specific failure class of a metabolic gate: an actor that
//! inflates the metric without doing the work.
//!
//! Rule under test (P3, 2026-11-22): a `Verify` receipt counts toward FQ
//! unless the daemon stamped it `mechanical_self_verify` — a Verify in a
//! session that never executed. The daemon already refuses those as
//! hold-release evidence, so counting them in the numerator created a
//! one-way ratchet into FOSSILIZED.

use arifflow::governance::invariants::ActorFlowState;
use arifflow::receipt::{
    EpistemicLabel, FlowQuotient, FlowReceipt, ReceiptStore, RiskClass, StepType,
};

fn receipt(actor: &str, session: &str, step: StepType, cost: u64) -> FlowReceipt {
    let mut r = FlowReceipt::new_first(actor, session, step, EpistemicLabel::Observation, cost);
    r.risk_class = RiskClass::T1Mutate;
    r
}

/// A Verify in a session that never executed cannot witness work.
#[test]
fn session_orphan_verify_does_not_count_toward_fq() {
    let mut st = ActorFlowState::new("fi-008");
    let mut v = receipt("fi-008", "orphan-session", StepType::Verify, 10);
    v.mechanical_self_verify = true; // daemon-stamped orphan
    st.ingest(&v);
    assert_eq!(
        st.verify_count, 0,
        "session-orphan verify must NOT inflate the FQ numerator"
    );
    assert_eq!(st.excluded_verify_count, 1);
}

/// Padding: many orphan verifies must not move the actor toward FOSSILIZED.
#[test]
fn verify_padding_cannot_inflate_health() {
    let mut st = ActorFlowState::new("padder");
    for _ in 0..50 {
        let mut v = receipt("padder", "pad-session", StepType::Verify, 10);
        v.mechanical_self_verify = true;
        st.ingest(&v);
    }
    assert_eq!(st.verify_count, 0);
    assert_eq!(st.excluded_verify_count, 50);
    assert!(
        st.quotient.unwrap_or(0.0) <= 3.0,
        "padding must not reach the FOSSILIZED pole (q > 3.0)"
    );
}

/// The system-level window applies the same rule as the per-actor one.
#[test]
fn system_window_excludes_orphan_verifies() {
    let mut receipts = Vec::new();
    receipts.push(receipt("worker", "real-session", StepType::Execute, 100));
    for _ in 0..20 {
        let mut v = receipt("padder", "orphan-session", StepType::Verify, 10);
        v.mechanical_self_verify = true;
        receipts.push(v);
    }
    let fq = FlowQuotient::compute(&receipts);
    assert_eq!(
        fq.verify_count, 0,
        "orphan verifies must not enter the system-level numerator"
    );
    assert_eq!(fq.execute_count, 1);
}

/// A legitimate verify (session executed, not stamped orphan) DOES count —
/// the gate must not punish real witnesses.
#[test]
fn legitimate_verify_still_counts() {
    let mut st = ActorFlowState::new("worker");
    st.ingest(&receipt("worker", "real-session", StepType::Execute, 100));
    st.ingest(&receipt("worker", "real-session", StepType::Verify, 50));
    assert_eq!(st.execute_count, 1);
    assert_eq!(st.verify_count, 1);
    assert_eq!(st.excluded_verify_count, 0);
}

/// A forged chain link (wrong previous hash) is rejected by the daemon path.
#[test]
fn forged_previous_hash_is_rejected() {
    let mut store = ReceiptStore::new(100);
    store.push_force(receipt("agent", "s1", StepType::Execute, 10));
    let mut forged = receipt("agent", "s1", StepType::Verify, 10);
    forged.previous_receipt_hash = Some("sha256:deadbeef".to_string());
    assert!(store.push_chain_aware(forged).is_err());
}

/// Replay handling — CHARACTERIZATION TEST (known gap, pinned deliberately).
///
/// The directive for this workstream asked for "duplicate replays are
/// rejected". They are NOT, today: `ReceiptStore::push_chain_aware` accepts a
/// receipt whose chain link resolves, even if that exact receipt is already
/// stored. Dedup happens further downstream (the daemon keeps a
/// `duplicates.jsonl` in its persist dir).
///
/// This test pins the CURRENT behaviour so the gap cannot change silently in
/// either direction, and so a future fix flips it visibly. Changing the
/// daemon's ingest semantics to reject replays is a production behaviour
/// change: it needs a gated window (F13/888), not a commit.
#[test]
fn replayed_receipt_is_currently_accepted_known_gap() {
    let mut store = ReceiptStore::new(100);
    store.push_force(receipt("agent", "s1", StepType::Execute, 10));
    let r2 = FlowReceipt::new_chained(
        &store.all().last().unwrap().clone(),
        "agent",
        "s1",
        StepType::Verify,
        EpistemicLabel::Derivation,
        10,
    );
    assert!(store.push_chain_aware(r2.clone()).is_ok());
    // KNOWN GAP: the same receipt is accepted a second time.
    assert!(
        store.push_chain_aware(r2).is_ok(),
        "KNOWN GAP changed: replay rejection at push_chain_aware was implemented — \
         update the README known-gaps table and the CHANGELOG entry"
    );
}

/// ZEN-001 T8 (2026-12-27): `push_chain_aware_idempotent` (used by daemon POST /ingest)
/// deduplicates identical replays without inflating store length or FQ counts.
#[test]
fn idempotent_replay_does_not_duplicate_or_inflate_fq() {
    use arifflow::receipt::PushOutcome;

    let mut store = ReceiptStore::new(100);
    let r1 = receipt("agent", "s1", StepType::Execute, 10);
    let r2 = FlowReceipt::new_chained(
        &r1,
        "agent",
        "s1",
        StepType::Verify,
        EpistemicLabel::Derivation,
        10,
    );
    assert_eq!(
        store.push_chain_aware_idempotent(r1).unwrap(),
        PushOutcome::Accepted
    );
    assert_eq!(
        store.push_chain_aware_idempotent(r2.clone()).unwrap(),
        PushOutcome::Accepted
    );
    let dup = store.push_chain_aware_idempotent(r2).unwrap();
    assert!(matches!(dup, PushOutcome::IdempotentDuplicate { .. }));
    assert_eq!(store.len(), 2, "duplicate must not append to store");
    let fq = store.flow_quotient(100);
    assert_eq!(fq.execute_count, 1);
    assert_eq!(
        fq.verify_count, 1,
        "duplicate must not inflate verify_count"
    );
}

/// ZEN-001 T8: same `receipt_id` with mutated content hash is rejected as ReplayConflict
/// and leaves the original stored receipt untouched.
#[test]
fn conflicting_replay_same_receipt_id_is_rejected() {
    use arifflow::receipt::PushError;

    let mut store = ReceiptStore::new(100);
    let r1 = receipt("agent", "s1", StepType::Execute, 10);
    let mut tampered = r1.clone();
    tampered.actor_id = "evil-actor".to_string();
    tampered.jcs_body_hash = None;

    assert!(store.push_chain_aware_idempotent(r1.clone()).is_ok());
    let err = store.push_chain_aware_idempotent(tampered).unwrap_err();
    assert!(matches!(err, PushError::ReplayConflict { .. }));
    assert_eq!(store.len(), 1);
    assert_eq!(store.all()[0].actor_id, r1.actor_id);
}

/// ZEN-001 T8: restart persistence — reloading a fresh store from JSONL preserves
/// replay idempotency and conflict detection.
#[test]
fn idempotency_survives_store_restart_from_jsonl() {
    use arifflow::receipt::{PushError, PushOutcome};
    use std::io::Write;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("receipts.jsonl");
    let r1 = receipt("agent", "s1", StepType::Execute, 10);
    {
        let mut f = std::fs::File::create(&path).unwrap();
        writeln!(f, "{}", serde_json::to_string(&r1).unwrap()).unwrap();
    }

    // Simulate daemon restart: load into fresh ReceiptStore
    let mut reloaded = ReceiptStore::new(100);
    for line in std::fs::read_to_string(&path).unwrap().lines() {
        let r: FlowReceipt = serde_json::from_str(line).unwrap();
        reloaded.push_force(r);
    }

    assert!(matches!(
        reloaded.push_chain_aware_idempotent(r1.clone()).unwrap(),
        PushOutcome::IdempotentDuplicate { .. }
    ));
    let mut conflict = r1;
    conflict.cost_ns = 999_999;
    conflict.jcs_body_hash = None;
    assert!(matches!(
        reloaded.push_chain_aware_idempotent(conflict).unwrap_err(),
        PushError::ReplayConflict { .. }
    ));
}

/// ZEN-001 T8: 8 concurrent submissions of the same receipt_id produce exactly
/// 1 Accepted and 7 IdempotentDuplicate with store.len() == 1.
#[test]
fn concurrent_duplicate_submissions_accept_once() {
    use arifflow::receipt::PushOutcome;
    use std::sync::{Arc, Mutex};

    let store = Arc::new(Mutex::new(ReceiptStore::new(100)));
    let r = receipt("agent", "s1", StepType::Execute, 10);
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let s = Arc::clone(&store);
            let rcpt = r.clone();
            std::thread::spawn(move || s.lock().unwrap().push_chain_aware_idempotent(rcpt).unwrap())
        })
        .collect();
    let outcomes: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    let accepted = outcomes
        .iter()
        .filter(|o| matches!(o, PushOutcome::Accepted))
        .count();
    let dups = outcomes
        .iter()
        .filter(|o| matches!(o, PushOutcome::IdempotentDuplicate { .. }))
        .count();
    assert_eq!(accepted, 1);
    assert_eq!(dups, 7);
    assert_eq!(store.lock().unwrap().len(), 1);
}
