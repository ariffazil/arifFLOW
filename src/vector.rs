// arifFlow — QG.V0.3 VECTOR ENGINE (v0.3.1-AMD, sealed 2026-08-14)
//
// Implements the seven-dimension vector ontology from
// /root/arifFlow/spec/QG_V0_3_VECTOR_SPEC.md:
//   - Band normalization (not monotone) — §3
//   - τ (tau) Reality Freshness half-life decay — §2.5
//   - Geometric (Nash) composition, fail-closed — §4.2
//   - Constellation classifier — §4.3
//   - FEEL anchoring (INV-9) — §2.2
//   - Independence monitoring (INV-3) — §1.1
//
// The vector diagnoses ("HOW am I unhealthy?"). The scalar ranks.
// Scalar never replaces vector. DITEMPA BUKAN DIBERI.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ── Epistemology ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Epistemology {
    Measure,
    Witness,
    Feel,
    Live,
}

impl Epistemology {
    pub fn code(&self) -> &'static str {
        match self {
            Epistemology::Measure => "MEASURE",
            Epistemology::Witness => "WITNESS",
            Epistemology::Feel => "FEEL",
            Epistemology::Live => "LIVE",
        }
    }

    /// Freshness half-life in cycles — spec §2.5.
    pub fn half_life_cycles(&self, feel_anchor_n: u64) -> u64 {
        match self {
            Epistemology::Live => 10,
            Epistemology::Measure => 100,
            Epistemology::Witness => 250,
            Epistemology::Feel => feel_anchor_n.max(1),
        }
    }
}

// ── Dimensions ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
pub enum Dimension {
    Fq,
    G,
    J,
    W3,
    CDark,
    DS,
    Omega0,
}

impl Dimension {
    pub fn code(&self) -> &'static str {
        match self {
            Dimension::Fq => "fq",
            Dimension::G => "g",
            Dimension::J => "j",
            Dimension::W3 => "w3",
            Dimension::CDark => "c_dark",
            Dimension::DS => "ds",
            Dimension::Omega0 => "omega",
        }
    }

    pub fn failure(&self) -> &'static str {
        match self {
            Dimension::Fq => "SIMULATION",
            Dimension::G => "GOVERNANCE_COLLAPSE",
            Dimension::J => "BAD_AUTHORIZATION",
            Dimension::W3 => "COHERENCE_FRACTURE",
            Dimension::CDark => "UNSEEN_DEBT",
            Dimension::DS => "THERMO_WASTE",
            Dimension::Omega0 => "STAGNATION",
        }
    }

    pub fn default_epistemology(&self) -> Epistemology {
        match self {
            Dimension::Fq => Epistemology::Live,
            Dimension::G => Epistemology::Witness,
            Dimension::J => Epistemology::Measure,
            Dimension::W3 => Epistemology::Witness,
            Dimension::CDark => Epistemology::Measure,
            Dimension::DS => Epistemology::Measure,
            Dimension::Omega0 => Epistemology::Feel,
        }
    }
}

// ── Band Normalization (spec §3) ─────────────────────────────────────────

/// Normalize a raw dimension value to a [0,1] health score via its BAND.
/// Not monotone — both tails of FQ/Ω₀ are disease.
pub fn band_normalize(dim: Dimension, raw: f64) -> f64 {
    match dim {
        // Triangular band: 1.0 at 1.0; 0 at ≤0.1 (BURNING) and ≥6.0 (VERIFICATION_DOMINANCE)
        Dimension::Fq => {
            if raw <= 0.1 || raw >= 6.0 {
                0.0
            } else if raw <= 1.0 {
                (raw - 0.1) / 0.9
            } else {
                1.0 - (raw - 1.0) / 5.0
            }
        }
        Dimension::G => raw.clamp(0.0, 1.0),
        // |J| ≤ 0.6 → 1.0; →0 as |J|→∞
        Dimension::J => {
            let a = raw.abs();
            if a <= 0.6 {
                1.0
            } else {
                (0.6 / a).clamp(0.0, 1.0)
            }
        }
        Dimension::W3 => raw.clamp(0.0, 1.0),
        // inverse: 0.30 → 1.0 healthy; 0.50 → 0.0
        Dimension::CDark => {
            if raw <= 0.05 {
                1.0 // some visible debt is healthy
            } else if raw <= 0.30 {
                1.0 - (raw - 0.05) / 0.25 * 0.0 // flat healthy band 0.05-0.30
            } else if raw >= 0.50 {
                0.0
            } else {
                (0.50 - raw) / 0.20
            }
        }
        // ΔS ≤ 0 → 1.0; linear decay to 0 at ΔS = +0.2
        Dimension::DS => {
            if raw <= 0.0 {
                1.0
            } else if raw >= 0.2 {
                0.0
            } else {
                (0.2 - raw) / 0.2
            }
        }
        // band 0.03–0.05 → 1.0; 0.0 or >0.10 → 0.0
        Dimension::Omega0 => {
            if raw <= 0.0 || raw > 0.10 {
                0.0
            } else if (0.03..=0.05).contains(&raw) {
                1.0
            } else if raw < 0.03 {
                raw / 0.03
            } else {
                (0.10 - raw) / 0.05
            }
        }
    }
}

// ── τ Freshness Decay (spec §2.5) ────────────────────────────────────────

/// Decay law: h_eff = h × 2^(−τ/τ₁/₂)
pub fn decay(h: f64, tau_cycles: u64, half_life: u64) -> f64 {
    if half_life == 0 {
        return 0.0;
    }
    h * 2f64.powf(-(tau_cycles as f64) / (half_life as f64))
}

/// Freshness band from age vs half-life.
///
/// `Pending` is a pre-wiring state: the dimension is part of the ontology
/// (spec §1) but its STEP hasn't shipped yet (spec §9). It is distinct from
/// `Dead` (which means a previously-wired dim went stale past 6·τ₁/₂).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Freshness {
    Pending,
    Fresh,
    Aging,
    Stale,
    Dead,
}

pub fn freshness_band(tau_cycles: u64, half_life: u64) -> Freshness {
    if half_life == 0 {
        return Freshness::Dead;
    }
    let hl = half_life as f64;
    let t = tau_cycles as f64;
    if t <= hl {
        Freshness::Fresh
    } else if t <= 3.0 * hl {
        Freshness::Aging
    } else if t <= 6.0 * hl {
        Freshness::Stale
    } else {
        Freshness::Dead
    }
}

// ── Dimension State & Vector Store ───────────────────────────────────────

