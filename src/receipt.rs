// arifFlow — Governed Parallel Execution Engine
// Flow Receipt v1 — Unit atom of governed flow
// DITEMPA BUKAN DIBERI

//! # Flow Receipt v1
//!
//! The unit atom of governed flow. Every hop, every execute, every verify,
//! every cool — recorded in an immutable, chained, Merkle-anchored receipt.
//!
//! ## Flow Quotient (FQ)
//!
//! Measures whether an agent is **in flow** or trapped in self-monitoring.
//!
//! Canonical formula (v2.1/v2.2 — `qg.v0.3.1-vector`), COUNT-based:
//!
//! ```text
//! FQ = verify_count / execute_count        (higher = healthier)
//! ```
//!
//! | Quotient (verify:execute) | Verdict | Meaning |
//! |--------------------------|---------|---------|
//! | > 3.0     | Fossilized | Verification far exceeds execution — contact, no motion. HOLD. |
//! | 1.0 - 3.0 | Optimal    | Verification leads execution. |
//! | 0.5 - 1.0 | Flowing    | Healthy metabolism. |
//! | 0.1 - 0.5 | Stuck      | Verification lagging execution. |
//! | < 0.1     | Burning    | Execution far outruns verification. |
//!
//! COUNTED AS EXECUTE: `StepType::Execute | Merge`, excluding `RiskClass::T0Observe`.
//! COUNTED AS VERIFY (P3, 2026-11-22): `StepType::Verify`, EXCLUDING
//! session-orphan self-verifies (`mechanical_self_verify`) — a Verify in a
//! session that never executed. The daemon already refuses those as
//! hold-release evidence, so counting them in the numerator created a one-way
//! ratchet into FOSSILIZED. Read-only (`T0Observe`) verifications DO count:
//! reading the evidence and confirming it is verification.
//!
//! The older cost-based ratio (`sum(Execute.cost_ns) / sum(Verify.cost_ns +
//! preceding_verify_cost_ns)`) is DEPRECATED and no longer describes the
//! implementation. `preceding_verify_cost_ns` is retained for chain
//! compatibility but is not populated by current emitters.
//!

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use std::fmt;
use uuid::Uuid;

use crate::merkle::MerkleRoot;

// ── Step Type ────────────────────────────────────────────────────────────

/// The kind of atomic step this receipt records.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum StepType {
    /// Actual work — computation, forge, deploy
    Execute,
    /// Verification, audit, floor check
    Verify,
    /// Cooling queue action — hold, clamp, bypass
    Cool,
    /// VAULT999 seal — irreversible commit
    Seal,
    /// Parallel barrier — wait for N lanes
    Barrier,
    /// Merge step — combine N lane outputs
    Merge,
    /// Routing — dispatch to another organ
    Route,
    /// Abort — session or step terminated prematurely
    Abort,
}

impl StepType {
    /// Returns true if this step type is counted as execution in FQ computation.
    pub fn is_execution(&self) -> bool {
        matches!(self, StepType::Execute | StepType::Seal | StepType::Merge)
    }

    /// Returns true if this step type is WORK for FQ computation.
    /// A Seal is a durable outcome record, not work performed. Counting it as
    /// execution inflates the denominator and depresses FQ (ruling 2026-10-19).
    pub fn is_work_execution(&self) -> bool {
        matches!(self, StepType::Execute | StepType::Merge)
    }

    /// Returns true if this step type is counted as verification in FQ computation.
    pub fn is_verification(&self) -> bool {
        matches!(self, StepType::Verify)
    }

    /// Returns true if this step type is a barrier/heartbeat step.
    pub fn is_barrier(&self) -> bool {
        matches!(self, StepType::Barrier)
    }

    /// Returns true if this step type is an abort.
    pub fn is_abort(&self) -> bool {
        matches!(self, StepType::Abort)
    }
}

impl fmt::Display for StepType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StepType::Execute => write!(f, "Execute"),
            StepType::Verify => write!(f, "Verify"),
            StepType::Cool => write!(f, "Cool"),
            StepType::Seal => write!(f, "Seal"),
            StepType::Barrier => write!(f, "Barrier"),
            StepType::Merge => write!(f, "Merge"),
            StepType::Route => write!(f, "Route"),
            StepType::Abort => write!(f, "Abort"),
        }
    }
}

// ── Epistemic Label ──────────────────────────────────────────────────────

/// Truth status of this step's output per F2/F7.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum EpistemicLabel {
    /// OBS — Direct sensed reality
    Observation,
    /// DER — Logical deduction from evidence
    Derivation,
    /// INT — Inference under uncertainty
    Interpretation,
    /// SPEC — Plan or intended action
    Specification,
    /// SEAL — Irreversible commitment
    Seal,
    /// UNK — Cannot witness; honest null (SAH 2026-10-05, additive)
    Unknown,
}

impl fmt::Display for EpistemicLabel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EpistemicLabel::Observation => write!(f, "OBS"),
            EpistemicLabel::Derivation => write!(f, "DER"),
            EpistemicLabel::Interpretation => write!(f, "INT"),
            EpistemicLabel::Specification => write!(f, "SPEC"),
            EpistemicLabel::Seal => write!(f, "SEAL"),
            EpistemicLabel::Unknown => write!(f, "UNK"),
        }
    }
}

// ── Explanation Class (CM-1, 2026-09-19) ─────────────────────────────────
//
// claim_kernel explanatory-class transmission.
//
// F2 (Checkpoint, Never Judge) + F3 (Observe, Never Interpret): arifFlow does
// NOT classify a claim. It receives the class the SENDER declared and applies
// exactly one mechanical rule — an execution-class receipt (Execute | Seal |
// Merge) whose justification class is not action-eligible (NARRATIVE,
// UNCLASSIFIED) is REFUSED at the receipt-validation point and reported as a
// flow-plane violation under the named code
// `F3_EXPLANATION_CLASS_INELIGIBLE`.
//
// This is a TRANSMISSION rule, not a truth rule. A NARRATIVE claim may be
// true, valuable and worth reading and still carry zero explanatory power: it
// may be published, it may never transit as the SOLE justification for a
// mutation. Classification authority belongs to the claim_kernel
// (`/root/AAA/lib/claim_kernel`, invoked by the organ that authored the
// claim); arifFlow only transmits the verdict — it never authors one.
//
// Additive + backward compatible (schema marker `explanation_schema`):
//   - BOTH fields absent            → legacy v1 receipt. Observed as
//     `LegacyUntagged`, accepted. Stored history is never retro-invalidated.
//   - `explanation_schema` present, class absent → a NEW receipt that opted
//     into the gate with an undeclared class → treated as UNCLASSIFIED →
//     REFUSED (fail-closed).
//   - Both fields are omitted from serialization when `None`, so legacy
//     chains stay byte-stable (`hash()` = SHA3-256 of canonical JSON).

/// Schema marker that opts a receipt into the explanatory-class gate.
/// Value mirrors the claim_kernel schema id.
pub const EXPLANATION_SCHEMA_V1: &str = "claim_kernel/v1";

/// Named flow-plane violation code emitted when arifFlow refuses to transmit
/// an execution-class receipt whose justification class is not action-eligible.
pub const FLOW_CODE_EXPLANATION_CLASS_INELIGIBLE: &str = "F3_EXPLANATION_CLASS_INELIGIBLE";

/// Flow-plane invariant pair the refusal is reported under.
pub const FLOW_INVARIANT_EXPLANATION_CLASS: &str = "F2+F3";

/// Explanatory class of a claim's justification — transmitted, never authored
/// here. Mirrors the claim_kernel class set exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExplanationClass {
    /// A number with a source. Not an explanation, but action-eligible.
    Measured,
    /// A testable cause with a stated pathway.
    Mechanism,
    /// Recurs across cases; cause contested.
    Pattern,
    /// No mechanism, no measure, not falsifiable. Publishable, never the sole
    /// justification for a mutation.
    Narrative,
    /// Undeclared — fails closed.
    Unclassified,
}

impl ExplanationClass {
    /// All classes, in claim_kernel order.
    pub const ALL: [ExplanationClass; 5] = [
        Self::Measured,
        Self::Mechanism,
        Self::Pattern,
        Self::Narrative,
        Self::Unclassified,
    ];

    /// Classes that may justify a mutation (claim_kernel ACTION_ELIGIBLE_CLASSES).
    pub const ACTION_ELIGIBLE: [ExplanationClass; 3] =
        [Self::Measured, Self::Mechanism, Self::Pattern];

    /// Canonical uppercase code used on the wire and in receipts.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Measured => "MEASURED",
            Self::Mechanism => "MECHANISM",
            Self::Pattern => "PATTERN",
            Self::Narrative => "NARRATIVE",
            Self::Unclassified => "UNCLASSIFIED",
        }
    }

    /// True when this class may be the sole justification for a mutation.
    pub fn is_action_eligible(&self) -> bool {
        matches!(self, Self::Measured | Self::Mechanism | Self::Pattern)
    }

    /// Parse a class from a wire string. Case-insensitive; unknown → None
    /// (callers fail closed rather than guessing a class).
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "MEASURED" => Some(Self::Measured),
            "MECHANISM" => Some(Self::Mechanism),
            "PATTERN" => Some(Self::Pattern),
            "NARRATIVE" => Some(Self::Narrative),
            "UNCLASSIFIED" => Some(Self::Unclassified),
            _ => None,
        }
    }
}

impl fmt::Display for ExplanationClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.code())
    }
}

impl Serialize for ExplanationClass {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}

impl<'de> Deserialize<'de> for ExplanationClass {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        ExplanationClass::parse(&raw).ok_or_else(|| {
            serde::de::Error::custom(format!(
                "unknown explanation_class '{}' — expected one of MEASURED|MECHANISM|PATTERN|NARRATIVE|UNCLASSIFIED",
                raw
            ))
        })
    }
}

/// What the explanatory-class gate decided for one receipt (or one declared
/// intent, pre-execute).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExplanationGateOutcome {
    /// Step is not execution-class — the gate does not apply.
    NotApplicable,
    /// No class, no schema marker: legacy v1 receipt. Accepted as observed.
    LegacyUntagged,
    /// Declared class is action-eligible (MEASURED | MECHANISM | PATTERN).
    Eligible,
    /// Ineligible class on an execution-class step — transmission REFUSED.
    Refused,
}

impl ExplanationGateOutcome {
    /// Machine-readable mirror of the outcome (stable on the wire).
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotApplicable => "NOT_APPLICABLE",
            Self::LegacyUntagged => "LEGACY_UNTAGGED",
            Self::Eligible => "ELIGIBLE",
            Self::Refused => "REFUSED",
        }
    }
}

/// The gate's decision — a report, not a verdict. arifFlow states what it
/// accepted or refused to transmit; it never states whether the claim is true.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExplanationGate {
    /// What the gate decided.
    pub outcome: ExplanationGateOutcome,
    /// Machine-readable outcome mirror.
    pub outcome_code: String,
    /// Effective class: declared, or UNCLASSIFIED for an opted-in receipt that
    /// omitted the class. `None` only for legacy untagged receipts.
    pub explanation_class: Option<ExplanationClass>,
    /// Schema marker as received, if any.
    pub schema: Option<String>,
    /// Named flow-plane violation code — `Some` only when `Refused`.
    pub code: Option<String>,
    /// Flow-plane invariants the refusal is reported under — `Some` iff Refused.
    pub invariant: Option<String>,
    /// Human-readable observation.
    pub reason: String,
}

impl ExplanationGate {
    /// True when arifFlow refused to transmit this receipt.
    pub fn is_refused(&self) -> bool {
        self.outcome == ExplanationGateOutcome::Refused
    }

    /// True when the receipt was accepted (eligible, legacy, or not applicable).
    pub fn is_accepted(&self) -> bool {
        !self.is_refused()
    }
}

/// Pure gate decision — shared by the receipt-validation point (`/ingest`,
/// `ReceiptStore::push_chain_aware`) and the pre-execute checkpoint (`/check`).
///
/// arifFlow performs no inference here: `class` and `schema` are what the
/// sender transmitted.
pub fn explanation_gate_decision(
    step_type: &StepType,
    class: Option<ExplanationClass>,
    schema: Option<&str>,
) -> ExplanationGate {
    let base = |outcome: ExplanationGateOutcome,
                effective: Option<ExplanationClass>,
                reason: String| ExplanationGate {
        outcome,
        outcome_code: outcome.code().to_string(),
        explanation_class: effective,
        schema: schema.map(|s| s.to_string()),
        code: None,
        invariant: None,
        reason,
    };

    if !step_type.is_execution() {
        return base(
            ExplanationGateOutcome::NotApplicable,
            class,
            format!(
                "step_type {} is not execution-class — explanatory-class gate not applicable \
                 ({} and {} gate only Execute | Seal | Merge)",
                step_type, FLOW_INVARIANT_EXPLANATION_CLASS, FLOW_CODE_EXPLANATION_CLASS_INELIGIBLE
            ),
        );
    }

    let effective = match (class, schema) {
        (Some(c), _) => c,
        // Opted into the gate (schema marker present) but declared no class.
        (None, Some(_)) => ExplanationClass::Unclassified,
        // Legacy v1 receipt: no class, no marker. Observed, not judged.
        (None, None) => {
            return base(
                ExplanationGateOutcome::LegacyUntagged,
                None,
                "legacy receipt: no explanation_class and no explanation_schema — \
                 accepted as observed; stored history is never retro-invalidated"
                    .to_string(),
            );
        }
    };

    if effective.is_action_eligible() {
        return base(
            ExplanationGateOutcome::Eligible,
            Some(effective),
            format!(
                "explanation_class {} is action-eligible (MEASURED | MECHANISM | PATTERN)",
                effective
            ),
        );
    }

    let mut gate = base(
        ExplanationGateOutcome::Refused,
        Some(effective),
        format!(
            "explanation_class {} is not action-eligible — refused as the sole justification \
             for an execution-class step. A narrative or undeclared class may be published; \
             it may not justify a mutation. Classification authority: claim_kernel.",
            effective
        ),
    );
    gate.code = Some(FLOW_CODE_EXPLANATION_CLASS_INELIGIBLE.to_string());
    gate.invariant = Some(FLOW_INVARIANT_EXPLANATION_CLASS.to_string());
    gate
}

// ── Evidence Origin (D3, 2026-09-16) ─────────────────────────────────────

/// Source axis for reconciliation evidence — **where** an evidence claim
/// came from. D3 ratification (F13, 2026-09-16): two-axis model.
///
/// `EvidenceOrigin` is the **origin axis** (provenance class of the evidence),
/// while `EpistemicLabel` is the **confidence axis** (truth status per F2/F7).
/// Neither replaces the other; every evidence reference carries both.
///
/// Worked examples (ratified proposal):
/// - policy-requires-confirmation → `(Intended, Specification|Seal)`
/// - CGC-finds-guard              → `(Static, Derivation)`
/// - arifFlow receipt             → `(Observed, Observation)`
/// - passing-test                 → `(Verified, Derivation)`
///
/// Additive + backward-compatible: v1 receipts (without this axis) deserialize
/// with an empty evidence set; serialization omits the field when empty so
/// legacy hash chains stay byte-stable.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "UPPERCASE")]
pub enum EvidenceOrigin {
    /// INTENDED — policy/design intent, not yet grounded in artifact or runtime
    Intended,
    /// STATIC — static analysis finding on an artifact (source, config, schema)
    Static,
    /// OBSERVED — runtime observation with provenance (receipt, probe, log)
    Observed,
    /// VERIFIED — independently checked claim (test pass, second witness)
    Verified,
}

impl fmt::Display for EvidenceOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EvidenceOrigin::Intended => write!(f, "INTENDED"),
            EvidenceOrigin::Static => write!(f, "STATIC"),
            EvidenceOrigin::Observed => write!(f, "OBSERVED"),
            EvidenceOrigin::Verified => write!(f, "VERIFIED"),
        }
    }
}

/// A single reconciliation evidence reference — one origin × one status ×
/// one pointer into reality (file:line, arifflow:receipt, policy:rule).
///
/// Carried additively on `FlowReceipt::evidence_refs` for
/// CODE_REALITY_RECONCILIATION events. Field-for-field serialization contract
/// (D3 golden fixtures): `origin` + `status` + `reference` + `captured_at` are
/// required; `repo_id` / `git_sha` / `environment` are optional and omitted
/// when `None`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EvidenceRef {
    /// Where this evidence came from (origin axis)
    pub origin: EvidenceOrigin,
    /// Truth status of this evidence (confidence axis, F2/F7) — untouched
    pub status: EpistemicLabel,
    /// Pointer into reality: `file:line` | `arifflow:receipt:<id>` | `policy:<rule>`
    pub reference: String,
    /// Repository identifier, when the evidence is repo-scoped
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo_id: Option<String>,
    /// Git SHA the evidence was captured against
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub git_sha: Option<String>,
    /// Environment the evidence was captured in (e.g. `kvm8`, `prod`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub environment: Option<String>,
    /// When the evidence was captured (UTC)
    pub captured_at: DateTime<Utc>,
}

impl EvidenceRef {
    /// Minimal evidence reference — origin, status, pointer, now.
    pub fn new(
        origin: EvidenceOrigin,
        status: EpistemicLabel,
        reference: impl Into<String>,
    ) -> Self {
        Self {
            origin,
            status,
            reference: reference.into(),
            repo_id: None,
            git_sha: None,
            environment: None,
            captured_at: Utc::now(),
        }
    }
}

// ── Risk Class ────────────────────────────────────────────────────────────

/// Autonomy tier classification for risk-weighted FQ thresholds.
///
/// Maps F13 SOVEREIGN autonomy ladder to FQ enforcement floors.
/// Higher risk = higher minimum FQ required before execution.
///
/// | RiskClass | FQ Required | Maps to |
/// |-----------|-------------|---------|
/// | T0Observe | 0.1 | Read, probe, grep |
/// | T1Mutate  | 0.3 | Edit, test, commit |
/// | T2Deploy  | 0.5 | Deploy, restart, multi-file |
/// | T3Irreversible | 1.0 | Irreversible, credential rotation, F13-gated |
///
/// Forged 2026-08-14 — FQ vector operationalization.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub enum RiskClass {
    /// T0: Read, probe, observe — minimal risk. FQ floor: 0.1
    #[default]
    T0Observe,
    /// T1: Edit, test, commit, lint — moderate risk. FQ floor: 0.3
    T1Mutate,
    /// T2: Deploy, restart, multi-file — elevated risk. FQ floor: 0.5
    T2Deploy,
    /// T3: Irreversible, credential rotation, production — critical risk. FQ floor: 1.0
    T3Irreversible,
}

impl RiskClass {
    /// Minimum FQ required before this risk class can execute.
    /// Higher risk = higher verification floor.
    /// Derived from F13 SOVEREIGN autonomy ladder.
    pub fn fq_required(&self) -> f64 {
        match self {
            Self::T0Observe => 0.1,
            Self::T1Mutate => 0.3,
            Self::T2Deploy => 0.5,
            Self::T3Irreversible => 1.0,
        }
    }

    /// Short code for logging and JSON serialization.
    pub fn code(&self) -> &'static str {
        match self {
            Self::T0Observe => "T0",
            Self::T1Mutate => "T1",
            Self::T2Deploy => "T2",
            Self::T3Irreversible => "T3",
        }
    }
}

impl fmt::Display for RiskClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.code())
    }
}

// ── Floor Verdict ────────────────────────────────────────────────────────

/// F1–F13 constitutional verdict for this step.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FloorVerdict {
    /// All applicable floors satisfied
    Pass,
    /// Soft floor tension (F5/F6) — proceed with awareness
    Caution,
    /// Hard floor violation — 888_HOLD
    Hold,
    /// Critical violation — blocked permanently
    Void,
}

impl fmt::Display for FloorVerdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FloorVerdict::Pass => write!(f, "PASS"),
            FloorVerdict::Caution => write!(f, "CAUTION"),
            FloorVerdict::Hold => write!(f, "HOLD"),
            FloorVerdict::Void => write!(f, "VOID"),
        }
    }
}

// ── Cooling Decision ─────────────────────────────────────────────────────

/// Cooling queue action.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CoolingDecision {
    /// No cooling needed
    None,
    /// Cool down — pause execution
    Hold,
    /// Reduce intensity/speed
    Clamp,
    /// Expedite — skip cooling queue
    Bypass,
}

impl fmt::Display for CoolingDecision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CoolingDecision::None => write!(f, "NONE"),
            CoolingDecision::Hold => write!(f, "HOLD"),
            CoolingDecision::Clamp => write!(f, "CLAMP"),
            CoolingDecision::Bypass => write!(f, "BYPASS"),
        }
    }
}

// ── Tri-Witness Votes ────────────────────────────────────────────────────

/// Aggregated witness scores for F3 TRI-WITNESS compliance.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TriWitnessVotes {
    /// Human witness confidence (0.0 – 1.0).
    ///
    /// G4 (HUMAN_RASA audit 2026-11-01): this is CONFIDENCE ABOUT a human
    /// witness, supplied by the caller. It is NOT the human's acceptance of
    /// the receipt. A high value here never implies consent — see
    /// `FlowReceipt::human_disposition` for the field a human actually sets.
    pub human: f64,
    /// AI witness confidence (0.0 – 1.0)
    pub ai: f64,
    /// Earth/data witness confidence (0.0 – 1.0)
    pub earth: f64,
}

impl TriWitnessVotes {
    /// Create a new TriWitnessVotes with validated ranges.
    pub fn new(human: f64, ai: f64, earth: f64) -> Result<Self, String> {
        for (name, val) in [("human", human), ("ai", ai), ("earth", earth)] {
            if !(0.0..=1.0).contains(&val) {
                return Err(format!(
                    "{} witness vote must be 0.0–1.0, got {}",
                    name, val
                ));
            }
        }
        Ok(Self { human, ai, earth })
    }

    /// Compute the Nash-aggregated witness score (F3 threshold: ≥ 0.75).
    pub fn nash_score(&self) -> f64 {
        self.human * self.ai * self.earth
    }

    /// Returns true if the Nash score meets the F3 TRI-WITNESS threshold.
    pub fn meets_f3_threshold(&self) -> bool {
        self.nash_score() >= 0.75
    }
}

impl Default for TriWitnessVotes {
    fn default() -> Self {
        Self {
            human: 0.0,
            ai: 0.0,
            earth: 0.0,
        }
    }
}

// ── Human Disposition (G4, HUMAN_RASA P0 REMEDIATION ::v1.0) ──────────────

/// What a HUMAN explicitly said about this receipt — never what a machine
/// computed about them.
///
/// G4 (HUMAN_RASA audit, 2026-11-01): receipts used to carry only
/// `TriWitnessVotes.human`, a caller-supplied confidence float. That is
/// machine testimony ABOUT a human witness; it is not the human's own
/// acceptance, and treating the two as the same number let a machine-side
/// PASS read as if a person had agreed.
///
/// Rules (contract, not convention):
///   - Set ONLY from an explicit human-sourced field in the ingest call.
///   - NEVER derived from `floor_verdict`, witness scores, status, or any
///     heuristic. Derivation is a constitutional violation of this field.
///   - `Unknown` means "no explicit human response recorded" — absence is
///     reported, never imputed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum HumanDisposition {
    /// Human explicitly accepted.
    Accept,
    /// Human explicitly rejected.
    Reject,
    /// Human explicitly deferred the decision.
    Defer,
    /// Human was offered and did not respond (explicit non-response record).
    NoResponse,
    /// No explicit human-sourced disposition recorded (default).
    #[default]
    Unknown,
}

impl HumanDisposition {
    /// True when no explicit human disposition was recorded. Used by serde to
    /// keep legacy receipts byte-stable (Unknown is omitted on the wire).
    pub fn is_unknown(&self) -> bool {
        matches!(self, HumanDisposition::Unknown)
    }
}

// ── Flow Verdict ─────────────────────────────────────────────────────────

/// Flow health verdict based on Flow Quotient (v2.2 — 2026-08-14).
///
/// Seven-state band per Arif F13 spec + Helix Codex Lock 2:
///   UNKNOWN    — verify_count == 0 (missing data)
///   CAUTION    — verify_count < 2 (insufficient pattern)
///   FOSSILIZED — quotient > 3.0 (verify:execute > 3:1 — contact, no motion)
///   OPTIMAL    — quotient >= 1.0 (verification leads execution)
///   FLOWING    — quotient >= 0.5 (healthy metabolism)
///   STUCK      — quotient >= 0.1 (verification lagging)
///   BURNING    — quotient < 0.1 (execute:verify > 10:1 — motion, no witness)
///
/// Helix Codex Lock 2 (Calhoun ratio-pole, both poles are sink):
///   verify:execute > 3:1  → FOSSILIZED  (contact exists, nothing moves)
///   execute:verify > 3:1  → BURNING     (motion without witness)
///
/// Legacy variants (retained for backward compat):
///   Overheat, Balanced, Watching
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FlowVerdict {
    /// verify_count == 0 — no data to ratio against (TS: UNKNOWN)
    Unknown,
    /// verify_count < 2 — single verification is coincidence, not pattern
    Caution,
    /// quotient > 3.0 — verification far exceeds execution (Helix Codex Lock 2)
    /// Calhoun fossilisation: contact exists, nothing moves. HOLD.
    Fossilized,
    /// quotient >= 1.0 — verification leads execution (v2.2)
    Optimal,
    /// quotient >= 0.5 — healthy metabolism
    Flowing,
    /// quotient >= 0.1 — verification lagging execution
    Stuck,
    /// quotient < 0.1 — execution far outruns verification
    Burning,
    // ── Legacy variants (retained for backward compat deserialization) ──
    /// Legacy alias for Unknown (pre-v2.2)
    Unmeasured,
    /// Legacy: FQ > 10.0 — under-verification risk
    Overheat,
    /// Legacy: FQ 1.0–3.0 — healthy verification
    Balanced,
    /// Legacy: FQ 0.5–1.0 — self-monitoring competes
    Watching,
}

impl fmt::Display for FlowVerdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FlowVerdict::Unknown => write!(f, "UNKNOWN"),
            FlowVerdict::Caution => write!(f, "CAUTION"),
            FlowVerdict::Fossilized => write!(f, "FOSSILIZED"),
            FlowVerdict::Optimal => write!(f, "OPTIMAL"),
            FlowVerdict::Flowing => write!(f, "FLOWING"),
            FlowVerdict::Stuck => write!(f, "STUCK"),
            FlowVerdict::Burning => write!(f, "BURNING"),
            FlowVerdict::Unmeasured => write!(f, "UNKNOWN"), // legacy alias
            FlowVerdict::Overheat => write!(f, "OVERHEAT"),
            FlowVerdict::Balanced => write!(f, "BALANCED"),
            FlowVerdict::Watching => write!(f, "WATCHING"),
        }
    }
}

// ── Flow Quotient ────────────────────────────────────────────────────────

/// Computed Flow Quotient over a window of receipts.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowQuotient {
    /// Number of execution steps in the window
    pub execute_count: usize,
    /// Total execution cost in nanoseconds
    pub execute_cost_ns: u64,
    /// Number of verification steps in the window
    pub verify_count: usize,
    /// Total verification cost in nanoseconds (including preceding)
    pub verify_cost_ns: u64,
    /// Number of barrier/heartbeat steps in the window (not counted in FQ ratio)
    pub barrier_count: usize,
    /// Flow Quotient = verify_count / execute_count (v2.1: count-based, inverted)
    /// None when verify_count == 0 (undefined — no verification to ratio against)
    pub quotient: Option<f64>,
    /// Health verdict
    pub verdict: FlowVerdict,
    /// Window size used
    pub window_size: usize,
    /// Latest APEX block number seen in the window (B6 follow-up, 2026-08-06)
    /// Links FQ pulse to constitutional G/J evaluation cycles.
    /// None when no APEX block registered in window.
    pub apex_block: Option<u64>,
    /// [SEMANTIC 2026-11-22] Execute receipts in the window that are T0Observe
    /// (read-only steps): excluded from the denominator BY DESIGN (a read is
    /// not work), but still steps. Published so the numerator/denominator
    /// asymmetry is computable rather than hidden inside one ratio.
    pub t0_execute_count: usize,
    /// [SEMANTIC 2026-11-22] Counted verifies that are T0Observe (read-only
    /// verification). These DO enter the numerator.
    pub t0_verify_count: usize,
    /// [SEMANTIC 2026-11-22] The same quotient with T0Observe EXECUTES also in
    /// the denominator ("all steps" reading). Published, not authoritative:
    /// which definition governs is a ratified-definition question (F13).
    pub quotient_all_steps: Option<f64>,
}

/// The single FQ band decision — the canonical source of truth (P1, 2026-11-22).
///
/// Every FQ verdict in the federation MUST come from this function: the
/// system window in [`FlowQuotient::compute`] and the per-actor enforcer in
/// [`crate::governance::invariants`]. Two copies of a threshold table is how a
/// health surface starts lying — change one, ship it, and two consumers of
/// the same metric disagree about the same actor.
///
/// Decided on COUNTS, not ratios, so the undefined boundaries (no verify,
/// a single verify, no execute) are settled in exactly one place.
pub fn classify_quotient(verify_count: u64, execute_count: u64) -> FlowVerdict {
    if verify_count == 0 {
        // No verify: undefined — NOT zero, NOT infinite.
        FlowVerdict::Unknown
    } else if verify_count < 2 {
        // One verification is coincidence, not pattern.
        FlowVerdict::Caution
    } else if execute_count == 0 {
        // Observe-only window: nothing to be out of balance with.
        FlowVerdict::Flowing
    } else {
        let q = verify_count as f64 / execute_count as f64;
        if q > 3.0 {
            // Helix Codex Lock 2: fossilisation pole — verify far exceeds
            // execute. Contact exists, nothing moves. HOLD.
            FlowVerdict::Fossilized
        } else if q >= 1.0 {
            FlowVerdict::Optimal
        } else if q >= 0.5 {
            FlowVerdict::Flowing
        } else if q >= 0.1 {
            FlowVerdict::Stuck
        } else {
            // Helix Codex Lock 2: burn pole — motion without witness.
            FlowVerdict::Burning
        }
    }
}

impl FlowQuotient {
    /// Compute FQ from a slice of receipts (v2.1 formula — 2026-08-05).
    ///
    /// v2.1 changes (Arif F13 spec):
    ///   - Quotient direction: verify_count / execute_count (was exec/verify)
    ///   - verify_count == 0 → UNKNOWN, quotient = None (was OPTIMAL, f64::MAX)
    ///   - verify_count < 2 → CAUTION, quotient = None
    ///   - Six-state band: UNKNOWN → CAUTION → OPTIMAL → FLOWING → STUCK → BURNING
    ///   - formula_hash: sha256:arifflow-fq-v2.2-2026-08-14
    ///   - formula_version: qg.v0.2
    pub fn compute(receipts: &[FlowReceipt]) -> Self {
        let mut execute_cost = 0u64;
        let mut verify_cost = 0u64;
        let mut execute_count = 0usize;
        let mut verify_count = 0usize;
        // [SEMANTIC 2026-11-22] definitional split, published not hidden.
        let mut t0_execute_count = 0usize;
        let mut t0_verify_count = 0usize;
        let mut barrier_count = 0usize;

        for r in receipts {
            // [Projection Correction 2026-10-28] Invariant: T0Observe ⟹ step_type ≠ Execute
            if r.step_type.is_work_execution() && r.risk_class != RiskClass::T0Observe {
                execute_cost += r.cost_ns;
                execute_count += 1;
            } else if r.step_type.is_work_execution() {
                // [SEMANTIC 2026-11-22] read-only step: not work, but a step.
                t0_execute_count += 1;
            }
            if r.step_type.is_verification() {
                // [P3 2026-11-22] Witness eligibility. A Verify that the daemon
                // already stamped as a session-orphan self-verify
                // (`mechanical_self_verify`) cannot witness work: the daemon
                // REFUSES it as hold-release evidence (AUTO-RELEASE REFUSED).
                // Counting it in the numerator anyway created a ONE-WAY
                // RATCHET — it could push an actor into FOSSILIZED
                // (verify:execute > 3:1) but never release it.
                // Read-only (T0Observe) verifications DO count: reading the
                // evidence and confirming it IS verification.
                if !r.mechanical_self_verify {
                    verify_cost += r.cost_ns;
                    verify_count += 1;
                    if r.risk_class == RiskClass::T0Observe {
                        // [SEMANTIC 2026-11-22] read-only verification: counted in
                        // the numerator (a read that confirms IS verification) while
                        // read-only EXECUTION is excluded from the denominator.
                        t0_verify_count += 1;
                    }
                }
            }
            if r.step_type.is_barrier() {
                barrier_count += 1;
            }
            if let Some(preceding) = r.preceding_verify_cost_ns {
                verify_cost = verify_cost.saturating_add(preceding);
            }
        }

        // v2.1: count-based quotient = verify / execute (inverted from v2.0)
        // None when verify_count == 0 — undefined, not 0, not ∞
        let raw_quotient = if verify_count == 0 {
            None
        } else if execute_count == 0 {
            // All verification, no execution — observe-only window
            // Return None to signal "no ratio possible" rather than ∞
            None
        } else {
            Some(verify_count as f64 / execute_count as f64)
        };

        // v2.2: seven-state band per Arif F13 spec + Helix Codex Lock 2
        // Both ratio poles are Calhoun sink:
        //   verify:execute > 3:1 → FOSSILIZED (contact, no motion)
        //   execute:verify > 3:1 → BURNING (motion, no witness)
        let verdict = classify_quotient(verify_count as u64, execute_count as u64);

        // v2.2: quotient is None for Unknown/Caution (undefined or insufficient data)
        let quotient = match verdict {
            FlowVerdict::Unknown | FlowVerdict::Unmeasured | FlowVerdict::Caution => None,
            _ => raw_quotient,
        };

        // B6: Extract the largest APEX block number seen in this window.
        // Links FQ pulse to constitutional G/J evaluation cycles.
        let apex_block = receipts.iter().filter_map(|r| r.apex_block).max();

        Self {
            execute_count,
            execute_cost_ns: execute_cost,
            verify_count,
            verify_cost_ns: verify_cost,
            barrier_count,
            quotient,
            verdict,
            window_size: receipts.len(),
            apex_block,
            // [SEMANTIC 2026-11-22] definitional split, published not hidden.
            t0_execute_count,
            t0_verify_count,
            quotient_all_steps: if execute_count + t0_execute_count == 0 {
                None
            } else {
                Some(verify_count as f64 / (execute_count + t0_execute_count) as f64)
            },
        }
    }
}

// ── Flow Receipt ─────────────────────────────────────────────────────────

/// The unit atom of governed flow.
///
/// OutcomeClass — matches A-FORGE `OutcomeClass` enum (UNKNOWN_OUTCOME v1).
/// Additive + backward compatible: omitted from serialization when `None` so
/// legacy receipt hashes remain byte-stable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OutcomeClass {
    Success,
    Failure,
    UnknownOutcome,
    Recovery,
    Denied,
}