/// A single dimension's live reading.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DimensionState {
    pub value: f64,
    pub epistemology: Epistemology,
    pub method_id: String,
    pub producer: String,
    /// Cycle when this reading was last updated
    pub last_update_cycle: u64,
    /// FEEL dimensions: whether a WITNESS/MEASURE anchor is present
    pub anchor_present: bool,
    /// Cycle of the last valid anchor (WITNESS/MEASURE), if any
    pub last_anchor_cycle: Option<u64>,
}

/// The live vector store — one slot per dimension.
#[derive(Debug, Clone, Default)]
pub struct VectorStore {
    pub dims: BTreeMap<Dimension, DimensionState>,
    pub cycle: u64,
    /// FEEL anchor window N cycles (INV-9). Default 10.
    pub feel_anchor_n: u64,
}

impl VectorStore {
    pub fn new() -> Self {
        Self {
            dims: BTreeMap::new(),
            cycle: 0,
            feel_anchor_n: 10,
        }
    }

    /// Advance the metabolic cycle (call on every /health and /ingest).
    pub fn tick(&mut self) {
        self.cycle = self.cycle.saturating_add(1);
    }

    /// Ingest a dimension reading.
    pub fn ingest(
        &mut self,
        dim: Dimension,
        value: f64,
        epistemology: Epistemology,
        method_id: &str,
        producer: &str,
        anchor_present: bool,
    ) {
        let mut anchor_present = anchor_present;
        // WITNESS/MEASURE readings themselves act as anchors for FEEL dims.
        if epistemology == Epistemology::Witness || epistemology == Epistemology::Measure {
            anchor_present = true;
        }
        self.dims.insert(
            dim,
            DimensionState {
                value,
                epistemology,
                method_id: method_id.to_string(),
                producer: producer.to_string(),
                last_update_cycle: self.cycle,
                anchor_present,
                last_anchor_cycle: if anchor_present {
                    Some(self.cycle)
                } else {
                    None
                },
            },
        );
    }

    /// Is this dimension wired (has an active producer)?
    ///
    /// Unwired means the dimension is in the spec but its STEP (per §9) hasn't
    /// shipped yet — pending ARIF approval. It is NOT a pathology; it is a
    /// honest declaration of what is and isn't built. See `constellation()`
    /// for how unwired dims interact with the diagnosis.
    pub fn is_wired(&self, dim: Dimension) -> bool {
        self.dims.contains_key(&dim)
    }

    /// Number of wired dimensions (0..=7).
    pub fn wired_count(&self) -> usize {
        [
            Dimension::Fq,
            Dimension::G,
            Dimension::J,
            Dimension::W3,
            Dimension::CDark,
            Dimension::DS,
            Dimension::Omega0,
        ]
        .iter()
        .filter(|d| self.is_wired(**d))
        .count()
    }

    /// Effective health for a dimension, τ-discounted and FEEL-anchored.
    ///
    /// Returns (h_eff, freshness_band, is_pathology).
    ///
    /// `is_pathology = true` means the dimension has a reading AND that reading
    /// is in a pathological state (UNANCHORED, STALE, DEAD, or band < 0.5).
    /// Unwired dimensions return `is_pathology = false` — they are not
    /// pathologies; their absence is part of the phased rollout (spec §9).
    pub fn health(&self, dim: Dimension) -> (f64, Freshness, bool) {
        let Some(st) = self.dims.get(&dim) else {
            // Unwired — pending ARIF approval per spec §9 STEPs.
            // NOT a pathology. Constellation will see this via is_wired().
            return (0.0, Freshness::Pending, false);
        };
        let hl = st.epistemology.half_life_cycles(self.feel_anchor_n);
        let tau = self.cycle.saturating_sub(st.last_update_cycle);

        // INV-9: FEEL without a recent WITNESS/MEASURE anchor is UNANCHORED.
        // An anchor is the most recent WITNESS or MEASURE reading anywhere in
        // the store (e.g. W³) — FEEL can never anchor itself.
        if st.epistemology == Epistemology::Feel {
            let anchor_cycle = self
                .dims
                .iter()
                .filter(|(d, s)| {
                    *d != &dim
                        && (s.epistemology == Epistemology::Witness
                            || s.epistemology == Epistemology::Measure)
                })
                .map(|(_, s)| s.last_update_cycle)
                .max();
            let Some(anchor) = anchor_cycle else {
                return (0.0, Freshness::Stale, true);
            };
            let anchor_age = self.cycle.saturating_sub(anchor);
            if anchor_age > self.feel_anchor_n {
                return (0.0, Freshness::Stale, true);
            }
            // FEEL health is anchored: the self-report is a lead indicator, its
            // trust derives from how fresh the WITNESS/MEASURE anchor is. The
            // self-report's own age does not decay it — the anchor does.
            let h_band = band_normalize(dim, st.value);
            let h_eff = decay(h_band, anchor_age, hl);
            return (h_eff, freshness_band(anchor_age, hl), false);
        }

        let h_band = band_normalize(dim, st.value);
        let h_eff = decay(h_band, tau, hl);
        let fb = freshness_band(tau, hl);
        (h_eff, fb, false)
    }

    /// FQ is computed live from the receipt store — inject it as a reading
    /// before calling health().
    pub fn inject_fq(&mut self, quotient: Option<f64>) {
        let q = quotient.unwrap_or(0.0);
        let st = self.dims.get_mut(&Dimension::Fq);
        if let Some(st) = st {
            st.value = q;
            st.last_update_cycle = self.cycle;
        } else {
            self.dims.insert(
                Dimension::Fq,
                DimensionState {
                    value: q,
                    epistemology: Epistemology::Live,
                    method_id: "flow_quotient_v2.1".into(),
                    producer: "arifFlow".into(),
                    last_update_cycle: self.cycle,
                    anchor_present: true,
                    last_anchor_cycle: Some(self.cycle),
                },
            );
        }
    }