/// Every hop, every execute, every verify, every cool — recorded in an
/// immutable, chained, Merkle-anchored receipt.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowReceipt {
    // ── Identity ──
    /// Globally unique receipt identifier (UUID v4)
    pub receipt_id: Uuid,
    /// SHA3-256 hex hash of the previous receipt in this flow chain.
    /// `None` for the first receipt in a session.
    pub previous_receipt_hash: Option<String>,
    /// Nanosecond-precision timestamp
    pub created_at: DateTime<Utc>,

    // ── Actor ──
    /// The agent or human who performed this step
    pub actor_id: String,
    /// Governing session (from arif_init)
    pub session_id: String,
    /// SCT session token if governed by arifOS
    pub session_token: Option<String>,

    // ── Flow Step ──
    /// What kind of step was this
    pub step_type: StepType,
    /// Risk class for this receipt — maps F13 autonomy tier to FQ floor
    #[serde(default)]
    pub risk_class: RiskClass,
    /// Which topology (fan-out/pipeline/cascade)
    pub topology_id: Option<String>,
    /// Which parallel lane within a topology
    pub lane_id: Option<u32>,
    /// Monotonic step number within this session
    pub step_number: u64,

    // ── Graph Edges (2026-09-12) ──
    /// Graph engineering Step 4 (Inspectable Routing): which organ did arif_route
    /// classify this receipt to? Makes routing decisions auditable on-chain.
    /// None when routing hasn't occurred or isn't applicable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub routed_organ: Option<String>,
    /// Graph engineering Step 3 (Edges as Data Contracts): DAG parent edges.
    /// Enables fan-out merge points where a receipt has multiple parents.
    /// `previous_receipt_hash` remains the single-chain anchor (backward compat).
    /// `parent_receipt_ids` provides multi-parent DAG support for composed topologies.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parent_receipt_ids: Vec<String>,

    /// RG-PH (2026-09-13): canonical JCS SHA3-256 of THIS receipt, computed
    /// over the receipt with `jcs_body_hash` itself excluded (block-header
    /// trick). Cross-language verifiable under `arifflow-jcs-v1`. Stamped by
    /// the daemon at ingest — client-supplied values are recomputed
    /// server-side, never trusted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jcs_body_hash: Option<String>,
    /// RG-PH (2026-09-13): parallel to `parent_receipt_ids` — the canonical
    /// `jcs_body_hash` of each parent AT EDGE-CREATION TIME. Binds content,
    /// not just identity: a tampered or replaced parent diverges from the
    /// recorded hash and the causal edge breaks VISIBLY. Must be 1:1 with
    /// `parent_receipt_ids` when present.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parent_receipt_hashes: Vec<String>,

    /// SEQ-N belief-death primitive (2026-09-13): receipts this one SUPERSEDES.
    /// Supersession is visible and non-deleting — the target stays in the
    /// ledger; this edge records that the belief it expressed has DIED and
    /// been replaced by this receipt's claim. 1:1 with
    /// `supersedes_receipt_hashes`. A forged death is rejected like a
    /// forged parent: the edge binds target content.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supersedes_receipt_ids: Vec<String>,
    /// Canonical `jcs_body_hash` of each superseded receipt at claim time.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supersedes_receipt_hashes: Vec<String>,

    // ── Genesis Bridge (RG-3, 2026-09-12) ──
    /// Constitutional anchor reference. When set, this receipt bridges the
    /// Historical Lineage (receipt DAG) to the Constitutional Origin (RCP-000,
    /// /000, F13 canon). The Genesis Receipt is the root of the Reality Graph
    /// — it has `parent_receipt_ids = []` and `genesis_anchor = Some(...)`.
    ///
    /// Without this field: "what happened?"
    /// With this field: "what happened AND why it has authority to exist."
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub genesis_anchor: Option<String>,

    // ── Cost ──
    /// Wall-clock duration of this step in nanoseconds
    pub cost_ns: u64,
    /// Total verification cost that led to this step
    pub preceding_verify_cost_ns: Option<u64>,

    // ── Sensor integrity (2026-10-15, WEALTH_THREE_DEFECT_CLOSURE follow-up) ──
    /// True when the DAEMON detected this Verify was emitted mechanically by the
    /// SAME actor as the immediately preceding Execute in the same session
    /// (≤1s apart, zero measured cost). Such receipts are evidence of transport
    /// dual-emission, not of verification work. Measure-first v1: stamped and
    /// exposed (ActorFlowState.mechanical_verify_count); FQ computation does
    /// NOT yet exclude them — that enforcement change waits for measured data.
    /// Serialization note: skipped when false so unstamped receipts remain
    /// byte-identical to the pre-field format (JCS-hash stability, old-reader
    /// compat). The field appears only when the daemon actually stamped it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mechanical_self_verify: bool,

    // ── Epistemic ──
    /// Truth status of this step's output (F2/F7)
    pub epistemic_label: EpistemicLabel,

    // ── Governance ──
    /// F1–F13 constitutional verdict for this step
    pub floor_verdict: FloorVerdict,
    /// [GRAMMAR 2026-11-22] arifFlow's OWN gate state — ALLOW / FLOW_BLOCKED /
    /// THROTTLED / COOLDOWN. Optional, so receipts minted before this release
    /// still parse. When present it is AUTHORITATIVE: the legacy
    /// `floor_verdict` is DERIVED from it (see `normalise_gate_state`), never
    /// the other way round — so a caller cannot write arifOS's constitutional
    /// verdict into the metabolism ledger.
    #[serde(
        default,
        deserialize_with = "crate::grammar::deserialize_gate_state_opt",
        skip_serializing_if = "Option::is_none"
    )]
    pub metabolic_gate_state: Option<crate::grammar::MetabolicGateState>,
    /// T2-1 (audit 2026-08-10): WHY bridge — first-class intent field.
    /// "Kenapa agent buat benda ni?" — governance without reading source code.
    pub intent_reason: Option<String>,
    /// T2-1: Expected outcome of this action — what the agent expected to happen.
    /// Completes the WHY bridge: intent (why) + expected_outcome (what should happen).
    pub expected_outcome: Option<String>,
    /// Cooling queue action
    pub cooling_decision: CoolingDecision,

    // ── Witness ──
    /// Aggregated witness scores for F3
    pub tri_witness_votes: Option<TriWitnessVotes>,
    /// G4 (HUMAN_RASA P0 REMEDIATION ::v1.0): the human's OWN disposition of
    /// this receipt. Contract: set only from an explicit human-sourced field
    /// in the ingest call — never derived from floor_verdict, witness scores,
    /// or status (see `HumanDisposition`). Default `Unknown` = "no explicit
    /// human response recorded"; it is omitted from serialization when
    /// Unknown so pre-G4 receipts keep byte-stable hashes and chains.
    #[serde(default, skip_serializing_if = "HumanDisposition::is_unknown")]
    pub human_disposition: HumanDisposition,

    // ── Merkle ──
    /// Root hash of Merkle tree this receipt belongs to
    pub merkle_root: Option<String>,
    /// Inclusion proof path (hex-encoded)
    pub merkle_inclusion_proof: Option<String>,

    // ── Payload ──
    /// Flexible JSON payload — step-specific data, errors, intermediates
    pub payload: Option<serde_json::Value>,

    // ── Provenance (Gate 1 Instrument — 2026-08-04) ──
    /// FQ formula version used when this receipt was recorded
    pub formula_version: Option<String>,
    /// SHA3-256 of the formula source
    pub formula_hash: Option<String>,
    /// Organs that witnessed this step
    pub witness_organs: Option<Vec<String>>,
    /// APEX block number — links this receipt to the constitutional G/J evaluation
    /// cycle it belongs to (B6 follow-up, 2026-08-06). None when outside any APEX block.
    pub apex_block: Option<u64>,
    /// QG.v0.3 (2026-08-14): FLOW block number — the metabolic evaluation cycle
    /// this receipt belongs to (vector spec §9 STEP 1). None when unwired.
    pub flow_block: Option<u64>,
    /// QG.v0.3 (2026-08-14): PROJECTION block number — the forward-model/projection
    /// cycle this receipt belongs to. None when unwired.
    pub projection_block: Option<u64>,
    // ── Evidence Origin (D3, 2026-09-16) ──
    /// Reconciliation evidence references (CODE_REALITY_RECONCILIATION events).
    /// Two-axis model: origin (`EvidenceOrigin`) × status (`EpistemicLabel`).
    /// Additive + backward-compatible: absent in v1 receipts (deserializes to
    /// empty via `serde(default)`), omitted when empty so legacy hash output
    /// (`hash()` = SHA3-256 of canonical JSON) is byte-stable.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence_refs: Vec<EvidenceRef>,
    // ── Explanation Class (CM-1, 2026-09-19) ──
    /// Explanatory class of this step's justification, as DECLARED BY THE
    /// SENDER (claim_kernel vocabulary). arifFlow transmits it; it never
    /// infers it. Additive: absent in v1 receipts (legacy) and omitted from
    /// serialization when `None`, so legacy hash chains stay byte-stable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explanation_class: Option<ExplanationClass>,
    /// Opt-in marker for the explanatory-class gate (`claim_kernel/v1`).
    /// Present on NEW receipts: a new execution-class receipt that carries the
    /// marker but no class is treated as UNCLASSIFIED and refused. Absent on
    /// legacy receipts → observed as `LEGACY_UNTAGGED`, accepted, and stored
    /// history is never retro-invalidated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explanation_schema: Option<String>,
    /// Typed execution outcome class sent by A-FORGE (`SUCCESS`, `FAILURE`,
    /// `UNKNOWN_OUTCOME`, `RECOVERY`, `DENIED`). Additive: absent in legacy
    /// receipts and omitted when `None` so legacy hash chains stay byte-stable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome_class: Option<OutcomeClass>,
}

/// Return sorted unknown top-level JSON field names on a raw `FlowReceipt`
/// payload. Non-object or malformed JSON returns an empty list (caller handles
/// parse errors separately). Used to log schema drift WITHOUT rejecting valid
/// receipts (no `#[serde(deny_unknown_fields)]`).
pub fn unknown_receipt_fields(raw_json: &str) -> Vec<String> {
    let Ok(serde_json::Value::Object(map)) = serde_json::from_str::<serde_json::Value>(raw_json)
    else {
        return Vec::new();
    };
    let mut unknown: Vec<String> = map
        .keys()
        .filter(|k| !FlowReceipt::KNOWN_FIELDS.contains(&k.as_str()))
        .cloned()
        .collect();
    unknown.sort();
    unknown
}

impl FlowReceipt {
    /// Complete list of known serialized top-level field names on `FlowReceipt`.
    pub const KNOWN_FIELDS: &'static [&'static str] = &[
        "receipt_id",
        "previous_receipt_hash",
        "created_at",
        "actor_id",
        "session_id",
        "session_token",
        "step_type",
        "risk_class",
        "topology_id",
        "lane_id",
        "step_number",
        "routed_organ",
        "parent_receipt_ids",
        "jcs_body_hash",
        "parent_receipt_hashes",
        "supersedes_receipt_ids",
        "supersedes_receipt_hashes",
        "genesis_anchor",
        "cost_ns",
        "preceding_verify_cost_ns",
        "mechanical_self_verify",
        "epistemic_label",
        "floor_verdict",
        "metabolic_gate_state",
        "intent_reason",
        "expected_outcome",
        "cooling_decision",
        "tri_witness_votes",
        "human_disposition",
        "merkle_root",
        "merkle_inclusion_proof",
        "payload",
        "formula_version",
        "formula_hash",
        "witness_organs",
        "apex_block",
        "flow_block",
        "projection_block",
        "evidence_refs",
        "explanation_class",
        "explanation_schema",
        "outcome_class",
    ];
    /// Bind DAG parents with cryptographic causal edges (RG-PH, 2026-09-13).
    /// `hashes` must be the parents' `jcs_body_hash` values, 1:1 with `ids`.
    pub fn with_causal_parents(mut self, ids: Vec<String>, hashes: Vec<String>) -> Self {
        self.parent_receipt_ids = ids;
        self.parent_receipt_hashes = hashes;
        self
    }

    /// SEQ-N (2026-09-13): record belief death — this receipt supersedes the
    /// given receipts. `hashes` are their `jcs_body_hash` values, 1:1.
    pub fn with_supersedes(mut self, ids: Vec<String>, hashes: Vec<String>) -> Self {
        self.supersedes_receipt_ids = ids;
        self.supersedes_receipt_hashes = hashes;
        self
    }

    /// RG-PH: canonical JCS SHA3-256 of this receipt, computed over the
    /// receipt with `jcs_body_hash` excluded (self-reference is impossible;
    /// the exclusion is the contract). Cross-language reproducible under
    /// `arifflow-jcs-v1` — see spec/RG_PREV_HASH_SCHEMA_v1.md.
    pub fn compute_jcs_body_hash(&self) -> Result<String, crate::jcs::JcsError> {
        let mut value =
            serde_json::to_value(self).map_err(|_| crate::jcs::JcsError::UnsupportedValue)?;
        if let Some(obj) = value.as_object_mut() {
            obj.remove("jcs_body_hash");
        }
        crate::jcs::jcs_sha3_hex(&value)
    }

    /// Create a new receipt as the **first** in a flow chain (no previous).
    pub fn new_first(
        actor_id: impl Into<String>,
        session_id: impl Into<String>,
        step_type: StepType,
        epistemic_label: EpistemicLabel,
        cost_ns: u64,
    ) -> Self {
        Self {
            receipt_id: Uuid::new_v4(),
            previous_receipt_hash: None,
            created_at: Utc::now(),
            actor_id: actor_id.into(),
            session_id: session_id.into(),
            session_token: None,
            risk_class: if step_type.is_work_execution() {
                RiskClass::T1Mutate
            } else {
                RiskClass::T0Observe
            },
            step_type,
            topology_id: None,
            lane_id: None,
            step_number: 0,
            routed_organ: None,
            parent_receipt_ids: Vec::new(),
            jcs_body_hash: None,
            parent_receipt_hashes: Vec::new(),
            supersedes_receipt_ids: Vec::new(),
            supersedes_receipt_hashes: Vec::new(),
            genesis_anchor: None,
            cost_ns,
            preceding_verify_cost_ns: None,
            mechanical_self_verify: false,
            epistemic_label,
            floor_verdict: FloorVerdict::Pass,
            metabolic_gate_state: None,
            intent_reason: None,
            expected_outcome: None,
            cooling_decision: CoolingDecision::None,
            tri_witness_votes: None,
            human_disposition: HumanDisposition::Unknown,
            merkle_root: None,
            merkle_inclusion_proof: None,
            payload: None,
            formula_version: Some("qg.v0.2".into()),
            formula_hash: Some("sha256:placeholder".into()),
            witness_organs: None,
            apex_block: None,
            flow_block: None,
            projection_block: None,
            evidence_refs: Vec::new(),
            explanation_class: None,
            explanation_schema: None,
            outcome_class: None,
        }
    }

    /// Create a new receipt chained to a previous receipt.
    pub fn new_chained(
        previous: &FlowReceipt,
        actor_id: impl Into<String>,
        session_id: impl Into<String>,
        step_type: StepType,
        epistemic_label: EpistemicLabel,
        cost_ns: u64,
    ) -> Self {
        let prev_hash = previous.hash();
        Self {
            receipt_id: Uuid::new_v4(),
            previous_receipt_hash: Some(prev_hash),
            created_at: Utc::now(),
            actor_id: actor_id.into(),
            session_id: session_id.into(),
            session_token: None,
            risk_class: if step_type.is_work_execution() {
                RiskClass::T1Mutate
            } else {
                RiskClass::T0Observe
            },
            step_type,
            topology_id: None,
            lane_id: None,
            step_number: previous.step_number + 1,
            routed_organ: None,
            parent_receipt_ids: Vec::new(),
            jcs_body_hash: None,
            parent_receipt_hashes: Vec::new(),
            supersedes_receipt_ids: Vec::new(),
            supersedes_receipt_hashes: Vec::new(),
            genesis_anchor: None,
            cost_ns,
            preceding_verify_cost_ns: None,
            mechanical_self_verify: false,
            epistemic_label,
            floor_verdict: FloorVerdict::Pass,
            metabolic_gate_state: None,
            intent_reason: None,
            expected_outcome: None,
            cooling_decision: CoolingDecision::None,
            tri_witness_votes: None,
            human_disposition: HumanDisposition::Unknown,
            merkle_root: None,
            merkle_inclusion_proof: None,
            payload: None,
            formula_version: Some("qg.v0.2".into()),
            formula_hash: Some("sha256:placeholder".into()),
            witness_organs: None,
            apex_block: None,
            flow_block: None,
            projection_block: None,
            evidence_refs: Vec::new(),
            explanation_class: None,
            explanation_schema: None,
            outcome_class: None,
        }
    }

    /// Compute the SHA3-256 hash of this receipt's canonical JSON.
    pub fn hash(&self) -> String {
        let json = serde_json::to_string(self).unwrap_or_default();
        let mut hasher = Sha3_256::new();
        hasher.update(json.as_bytes());
        hex::encode(hasher.finalize())
    }

    /// Set the step type builder-style.
    pub fn with_step_type(mut self, step_type: StepType) -> Self {
        self.step_type = step_type;
        self
    }

    /// Set the risk class builder-style.
    pub fn with_risk_class(mut self, risk_class: RiskClass) -> Self {
        self.risk_class = risk_class;
        self
    }

    /// Set the epistemic label builder-style.
    pub fn with_epistemic(mut self, label: EpistemicLabel) -> Self {
        self.epistemic_label = label;
        self
    }

    /// Set the floor verdict builder-style.
    pub fn with_floor_verdict(mut self, verdict: FloorVerdict) -> Self {
        self.floor_verdict = verdict;
        self
    }

    /// [GRAMMAR 2026-11-22] Set arifFlow's own gate state. The legacy
    /// `floor_verdict` is derived from it, so the two can never disagree.
    pub fn with_metabolic_gate_state(mut self, state: crate::grammar::MetabolicGateState) -> Self {
        self.metabolic_gate_state = Some(state);
        self.floor_verdict = match state {
            crate::grammar::MetabolicGateState::Allow => FloorVerdict::Pass,
            crate::grammar::MetabolicGateState::Throttled => FloorVerdict::Caution,
            crate::grammar::MetabolicGateState::FlowBlocked
            | crate::grammar::MetabolicGateState::Cooldown => FloorVerdict::Hold,
        };
        self
    }

    /// [GRAMMAR 2026-11-22] Enforce the grammar boundary at the daemon: when a
    /// gate state is present it is authoritative and the legacy
    /// `floor_verdict` is DERIVED from it. A caller's legacy value is never
    /// trusted while the gate state is known — this is the layer where
    /// "arifFlow never adjudicates" becomes enforced rather than documented.
    pub fn normalise_gate_state(&mut self) {
        if let Some(state) = self.metabolic_gate_state {
            self.floor_verdict = match state {
                crate::grammar::MetabolicGateState::Allow => FloorVerdict::Pass,
                crate::grammar::MetabolicGateState::Throttled => FloorVerdict::Caution,
                crate::grammar::MetabolicGateState::FlowBlocked
                | crate::grammar::MetabolicGateState::Cooldown => FloorVerdict::Hold,
            };
        }
    }

    /// Set the cooling decision builder-style.
    pub fn with_cooling(mut self, decision: CoolingDecision) -> Self {
        self.cooling_decision = decision;
        self
    }

    /// Set witness votes builder-style.
    pub fn with_witness(mut self, votes: TriWitnessVotes) -> Self {
        self.tri_witness_votes = Some(votes);
        self
    }

    /// Record the human's own disposition builder-style (G4).
    ///
    /// Pass ONLY a value sourced from an explicit human response — never a
    /// value derived from verdicts, witness scores or status. Derivation is a
    /// constitutional misuse of this field (see `HumanDisposition`).
    pub fn with_human_disposition(mut self, disposition: HumanDisposition) -> Self {
        self.human_disposition = disposition;
        self
    }

    /// Set preceding verification cost builder-style.
    pub fn with_preceding_verify_cost(mut self, cost_ns: u64) -> Self {
        self.preceding_verify_cost_ns = Some(cost_ns);
        self
    }

    /// Set topology context builder-style.
    pub fn with_topology(mut self, topology_id: impl Into<String>, lane_id: u32) -> Self {
        self.topology_id = Some(topology_id.into());
        self.lane_id = Some(lane_id);
        self
    }

    /// Set the payload builder-style.
    pub fn with_payload(mut self, payload: serde_json::Value) -> Self {
        self.payload = Some(payload);
        self
    }

    /// Set the session token builder-style.
    pub fn with_token(mut self, token: impl Into<String>) -> Self {
        self.session_token = Some(token.into());
        self
    }

    /// Set the routed organ builder-style (Inspectable Routing — Pattern 6).
    pub fn with_routed_organ(mut self, organ: impl Into<String>) -> Self {
        self.routed_organ = Some(organ.into());
        self
    }

    /// Add a DAG parent edge (Edges as Data Contracts — Pattern 3).
    /// Use for fan-out merge points where a receipt has multiple parents.
    pub fn with_parent(mut self, receipt_hash: impl Into<String>) -> Self {
        self.parent_receipt_ids.push(receipt_hash.into());
        self
    }

    /// Set all DAG parent edges at once.
    pub fn with_parents(mut self, hashes: Vec<String>) -> Self {
        self.parent_receipt_ids = hashes;
        self
    }

    /// Set the genesis anchor — bridges this receipt to a constitutional origin.
    /// Use on the first receipt in a session/graph to establish the Genesis Bridge:
    /// constitutional ancestry ↔ historical ancestry.
    ///
    /// Example: `.with_genesis_anchor("RCP-000")` or `.with_genesis_anchor("/000")`
    pub fn with_genesis_anchor(mut self, anchor: impl Into<String>) -> Self {
        self.genesis_anchor = Some(anchor.into());
        self
    }

    /// Attach one reconciliation evidence reference (D3, 2026-09-16).
    /// Append-only by design — evidence accumulates, never rewrites.
    pub fn with_evidence_ref(mut self, evidence: EvidenceRef) -> Self {
        self.evidence_refs.push(evidence);
        self
    }

    /// Set the full reconciliation evidence set (D3, 2026-09-16).
    pub fn with_evidence_refs(mut self, evidence: Vec<EvidenceRef>) -> Self {
        self.evidence_refs = evidence;
        self
    }

    /// Declare the explanatory class of this step's justification (CM-1).
    /// The value is transmitted as declared — arifFlow never infers it.
    pub fn with_explanation_class(mut self, class: ExplanationClass) -> Self {
        self.explanation_class = Some(class);
        self
    }

    /// Mark this receipt as opting into the explanatory-class gate (CM-1).
    /// Use `EXPLANATION_SCHEMA_V1` for the current claim_kernel schema.
    pub fn with_explanation_schema(mut self, schema: impl Into<String>) -> Self {
        self.explanation_schema = Some(schema.into());
        self
    }

    /// Apply the explanatory-class gate to THIS receipt (F2 + F3).
    ///
    /// Reports the decision; the caller decides what to do with a refusal
    /// (`is_refused()`). arifFlow never classifies the claim itself — it only
    /// observes whether the transmitted class may justify a mutation.
    pub fn explanation_gate(&self) -> ExplanationGate {
        explanation_gate_decision(
            &self.step_type,
            self.explanation_class,
            self.explanation_schema.as_deref(),
        )
    }
}