    /// Per-dimension vector state with band labels (spec §4.1).
    ///
    /// Unwired dimensions (no producer ever ingested) are emitted with
    /// `band: "PENDING_WIRING"`, `wiring: "UNWIRED"`, `pathological: false`,
    /// and null h/value/producer — they are pending ARIF approval per
    /// spec §9 STEPs, not a system pathology.
    pub fn vector_state(&self) -> BTreeMap<String, serde_json::Value> {
        let mut out = BTreeMap::new();
        for dim in [
            Dimension::Fq,
            Dimension::G,
            Dimension::J,
            Dimension::W3,
            Dimension::CDark,
            Dimension::DS,
            Dimension::Omega0,
        ] {
            // Unwired (pre-STEP) → honest PENDING_WIRING declaration.
            if !self.is_wired(dim) {
                out.insert(
                    dim.code().to_string(),
                    serde_json::json!({
                        "h": serde_json::Value::Null,
                        "band": "PENDING_WIRING",
                        "wiring": "UNWIRED",
                        "pathological": false,
                        "freshness": "Pending",
                        "epistemic": serde_json::Value::Null,
                        "value": serde_json::Value::Null,
                        "producer": serde_json::Value::Null,
                    }),
                );
                continue;
            }
            let (h, fb, _) = self.health(dim);
            let (band, pathological) = band_of(h);
            let st = self.dims.get(&dim);
            // RED-010: surface G's calibration state so consumers can see the
            // constitutional alarm is gated on an uncalibrated heuristic.
            let calibration = if dim == Dimension::G {
                serde_json::json!(G_CALIBRATION_STATE)
            } else {
                serde_json::Value::Null
            };
            out.insert(
                dim.code().to_string(),
                serde_json::json!({
                    "h": (h * 100.0).round() / 100.0,
                    "band": band,
                    "wiring": "WIRED",
                    "pathological": pathological,
                    "freshness": format!("{:?}", fb),
                    "epistemic": st.map_or("UNMEASURED".to_string(), |s| s.epistemology.code().to_string()),
                    "value": st.map_or(serde_json::Value::Null, |s| serde_json::json!(s.value)),
                    "producer": st.map_or(serde_json::Value::Null, |s| serde_json::json!(s.producer)),
                    "calibration": calibration,
                }),
            );
        }
        out
    }

    /// Fused rank — weighted geometric mean, fail-closed (spec §4.2).
    ///
    /// Unwired dimensions are excluded from the geometric mean (they have no
    /// reading to contribute). Fail-closed applies to wired dims only.
    pub fn rank(&self) -> f64 {
        let hs: Vec<f64> = [
            Dimension::Fq,
            Dimension::G,
            Dimension::J,
            Dimension::W3,
            Dimension::CDark,
            Dimension::DS,
            Dimension::Omega0,
        ]
        .iter()
        .filter(|d| self.is_wired(**d))
        .map(|d| {
            let (h, _, _) = self.health(*d);
            h
        })
        .collect();

        if hs.is_empty() {
            // Nothing wired → no rank to compute (return 0.0, not NaN).
            return 0.0;
        }

        // Any zero dimension → rank 0.0 (fail-closed).
        if hs.iter().any(|h| *h <= 0.0) {
            return 0.0;
        }
        let product: f64 = hs.iter().map(|h| h.ln()).sum();
        (product / hs.len() as f64).exp()
    }

    /// Primary pathology — argmin health among WIRED-and-pathological dims
    /// (the diagnosis, spec §4.1). Unwired dims are excluded; they are
    /// pending ARIF approval (spec §9), not pathologies. If no wired dim
    /// is pathological (h ≥ 0.5), returns None — there is no diagnosis
    /// to make.
    pub fn primary_pathology(&self) -> Option<Dimension> {
        [
            Dimension::Fq,
            Dimension::G,
            Dimension::J,
            Dimension::W3,
            Dimension::CDark,
            Dimension::DS,
            Dimension::Omega0,
        ]
        .iter()
        .filter(|d| self.is_wired(**d))
        .map(|d| {
            let (h, _, _) = self.health(*d);
            (*d, h)
        })
        .filter(|(_, h)| *h < 0.5)
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(d, _)| d)
    }

    /// The dimension driving the current primary pathology, with its raw
    /// value and normalized health — so consumers of the diagnosis block
    /// see WHICH dimension failed, not just the failure label.
    /// [2026-11-19, FI-003] Three consecutive sessions (AGY digest,
    /// NEXT.md row framing, chamber queue) misread the top-level
    /// COHERENCE_FRACTURE as a per-actor flow fracture because the
    /// label alone does not name its driver. None when no wired
    /// dimension is pathological.
    pub fn driving_pathology(&self) -> Option<(Dimension, f64, f64)> {
        let d = self.primary_pathology()?;
        let (h, _, _) = self.health(d);
        let raw = self.dims.get(&d).map(|s| s.value)?;
        Some((d, raw, h))
    }

    /// Constellation classifier (spec §4.3, extended for phased rollout).
    ///
    /// Unwired dimensions (pending ARIF approval per §9 STEPs) shift the
    /// constellation to `PARTIAL_WIRING` — they are not pathologies. Once
    /// all 7 dimensions are wired, the existing constellation logic applies.
    pub fn constellation(&self) -> String {
        // Unanchored FEEL — highest priority (existing logic, unchanged).
        if let Some(st) = self.dims.get(&Dimension::Omega0)
            && st.epistemology == Epistemology::Feel
            && !self.omega_anchored()
        {
            return "FEEL_UNANCHORED".into();
        }

        // Reality lag — any WIRED dimension STALE or DEAD.
        for d in [
            Dimension::Fq,
            Dimension::G,
            Dimension::J,
            Dimension::W3,
            Dimension::CDark,
            Dimension::DS,
            Dimension::Omega0,
        ] {
            if !self.is_wired(d) {
                continue;
            }
            let (_, fb, _) = self.health(d);
            if fb == Freshness::Stale || fb == Freshness::Dead {
                return "REALITY_LAG".into();
            }
        }

        // Pathological dimension detection on WIRED dims only.
        let mut pathological: Vec<Dimension> = Vec::new();
        for d in [
            Dimension::Fq,
            Dimension::G,
            Dimension::J,
            Dimension::W3,
            Dimension::CDark,
            Dimension::DS,
            Dimension::Omega0,
        ] {
            if !self.is_wired(d) {
                continue;
            }
            let (h, _, _) = self.health(d);
            if h < 0.5 {
                pathological.push(d);
            }
        }

        let unwired_count = 7 - self.wired_count();

        // No pathologies among wired dims.
        if pathological.is_empty() {
            if unwired_count > 0 {
                // Phased rollout — system is healthy where measured, but
                // some dimensions haven't shipped yet. Honest declaration.
                return "PARTIAL_WIRING".into();
            }
            return "FLOWING".into();
        }

        // Pathologies present among wired dims.
        if pathological.len() == 1 && unwired_count == 0 {
            // Single pathology, all wired → existing named constellation.
            let d = pathological[0];
            // RED-010: uncalibrated G is advisory, not a constitutional alarm.
            if d == Dimension::G && !G_CALIBRATED {
                return "HEURISTIC_ADVISORY".into();
            }
            return d.failure().into();
        }

        // Either multi-pathology, OR pathology + unwired dims.
        // Prefix with PARTIAL_WIRING when unwired dims are present so the
        // diagnosis is honest about incomplete coverage.
        // RED-010: uncalibrated G is advisory, not a constitutional alarm.
        let primary = match self.primary_pathology() {
            Some(Dimension::G) if !G_CALIBRATED => "HEURISTIC_ADVISORY".to_string(),
            Some(d) => d.failure().to_string(),
            None => "UNKNOWN".to_string(),
        };
        if unwired_count > 0 {
            return format!("PARTIAL_WIRING:{}", primary);
        }
        format!("PARADOX:{}", primary)
    }

    fn omega_anchored(&self) -> bool {
        let Some(st) = self.dims.get(&Dimension::Omega0) else {
            return false;
        };
        if st.epistemology != Epistemology::Feel {
            return true;
        }
        self.dims
            .iter()
            .filter(|(d, s)| {
                *d != &Dimension::Omega0
                    && (s.epistemology == Epistemology::Witness
                        || s.epistemology == Epistemology::Measure)
            })
            .map(|(_, s)| s.last_update_cycle)
            .max()
            .is_some_and(|anchor_cycle| {
                self.cycle.saturating_sub(anchor_cycle) <= self.feel_anchor_n
            })
    }
}

/// Band label + pathological flag from effective health h ∈ [0,1].
fn band_of(h: f64) -> (&'static str, bool) {
    if h >= 0.75 {
        ("HEALTHY", false)
    } else if h >= 0.5 {
        ("CAUTION", false)
    } else {
        ("PATHOLOGICAL", true)
    }
}

// RED-010: G (governance) calibration state.
// A-FORGE `forge_evaluate` declares G as "PHASE 1 HEURISTIC,
// calibration_required: true". Until G is calibrated, its pathological band
// MUST NOT trigger the constitutional alarm `GOVERNANCE_COLLAPSE` — it is
// advisory only and reports `HEURISTIC_ADVISORY`.
const G_CALIBRATED: bool = false;
const G_CALIBRATION_STATE: &str = "PHASE_1_HEURISTIC_UNCALIBRATED";

// ── Independence Monitor (INV-3, spec §1.1) ──────────────────────────────

/// Running window of per-dimension health for independence tracking.
#[derive(Debug, Clone, Default)]
pub struct IndependenceMonitor {
    /// dimension code → recent h history
    pub history: BTreeMap<Dimension, Vec<f64>>,
    pub max_window: usize,
}

impl IndependenceMonitor {
    pub fn new(max_window: usize) -> Self {
        Self {
            history: BTreeMap::new(),
            max_window,
        }
    }

    pub fn record(&mut self, vector: &VectorStore) {
        for dim in [
            Dimension::Fq,
            Dimension::G,
            Dimension::J,
            Dimension::W3,
            Dimension::CDark,
            Dimension::DS,
            Dimension::Omega0,
        ] {
            // Unwired dims don't contribute to independence math (absence is
            // not a value). Only wired dims with readings are recorded.
            //
            // Record band-normalized RAW value, not decayed health.
            // Correlating h_eff (shared tick + same half-life) manufactured
            // ρ=1.0 across stale constants — a dashboard lie (2026-08-18).
            if !vector.is_wired(dim) {
                continue;
            }
            let Some(st) = vector.dims.get(&dim) else {
                continue;
            };
            let sample = band_normalize(dim, st.value);
            let entry = self.history.entry(dim).or_default();
            if entry.len() >= self.max_window {
                entry.remove(0);
            }
            entry.push(sample);
        }
    }

    /// All wired pairs whose Pearson |ρ| exceeds the 0.85 threshold — the raw
    /// observability denominator. This is CORRELATION, not collapse: two
    /// dimensions can move together perfectly and both be healthy. Kept
    /// separate from `collapse_pairs` so the signal stays visible without
    /// overstating it as an independence failure.
    pub fn correlated_pairs(&self) -> Vec<(Dimension, Dimension, f64)> {
        let dims = [
            Dimension::Fq,
            Dimension::G,
            Dimension::J,
            Dimension::W3,
            Dimension::CDark,
            Dimension::DS,
            Dimension::Omega0,
        ];
        let mut out = Vec::new();
        for (i, d1) in dims.iter().enumerate() {
            for d2 in dims.iter().skip(i + 1) {
                if let (Some(a), Some(b)) = (self.history.get(d1), self.history.get(d2)) {
                    if a.len() < 3 || b.len() < 3 {
                        continue;
                    }
                    let r = pearson(a, b);
                    if r.abs() > 0.85 {
                        out.push((*d1, *d2, r));
                    }
                }
            }
        }
        out
    }

    /// The INV-3 independence test proper. A high-correlation pair is a
    /// COLLAPSE only when (1) exactly one dimension is currently pathological
    /// (latest recorded health < 0.5) while the other is healthy (>= 0.5) — a
    /// bad dimension dragging a good one — and (2) the pair is not
    /// structurally coupled (see `STRUCTURAL_PAIRS`). Two co-varying HEALTHY
    /// dims, and one-producer coordinate pairs, are correlations not collapses.
    /// (defect #1, measured 2026-12-11: g↔j ρ=-1.0, both healthy, was
    /// mislabelled a collapse.)
    pub fn collapse_pairs(&self) -> Vec<(Dimension, Dimension, f64)> {
        self.correlated_pairs()
            .into_iter()
            .filter(|(d1, d2, _r)| {
                if structurally_coupled(*d1, *d2) {
                    return false;
                }
                let d1_patho = self
                    .history
                    .get(d1)
                    .and_then(|v| v.last())
                    .is_some_and(|v| *v < 0.5);
                let d2_patho = self
                    .history
                    .get(d2)
                    .and_then(|v| v.last())
                    .is_some_and(|v| *v < 0.5);
                d1_patho ^ d2_patho
            })
            .collect()
    }
}

/// Pairs that are two coordinates of ONE producer's output, so their
/// correlation is structural collinearity, never an independence state.
/// `g` and `j` are both emitted by A-FORGE `forge_evaluate` (g = apex
/// G = (A·P·E·X)^(1/4), j = authorization residual). Correlating them is
/// producer ↔ transform(producer) — the same category error the spec flags
/// for τ (§1.1, INV-11). Single source for the filter and the /health
/// disclosure.
pub const STRUCTURAL_PAIRS: &[(Dimension, Dimension)] = &[(Dimension::G, Dimension::J)];

fn structurally_coupled(a: Dimension, b: Dimension) -> bool {
    STRUCTURAL_PAIRS
        .iter()
        .any(|(x, y)| (*x == a && *y == b) || (*x == b && *y == a))
}