// ── Chain Verification ───────────────────────────────────────────────────

/// Verify the integrity of a receipt chain.
///
/// Every receipt must have `previous_receipt_hash` matching the SHA3-256
/// of the previous receipt. The first receipt must have `None`.
/// Canonicalize an actor identifier at ingest (server-side, RG-PH pattern:
/// daemon normalizes, client-supplied values are never trusted for identity).
///
/// Problem being fixed (2026-10-15): one agent appears in the ledger under many
/// spellings — `333-AGI`, `333-agi`, `opencode/333-AGI` — and shards receive
/// OPPOSITE flow diagnoses (uppercase-555 = pure executor, lowercase-555 =
/// pure verifier). FQ per actor is meaningless until identity is one key.
///
/// Rules (conservative v1 — fold only provable shards):
///   1. trim + lowercase
///   2. strip a known harness prefix (`opencode/`, `kimi-code/`, …) ONLY when
///      the remainder is a recognized agent id pattern (trinity numerals,
///      `fi-NNN`, `a-forge`). Garbage remainders (e.g. `codex:/root`) stay.
///   3. `agent/subsystem` lanes (e.g. `333-agi/memory-helix`) stay DISTINCT —
///      they are real lanes, not spelling shards.
pub fn canonical_actor_id(raw: &str) -> String {
    let mut s = raw.trim().to_lowercase();

    const HARNESS_PREFIXES: &[&str] = &[
        "opencode/",
        "openclaw/",
        "kimi-code/",
        "claude-code/",
        "qwen-code/",
        "grok-build/",
        "antigravity/",
        "codex:",
        "hermes/",
    ];

    fn is_agent_id(rem: &str) -> bool {
        if rem.is_empty() || rem.starts_with('/') {
            return false;
        }
        // trinity/cognitive numerals: 000-999 bands (333-agi, 555-asi, …)
        for band in [
            "000", "111", "222", "333", "444", "555", "666", "777", "888", "999",
        ] {
            if rem.starts_with(band) && rem.len() >= 7 {
                return true;
            }
        }
        // federation instance ids: fi-002, fi-008, …
        if rem.len() >= 6 && rem.starts_with("fi-") && rem[3..].chars().all(|c| c.is_ascii_digit())
        {
            return true;
        }
        // organs that appear as harness-invoked actors
        matches!(
            rem,
            "a-forge" | "arifos" | "arifflow" | "well" | "geox" | "wealth" | "chron" | "aaa"
        )
    }

    // loop-strip: handle at most two stacked prefixes (e.g. hermes/opencode/x)
    for _ in 0..2 {
        let mut stripped = false;
        for p in HARNESS_PREFIXES {
            if let Some(rest) = s.strip_prefix(p)
                && is_agent_id(rest)
            {
                s = rest.to_string();
                stripped = true;
                break;
            }
        }
        if !stripped {
            break;
        }
    }
    s
}

pub fn verify_chain(receipts: &[FlowReceipt]) -> Result<(), String> {
    if receipts.is_empty() {
        return Err("Empty receipt chain".to_string());
    }

    // First receipt must have no previous hash
    if receipts[0].previous_receipt_hash.is_some() {
        return Err(format!(
            "First receipt must have no previous hash, but got: {}",
            receipts[0].previous_receipt_hash.as_ref().unwrap()
        ));
    }

    for i in 1..receipts.len() {
        let expected_hash = receipts[i - 1].hash();
        let actual_hash = receipts[i]
            .previous_receipt_hash
            .as_ref()
            .ok_or_else(|| {
                format!(
                    "Receipt {} (step {}) has no previous hash, but is not the first receipt (index {})",
                    receipts[i].receipt_id, receipts[i].step_number, i
                )
            })?;

        if *actual_hash != expected_hash {
            return Err(format!(
                "Chain break at receipt {} (step {}): expected hash {}, got {}",
                receipts[i].receipt_id, receipts[i].step_number, expected_hash, actual_hash
            ));
        }
    }

    Ok(())
}

// ── Receipt Store ────────────────────────────────────────────────────────

/// A simple in-memory store for flow receipts in a session.
///
/// Maintains chain order and provides FQ computation.
#[derive(Debug, Clone)]
pub struct ReceiptStore {
    receipts: Vec<FlowReceipt>,
    max_receipts: usize,
}

impl ReceiptStore {
    /// Create a new receipt store with a maximum capacity.
    pub fn new(max_receipts: usize) -> Self {
        Self {
            receipts: Vec::with_capacity(max_receipts.min(1000)),
            max_receipts,
        }
    }

    /// Push a receipt bypassing chain validation — for monitoring/observability.
    pub fn push_force(&mut self, receipt: FlowReceipt) {
        if self.receipts.len() >= self.max_receipts {
            self.receipts.remove(0);
        }
        self.receipts.push(receipt);
    }

    /// Push a receipt with chain-aware validation (multi-session safe).
    ///
    /// [OBS] 2026-08-10 — replaces push_force in daemon ingest to catch malformed hash chains
    /// without requiring all clients to track chains. Acceptance rules:
    ///
    /// 0. CM-1 (2026-09-19) — explanatory-class gate (F2/F3): an
    ///    execution-class receipt (Execute | Seal | Merge) whose declared
    ///    `explanation_class` is NARRATIVE or UNCLASSIFIED is REFUSED and
    ///    reported under the named code `F3_EXPLANATION_CLASS_INELIGIBLE`.
    ///    Legacy receipts (no `explanation_class`, no `explanation_schema`)
    ///    are observed as `LEGACY_UNTAGGED` and accepted — stored history is
    ///    never retro-invalidated. `push_force` (startup replay /
    ///    observability) deliberately bypasses this gate.
    /// 1. If receipt has `previous_receipt_hash`, search store for a receipt whose hash
    ///    equals that value. Found → accept (chain valid). Not found → reject.
    /// 2. If receipt has no `previous_receipt_hash` → accept (new chain start, multi-session compatible).
    pub fn push_chain_aware(&mut self, receipt: FlowReceipt) -> Result<(), String> {
        // Rule 0 — explanatory-class gate. Cheap, local, no store lookups:
        // evaluated before chain checks so the refusal is never masked.
        let gate = receipt.explanation_gate();
        if gate.is_refused() {
            return Err(format!(
                "{}: {} (receipt {}, actor {}, step {}, class {})",
                gate.code
                    .as_deref()
                    .unwrap_or(FLOW_CODE_EXPLANATION_CLASS_INELIGIBLE),
                gate.reason,
                receipt.receipt_id,
                receipt.actor_id,
                receipt.step_type,
                gate.explanation_class
                    .map(|c| c.code())
                    .unwrap_or("UNKNOWN"),
            ));
        }
        if let Some(ref prev_hash) = receipt.previous_receipt_hash {
            // Client claims this is chained — verify the predecessor exists in our store.
            let found = self.receipts.iter().any(|r| r.hash() == *prev_hash);
            if !found {
                return Err(format!(
                    "Chain-aware reject: previous_receipt_hash {} not found in store ({} receipts). \
                     Accepting only: (a) receipts with no previous hash (new chain), or \
                     (b) receipts whose previous hash matches a stored receipt.",
                    prev_hash,
                    self.receipts.len()
                ));
            }
        }
        // RG-PH (2026-09-13): cryptographic causal-edge verification. When the
        // client binds parent content hashes, each claim is checked against
        // the stored parent's canonical jcs_body_hash. A mismatch means the
        // edge points at different content than it was created against —
        // reject: a false "because" is worse than no edge.
        if !receipt.parent_receipt_hashes.is_empty() {
            if receipt.parent_receipt_hashes.len() != receipt.parent_receipt_ids.len() {
                return Err(format!(
                    "Causal-edge reject: parent_receipt_hashes has {} entries but \
                     parent_receipt_ids has {} — must be 1:1",
                    receipt.parent_receipt_hashes.len(),
                    receipt.parent_receipt_ids.len()
                ));
            }
            for (pid, claimed) in receipt
                .parent_receipt_ids
                .iter()
                .zip(receipt.parent_receipt_hashes.iter())
            {
                let parent = self
                    .receipts
                    .iter()
                    .find(|r| r.receipt_id.to_string() == *pid);
                let Some(parent) = parent else {
                    // Parent outside the in-memory window — cannot verify.
                    // Accept with a logged gap rather than reject: the edge
                    // stays queryable; verification simply didn't happen.
                    eprintln!(
                        "[arifFlow] WARN: causal-edge parent {} not in store window — \
                         hash claim unverifiable, accepted unverified",
                        pid
                    );
                    continue;
                };
                let actual = parent
                    .jcs_body_hash
                    .clone()
                    .or_else(|| parent.compute_jcs_body_hash().ok());
                match actual {
                    Some(ref h) if h == claimed => {}
                    Some(ref h) => {
                        return Err(format!(
                            "Causal-edge reject: parent {} content hash mismatch — \
                             claimed {}, actual {}. The edge binds content; refusing \
                             to record a false 'because'.",
                            pid, claimed, h
                        ));
                    }
                    None => {
                        eprintln!(
                            "[arifFlow] WARN: causal-edge parent {} unhashable \
                             (schema-discipline violation in parent) — accepted unverified",
                            pid
                        );
                    }
                }
            }
        }
        // SEQ-N (2026-09-13): belief-death verification. A supersession claim
        // binds the TARGET's content hash — a forged death (claiming to kill
        // content that isn't there) is rejected exactly like a forged parent.
        if !receipt.supersedes_receipt_ids.is_empty() {
            if !receipt.supersedes_receipt_hashes.is_empty()
                && receipt.supersedes_receipt_hashes.len() != receipt.supersedes_receipt_ids.len()
            {
                return Err(format!(
                    "Supersession reject: supersedes_receipt_hashes has {} entries but \
                     supersedes_receipt_ids has {} — must be 1:1",
                    receipt.supersedes_receipt_hashes.len(),
                    receipt.supersedes_receipt_ids.len()
                ));
            }
            let self_id = receipt.receipt_id.to_string();
            if receipt.supersedes_receipt_ids.iter().any(|t| t == &self_id) {
                return Err("Supersession reject: a receipt cannot supersede itself".to_string());
            }
            for (tid, claimed) in receipt
                .supersedes_receipt_ids
                .iter()
                .zip(receipt.supersedes_receipt_hashes.iter())
            {
                if tid == &self_id {
                    return Err(
                        "Supersession reject: a receipt cannot supersede itself".to_string()
                    );
                }
                let target = self
                    .receipts
                    .iter()
                    .find(|r| r.receipt_id.to_string() == *tid);
                let Some(target) = target else {
                    eprintln!(
                        "[arifFlow] WARN: supersession target {} not in store window — \
                         hash claim unverifiable, accepted unverified",
                        tid
                    );
                    continue;
                };
                let actual = target
                    .jcs_body_hash
                    .clone()
                    .or_else(|| target.compute_jcs_body_hash().ok());
                match actual {
                    Some(ref h) if h == claimed => {}
                    Some(ref h) => {
                        return Err(format!(
                            "Supersession reject: target {} content hash mismatch — \
                             claimed {}, actual {}. The death edge binds content; refusing \
                             to record a false death.",
                            tid, claimed, h
                        ));
                    }
                    None => {
                        eprintln!(
                            "[arifFlow] WARN: supersession target {} unhashable — \
                             accepted unverified",
                            tid
                        );
                    }
                }
            }
        }
        // Either no hash (new chain) or hash matched → accept.
        if self.receipts.len() >= self.max_receipts {
            self.receipts.remove(0);
        }
        self.receipts.push(receipt);
        Ok(())
    }

    /// Push a receipt with chain-aware validation AND durable `receipt_id` idempotency.
    ///
    /// - If `receipt_id` is already stored with the same canonical content fingerprint,
    ///   returns `Ok(PushOutcome::IdempotentDuplicate { existing_hash })` with zero
    ///   mutation (no duplicate storage, no FQ inflation).
    /// - If `receipt_id` is already stored with a DIFFERENT content fingerprint, returns
    ///   `Err(PushError::ReplayConflict { .. })` leaving the original receipt intact.
    /// - Otherwise delegates to [`Self::push_chain_aware`] and returns `Ok(PushOutcome::Accepted)`.
    pub fn push_chain_aware_idempotent(
        &mut self,
        receipt: FlowReceipt,
    ) -> Result<PushOutcome, PushError> {
        if let Some(existing) = self
            .receipts
            .iter()
            .find(|r| r.receipt_id == receipt.receipt_id)
        {
            let existing_hash = receipt_canonical_fingerprint(existing);
            let incoming_hash = receipt_canonical_fingerprint(&receipt);
            if existing_hash == incoming_hash {
                return Ok(PushOutcome::IdempotentDuplicate { existing_hash });
            }
            return Err(PushError::ReplayConflict {
                receipt_id: receipt.receipt_id.to_string(),
                existing_hash,
                incoming_hash,
            });
        }
        self.push_chain_aware(receipt)
            .map(|()| PushOutcome::Accepted)
            .map_err(PushError::ChainInvalid)
    }

    pub fn push(&mut self, receipt: FlowReceipt) -> Result<(), String> {
        // Validate chain continuity
        if let Some(last) = self.receipts.last() {
            let expected_hash = last.hash();
            match &receipt.previous_receipt_hash {
                Some(h) if h == &expected_hash => { /* OK */ }
                Some(h) => {
                    return Err(format!(
                        "Chain continuity violation: expected prev hash {}, got {}",
                        expected_hash, h
                    ));
                }
                None => {
                    return Err(
                        "Chain continuity violation: chained receipt has no previous hash"
                            .to_string(),
                    );
                }
            }
        } else if receipt.previous_receipt_hash.is_some() {
            return Err("First receipt in store must have no previous hash".to_string());
        }

        // Enforce capacity
        if self.receipts.len() >= self.max_receipts {
            self.receipts.remove(0); // drop oldest
        }

        self.receipts.push(receipt);
        Ok(())
    }