fn pearson(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len().min(b.len()) as f64;
    if n < 2.0 {
        return 0.0;
    }
    let a_mean = a.iter().take(n as usize).sum::<f64>() / n;
    let b_mean = b.iter().take(n as usize).sum::<f64>() / n;
    let mut num = 0.0;
    let mut da = 0.0;
    let mut db = 0.0;
    for i in 0..n as usize {
        let x = a[i] - a_mean;
        let y = b[i] - b_mean;
        num += x * y;
        da += x * x;
        db += y * y;
    }
    // Near-constant series: repeated /health polling on an almost-flat health
    // scalar (std ~1e-4) must not manufacture a spurious ±1.0 correlation
    // (INV-3 false-fire class, 2026-08-18). Gate on STANDARD DEVIATION of the
    // band-normalized readings — a fixed sum-of-squares threshold (da) would
    // drift with window length n, so the guard is unit-honest here. Below
    // MIN_STD there is no trajectory to correlate: return 0.0 (absence of
    // signal, not a collapse claim).
    const MIN_STD: f64 = 1e-3;
    let var_a = da / n;
    let var_b = db / n;
    if var_a.sqrt() < MIN_STD || var_b.sqrt() < MIN_STD {
        0.0
    } else {
        num / (da.sqrt() * db.sqrt())
    }
}

// ── Tests ────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_band_fq_both_tails_disease() {
        // FQ = 6.5 (VERIFICATION_DOMINANCE) → 0.0, not 1.0 (scalar trap killed)
        assert!(band_normalize(Dimension::Fq, 6.5) < 0.1);
        assert!(band_normalize(Dimension::Fq, 0.05) == 0.0); // BURNING
        assert!(band_normalize(Dimension::Fq, 1.0) > 0.99); // peak
        assert!(band_normalize(Dimension::Fq, 0.5) > 0.4); // lower healthy edge
        assert!(band_normalize(Dimension::Fq, 2.0) > 0.79); // upper healthy edge
    }

    #[test]
    fn test_band_g_monotone() {
        assert!(band_normalize(Dimension::G, 0.9) > band_normalize(Dimension::G, 0.6));
        assert!(band_normalize(Dimension::G, 0.95) <= 1.0);
    }

    #[test]
    fn test_band_j_small_good() {
        assert!(band_normalize(Dimension::J, 0.3) > 0.99);
        assert!(band_normalize(Dimension::J, 0.6) > 0.99);
        assert!(band_normalize(Dimension::J, 3.0) < 0.25);
    }

    #[test]
    fn test_band_cdark_low_good() {
        assert!(band_normalize(Dimension::CDark, 0.2) > 0.9);
        assert!(band_normalize(Dimension::CDark, 0.6) == 0.0);
    }

    #[test]
    fn test_band_omega_zero_is_dead() {
        assert!(band_normalize(Dimension::Omega0, 0.0) == 0.0);
        assert!(band_normalize(Dimension::Omega0, 0.04) > 0.99);
        assert!(band_normalize(Dimension::Omega0, 0.12) == 0.0);
    }

    #[test]
    fn test_tau_decay() {
        // At half-life, health halves
        let h = decay(1.0, 100, 100);
        assert!((h - 0.5).abs() < 0.01);
        // Fresh: no meaningful decay
        let h2 = decay(1.0, 1, 100);
        assert!(h2 > 0.99);
        // Dead after 6 half-lives
        let h3 = decay(1.0, 700, 100);
        assert!(h3 < 0.01);
    }

    #[test]
    fn test_freshness_bands() {
        assert_eq!(freshness_band(50, 100), Freshness::Fresh);
        assert_eq!(freshness_band(200, 100), Freshness::Aging);
        assert_eq!(freshness_band(400, 100), Freshness::Stale);
        assert_eq!(freshness_band(700, 100), Freshness::Dead);
    }

    #[test]
    fn test_feel_unanchored_demotes_to_unmeasured() {
        let mut vs = VectorStore::new();
        vs.tick();
        // Ω₀ ingested as FEEL without anchor
        vs.ingest(
            Dimension::Omega0,
            0.04,
            Epistemology::Feel,
            "humility",
            "333-AGI",
            false,
        );
        let (h, _, unmeasured) = vs.health(Dimension::Omega0);
        assert!(unmeasured);
        assert_eq!(h, 0.0);
        // After 20 cycles (beyond N=10), still unanchored
        for _ in 0..20 {
            vs.tick();
        }
        let (_, _, unmeasured) = vs.health(Dimension::Omega0);
        assert!(unmeasured);
        // Anchoring via W³ (WITNESS) within N cycles restores it
        vs.ingest(
            Dimension::W3,
            0.8,
            Epistemology::Witness,
            "forge_witness",
            "A-FORGE",
            true,
        );
        vs.tick();
        let (h, _, unmeasured) = vs.health(Dimension::Omega0);
        assert!(!unmeasured);
        assert!(h > 0.5);
    }

    #[test]
    fn test_rank_fail_closed() {
        // GENUINELY unanchored: no WITNESS/MEASURE in the store at all.
        let mut vs = VectorStore::new();
        vs.tick();
        vs.inject_fq(Some(1.0));
        vs.ingest(
            Dimension::Omega0,
            0.04,
            Epistemology::Feel,
            "humility",
            "333-AGI",
            false,
        );
        // Ω₀ unanchored → rank must collapse to 0.0 (fail-closed)
        let rank = vs.rank();
        assert_eq!(rank, 0.0);
        // Now build a full healthy vector — W3 (WITNESS) anchors Ω₀
        vs.ingest(
            Dimension::G,
            0.9,
            Epistemology::Witness,
            "evaluate",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::J,
            0.3,
            Epistemology::Measure,
            "apex",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::W3,
            0.85,
            Epistemology::Witness,
            "witness",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::CDark,
            0.2,
            Epistemology::Measure,
            "evaluate",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::DS,
            -0.05,
            Epistemology::Measure,
            "entropy",
            "arifFlow",
            true,
        );
        vs.tick();
        let rank = vs.rank();
        assert!(rank > 0.5, "rank was {}", rank);
    }

    #[test]
    fn test_constellation_detects_simulation() {
        let mut vs = VectorStore::new();
        vs.tick();
        vs.inject_fq(Some(0.05)); // BURNING → simulation
        vs.ingest(
            Dimension::G,
            0.9,
            Epistemology::Witness,
            "evaluate",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::J,
            0.3,
            Epistemology::Measure,
            "apex",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::W3,
            0.85,
            Epistemology::Witness,
            "witness",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::CDark,
            0.2,
            Epistemology::Measure,
            "evaluate",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::DS,
            -0.05,
            Epistemology::Measure,
            "entropy",
            "arifFlow",
            true,
        );
        vs.ingest(
            Dimension::Omega0,
            0.04,
            Epistemology::Feel,
            "humility",
            "333-AGI",
            true,
        );
        let c = vs.constellation();
        assert_eq!(c, "SIMULATION");
    }

    #[test]
    fn test_driving_pathology_names_w3_driver() {
        // The 2026-11-19 live state, reproduced: every dimension healthy
        // except W3 = 0.4622 (witness legs). The diagnosis block must name
        // W3 as the driver, not emit an unattributed failure label.
        let mut vs = VectorStore::new();
        vs.tick();
        vs.inject_fq(Some(1.2)); // HEALTHY band
        vs.ingest(
            Dimension::G,
            0.9,
            Epistemology::Witness,
            "evaluate",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::J,
            0.3,
            Epistemology::Measure,
            "apex",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::W3,
            0.4622,
            Epistemology::Witness,
            "witness",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::CDark,
            0.2,
            Epistemology::Measure,
            "evaluate",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::DS,
            -0.05,
            Epistemology::Measure,
            "entropy",
            "arifFlow",
            true,
        );
        vs.ingest(
            Dimension::Omega0,
            0.04,
            Epistemology::Feel,
            "humility",
            "333-AGI",
            true,
        );
        assert_eq!(vs.constellation(), "COHERENCE_FRACTURE");
        let (d, raw, h) = vs
            .driving_pathology()
            .expect("pathological W3 must yield a driver");
        assert_eq!(d, Dimension::W3);
        assert!((raw - 0.4622).abs() < 1e-9, "raw was {}", raw);
        assert!(h < 0.5, "health was {}", h);
    }

    #[test]
    fn test_driving_pathology_none_when_flowing() {
        // Same wiring, everything healthy: no driver, no label.
        let mut vs = VectorStore::new();
        vs.tick();
        vs.inject_fq(Some(1.2));
        vs.ingest(
            Dimension::G,
            0.9,
            Epistemology::Witness,
            "evaluate",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::J,
            0.3,
            Epistemology::Measure,
            "apex",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::W3,
            0.85,
            Epistemology::Witness,
            "witness",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::CDark,
            0.2,
            Epistemology::Measure,
            "evaluate",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::DS,
            -0.05,
            Epistemology::Measure,
            "entropy",
            "arifFlow",
            true,
        );
        vs.ingest(
            Dimension::Omega0,
            0.04,
            Epistemology::Feel,
            "humility",
            "333-AGI",
            true,
        );
        assert_eq!(vs.constellation(), "FLOWING");
        assert!(vs.driving_pathology().is_none());
    }

    #[test]
    fn test_constellation_flowing() {
        let mut vs = VectorStore::new();
        vs.tick();
        vs.inject_fq(Some(1.0));
        vs.ingest(
            Dimension::G,
            0.9,
            Epistemology::Witness,
            "evaluate",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::J,
            0.3,
            Epistemology::Measure,
            "apex",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::W3,
            0.85,
            Epistemology::Witness,
            "witness",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::CDark,
            0.2,
            Epistemology::Measure,
            "evaluate",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::DS,
            -0.05,
            Epistemology::Measure,
            "entropy",
            "arifFlow",
            true,
        );
        vs.ingest(
            Dimension::Omega0,
            0.04,
            Epistemology::Feel,
            "humility",
            "333-AGI",
            true,
        );
        vs.ingest(
            Dimension::W3,
            0.85,
            Epistemology::Witness,
            "witness",
            "A-FORGE",
            true,
        );
        let c = vs.constellation();
        assert_eq!(c, "FLOWING");
    }

    #[test]
    fn test_independence_monitor() {
        let mut mon = IndependenceMonitor::new(10);
        let mut vs = VectorStore::new();
        // Two dims that always move together
        for _ in 0..10 {
            vs.tick();
            vs.inject_fq(Some(1.0));
            vs.ingest(
                Dimension::G,
                0.9,
                Epistemology::Witness,
                "e",
                "A-FORGE",
                true,
            );
            vs.ingest(
                Dimension::W3,
                0.9,
                Epistemology::Witness,
                "w",
                "A-FORGE",
                true,
            );
            vs.ingest(
                Dimension::J,
                0.3,
                Epistemology::Measure,
                "a",
                "A-FORGE",
                true,
            );
            vs.ingest(
                Dimension::CDark,
                0.2,
                Epistemology::Measure,
                "e",
                "A-FORGE",
                true,
            );
            vs.ingest(
                Dimension::DS,
                -0.05,
                Epistemology::Measure,
                "e",
                "arifFlow",
                true,
            );
            vs.ingest(
                Dimension::Omega0,
                0.04,
                Epistemology::Feel,
                "h",
                "333-AGI",
                true,
            );
            mon.record(&vs);
        }
        // Same constant readings: no variance → ρ=0, not a collapse.
        let pairs = mon.collapse_pairs();
        assert!(
            pairs.is_empty(),
            "constant readings must not fake INV-3 collapse: {:?}",
            pairs
        );

        // Lockstep raw motion of G and W3 should still fire.
        let mut mon2 = IndependenceMonitor::new(10);
        let mut vs2 = VectorStore::new();
        for i in 0..10 {
            vs2.tick();
            let v = 0.4 + (i as f64) * 0.05;
            vs2.ingest(Dimension::G, v, Epistemology::Witness, "e", "A-FORGE", true);
            vs2.ingest(
                Dimension::W3,
                v,
                Epistemology::Witness,
                "w",
                "A-FORGE",
                true,
            );
            vs2.ingest(
                Dimension::J,
                0.3,
                Epistemology::Measure,
                "a",
                "A-FORGE",
                true,
            );
            vs2.ingest(
                Dimension::CDark,
                0.2,
                Epistemology::Measure,
                "e",
                "A-FORGE",
                true,
            );
            vs2.ingest(
                Dimension::DS,
                -0.05,
                Epistemology::Measure,
                "e",
                "arifFlow",
                true,
            );
            vs2.ingest(
                Dimension::Omega0,
                0.04,
                Epistemology::Feel,
                "h",
                "333-AGI",
                true,
            );
            vs2.inject_fq(Some(1.0));
            mon2.record(&vs2);
        }
        let pairs2 = mon2.collapse_pairs();
        assert!(
            pairs2.is_empty(),
            "two HEALTHY co-varying dims (lockstep G/W3, both >=0.5) must \
             NOT be a collapse — INV-3 fires only when ONE is pathological: {:?}",
            pairs2
        );

        // Positive control (defect #1 contract): a genuinely pathological dim
        // co-varying with a healthy one IS a collapse (a bad dim drags a good
        // one). G stays <0.5 (latest 0.48) while W3 stays >=0.5 (latest 0.87),
        // both strictly increasing → ρ=+1.0, one pathological → must fire.
        let mut mon3 = IndependenceMonitor::new(10);
        let mut vs3 = VectorStore::new();
        for i in 0..10 {
            vs3.tick();
            let gv = 0.30 + (i as f64) * 0.02; // 0.30..=0.48 → pathological
            let wv = 0.60 + (i as f64) * 0.03; // 0.60..=0.87 → healthy
            vs3.ingest(
                Dimension::G,
                gv,
                Epistemology::Witness,
                "e",
                "A-FORGE",
                true,
            );
            vs3.ingest(
                Dimension::W3,
                wv,
                Epistemology::Witness,
                "w",
                "A-FORGE",
                true,
            );
            vs3.ingest(
                Dimension::J,
                0.3,
                Epistemology::Measure,
                "a",
                "A-FORGE",
                true,
            );
            vs3.ingest(
                Dimension::CDark,
                0.2,
                Epistemology::Measure,
                "e",
                "A-FORGE",
                true,
            );
            vs3.ingest(
                Dimension::DS,
                -0.05,
                Epistemology::Measure,
                "e",
                "arifFlow",
                true,
            );
            vs3.ingest(
                Dimension::Omega0,
                0.04,
                Epistemology::Feel,
                "h",
                "333-AGI",
                true,
            );
            vs3.inject_fq(Some(1.0));
            mon3.record(&vs3);
        }
        let pairs3 = mon3.collapse_pairs();
        assert!(
            pairs3.iter().any(|(a, b, r)| {
                matches!(
                    (*a, *b),
                    (Dimension::G, Dimension::W3) | (Dimension::W3, Dimension::G)
                ) && r.abs() > 0.85
            }),
            "pathological G + healthy W3 co-moving must collapse: {:?}",
            pairs3
        );
    }

    // ── PARTIAL_WIRING / PENDING_WIRING semantics ──────────────────────
    //
    // Spec §9 STEPs are individually approved by ARIF. Until a STEP ships,
    // its dimension is unwired. Unwired dims must NOT be diagnosed as
    // pathology — they are pending ARIF approval, not broken.

    #[test]
    fn test_correlated_vs_collapse_split() {
        // (a) The live g↔j shape: two HEALTHY dims whose band-normalized
        // samples move in opposite directions (ρ≈-1). Correlation must be
        // VISIBLE in correlated_pairs, but it is NOT a collapse (neither
        // pathological). G raw rises (band = clamp, rises); J raw rises so its
        // reciprocal band 0.6/|J| falls → anti-correlated.
        let mut mon = IndependenceMonitor::new(10);
        let mut vs = VectorStore::new();
        for i in 0..10 {
            vs.tick();
            let gv = 0.81 + (i as f64) * 0.01; // band up, healthy
            let jv = 0.62 + (i as f64) * 0.01; // band 0.968..=0.845 down, healthy
            vs.ingest(
                Dimension::G,
                gv,
                Epistemology::Witness,
                "e",
                "A-FORGE",
                true,
            );
            vs.ingest(
                Dimension::J,
                jv,
                Epistemology::Measure,
                "a",
                "A-FORGE",
                true,
            );
            vs.inject_fq(Some(1.0));
            mon.record(&vs);
        }
        let has_gj = |v: &[(Dimension, Dimension, f64)]| {
            v.iter().any(|(a, b, r)| {
                matches!(
                    (*a, *b),
                    (Dimension::G, Dimension::J) | (Dimension::J, Dimension::G)
                ) && r.abs() > 0.85
            })
        };
        assert!(
            has_gj(&mon.correlated_pairs()),
            "g↔j high correlation must stay VISIBLE: {:?}",
            mon.correlated_pairs()
        );
        assert!(
            !has_gj(&mon.collapse_pairs()),
            "g↔j both healthy must NOT be a collapse: {:?}",
            mon.collapse_pairs()
        );

        // (b) Structural exclusion does real work: G pathological + J healthy
        // alone passes the XOR pathology test, but (G,J) is producer-collinear
        // and must still be excluded from collapse_pairs.
        let mut mon2 = IndependenceMonitor::new(10);
        let mut vs2 = VectorStore::new();
        for i in 0..10 {
            vs2.tick();
            let gv = 0.30 + (i as f64) * 0.02; // pathological, band up
            let jv = 0.62 + (i as f64) * 0.01; // healthy, band down → anti
            vs2.ingest(
                Dimension::G,
                gv,
                Epistemology::Witness,
                "e",
                "A-FORGE",
                true,
            );
            vs2.ingest(
                Dimension::J,
                jv,
                Epistemology::Measure,
                "a",
                "A-FORGE",
                true,
            );
            vs2.inject_fq(Some(1.0));
            mon2.record(&vs2);
        }
        assert!(
            has_gj(&mon2.correlated_pairs()),
            "structural g↔j must still show in correlated_pairs: {:?}",
            mon2.correlated_pairs()
        );
        assert!(
            !has_gj(&mon2.collapse_pairs()),
            "structurally coupled (g,j) excluded from collapse even when G pathological: {:?}",
            mon2.collapse_pairs()
        );
    }

    #[test]
    fn test_pearson_suppresses_micro_noise() {
        // Two near-flat series (std << MIN_STD=1e-3) with tiny opposite
        // wiggles — the /health-polling shape that used to yield spurious
        // ±1.0. Must read 0.0 (absence of signal), not a fake correlation.
        let a: Vec<f64> = (0..100).map(|i| 0.9000 + (i as f64) * 1e-6).collect();
        let b: Vec<f64> = (0..100).map(|i| 0.8000 - (i as f64) * 1e-6).collect();
        assert_eq!(
            pearson(&a, &b),
            0.0,
            "micro-noise must not be a correlation"
        );

        // Sanity: a real trajectory still correlates (anti-correlated here).
        let c: Vec<f64> = (0..100).map(|i| 0.2 + (i as f64) * 0.005).collect();
        let d: Vec<f64> = (0..100).map(|i| 0.8 - (i as f64) * 0.005).collect();
        assert!(
            pearson(&c, &d) < -0.99,
            "real anti-trajectory must correlate"
        );
    }

    #[test]
    fn test_is_wired_distinguishes_unwired_from_wired() {
        let mut vs = VectorStore::new();
        vs.tick();
        // Only FQ wired.
        vs.inject_fq(Some(1.0));
        assert!(vs.is_wired(Dimension::Fq));
        assert!(!vs.is_wired(Dimension::G));
        assert!(!vs.is_wired(Dimension::Omega0));
        assert_eq!(vs.wired_count(), 1);
    }

    #[test]
    fn test_health_unwired_is_not_pathology() {
        let vs = VectorStore::new();
        let (h, fb, is_pathology) = vs.health(Dimension::G);
        assert_eq!(h, 0.0);
        assert_eq!(fb, Freshness::Pending);
        assert!(
            !is_pathology,
            "unwired dim must NOT be flagged as pathology"
        );
    }

    #[test]
    fn test_vector_state_pending_wiring_for_unwired() {
        let mut vs = VectorStore::new();
        vs.tick();
        vs.inject_fq(Some(1.0)); // FQ wired, others unwired
        let state = vs.vector_state();
        let fq = state.get("fq").unwrap();
        let g = state.get("g").unwrap();
        let j = state.get("j").unwrap();
        let w3 = state.get("w3").unwrap();
        let cd = state.get("c_dark").unwrap();
        let ds = state.get("ds").unwrap();
        let om = state.get("omega").unwrap();

        // FQ is wired + healthy.
        assert_eq!(fq["wiring"], "WIRED");
        assert_eq!(fq["band"], "HEALTHY");
        assert_eq!(fq["pathological"], false);

        // 6 unwired dims — all PENDING_WIRING, all NOT pathological.
        for dim_state in [g, j, w3, cd, ds, om] {
            assert_eq!(dim_state["wiring"], "UNWIRED");
            assert_eq!(dim_state["band"], "PENDING_WIRING");
            assert_eq!(dim_state["freshness"], "Pending");
            assert_eq!(dim_state["pathological"], false);
            assert!(dim_state["h"].is_null());
            assert!(dim_state["value"].is_null());
            assert!(dim_state["producer"].is_null());
            assert!(dim_state["epistemic"].is_null());
        }
    }

    #[test]
    fn test_constellation_partial_wiring_clean() {
        // Only FQ wired, FQ healthy → PARTIAL_WIRING (not GOVERNANCE_COLLAPSE).
        let mut vs = VectorStore::new();
        vs.tick();
        vs.inject_fq(Some(1.0));
        assert_eq!(vs.constellation(), "PARTIAL_WIRING");
    }

    #[test]
    fn test_constellation_partial_wiring_with_pathology() {
        // Only FQ wired, FQ BURNING → PARTIAL_WIRING:SIMULATION (not ONTOLOGY_BREACH).
        let mut vs = VectorStore::new();
        vs.tick();
        vs.inject_fq(Some(0.05)); // BURNING
        let c = vs.constellation();
        assert!(c.starts_with("PARTIAL_WIRING:"), "got {}", c);
        assert!(c.contains("SIMULATION"), "got {}", c);
    }

    #[test]
    fn test_constellation_all_unwired() {
        // Nothing wired → PARTIAL_WIRING (not ONTOLOGY_BREACH).
        let vs = VectorStore::new();
        assert_eq!(vs.constellation(), "PARTIAL_WIRING");
    }

    #[test]
    fn test_rank_skips_unwired_dims() {
        // Only FQ wired at healthy value → rank should reflect what's wired,
        // not collapse to 0 due to missing dims.
        let mut vs = VectorStore::new();
        vs.tick();
        vs.inject_fq(Some(1.0));
        let rank = vs.rank();
        assert!(rank > 0.5, "rank was {}", rank);
        assert!(rank <= 1.0);
    }

    #[test]
    fn test_rank_zero_when_nothing_wired() {
        let vs = VectorStore::new();
        assert_eq!(vs.rank(), 0.0);
    }

    #[test]
    fn test_rank_fail_closed_still_holds_when_unanchored_wired_dim() {
        // Even with unwired dims excluded, an UNANCHORED FEEL still kills rank.
        let mut vs = VectorStore::new();
        vs.tick();
        vs.inject_fq(Some(1.0));
        vs.ingest(
            Dimension::Omega0,
            0.04,
            Epistemology::Feel,
            "humility",
            "333-AGI",
            false, // UNANCHORED
        );
        // Ω₀ unanchored → rank must collapse to 0.0 (fail-closed)
        let rank = vs.rank();
        assert_eq!(rank, 0.0);
    }

    #[test]
    fn test_primary_pathology_skips_unwired() {
        // Only FQ wired, FQ healthy. primary_pathology should be None
        // (no pathology among wired dims), not G (which is just unwired).
        let mut vs = VectorStore::new();
        vs.tick();
        vs.inject_fq(Some(1.0));
        assert!(vs.primary_pathology().is_none());
    }

    #[test]
    fn test_independence_monitor_skips_unwired() {
        // Record 10 cycles. Only FQ wired. IndependenceMonitor should
        // not record unwired dims (no spurious zero entries).
        let mut mon = IndependenceMonitor::new(10);
        let mut vs = VectorStore::new();
        for _ in 0..10 {
            vs.tick();
            vs.inject_fq(Some(1.0));
            mon.record(&vs);
        }
        // Only FQ should have history.
        assert!(mon.history.get(&Dimension::Fq).is_some());
        for d in [
            Dimension::G,
            Dimension::J,
            Dimension::W3,
            Dimension::CDark,
            Dimension::DS,
            Dimension::Omega0,
        ] {
            assert!(
                mon.history.get(&d).is_none() || mon.history.get(&d).unwrap().is_empty(),
                "unwired dim {:?} should not have history",
                d
            );
        }
    }

    #[test]
    fn test_partial_wiring_does_not_collude_with_full_wiring() {
        // Regression: ensure full-vector wiring still produces the right
        // constellation (no PARTIAL_WIRING false positive when all 7 wired).
        let mut vs = VectorStore::new();
        vs.tick();
        vs.inject_fq(Some(1.0));
        vs.ingest(
            Dimension::G,
            0.9,
            Epistemology::Witness,
            "e",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::J,
            0.3,
            Epistemology::Measure,
            "a",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::W3,
            0.85,
            Epistemology::Witness,
            "w",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::CDark,
            0.2,
            Epistemology::Measure,
            "e",
            "A-FORGE",
            true,
        );
        vs.ingest(
            Dimension::DS,
            -0.05,
            Epistemology::Measure,
            "e",
            "arifFlow",
            true,
        );
        vs.ingest(
            Dimension::Omega0,
            0.04,
            Epistemology::Feel,
            "h",
            "333-AGI",
            true,
        );
        assert_eq!(vs.wired_count(), 7);
        assert_eq!(vs.constellation(), "FLOWING");
    }
}