    /// Get all receipts in the store.
    pub fn all(&self) -> &[FlowReceipt] {
        &self.receipts
    }

    /// Get the last N receipts (sliding window).
    pub fn last_n(&self, n: usize) -> &[FlowReceipt] {
        let len = self.receipts.len();
        let start = len.saturating_sub(n);
        &self.receipts[start..]
    }

    /// Compute the Flow Quotient over the last N receipts.
    pub fn flow_quotient(&self, window: usize) -> FlowQuotient {
        let window_receipts = self.last_n(window);
        // The T0 definitional split is published from FlowQuotient::compute's own
        // initializer (t0_execute_count, t0_verify_count, quotient_all_steps) —
        // it is a property of the window, not of this caller.
        FlowQuotient::compute(window_receipts)
    }

    /// Get the number of receipts stored.
    pub fn len(&self) -> usize {
        self.receipts.len()
    }

    /// Returns true if the store is empty.
    pub fn is_empty(&self) -> bool {
        self.receipts.is_empty()
    }

    /// Verify the entire stored chain.
    pub fn verify_chain(&self) -> Result<(), String> {
        verify_chain(&self.receipts)
    }
}

impl Default for ReceiptStore {
    fn default() -> Self {
        Self::new(1000)
    }
}

/// Outcome of an idempotent chain-aware receipt ingestion (ZEN-001 T8, 2026-12-27).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PushOutcome {
    /// New receipt passed validation and was appended to the store.
    Accepted,
    /// Same `receipt_id` with identical canonical content hash was already stored.
    /// Callers MUST NOT re-persist, re-seal, or re-ingest into the enforcer.
    IdempotentDuplicate { existing_hash: String },
}

/// Error returned by [`ReceiptStore::push_chain_aware_idempotent`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PushError {
    /// Validation, explanatory-class, chain-link, causal-edge, or supersession failure.
    ChainInvalid(String),
    /// Same `receipt_id` already exists with a DIFFERENT canonical content hash.
    /// Original stored receipt is preserved untouched.
    ReplayConflict {
        receipt_id: String,
        existing_hash: String,
        incoming_hash: String,
    },
}

impl fmt::Display for PushError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PushError::ChainInvalid(msg) => write!(f, "{}", msg),
            PushError::ReplayConflict {
                receipt_id,
                existing_hash,
                incoming_hash,
            } => write!(
                f,
                "Replay conflict for receipt_id {}: existing hash {}, incoming hash {}",
                receipt_id, existing_hash, incoming_hash
            ),
        }
    }
}

/// Compute the canonical content fingerprint used for replay idempotency.
/// Prefers `jcs_body_hash` when stamped (or computable); falls back to `receipt.hash()`.
pub fn receipt_canonical_fingerprint(receipt: &FlowReceipt) -> String {
    receipt
        .jcs_body_hash
        .clone()
        .or_else(|| receipt.compute_jcs_body_hash().ok())
        .unwrap_or_else(|| receipt.hash())
}

// ── Backward Compatibility Types ─────────────────────────────────────────
// These bridge the sibling subagent's channel.rs/scheduler.rs code
// (written in parallel with the old FlowReceipt API) to the new v1 API.

/// Legacy alias — maps to EpistemicLabel.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum EpistemicTag {
    Observation,
    Derivation,
    Interpretation,
    Specification,
    Unclassified,
}

impl From<EpistemicTag> for EpistemicLabel {
    fn from(tag: EpistemicTag) -> Self {
        match tag {
            EpistemicTag::Observation => EpistemicLabel::Observation,
            EpistemicTag::Derivation => EpistemicLabel::Derivation,
            EpistemicTag::Interpretation => EpistemicLabel::Interpretation,
            EpistemicTag::Specification => EpistemicLabel::Specification,
            EpistemicTag::Unclassified => EpistemicLabel::Observation, // default
        }
    }
}

/// Legacy governance overlay — carried alongside FlowReceipt.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GovernanceOverlay {
    pub floor_verdict: FloorVerdict,
    pub cooling: CoolingDecision,
}

impl GovernanceOverlay {
    pub fn none() -> Self {
        Self {
            floor_verdict: FloorVerdict::Pass,
            cooling: CoolingDecision::None,
        }
    }
}

/// Legacy Agentic Flow Quotient metric — replaced by FlowQuotient.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AFQMetric {
    pub flow_quotient: f64,
    pub execution_steps: u64,
    pub governance_steps: u64,
    pub execute_count: u64,
    pub verify_count: u64,
    pub afq: f64,
    pub verdict: String,
}

impl AFQMetric {
    pub fn compute(receipts: &[FlowReceipt]) -> Self {
        let fq = FlowQuotient::compute(receipts);
        Self {
            flow_quotient: fq.quotient.unwrap_or(0.0),
            execution_steps: fq.execute_count as u64,
            governance_steps: fq.verify_count as u64,
            execute_count: fq.execute_count as u64,
            verify_count: fq.verify_count as u64,
            afq: fq.quotient.unwrap_or(0.0),
            verdict: fq.verdict.to_string(),
        }
    }

    /// Legacy constructor — bridges old scheduler.rs call site.
    pub fn new(execution_steps: u64, governance_steps: u64) -> Self {
        let quotient = if governance_steps == 0 {
            f64::MAX
        } else {
            execution_steps as f64 / governance_steps as f64
        };
        Self {
            flow_quotient: quotient,
            execution_steps,
            governance_steps,
            execute_count: execution_steps,
            verify_count: governance_steps,
            afq: quotient,
            verdict: if quotient > 3.0 {
                "OPTIMAL"
            } else if quotient > 1.0 {
                "BALANCED"
            } else if quotient > 0.5 {
                "WATCHING"
            } else {
                "STUCK"
            }
            .to_string(),
        }
    }

    /// Legacy diagnosis — returns the verdict string.
    pub fn diagnosis(&self) -> &str {
        &self.verdict
    }
}

impl Default for AFQMetric {
    fn default() -> Self {
        Self {
            flow_quotient: 0.0,
            execution_steps: 0,
            governance_steps: 0,
            execute_count: 0,
            verify_count: 0,
            afq: 0.0,
            verdict: "UNKNOWN".to_string(),
        }
    }
}

/// Legacy receipt chain alias — ordered list of receipts.
pub type ReceiptChain = Vec<FlowReceipt>;

impl FlowReceipt {
    /// Legacy constructor — bridges old channel.rs API to new FlowReceipt v1.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        _payload_bytes: &[u8],
        _epoch: u64,
        _lease_id: uuid::Uuid,
        actor_id: &str,
        _cc_id: uuid::Uuid,
        _parent_receipt_id: Option<uuid::Uuid>,
        epistemic_tag: EpistemicTag,
        _state_root: MerkleRoot,
        _governance: GovernanceOverlay,
        _afq: AFQMetric,
    ) -> Self {
        Self::new_first(
            actor_id,
            "legacy-session",
            StepType::Execute,
            epistemic_tag.into(),
            0,
        )
    }
}

// ── Tests ────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    // ── canonical_actor_id (2026-10-15) ──────────────────────────────────

    #[test]
    fn canonical_folds_case_and_whitespace() {
        assert_eq!(canonical_actor_id("  333-AGI "), "333-agi");
        assert_eq!(canonical_actor_id("555-ASI"), "555-asi");
        assert_eq!(canonical_actor_id("A-FORGE"), "a-forge");
        assert_eq!(canonical_actor_id("FI-002"), "fi-002");
        assert_eq!(canonical_actor_id("CODEX"), "codex");
    }

    #[test]
    fn canonical_strips_known_harness_prefixes() {
        assert_eq!(canonical_actor_id("opencode/333-AGI"), "333-agi");
        assert_eq!(canonical_actor_id("kimi-code/FI-008"), "fi-008");
        assert_eq!(canonical_actor_id("qwen-code/FI-003"), "fi-003");
        assert_eq!(canonical_actor_id("grok-build/FI-007"), "fi-007");
        assert_eq!(canonical_actor_id("HERMES/555-ASI"), "555-asi");
        assert_eq!(canonical_actor_id("openclaw/FI-017"), "fi-017");
    }

    #[test]
    fn canonical_keeps_subsystem_lanes_distinct() {
        // agent/subsystem lanes are real distinct lanes — NOT folded
        assert_eq!(
            canonical_actor_id("333-AGI/memory-helix"),
            "333-agi/memory-helix"
        );
        assert_eq!(
            canonical_actor_id("333-agi/memory-helix"),
            "333-agi/memory-helix"
        );
    }

    #[test]
    fn canonical_does_not_strip_garbage_remainders() {
        // "codex:/root" — remainder after prefix is a path, not an agent id
        assert_eq!(canonical_actor_id("codex:/root"), "codex:/root");
        // unknown harness stays intact
        assert_eq!(canonical_actor_id("some-random/agent"), "some-random/agent");
    }

    use std::path::Path;

    #[test]
    fn test_create_first_receipt() {
        let r = FlowReceipt::new_first(
            "a-forge",
            "session-123",
            StepType::Execute,
            EpistemicLabel::Observation,
            1_000_000,
        );
        assert_eq!(r.actor_id, "a-forge");
        assert_eq!(r.session_id, "session-123");
        assert_eq!(r.step_type, StepType::Execute);
        assert_eq!(r.epistemic_label, EpistemicLabel::Observation);
        assert!(r.previous_receipt_hash.is_none());
        assert_eq!(r.step_number, 0);
    }

    #[test]
    fn test_create_chained_receipt() {
        let r1 = FlowReceipt::new_first(
            "a-forge",
            "session-123",
            StepType::Execute,
            EpistemicLabel::Observation,
            1_000_000,
        );
        let r2 = FlowReceipt::new_chained(
            &r1,
            "a-forge",
            "session-123",
            StepType::Verify,
            EpistemicLabel::Derivation,
            500_000,
        );

        assert!(r2.previous_receipt_hash.is_some());
        assert_eq!(r2.step_number, 1);
        assert_eq!(r2.step_type, StepType::Verify);

        // Hash matches
        let expected_hash = r1.hash();
        assert_eq!(r2.previous_receipt_hash.unwrap(), expected_hash);
    }

    #[test]
    fn test_receipt_hash_deterministic() {
        let r1 = FlowReceipt::new_first(
            "a-forge",
            "session-123",
            StepType::Execute,
            EpistemicLabel::Observation,
            1_000_000,
        );
        let hash1 = r1.hash();
        let hash2 = r1.hash();
        assert_eq!(hash1, hash2);
    }

    #[test]
    fn test_verify_chain_valid() {
        let mut receipts = Vec::new();
        let r1 = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            100,
        );
        receipts.push(r1.clone());

        let r2 = FlowReceipt::new_chained(
            &r1,
            "agent",
            "s1",
            StepType::Verify,
            EpistemicLabel::Derivation,
            50,
        );
        receipts.push(r2.clone());

        let r3 = FlowReceipt::new_chained(
            &r2,
            "agent",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            200,
        );
        receipts.push(r3);

        assert!(verify_chain(&receipts).is_ok());
    }

    #[test]
    fn test_verify_chain_break() {
        let mut receipts = Vec::new();
        let r1 = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            100,
        );
        receipts.push(r1);

        // Manually create a receipt with wrong hash
        let broken = FlowReceipt {
            previous_receipt_hash: Some("deadbeef".to_string()),
            ..FlowReceipt::new_chained(
                &receipts[0],
                "agent",
                "s1",
                StepType::Execute,
                EpistemicLabel::Observation,
                100,
            )
        };
        receipts.push(broken);

        assert!(verify_chain(&receipts).is_err());
    }

    #[test]
    fn test_verify_chain_empty() {
        assert!(verify_chain(&[]).is_err());
    }

    #[test]
    fn test_tri_witness_votes() {
        let votes = TriWitnessVotes::new(0.9, 0.8, 0.95).unwrap();
        assert!((votes.nash_score() - 0.684).abs() < 0.001);
        assert!(!votes.meets_f3_threshold()); // 0.684 < 0.75
    }

    #[test]
    fn test_tri_witness_f3_pass() {
        let votes = TriWitnessVotes::new(1.0, 0.9, 0.95).unwrap();
        assert!(votes.meets_f3_threshold()); // 0.855 >= 0.75
    }

    #[test]
    fn test_tri_witness_invalid_range() {
        assert!(TriWitnessVotes::new(1.5, 0.5, 0.5).is_err());
        assert!(TriWitnessVotes::new(0.5, -0.1, 0.5).is_err());
    }

    // ── Flow Quotient v2.1 Tests ────────────────────────────────────────────

    #[test]
    fn test_fq_v21_optimal() {
        // 5 exec + 5 verify → quotient = 5/5 = 1.0 → OPTIMAL
        let mut store = ReceiptStore::new(100);
        for _ in 0..5 {
            store.push_force(FlowReceipt::new_first(
                "agent",
                "s1",
                StepType::Execute,
                EpistemicLabel::Observation,
                1_000_000,
            ));
        }
        for _ in 0..5 {
            store.push_force(FlowReceipt::new_first(
                "agent",
                "s1",
                StepType::Verify,
                EpistemicLabel::Derivation,
                500_000,
            ));
        }
        let fq = store.flow_quotient(20);
        assert_eq!(fq.verdict, FlowVerdict::Optimal);
        assert_eq!(fq.quotient, Some(1.0));
    }

    #[test]
    fn test_fq_v21_flowing() {
        // 4 exec + 3 verify → quotient = 3/4 = 0.75 → FLOWING
        let mut store = ReceiptStore::new(100);
        for _ in 0..4 {
            store.push_force(FlowReceipt::new_first(
                "agent",
                "s1",
                StepType::Execute,
                EpistemicLabel::Observation,
                1_000_000,
            ));
        }
        for _ in 0..3 {
            store.push_force(FlowReceipt::new_first(
                "agent",
                "s1",
                StepType::Verify,
                EpistemicLabel::Derivation,
                500_000,
            ));
        }
        let fq = store.flow_quotient(20);
        assert_eq!(fq.verdict, FlowVerdict::Flowing);
        assert_eq!(fq.quotient, Some(0.75));
    }

    #[test]
    fn test_fq_v21_stuck() {
        // 5 exec + 2 verify → quotient = 2/5 = 0.4 → STUCK
        let mut store = ReceiptStore::new(100);
        for _ in 0..5 {
            store.push_force(FlowReceipt::new_first(
                "agent",
                "s1",
                StepType::Execute,
                EpistemicLabel::Observation,
                1_000_000,
            ));
        }
        for _ in 0..2 {
            store.push_force(FlowReceipt::new_first(
                "agent",
                "s1",
                StepType::Verify,
                EpistemicLabel::Derivation,
                500_000,
            ));
        }
        let fq = store.flow_quotient(20);
        assert_eq!(fq.verdict, FlowVerdict::Stuck);
        assert_eq!(fq.quotient, Some(0.4));
    }

    #[test]
    fn test_fq_v21_burning() {
        // 21 exec + 2 verify → quotient = 2/21 ≈ 0.095 → BURNING
        let mut store = ReceiptStore::new(100);
        for _ in 0..21 {
            store.push_force(FlowReceipt::new_first(
                "agent",
                "s1",
                StepType::Execute,
                EpistemicLabel::Observation,
                1_000_000,
            ));
        }
        for _ in 0..2 {
            store.push_force(FlowReceipt::new_first(
                "agent",
                "s1",
                StepType::Verify,
                EpistemicLabel::Derivation,
                500_000,
            ));
        }
        let fq = store.flow_quotient(50);
        assert_eq!(fq.verdict, FlowVerdict::Burning);
        assert!(fq.quotient.unwrap() < 0.1);
    }

    #[test]
    fn test_fq_v21_unknown_no_verify() {
        // 3 exec + 0 verify → UNKNOWN (undefined quotient)
        let mut store = ReceiptStore::new(100);
        for _ in 0..3 {
            store.push_force(FlowReceipt::new_first(
                "agent",
                "s1",
                StepType::Execute,
                EpistemicLabel::Observation,
                1_000_000,
            ));
        }
        let fq = store.flow_quotient(20);
        assert_eq!(fq.verdict, FlowVerdict::Unknown);
        assert_eq!(fq.quotient, None);
    }

    #[test]
    fn test_fq_v21_caution_single_verify() {
        // 3 exec + 1 verify → CAUTION (verify < 2)
        let mut store = ReceiptStore::new(100);
        for _ in 0..3 {
            store.push_force(FlowReceipt::new_first(
                "agent",
                "s1",
                StepType::Execute,
                EpistemicLabel::Observation,
                1_000_000,
            ));
        }
        store.push_force(FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Verify,
            EpistemicLabel::Derivation,
            500_000,
        ));
        let fq = store.flow_quotient(20);
        assert_eq!(fq.verdict, FlowVerdict::Caution);
        assert_eq!(fq.quotient, None);
    }

    #[test]
    fn test_fq_v21_empty() {
        let store = ReceiptStore::new(100);
        let fq = store.flow_quotient(20);
        assert_eq!(fq.verdict, FlowVerdict::Unknown);
        assert_eq!(fq.quotient, None);
    }

    #[test]
    fn test_receipt_store_push_validates_chain() {
        let mut store = ReceiptStore::new(100);

        let r1 = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            100,
        );
        assert!(store.push(r1).is_ok());

        let r2 = FlowReceipt::new_chained(
            store.all().last().unwrap(),
            "agent",
            "s1",
            StepType::Verify,
            EpistemicLabel::Derivation,
            50,
        );
        assert!(store.push(r2).is_ok());

        // Push a broken receipt
        let broken = FlowReceipt {
            previous_receipt_hash: Some("badhash".to_string()),
            ..FlowReceipt::new_first(
                "agent",
                "s1",
                StepType::Execute,
                EpistemicLabel::Observation,
                100,
            )
        };
        assert!(store.push(broken).is_err());
    }

    #[test]
    fn test_receipt_store_default_capacity() {
        let store = ReceiptStore::default();
        assert_eq!(store.max_receipts, 1000);
    }

    #[test]
    fn test_receipt_store_enforces_max() {
        let mut store = ReceiptStore::new(3);
        let r1 = FlowReceipt::new_first(
            "a",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            10,
        );
        store.push(r1).unwrap();
        let r2 = FlowReceipt::new_chained(
            store.all().last().unwrap(),
            "a",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            10,
        );
        store.push(r2).unwrap();
        let r3 = FlowReceipt::new_chained(
            store.all().last().unwrap(),
            "a",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            10,
        );
        store.push(r3).unwrap();

        assert_eq!(store.len(), 3);

        // Push 4th — oldest should drop
        let r4 = FlowReceipt::new_chained(
            store.all().last().unwrap(),
            "a",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            10,
        );
        store.push(r4).unwrap();
        assert_eq!(store.len(), 3);
    }

    // ── push_chain_aware tests (Fix 2 — 2026-08-10) ──────────────────────

    // ── RG-PH tests (2026-09-13) — cryptographically-chained causal edges ──

    fn rgph_pair() -> (FlowReceipt, FlowReceipt) {
        let parent = FlowReceipt::new_first(
            "rgph-test",
            "s-rgph",
            StepType::Execute,
            EpistemicLabel::Observation,
            10,
        );
        let child = FlowReceipt::new_first(
            "rgph-test",
            "s-rgph",
            StepType::Verify,
            EpistemicLabel::Observation,
            5,
        );
        (parent, child)
    }

    #[test]
    fn rgph_stamp_roundtrip_is_stable() {
        // Exclusion rule: setting jcs_body_hash must not change its own
        // recomputation (self-reference impossible, exclusion is the contract).
        let (parent, _) = rgph_pair();
        let h1 = parent.compute_jcs_body_hash().unwrap();
        let mut stamped = parent.clone();
        stamped.jcs_body_hash = Some(h1.clone());
        let h2 = stamped.compute_jcs_body_hash().unwrap();
        assert_eq!(h1, h2);
        assert_eq!(h1.len(), 64);
        assert!(h1.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn rgph_causal_edge_happy_path() {
        let (mut parent, child) = rgph_pair();
        let pid = parent.receipt_id.to_string();
        let ph = parent.compute_jcs_body_hash().unwrap();
        parent.jcs_body_hash = Some(ph.clone());

        let mut store = ReceiptStore::new(100);
        store.push_chain_aware(parent.clone()).unwrap();

        let bound = child.with_causal_parents(vec![pid], vec![ph.clone()]);
        assert!(store.push_chain_aware(bound.clone()).is_ok());
        let stored = store.receipts.last().unwrap();
        assert_eq!(stored.parent_receipt_hashes, vec![ph]);
    }

    #[test]
    fn rgph_causal_edge_tamper_rejected() {
        let (mut parent, child) = rgph_pair();
        let pid = parent.receipt_id.to_string();
        parent.jcs_body_hash = Some(parent.compute_jcs_body_hash().unwrap());

        let mut store = ReceiptStore::new(100);
        store.push_chain_aware(parent).unwrap();

        let forged = child.with_causal_parents(
            vec![pid],
            vec!["deadbeef".repeat(8)], // claims content that isn't the parent's
        );
        let err = store.push_chain_aware(forged).unwrap_err();
        assert!(err.contains("refusing to record a false"), "{err}");
        assert_eq!(store.len(), 1, "forged child must not be stored");
    }

    #[test]
    fn rgph_causal_edge_length_mismatch_rejected() {
        let (parent, child) = rgph_pair();
        let pid = parent.receipt_id.to_string();
        let mut store = ReceiptStore::new(100);
        store.push_chain_aware(parent).unwrap();
        let bad = child.with_causal_parents(vec![pid, "other".into()], vec!["x".into()]);
        let err = store.push_chain_aware(bad).unwrap_err();
        assert!(err.contains("1:1"), "{err}");
    }

    #[test]
    fn rgph_legacy_ids_only_still_accepted() {
        // Compat path: RG-1.5 emitters send ids without hashes.
        let (parent, child) = rgph_pair();
        let pid = parent.receipt_id.to_string();
        let mut store = ReceiptStore::new(100);
        store.push_chain_aware(parent).unwrap();
        let legacy = child.with_causal_parents(vec![pid], Vec::new());
        assert!(store.push_chain_aware(legacy).is_ok());
    }

    #[test]
    fn rgph_client_stamp_is_recomputed_not_trusted() {
        // Same receipt content, two different lying client stamps → the
        // canonical hash depends only on content, never on the field itself.
        let (parent, _) = rgph_pair();
        let mut liar = parent.clone();
        liar.jcs_body_hash = Some("0".repeat(64));
        assert_eq!(
            liar.compute_jcs_body_hash().unwrap(),
            parent.compute_jcs_body_hash().unwrap()
        );
    }

    // ── SEQ-N supersession tests (2026-09-13) — belief death ─────────────

    #[test]
    fn seqn_supersede_happy_path() {
        let (mut belief, _) = rgph_pair();
        let bid = belief.receipt_id.to_string();
        let bh = belief.compute_jcs_body_hash().unwrap();
        belief.jcs_body_hash = Some(bh.clone());

        let mut store = ReceiptStore::new(100);
        store.push_chain_aware(belief).unwrap();

        let killer = FlowReceipt::new_first(
            "rgph-test",
            "s-rgph",
            StepType::Execute,
            EpistemicLabel::Derivation,
            1,
        )
        .with_supersedes(vec![bid], vec![bh]);
        assert!(store.push_chain_aware(killer).is_ok());
        assert_eq!(
            store.receipts.last().unwrap().supersedes_receipt_ids.len(),
            1
        );
    }

    #[test]
    fn seqn_forged_death_rejected() {
        let (mut belief, _) = rgph_pair();
        let bid = belief.receipt_id.to_string();
        belief.jcs_body_hash = Some(belief.compute_jcs_body_hash().unwrap());
        let mut store = ReceiptStore::new(100);
        store.push_chain_aware(belief).unwrap();

        let forged = FlowReceipt::new_first(
            "rgph-test",
            "s-rgph",
            StepType::Execute,
            EpistemicLabel::Derivation,
            1,
        )
        .with_supersedes(vec![bid], vec!["e".repeat(64)]);
        let err = store.push_chain_aware(forged).unwrap_err();
        assert!(err.contains("refusing to record a false death"), "{err}");
        assert_eq!(store.len(), 1);
    }

    #[test]
    fn seqn_self_supersede_rejected() {
        let (belief, _) = rgph_pair();
        let mut store = ReceiptStore::new(100);
        // not stored yet — self-check fires before lookup
        let bid = belief.receipt_id.to_string();
        let self_killer = belief.with_supersedes(vec![bid], Vec::new());
        let err = store.push_chain_aware(self_killer).unwrap_err();
        assert!(err.contains("cannot supersede itself"), "{err}");
    }

    #[test]
    fn seqn_supersede_length_mismatch_rejected() {
        let (mut belief, _) = rgph_pair();
        let bid = belief.receipt_id.to_string();
        belief.jcs_body_hash = Some(belief.compute_jcs_body_hash().unwrap());
        let mut store = ReceiptStore::new(100);
        store.push_chain_aware(belief).unwrap();
        let bad = FlowReceipt::new_first(
            "rgph-test",
            "s-rgph",
            StepType::Execute,
            EpistemicLabel::Derivation,
            1,
        )
        .with_supersedes(vec![bid, "other".into()], vec!["x".into()]);
        let err = store.push_chain_aware(bad).unwrap_err();
        assert!(err.contains("1:1"), "{err}");
    }

    #[test]
    fn seqn_supersede_legacy_ids_only_accepted() {
        let (belief, _) = rgph_pair();
        let bid = belief.receipt_id.to_string();
        let mut store = ReceiptStore::new(100);
        store.push_chain_aware(belief).unwrap();
        let legacy = FlowReceipt::new_first(
            "rgph-test",
            "s-rgph",
            StepType::Execute,
            EpistemicLabel::Derivation,
            1,
        )
        .with_supersedes(vec![bid], Vec::new());
        assert!(store.push_chain_aware(legacy).is_ok());
    }

    #[test]
    fn test_push_chain_aware_accepts_no_previous_hash() {
        // [OBS] Receipt with no previous_receipt_hash → accepted (new chain start, multi-session safe)
        let mut store = ReceiptStore::new(100);
        let r = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            100,
        );
        assert!(store.push_chain_aware(r).is_ok());
        assert_eq!(store.len(), 1);
    }

    #[test]
    fn test_push_chain_aware_accepts_valid_previous_hash() {
        // [OBS] Receipt with valid previous_receipt_hash pointing to existing receipt → accepted
        let mut store = ReceiptStore::new(100);
        let r1 = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            100,
        );
        store.push_chain_aware(r1.clone()).unwrap();

        let r2 = FlowReceipt::new_chained(
            &r1,
            "agent",
            "s1",
            StepType::Verify,
            EpistemicLabel::Derivation,
            50,
        );
        assert!(store.push_chain_aware(r2).is_ok());
        assert_eq!(store.len(), 2);
    }

    #[test]
    fn test_push_chain_aware_rejects_invalid_previous_hash() {
        // [OBS] Receipt with previous_receipt_hash not matching any stored receipt → rejected
        let mut store = ReceiptStore::new(100);
        // Pre-populate with a receipt so the store isn't empty
        let r1 = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            100,
        );
        store.push_chain_aware(r1).unwrap();

        // Create a receipt with a bogus hash
        let broken = FlowReceipt {
            previous_receipt_hash: Some("deadbeef_not_a_real_hash".to_string()),
            ..FlowReceipt::new_first(
                "agent",
                "s1",
                StepType::Execute,
                EpistemicLabel::Observation,
                100,
            )
        };
        assert!(
            store.push_chain_aware(broken).is_err(),
            "Invalid hash must be rejected"
        );
        assert_eq!(store.len(), 1, "Store must not grow on reject");
    }

    #[test]
    fn test_push_chain_aware_multi_session_interleaving() {
        // [OBS] Multiple sessions can coexist — each starts with no previous hash.
        let mut store = ReceiptStore::new(100);

        // Session A: 2 receipts
        let r_a1 = FlowReceipt::new_first(
            "agent-a",
            "session-a",
            StepType::Execute,
            EpistemicLabel::Observation,
            100,
        );
        store.push_chain_aware(r_a1.clone()).unwrap();
        let r_a2 = FlowReceipt::new_chained(
            &r_a1,
            "agent-a",
            "session-a",
            StepType::Verify,
            EpistemicLabel::Derivation,
            50,
        );
        store.push_chain_aware(r_a2).unwrap();

        // Session B: starts fresh (no previous hash)
        let r_b1 = FlowReceipt::new_first(
            "agent-b",
            "session-b",
            StepType::Execute,
            EpistemicLabel::Observation,
            200,
        );
        assert!(
            store.push_chain_aware(r_b1).is_ok(),
            "New session must be accepted"
        );
        assert_eq!(store.len(), 3);
    }

    #[test]
    fn test_builder_pattern() {
        let receipt = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            100,
        )
        .with_epistemic(EpistemicLabel::Interpretation)
        .with_floor_verdict(FloorVerdict::Caution)
        .with_cooling(CoolingDecision::Clamp)
        .with_witness(TriWitnessVotes::new(0.9, 0.85, 0.95).unwrap())
        .with_preceding_verify_cost(50_000)
        .with_topology("fan-out:build", 3)
        .with_payload(serde_json::json!({"action": "deploy", "target": "production"}));

        assert_eq!(receipt.epistemic_label, EpistemicLabel::Interpretation);
        assert_eq!(receipt.floor_verdict, FloorVerdict::Caution);
        assert_eq!(receipt.cooling_decision, CoolingDecision::Clamp);
        assert!(receipt.tri_witness_votes.is_some());
        assert!(receipt.preceding_verify_cost_ns.is_some());
        assert_eq!(receipt.topology_id.unwrap(), "fan-out:build");
        assert_eq!(receipt.lane_id.unwrap(), 3);
    }

    #[test]
    fn test_flow_quotient_no_verification() {
        let mut store = ReceiptStore::new(10);
        let r1 = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            1_000_000,
        );
        store.push(r1).unwrap();
        let r2 = FlowReceipt::new_chained(
            store.all().last().unwrap(),
            "agent",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            2_000_000,
        );
        store.push(r2).unwrap();

        let fq = store.flow_quotient(10);
        assert_eq!(fq.verdict, FlowVerdict::Unknown);
        assert_eq!(fq.quotient, None);
    }

    #[test]
    fn test_step_type_display() {
        assert_eq!(StepType::Execute.to_string(), "Execute");
        assert_eq!(StepType::Verify.to_string(), "Verify");
        assert_eq!(StepType::Cool.to_string(), "Cool");
        assert_eq!(StepType::Seal.to_string(), "Seal");
        assert_eq!(StepType::Barrier.to_string(), "Barrier");
        assert_eq!(StepType::Merge.to_string(), "Merge");
        assert_eq!(StepType::Route.to_string(), "Route");
        assert_eq!(StepType::Abort.to_string(), "Abort");
    }

    #[test]
    fn test_epistemic_label_display() {
        assert_eq!(EpistemicLabel::Observation.to_string(), "OBS");
        assert_eq!(EpistemicLabel::Derivation.to_string(), "DER");
        assert_eq!(EpistemicLabel::Interpretation.to_string(), "INT");
        assert_eq!(EpistemicLabel::Specification.to_string(), "SPEC");
        assert_eq!(EpistemicLabel::Seal.to_string(), "SEAL");
    }

    #[test]
    fn test_step_type_classification() {
        assert!(StepType::Execute.is_execution());
        assert!(StepType::Seal.is_execution());
        assert!(!StepType::Seal.is_work_execution());
        assert!(StepType::Execute.is_work_execution());
        assert!(StepType::Merge.is_work_execution());
        assert!(StepType::Merge.is_execution());
        assert!(!StepType::Execute.is_verification());
        assert!(StepType::Verify.is_verification());
        assert!(!StepType::Cool.is_execution());
        assert!(!StepType::Abort.is_execution());
        assert!(!StepType::Abort.is_verification());
        assert!(StepType::Abort.is_abort());
    }

    #[test]
    fn test_store_verify_chain() {
        let mut store = ReceiptStore::new(100);
        let r1 = FlowReceipt::new_first(
            "a",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            10,
        );
        store.push(r1).unwrap();
        let r2 = FlowReceipt::new_chained(
            store.all().last().unwrap(),
            "a",
            "s1",
            StepType::Verify,
            EpistemicLabel::Derivation,
            5,
        );
        store.push(r2).unwrap();
        assert!(store.verify_chain().is_ok());
    }

    // ── Graph Edge tests (2026-09-12) ────────────────────────────────────────

    #[test]
    fn test_routed_organ_builder() {
        let receipt = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Route,
            EpistemicLabel::Specification,
            100,
        )
        .with_routed_organ("geox");

        assert_eq!(receipt.routed_organ.as_deref(), Some("geox"));
    }

    #[test]
    fn test_routed_organ_none_by_default() {
        let receipt = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            100,
        );
        assert!(receipt.routed_organ.is_none());
    }

    #[test]
    fn test_routed_organ_serializes_optional() {
        let receipt = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            100,
        );
        let json = serde_json::to_string(&receipt).unwrap();
        // When None, skip_serializing_if prevents it from appearing
        assert!(!json.contains("routed_organ"));

        let routed = receipt.with_routed_organ("wealth");
        let json2 = serde_json::to_string(&routed).unwrap();
        assert!(json2.contains("routed_organ"));
        assert!(json2.contains("wealth"));
    }

    #[test]
    fn test_routed_organ_backward_compat_deserialize() {
        // Old receipts without routed_organ must deserialize cleanly
        let json = r#"{
            "receipt_id": "00000000-0000-0000-0000-000000000001",
            "previous_receipt_hash": null,
            "created_at": "2026-09-12T00:00:00Z",
            "actor_id": "agent",
            "session_id": "s1",
            "step_type": "Execute",
            "cost_ns": 100,
            "epistemic_label": "Observation",
            "floor_verdict": "Pass",
            "cooling_decision": "None",
            "step_number": 0,
            "risk_class": "T0Observe"
        }"#;
        let receipt: FlowReceipt = serde_json::from_str(json).unwrap();
        assert!(receipt.routed_organ.is_none());
        assert!(receipt.parent_receipt_ids.is_empty());
    }

    #[test]
    fn test_parent_receipt_ids_builder() {
        let r1 = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            100,
        );
        let r2 = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            200,
        );

        // Merge point: receipt with two parents
        let merge = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Merge,
            EpistemicLabel::Derivation,
            50,
        )
        .with_parent(r1.hash())
        .with_parent(r2.hash());

        assert_eq!(merge.parent_receipt_ids.len(), 2);
        assert_eq!(merge.parent_receipt_ids[0], r1.hash());
        assert_eq!(merge.parent_receipt_ids[1], r2.hash());
    }

    #[test]
    fn test_parent_receipt_ids_with_parents_bulk() {
        let hashes = vec![
            "hash_a".to_string(),
            "hash_b".to_string(),
            "hash_c".to_string(),
        ];
        let receipt = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Merge,
            EpistemicLabel::Derivation,
            50,
        )
        .with_parents(hashes.clone());

        assert_eq!(receipt.parent_receipt_ids, hashes);
    }

    #[test]
    fn test_parent_receipt_ids_empty_by_default() {
        let receipt = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            100,
        );
        assert!(receipt.parent_receipt_ids.is_empty());
    }

    #[test]
    fn test_parent_receipt_ids_serializes_optional() {
        let receipt = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            100,
        );
        let json = serde_json::to_string(&receipt).unwrap();
        // When empty vec, skip_serializing_if prevents it from appearing
        assert!(!json.contains("parent_receipt_ids"));

        let with_parents = receipt.with_parent("abc123");
        let json2 = serde_json::to_string(&with_parents).unwrap();
        assert!(json2.contains("parent_receipt_ids"));
        assert!(json2.contains("abc123"));
    }

    #[test]
    fn test_dag_fanout_merge_pattern() {
        // Simulate: Input → [A, B, C] → Merge → Output
        let input = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            100,
        );

        // Fan-out: 3 parallel lanes
        let a = FlowReceipt::new_chained(
            &input,
            "agent-a",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            50,
        )
        .with_topology("fan-out:research", 0);

        let b = FlowReceipt::new_chained(
            &input,
            "agent-b",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            75,
        )
        .with_topology("fan-out:research", 1);

        let c = FlowReceipt::new_chained(
            &input,
            "agent-c",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            60,
        )
        .with_topology("fan-out:research", 2);

        // Merge point: 3 parents from the fan-out lanes
        let merge = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Merge,
            EpistemicLabel::Derivation,
            30,
        )
        .with_parents(vec![a.hash(), b.hash(), c.hash()])
        .with_topology("fan-out:research", 0);

        assert_eq!(merge.parent_receipt_ids.len(), 3);
        assert_eq!(merge.topology_id.as_deref(), Some("fan-out:research"));
    }

    #[test]
    fn test_receipt_with_both_new_fields() {
        let receipt = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            100,
        )
        .with_routed_organ("geox")
        .with_parent("prev_hash_123");

        let json = serde_json::to_string(&receipt).unwrap();
        assert!(json.contains("routed_organ"));
        assert!(json.contains("geox"));
        assert!(json.contains("parent_receipt_ids"));
        assert!(json.contains("prev_hash_123"));

        // Roundtrip
        let deserialized: FlowReceipt = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.routed_organ.as_deref(), Some("geox"));
        assert_eq!(deserialized.parent_receipt_ids, vec!["prev_hash_123"]);
    }

    // ── Genesis Bridge tests (RG-3, 2026-09-12) ──────────────────────────

    #[test]
    fn test_genesis_anchor_none_by_default() {
        let r = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            100,
        );
        assert!(r.genesis_anchor.is_none());
    }

    #[test]
    fn test_genesis_anchor_builder() {
        let r = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            100,
        )
        .with_genesis_anchor("RCP-000");
        assert_eq!(r.genesis_anchor.as_deref(), Some("RCP-000"));
    }

    #[test]
    fn test_genesis_anchor_serializes_optional() {
        let r = FlowReceipt::new_first(
            "agent",
            "s1",
            StepType::Execute,
            EpistemicLabel::Observation,
            100,
        );
        let json = serde_json::to_string(&r).unwrap();
        assert!(!json.contains("genesis_anchor"));

        let anchored = r.with_genesis_anchor("/000");
        let json2 = serde_json::to_string(&anchored).unwrap();
        assert!(json2.contains("genesis_anchor"));
        assert!(json2.contains("/000"));
    }

    #[test]
    fn test_genesis_anchor_backward_compat() {
        let json = r#"{
            "receipt_id": "00000000-0000-0000-0000-000000000001",
            "previous_receipt_hash": null,
            "created_at": "2026-09-12T00:00:00Z",
            "actor_id": "agent", "session_id": "s1",
            "step_type": "Execute", "cost_ns": 100,
            "epistemic_label": "Observation", "floor_verdict": "Pass",
            "cooling_decision": "None", "step_number": 0,
            "risk_class": "T0Observe"
        }"#;
        let r: FlowReceipt = serde_json::from_str(json).unwrap();
        assert!(r.genesis_anchor.is_none());
    }

    #[test]
    fn test_genesis_receipt_pattern() {
        // Genesis Receipt: root of the Reality Graph
        let genesis = FlowReceipt::new_first(
            "arifOS",
            "genesis-session",
            StepType::Seal,
            EpistemicLabel::Seal,
            0,
        )
        .with_genesis_anchor("RCP-000")
        .with_floor_verdict(FloorVerdict::Pass);

        assert!(genesis.parent_receipt_ids.is_empty());
        assert!(genesis.previous_receipt_hash.is_none());
        assert_eq!(genesis.genesis_anchor.as_deref(), Some("RCP-000"));

        // First action chains from genesis
        let first_action = FlowReceipt::new_chained(
            &genesis,
            "333-AGI",
            "genesis-session",
            StepType::Execute,
            EpistemicLabel::Observation,
            500,
        )
        .with_routed_organ("geox")
        .with_parent(genesis.hash());

        assert_eq!(first_action.parent_receipt_ids.len(), 1);
        assert!(first_action.genesis_anchor.is_none());

        // Serialize genesis — genesis_anchor appears
        let json = serde_json::to_string(&genesis).unwrap();
        assert!(json.contains("genesis_anchor"));
        assert!(json.contains("RCP-000"));

        // Serialize first action — genesis_anchor absent
        let json2 = serde_json::to_string(&first_action).unwrap();
        assert!(!json2.contains("genesis_anchor"));
    }

    #[test]
    fn test_genesis_bridge_full_lineage() {
        // Genesis → Observe → Interpret → Verify
        let genesis = FlowReceipt::new_first(
            "arifOS",
            "bridge-test",
            StepType::Seal,
            EpistemicLabel::Seal,
            0,
        )
        .with_genesis_anchor("RCP-000");

        let observe = FlowReceipt::new_chained(
            &genesis,
            "333-AGI",
            "bridge-test",
            StepType::Execute,
            EpistemicLabel::Observation,
            100,
        )
        .with_routed_organ("GEOX")
        .with_parent(genesis.hash());

        let interpret = FlowReceipt::new_chained(
            &observe,
            "333-AGI",
            "bridge-test",
            StepType::Execute,
            EpistemicLabel::Interpretation,
            200,
        )
        .with_parent(observe.hash());

        let verify = FlowReceipt::new_chained(
            &interpret,
            "555-ASI",
            "bridge-test",
            StepType::Verify,
            EpistemicLabel::Derivation,
            150,
        )
        .with_parent(interpret.hash());

        // Lineage reconstructable: verify → interpret → observe → genesis → RCP-000
        assert!(verify.parent_receipt_ids.contains(&interpret.hash()));
        assert!(interpret.parent_receipt_ids.contains(&observe.hash()));
        assert!(observe.parent_receipt_ids.contains(&genesis.hash()));
        assert_eq!(genesis.genesis_anchor.as_deref(), Some("RCP-000"));
        assert!(observe.genesis_anchor.is_none());
        assert!(interpret.genesis_anchor.is_none());
        assert!(verify.genesis_anchor.is_none());
    }

    // ── D3 Evidence Origin (2026-09-16) ──────────────────────────────────

    /// D3: all four origin variants serialize to the canonical UPPERCASE wire
    /// form (INTENDED/STATIC/OBSERVED/VERIFIED) and round-trip losslessly.
    #[test]
    fn test_evidence_origin_serde_uppercase_wire_form() {
        for (variant, wire) in [
            (EvidenceOrigin::Intended, "INTENDED"),
            (EvidenceOrigin::Static, "STATIC"),
            (EvidenceOrigin::Observed, "OBSERVED"),
            (EvidenceOrigin::Verified, "VERIFIED"),
        ] {
            let json = serde_json::to_string(&variant).expect("serialize origin");
            assert_eq!(json, format!("\"{wire}\""), "wire form of {wire}");

            let back: EvidenceOrigin = serde_json::from_str(&json).expect("deserialize origin");
            assert_eq!(back, variant);

            // Display matches the wire form (single spelling per axis).
            assert_eq!(variant.to_string(), wire);
        }
    }

    /// D3: EvidenceRef field-for-field serde round-trip, including optional
    /// provenance fields and the worked examples from the ratified proposal.
    #[test]
    fn test_evidence_ref_round_trip() {
        let refs = vec![
            // Worked example: policy-requires-confirmation = (Intended, Spec)
            EvidenceRef {
                origin: EvidenceOrigin::Intended,
                status: EpistemicLabel::Specification,
                reference: "policy:human-confirm-required".into(),
                repo_id: None,
                git_sha: None,
                environment: None,
                captured_at: Utc::now(),
            },
            // Worked example: CGC-finds-guard = (Static, Der)
            EvidenceRef {
                origin: EvidenceOrigin::Static,
                status: EpistemicLabel::Derivation,
                reference: "src/governance/invariants.rs:210".into(),
                repo_id: Some("arifFlow".into()),
                git_sha: Some("934d989".into()),
                environment: None,
                captured_at: Utc::now(),
            },
            // Worked example: arifFlow-receipt = (Observed, Obs)
            EvidenceRef {
                origin: EvidenceOrigin::Observed,
                status: EpistemicLabel::Observation,
                reference: "arifflow:receipt:0190e1a2-0000-7000-8000-000000000001".into(),
                repo_id: None,
                git_sha: None,
                environment: Some("kvm8".into()),
                captured_at: Utc::now(),
            },
            // Worked example: passing-test = (Verified, Der)
            EvidenceRef {
                origin: EvidenceOrigin::Verified,
                status: EpistemicLabel::Derivation,
                reference: "cargo::test_receipt_hash_deterministic".into(),
                repo_id: Some("arifFlow".into()),
                git_sha: Some("934d989".into()),
                environment: Some("ci".into()),
                captured_at: Utc::now(),
            },
        ];

        for r in refs {
            let json = serde_json::to_string(&r).expect("serialize EvidenceRef");
            let back: EvidenceRef = serde_json::from_str(&json).expect("deserialize EvidenceRef");
            assert_eq!(back, r);

            // None-valued optional fields are omitted from the wire form.
            if r.repo_id.is_none() {
                assert!(
                    !json.contains("repo_id"),
                    "None repo_id must be omitted: {json}"
                );
            }
            if r.git_sha.is_none() {
                assert!(
                    !json.contains("git_sha"),
                    "None git_sha must be omitted: {json}"
                );
            }
            if r.environment.is_none() {
                assert!(
                    !json.contains("environment"),
                    "None environment must be omitted: {json}"
                );
            }
        }
    }

    /// D3: full FlowReceipt carrying evidence_refs survives the serde
    /// round-trip field-for-field (the reconciliation-result contract).
    #[test]
    fn test_receipt_with_evidence_refs_round_trip() {
        let evidence = EvidenceRef {
            origin: EvidenceOrigin::Observed,
            status: EpistemicLabel::Observation,
            reference: "arifflow:receipt:probe-5-fq-drift".into(),
            repo_id: Some("arifFlow".into()),
            git_sha: Some("934d989".into()),
            environment: Some("kvm8".into()),
            captured_at: Utc::now(),
        };
        let receipt = FlowReceipt::new_first(
            "555-ASI",
            "code-reality-reconciliation",
            StepType::Verify,
            EpistemicLabel::Derivation,
            120_000,
        )
        .with_evidence_ref(evidence.clone());

        let json = serde_json::to_string(&receipt).expect("serialize receipt");
        assert!(
            json.contains("evidence_refs"),
            "field present when non-empty"
        );

        let back: FlowReceipt = serde_json::from_str(&json).expect("deserialize receipt");
        assert_eq!(back.evidence_refs.len(), 1);
        assert_eq!(back.evidence_refs[0], evidence);
        assert_eq!(back.hash(), receipt.hash(), "hash stable across round-trip");
    }

    /// D3 backward compat: a v1 receipt JSON (no `evidence_refs` key) parses
    /// cleanly with an empty evidence set — old receipts still load.
    #[test]
    fn test_old_receipt_compat_without_evidence_field() {
        let legacy_json = r#"{
            "receipt_id": "0190e1a2-0000-7000-8000-000000000000",
            "previous_receipt_hash": null,
            "created_at": "2026-09-10T04:58:00Z",
            "actor_id": "333-AGI",
            "session_id": "legacy-session",
            "session_token": null,
            "step_type": "Execute",
            "risk_class": "T0Observe",
            "topology_id": null,
            "lane_id": null,
            "step_number": 0,
            "cost_ns": 1000000,
            "preceding_verify_cost_ns": null,
            "epistemic_label": "Observation",
            "floor_verdict": "Pass",
            "intent_reason": null,
            "expected_outcome": null,
            "cooling_decision": "None",
            "tri_witness_votes": null,
            "merkle_root": null,
            "merkle_inclusion_proof": null,
            "payload": null,
            "formula_version": "qg.v0.2",
            "formula_hash": "sha256:placeholder",
            "witness_organs": null,
            "apex_block": null,
            "flow_block": null,
            "projection_block": null
        }"#;

        let receipt: FlowReceipt =
            serde_json::from_str(legacy_json).expect("v1 receipt without evidence_refs must parse");
        assert!(receipt.evidence_refs.is_empty(), "defaults to empty set");
        assert_eq!(receipt.actor_id, "333-AGI");
        assert_eq!(receipt.step_type, StepType::Execute);

        // Re-serialization must NOT introduce the new key — legacy hash
        // chains over this receipt's bytes stay stable.
        let reserialized = serde_json::to_string(&receipt).expect("reserialize");
        assert!(
            !reserialized.contains("evidence_refs"),
            "empty evidence_refs omitted from wire form: {reserialized}"
        );
        assert_eq!(reserialized, legacy_json.replace(char::is_whitespace, ""));
    }

    /// D3: hash() of an evidence-free receipt is unchanged by the field's
    /// existence — proves additive-compat for the SHA3-256 chain.
    #[test]
    fn test_empty_evidence_refs_do_not_change_hash() {
        let receipt = FlowReceipt::new_first(
            "a-forge",
            "hash-stability",
            StepType::Execute,
            EpistemicLabel::Observation,
            1_000,
        );
        // The receipt has an (empty) evidence_refs vec in memory; the wire
        // form must be identical to a v1-shaped receipt.
        let json = serde_json::to_string(&receipt).expect("serialize");
        let v: serde_json::Value = serde_json::from_str(&json).expect("parse");
        assert!(v.get("evidence_refs").is_none());

        // Chaining still works: chained receipt anchors to first's hash.
        let chained = FlowReceipt::new_chained(
            &receipt,
            "a-forge",
            "hash-stability",
            StepType::Verify,
            EpistemicLabel::Derivation,
            500,
        );
        assert_eq!(
            chained.previous_receipt_hash.as_deref(),
            Some(receipt.hash().as_str())
        );
    }

    /// D3: builder semantics — evidence accumulates append-only, and a
    /// reconciliation receipt can carry multiple origin axes at once.
    #[test]
    fn test_evidence_builder_accumulates_multi_origin() {
        let receipt = FlowReceipt::new_first(
            "333-AGI",
            "code-reality-reconciliation",
            StepType::Verify,
            EpistemicLabel::Derivation,
            90_000,
        )
        .with_evidence_ref(EvidenceRef::new(
            EvidenceOrigin::Intended,
            EpistemicLabel::Specification,
            "policy:arifflow-evidence-origin-proposal",
        ))
        .with_evidence_ref(EvidenceRef::new(
            EvidenceOrigin::Static,
            EpistemicLabel::Derivation,
            "src/receipt.rs:1",
        ));

        assert_eq!(receipt.evidence_refs.len(), 2);
        assert_eq!(receipt.evidence_refs[0].origin, EvidenceOrigin::Intended);
        assert_eq!(receipt.evidence_refs[1].origin, EvidenceOrigin::Static);
    }

    /// D3 golden fixtures: the committed fixture pair — a v1 legacy receipt
    /// (no evidence axis) and a v2 reconciliation receipt (with evidence
    /// axis) — both parse and represent the cross-version contract.
    #[test]
    fn test_golden_fixtures_parse() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/evidence-origin");

        // Fixture 1 — legacy v1 receipt without evidence_refs.
        let legacy_bytes = std::fs::read_to_string(dir.join("receipt-v1-legacy.json"))
            .expect("legacy fixture exists");
        let legacy: FlowReceipt =
            serde_json::from_str(&legacy_bytes).expect("legacy fixture parses");
        assert!(legacy.evidence_refs.is_empty());

        // Fixture 2 — v2 reconciliation receipt with all four origins.
        let v2_bytes = std::fs::read_to_string(dir.join("receipt-v2-reconciliation.json"))
            .expect("v2 fixture exists");
        let v2: FlowReceipt = serde_json::from_str(&v2_bytes).expect("v2 fixture parses");
        assert_eq!(v2.evidence_refs.len(), 4);
        for (i, expected) in [
            EvidenceOrigin::Intended,
            EvidenceOrigin::Static,
            EvidenceOrigin::Observed,
            EvidenceOrigin::Verified,
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(v2.evidence_refs[i].origin, expected);
        }

        // Round-trip the v2 fixture through the wire.
        let wire = serde_json::to_string(&v2).expect("reserialize v2");
        let back: FlowReceipt = serde_json::from_str(&wire).expect("reparses");
        assert_eq!(back.evidence_refs, v2.evidence_refs);
    }

    // ── CM-1 explanatory-class gate (2026-09-19) ─────────────────────────
    // F2 (checkpoint, never judge) + F3 (observe, never interpret): arifFlow
    // transmits the class the sender declared and REFUSES an execution-class
    // receipt whose justification is NARRATIVE or UNCLASSIFIED.

    fn execute_receipt(actor: &str) -> FlowReceipt {
        FlowReceipt::new_first(
            actor,
            "s-cm1",
            StepType::Execute,
            EpistemicLabel::Specification,
            1_000,
        )
    }

    /// Execute + NARRATIVE (opted in) → REFUSED with the named code, and the
    /// store refuses to accept the receipt at all.
    #[test]
    fn test_explanation_gate_refuses_narrative_execute() {
        let receipt = execute_receipt("333-AGI")
            .with_explanation_class(ExplanationClass::Narrative)
            .with_explanation_schema(EXPLANATION_SCHEMA_V1);

        let gate = receipt.explanation_gate();
        assert_eq!(gate.outcome, ExplanationGateOutcome::Refused);
        assert!(gate.is_refused());
        assert!(!gate.is_accepted());
        assert_eq!(gate.outcome_code, "REFUSED");
        assert_eq!(
            gate.code.as_deref(),
            Some(FLOW_CODE_EXPLANATION_CLASS_INELIGIBLE)
        );
        assert_eq!(
            gate.invariant.as_deref(),
            Some(FLOW_INVARIANT_EXPLANATION_CLASS)
        );
        assert_eq!(gate.explanation_class, Some(ExplanationClass::Narrative));

        let mut store = ReceiptStore::new(32);
        let err = store
            .push_chain_aware(receipt)
            .expect_err("NARRATIVE execute receipt must be refused");
        assert!(
            err.contains(FLOW_CODE_EXPLANATION_CLASS_INELIGIBLE),
            "refusal must carry the named code, got: {err}"
        );
        assert!(err.contains("NARRATIVE"), "got: {err}");
        assert_eq!(store.len(), 0, "refused receipt must not be stored");
    }

    /// Execute + UNCLASSIFIED, both explicit and via the opt-in marker with
    /// the class omitted → both REFUSED (fail-closed).
    #[test]
    fn test_explanation_gate_refuses_unclassified_execute() {
        let explicit = execute_receipt("333-AGI")
            .with_explanation_class(ExplanationClass::Unclassified)
            .with_explanation_schema(EXPLANATION_SCHEMA_V1);
        let gate = explicit.explanation_gate();
        assert_eq!(gate.outcome, ExplanationGateOutcome::Refused);
        assert_eq!(gate.explanation_class, Some(ExplanationClass::Unclassified));

        // NEW receipt that opted into the gate but declared no class —
        // missing class is UNCLASSIFIED here.
        let opted_in_undeclared =
            execute_receipt("333-AGI").with_explanation_schema(EXPLANATION_SCHEMA_V1);
        let gate = opted_in_undeclared.explanation_gate();
        assert_eq!(gate.outcome, ExplanationGateOutcome::Refused);
        assert_eq!(gate.explanation_class, Some(ExplanationClass::Unclassified));

        let mut store = ReceiptStore::new(32);
        assert!(store.push_chain_aware(opted_in_undeclared).is_err());
        assert_eq!(store.len(), 0);
    }

    /// Execute + MECHANISM → accepted.
    #[test]
    fn test_explanation_gate_accepts_mechanism_execute() {
        let receipt = execute_receipt("A-FORGE")
            .with_explanation_class(ExplanationClass::Mechanism)
            .with_explanation_schema(EXPLANATION_SCHEMA_V1);

        let gate = receipt.explanation_gate();
        assert_eq!(gate.outcome, ExplanationGateOutcome::Eligible);
        assert!(gate.is_accepted());
        assert_eq!(gate.outcome_code, "ELIGIBLE");
        assert!(gate.code.is_none());
        assert!(gate.invariant.is_none());
        assert_eq!(gate.explanation_class, Some(ExplanationClass::Mechanism));

        let mut store = ReceiptStore::new(32);
        store
            .push_chain_aware(receipt)
            .expect("MECHANISM execute receipt must be accepted");
        assert_eq!(store.len(), 1);
    }

    /// MEASURED and PATTERN are action-eligible too (claim_kernel parity).
    #[test]
    fn test_explanation_gate_accepts_measured_and_pattern() {
        for class in [ExplanationClass::Measured, ExplanationClass::Pattern] {
            let receipt = execute_receipt("555-ASI").with_explanation_class(class);
            let gate = receipt.explanation_gate();
            assert_eq!(
                gate.outcome,
                ExplanationGateOutcome::Eligible,
                "{class} must be action-eligible"
            );
        }
        assert!(ExplanationClass::Measured.is_action_eligible());
        assert!(ExplanationClass::Mechanism.is_action_eligible());
        assert!(ExplanationClass::Pattern.is_action_eligible());
        assert!(!ExplanationClass::Narrative.is_action_eligible());
        assert!(!ExplanationClass::Unclassified.is_action_eligible());
        assert_eq!(ExplanationClass::ACTION_ELIGIBLE.len(), 3);
    }

    /// Legacy receipt WITHOUT the field still parses, is observed as
    /// LEGACY_UNTAGGED, and is accepted — stored history is not
    /// retro-invalidated. Verified against the committed v1 golden fixture
    /// (a real stored-shape Execute receipt with no explanation keys).
    #[test]
    fn test_legacy_receipt_without_field_parses_and_is_accepted() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/evidence-origin");
        let legacy_bytes = std::fs::read_to_string(dir.join("receipt-v1-legacy.json"))
            .expect("legacy fixture exists");
        let legacy: FlowReceipt =
            serde_json::from_str(&legacy_bytes).expect("legacy v1 receipt parses");
        assert_eq!(legacy.step_type, StepType::Execute);
        assert!(legacy.explanation_class.is_none());
        assert!(legacy.explanation_schema.is_none());

        let gate = legacy.explanation_gate();
        assert_eq!(gate.outcome, ExplanationGateOutcome::LegacyUntagged);
        assert!(gate.is_accepted());
        assert_eq!(gate.outcome_code, "LEGACY_UNTAGGED");
        assert!(gate.code.is_none());

        let mut store = ReceiptStore::new(32);
        store
            .push_chain_aware(legacy.clone())
            .expect("legacy receipt must still be accepted");
        assert_eq!(store.len(), 1);

        // Additive proof: the new fields never appear in legacy wire output,
        // so `hash()` (SHA3-256 of canonical JSON) is byte-stable.
        let wire = serde_json::to_string(&legacy).expect("reserialize legacy");
        assert!(
            !wire.contains("explanation"),
            "legacy serialization must not gain explanation keys: {wire}"
        );
        let reparsed: FlowReceipt = serde_json::from_str(&wire).expect("legacy wire reparses");
        assert_eq!(reparsed.hash(), legacy.hash());
    }

    /// The gate applies to execution-class steps only — Verify / Route / Cool
    /// observations keep flowing (arifFlow does not extend it by inference).
    #[test]
    fn test_explanation_gate_not_applicable_to_non_execution_steps() {
        let verify = FlowReceipt::new_first(
            "555-ASI",
            "s-cm1",
            StepType::Verify,
            EpistemicLabel::Derivation,
            500,
        )
        .with_explanation_class(ExplanationClass::Narrative);

        let gate = verify.explanation_gate();
        assert_eq!(gate.outcome, ExplanationGateOutcome::NotApplicable);
        assert!(gate.is_accepted());

        let mut store = ReceiptStore::new(32);
        store
            .push_chain_aware(verify)
            .expect("non-execution step is not gated");
        assert_eq!(store.len(), 1);
    }

    /// Wire contract: case-insensitive parse, uppercase canonical code,
    /// unknown class strings are rejected (fail-closed, never guessed).
    #[test]
    fn test_explanation_class_wire_contract() {
        assert_eq!(
            ExplanationClass::parse("mechanism"),
            Some(ExplanationClass::Mechanism)
        );
        assert_eq!(
            ExplanationClass::parse(" Narrative "),
            Some(ExplanationClass::Narrative)
        );
        assert_eq!(ExplanationClass::parse("VIBES"), None);
        assert_eq!(ExplanationClass::Mechanism.code(), "MECHANISM");
        assert_eq!(
            serde_json::to_string(&ExplanationClass::Unclassified).unwrap(),
            "\"UNCLASSIFIED\""
        );
        assert_eq!(
            serde_json::from_str::<ExplanationClass>("\"narrative\"").unwrap(),
            ExplanationClass::Narrative
        );
        let err = serde_json::from_str::<ExplanationClass>("\"because-i-say-so\"")
            .expect_err("unknown class must fail to parse");
        assert!(err.to_string().contains("unknown explanation_class"));
    }

    /// A receipt carrying the field keeps every other byte of its shape —
    /// additive, no removals.
    #[test]
    fn test_explanation_class_round_trip_is_additive() {
        let receipt = execute_receipt("888-APEX")
            .with_explanation_class(ExplanationClass::Mechanism)
            .with_explanation_schema(EXPLANATION_SCHEMA_V1);
        let wire = serde_json::to_string(&receipt).unwrap();
        assert!(
            wire.contains("\"explanation_class\":\"MECHANISM\""),
            "{wire}"
        );
        assert!(
            wire.contains("\"explanation_schema\":\"claim_kernel/v1\""),
            "{wire}"
        );
        let back: FlowReceipt = serde_json::from_str(&wire).unwrap();
        assert_eq!(back.explanation_class, Some(ExplanationClass::Mechanism));
        assert_eq!(
            back.explanation_schema.as_deref(),
            Some(EXPLANATION_SCHEMA_V1)
        );
        assert_eq!(back.hash(), receipt.hash());
    }

    #[test]
    fn test_outcome_class_roundtrip_and_none_omitted() {
        let base = execute_receipt("888-APEX");
        let base_wire = serde_json::to_string(&base).unwrap();
        assert!(!base_wire.contains("\"outcome_class\""), "{base_wire}");

        for (variant, expected) in [
            (OutcomeClass::Success, "\"SUCCESS\""),
            (OutcomeClass::Failure, "\"FAILURE\""),
            (OutcomeClass::UnknownOutcome, "\"UNKNOWN_OUTCOME\""),
            (OutcomeClass::Recovery, "\"RECOVERY\""),
            (OutcomeClass::Denied, "\"DENIED\""),
        ] {
            let mut r = base.clone();
            r.outcome_class = Some(variant);
            let wire = serde_json::to_string(&r).unwrap();
            assert!(
                wire.contains(&format!("\"outcome_class\":{expected}")),
                "{wire}"
            );
            let back: FlowReceipt = serde_json::from_str(&wire).unwrap();
            assert_eq!(back.outcome_class, Some(variant));
            assert_eq!(back.hash(), r.hash());
        }
    }

    #[test]
    fn test_unknown_fields_logged_without_rejecting() {
        let mut r = execute_receipt("A-FORGE");
        r.outcome_class = Some(OutcomeClass::UnknownOutcome);
        let mut val = serde_json::to_value(&r).unwrap();
        let obj = val.as_object_mut().unwrap();
        obj.insert("future_field_b".into(), serde_json::json!(1));
        obj.insert("future_field_a".into(), serde_json::json!("x"));
        let raw = serde_json::to_string(&val).unwrap();

        let unknown = unknown_receipt_fields(&raw);
        assert_eq!(unknown, vec!["future_field_a", "future_field_b"]);

        let parsed: FlowReceipt = serde_json::from_str(&raw).unwrap();
        assert_eq!(parsed.outcome_class, Some(OutcomeClass::UnknownOutcome));
    }

    #[test]
    fn test_known_fields_covers_every_serialized_field() {
        let mut r = execute_receipt("A-FORGE");
        r.previous_receipt_hash = Some("prev".into());
        r.session_token = Some("tok".into());
        r.topology_id = Some("top".into());
        r.lane_id = Some(1);
        r.routed_organ = Some("arifOS".into());
        r.parent_receipt_ids = vec!["p1".into()];
        r.jcs_body_hash = Some("jcs".into());
        r.parent_receipt_hashes = vec!["ph1".into()];
        r.supersedes_receipt_ids = vec!["s1".into()];
        r.supersedes_receipt_hashes = vec!["sh1".into()];
        r.genesis_anchor = Some("RCP-000".into());
        r.preceding_verify_cost_ns = Some(42);
        r.mechanical_self_verify = true;
        r.metabolic_gate_state = Some(crate::grammar::MetabolicGateState::Allow);
        r.intent_reason = Some("reason".into());
        r.expected_outcome = Some("outcome".into());
        r.tri_witness_votes = Some(TriWitnessVotes {
            human: 1.0,
            ai: 1.0,
            earth: 1.0,
        });
        r.merkle_root = Some("mr".into());
        r.merkle_inclusion_proof = Some("mp".into());
        r.payload = Some(serde_json::json!({"ok": true}));
        r.witness_organs = Some(vec!["FRAME".into()]);
        r.apex_block = Some(1);
        r.flow_block = Some(2);
        r.projection_block = Some(3);
        r.evidence_refs = vec![EvidenceRef::new(
            EvidenceOrigin::Observed,
            EpistemicLabel::Observation,
            "test",
        )];
        r.explanation_class = Some(ExplanationClass::Mechanism);
        r.explanation_schema = Some(EXPLANATION_SCHEMA_V1.into());
        r.outcome_class = Some(OutcomeClass::Success);

        let raw = serde_json::to_string(&r).unwrap();
        let unknown = unknown_receipt_fields(&raw);
        assert!(unknown.is_empty(), "KNOW_FIELDS drifted: {unknown:?}");
    }

    /// Backward-compat against REAL stored history: the first 2,000 receipts
    /// of the live ledger (`/var/lib/arifflow/receipts.jsonl`) still parse and
    /// NOT ONE is retro-refused by the new gate. Skips (does not fail) when
    /// the ledger is absent, so CI on a clean host stays green.
    #[test]
    fn test_stored_ledger_not_retro_invalidated() {
        use std::io::{BufRead, BufReader};

        let path = Path::new("/var/lib/arifflow/receipts.jsonl");
        let Ok(file) = std::fs::File::open(path) else {
            eprintln!("[skip] {path:?} absent — no stored history to check");
            return;
        };

        let (mut lines, mut parsed, mut refused, mut untagged) = (0u64, 0u64, 0u64, 0u64);
        for line in BufReader::new(file).lines().take(2_000) {
            let Ok(line) = line else { break };
            if line.trim().is_empty() {
                continue;
            }
            lines += 1;
            match serde_json::from_str::<FlowReceipt>(&line) {
                Ok(receipt) => {
                    parsed += 1;
                    let gate = receipt.explanation_gate();
                    if gate.is_refused() {
                        refused += 1;
                        eprintln!(
                            "refused stored receipt {} ({})",
                            receipt.receipt_id, gate.outcome_code
                        );
                    }
                    if gate.outcome == ExplanationGateOutcome::LegacyUntagged {
                        untagged += 1;
                    }
                }
                Err(e) => panic!("stored receipt line failed to parse: {e}"),
            }
        }

        eprintln!(
            "stored history sample: lines={lines} parsed={parsed} legacy_untagged={untagged} refused={refused}"
        );
        assert_eq!(lines, parsed, "every stored receipt must still parse");
        assert_eq!(
            refused, 0,
            "no stored receipt may be retro-refused by the newer gate"
        );
    }

    // ── G4: Human receipt disposition (HUMAN_RASA P0 REMEDIATION ::v1.0) ──
    //
    // Before G4 a receipt carried ONLY `tri_witness_votes.human: f64` — a
    // caller-supplied witness CONFIDENCE. Nothing on the receipt recorded
    // whether a human actually accepted, rejected, deferred or never
    // responded, so a machine-side PASS read like human acceptance.

    /// A receipt with a PASS floor verdict and perfect witness votes must
    /// still report Unknown: machine success is not human acceptance.
    #[test]
    fn g4_success_receipt_reports_unknown_disposition() {
        let r = FlowReceipt::new_first(
            "agent",
            "s-g4-pass",
            StepType::Verify,
            EpistemicLabel::Observation,
            1000,
        )
        .with_floor_verdict(FloorVerdict::Pass)
        .with_witness(TriWitnessVotes::new(1.0, 1.0, 1.0).unwrap());

        assert_eq!(r.human_disposition, HumanDisposition::Unknown);
        assert!(r.tri_witness_votes.as_ref().unwrap().meets_f3_threshold());
    }

    /// Legacy receipts (JSON written before G4, key absent) still deserialize
    /// and land on Unknown — old history is never reinterpreted.
    #[test]
    fn g4_legacy_json_without_disposition_deserializes_unknown() {
        let r = FlowReceipt::new_first(
            "agent",
            "s-g4-legacy",
            StepType::Execute,
            EpistemicLabel::Observation,
            1,
        );
        let mut v = serde_json::to_value(&r).unwrap();
        v.as_object_mut().unwrap().remove("human_disposition"); // simulate a pre-G4 receipt
        let back: FlowReceipt = serde_json::from_value(v).unwrap();
        assert_eq!(back.human_disposition, HumanDisposition::Unknown);
    }

    /// Unknown must NOT be serialized — legacy hash chains stay byte-stable
    /// (same additive pattern as evidence_refs / explanation_class).
    #[test]
    fn g4_unknown_disposition_omitted_from_serialization() {
        let r = FlowReceipt::new_first(
            "agent",
            "s-g4-ser",
            StepType::Execute,
            EpistemicLabel::Observation,
            1,
        );
        let json = serde_json::to_string(&r).unwrap();
        assert!(
            !json.contains("human_disposition"),
            "Unknown must be omitted from serialization, got: {json}"
        );
    }

    /// An explicit human-sourced disposition round-trips; a witness
    /// confidence above the F3 threshold does not become acceptance.
    #[test]
    fn g4_explicit_disposition_round_trips_and_stays_independent() {
        let accept = FlowReceipt::new_first(
            "agent",
            "s-g4-accept",
            StepType::Execute,
            EpistemicLabel::Observation,
            1,
        )
        .with_human_disposition(HumanDisposition::Accept);
        let back: FlowReceipt =
            serde_json::from_str(&serde_json::to_string(&accept).unwrap()).unwrap();
        assert_eq!(back.human_disposition, HumanDisposition::Accept);

        let reject = FlowReceipt::new_first(
            "agent",
            "s-g4-reject",
            StepType::Execute,
            EpistemicLabel::Observation,
            1,
        )
        .with_human_disposition(HumanDisposition::Reject);
        let back: FlowReceipt =
            serde_json::from_str(&serde_json::to_string(&reject).unwrap()).unwrap();
        assert_eq!(back.human_disposition, HumanDisposition::Reject);

        // Confidence is a different axis from acceptance — both can coexist.
        let conf = FlowReceipt::new_first(
            "agent",
            "s-g4-conf",
            StepType::Verify,
            EpistemicLabel::Observation,
            1,
        )
        .with_witness(TriWitnessVotes::new(1.0, 0.95, 0.9).unwrap());
        assert!(
            conf.tri_witness_votes
                .as_ref()
                .unwrap()
                .meets_f3_threshold()
        );
        assert_eq!(conf.human_disposition, HumanDisposition::Unknown);
    }
}
