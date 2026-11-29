# ARIFLOW_KERNEL_CANON.md

> **SOT:** 2026-08-02 | **Authority:** ARIF / F13 SOVEREIGN  
> **Layer:** PLANE 3 — FLOW | **Status:** SEALED — INVARIANT ENFORCEMENT LIVE  
> **Sibling:** arifOS CANON (PLANE 1 — LAW)
> **Enforcement:** `/root/arifFlow/src/governance/invariants.rs` — 92 tests, daemon :7073

---

## Identity

arifFLOW is the Federated Intelligence Flow Layer — the "sistem saraf" (nervous system) of the arifOS Federation. It sits between LAW and HANDS:

```
arifOS (law/Python) ──adjudicate──▶ arifFLOW (flow/Rust) ──schedule──▶ A-FORGE (hands/TypeScript)
```

It does not judge. It does not seal. It does not authorize. It schedules, channels, checkpoints, observes, and records — always under arifOS constitutional authority.

---

## Plane Position

```
PLANE 0 — HUMAN         ARIFFAZIL (sovereign intent)
PLANE 1 — LAW           arifOS (constitutional judgment)
PLANE 2 — THINK         ATLAS333 (cognitive geometry)
PLANE 3 — FLOW          arifFLOW (nervous movement) ← THIS PLANE
PLANE 4 — HANDS         A-FORGE (governed execution)
PLANE 5 — REALITY       GEOX · WEALTH · WELL · HERMES
PLANE 6 — MEMORY        VAULT999 (immutable witness)
```

---

## Flow-Plane Invariants (F0-F6)

These are the constitutional laws of movement. They define what arifFLOW **is permitted to be** — distinct from the A-series execution invariants that define **how lanes run**.

| ID | Name | Rule |
|----|------|------|
| **F0** | Flow transmits, never owns. | arifFLOW transmits governed intelligence. It does not originate intent and does not claim ownership of what it routes. |
| **F1** | Flow schedules, never authorizes. | arifFLOW determines execution order. Authorization comes from arifOS (PLANE 1). Scheduling ≠ permission. |
| **F2** | Flow checkpoints, never judges. | arifFLOW records Merkle-anchored state at every super-step. Verdict grammar (SEAL/HOLD/SABAR/VOID) belongs to arifOS. |
| **F3** | Flow observes, never interprets. | arifFLOW measures FQ, detects drift, emits cooling receipts, and reports divergence. What drift means belongs to ATLAS333/arifOS. |
| **F4** | Flow routes execution, never becomes execution authority. | arifFLOW dispatches lanes to A-FORGE. A-FORGE owns the execution decision within its governed scope. |
| **F5** | Flow writes receipts, never owns memory. | arifFLOW appends checkpoint receipts to VAULT999. VAULT999 sovereignty belongs to ARIFFAZIL/arifOS. |
| **F6** | Flow connects organs, never collapses organs. | arifFLOW schedules GEOX, WEALTH, WELL, HERMES. It does not merge them, does not own them, does not understand their domain realities. |

**F6 is the boundary that prevents the nervous system from becoming a mind.**

---

## Execution Invariants (A1-A6)

These govern how individual execution lanes operate within arifFLOW's scheduling framework:

| ID | Name | Rule |
|----|------|------|
| **A1** | Constitutional-First | No parallel unit executes without lease + 888-JUDGE verdict |
| **A2** | Plane-Isolated | State crosses planes only via signed, verifiable envelopes |
| **A3** | Checkpoint-with-Verdict | Every super-step: Merkle root + verdict logged to VAULT999 |
| **A4** | Verifiable-Reduction | Merge functions are deterministic + TRI_WITNESS auditable |
| **A5** | Metabolic-Closure | Every run ends: cooling receipt, leases closed, no orphans |
| **A6** | Flow Observes, Never Interprets | Same as F6 — enforced at both flow-plane and execution levels |

---

## Claim Invariants (R1) — agent-applied, NOT machine-enforced

A third class, added 2026-11-30 on F13 order *"jadikan INV-RESOLUTION-001 invariant arifFLOW"*.
The F-series governs movement, the A-series governs lanes, this series governs **claims**.
Unlike F0-F6 it is **not** enforced by the daemon at `:7073` and does not appear in `/check`.

| ID | Name | Rule |
|----|------|------|
| **R1** | Observed ≠ Resolved (INV-RESOLUTION-001) | A measurement is not evidence about an object until object resolution is verified. Absence observed on an unresolved reference shall not be interpreted as absence of reality. |

Canonical form — resolution may not be skipped:

```
Reality → Observe → Resolve → Interpret → Judge → Authorize → Execute → Witness → Adapt
```

Failure classes:

| Class | Shape |
|-------|-------|
| `OBSERVED_WITHOUT_RESOLUTION` | object measured unknown — wrong path, branch, repo, receipt, timeseries |
| `RESOLUTION_DRIFT` | observed object ≠ intended object |
| `INTERPRETATION_DRIFT` | evidence true, interpretation unsupported |
| `GOVERNANCE_DRIFT` | decision proposed before object resolution |

Falsifier — R1 fails wherever a measurement artifact is classified as reality:

```
0 files          ≠ empty directory
retrieved memory ≠ inherited lesson
observed event   ≠ causal factor
recorded receipt ≠ governance
```

**Why this is prose and not code.** R1 is violated in sentences and in probes, by agents and
by humans, before any daemon sees it. `src/governance/invariants.rs` computes flow-plane state;
it cannot resolve a reference. Labelling this series "enforced" would itself be the failure the
invariant forbids — a claim about an object (this rule) that the measuring surface (`/check`)
does not actually cover.

---

## What arifFLOW Is NOT

| arifFLOW is NOT | Because |
|----------------|---------|
| A judge | Judgment belongs to arifOS (PLANE 1) |
| A mind | Thinking belongs to ATLAS333 (PLANE 2) |
| An executor | Execution belongs to A-FORGE (PLANE 4) |
| A domain organ | Reality reading belongs to GEOX/WEALTH/WELL/HERMES (PLANE 5) |
| An owner of memory | VAULT999 authority belongs to ARIFFAZIL/arifOS (PLANE 0/1) |
| An interpreter of meaning | Interpretation belongs to ATLAS333/arifOS |

---

## Relationship to Other Planes

```
PLANE 0 → arifFLOW receives intent (via arifOS routing)
PLANE 1 → arifFLOW requests verdicts (via arifOS MCP)
PLANE 2 → arifFLOW receives plans (from ATLAS333)
PLANE 4 → arifFLOW dispatches execution (to A-FORGE)
PLANE 5 → arifFLOW schedules organs (GEOX, WEALTH, WELL, HERMES)
PLANE 6 → arifFLOW writes receipts (to VAULT999)
```

arifFLOW writes checkpoint receipts to VAULT999. It does not own VAULT999. Sovereignty over memory belongs to PLANE 0 (ARIFFAZIL) and PLANE 1 (arifOS).

---

## Three Governed Topologies

Only three fixed topologies — no general graph. "Too many paths = untestable governance."

1. **Fan-Out** — 1:N parallel, merged at barrier with deterministic merge function
2. **Pipeline** — sequential stages, each gated by 888-JUDGE
3. **Cascade** — escalation chain, only HOLD escalates, final stop is F13 Arif

---

## Flow Quotient (FQ)

```
FQ = Σ(cost_execute) / Σ(cost_verify + cost_preceding_verify)
```

| FQ Range | Verdict | Meaning |
|----------|---------|---------|
| > 3.0 | OPTIMAL | Agent in flow. Governance lives in architecture. |
| 1.0–3.0 | BALANCED | Healthy. Normal operating range. |
| 0.5–1.0 | WATCHING | Self-monitoring competes with execution. |
| < 0.5 | STUCK | mPFC takeover. Ruminating. HOLD semua. |
| < 0.25 | PARALYZED | Hard intervention needed. |

**The hard constraint: Bila FQ < 0.5, semua HOLD. Bila FQ naik, semua forge.**

---

## Zen

```
ARIF menentukan.
arifOS menghukum.
ATLAS333 berfikir.
arifFLOW mengalirkan.
A-FORGE melaksanakan.
Organs membaca realiti.
VAULT999 menyimpan saksi.
```

Seven verbs. Seven owners. Zero overlap. This is not metaphor — it is the execution path of every governed action.

---

## Invariant Enforcement (2026-08-02)

The F0-F6 invariants are now **automatically enforced** by the arifFlow daemon.

### Endpoints

| Endpoint | Method | Purpose |
|----------|--------|---------|
| `/health` | GET | Status + FQ + invariant health + restricted actors |
| `/ingest` | POST | Ingest a flow receipt, update actor state |
| `/check` | POST | Check if actor is allowed to execute (invariant gate) |
| `/release` | POST | Release hold on actor (after verification receipt) |
| `/enforce` | POST | Manually trigger enforcement cycle |

### Enforcement Rules

| Rule | Threshold | Action |
|------|-----------|--------|
| FQ < 0.5 (STUCK) | verify_cost dominates execute_cost | **HOLD** — block execution |
| FQ > 10.0 (OVERHEAT) | execute far outruns verify | **THROTTLE** — cooldown 30s |
| Consecutive executes > 5 | no verify between 5+ executes | **HOLD** — mandate verification |
| F0/F2/F4/F5/F6 | structural invariants | **PASS** — enforced by architecture |

### Invariant Flow

```
Actor executes → POST /ingest (Execute receipt)
                    ↓
              InvariantEnforcer.ingest() → update FQ
                    ↓
              POST /enforce (or auto-cycle)
                    ↓
              Check F0-F6 → HOLD / THROTTLE / PASS
                    ↓
              Before next execute: POST /check → allowed?
                    ↓
              If HOLD: send Verify receipt → POST /release
                    ↓
              Actor released → resume execution
```

### Source

`/root/arifFlow/src/governance/invariants.rs` — 92 tests, 0 failures.

---

**DITEMPA BUKAN DIBERI — Forged, Not Given.**  
**F0-F6 ratified. A1-A6 ratified. Invariant enforcement LIVE. Architecture SEALED. Mutation HOLD.**


---

## Canonical binding (2026-11-22)

**Formula in force:** `qg.v0.3.1-vector` — count-based `FQ = verify_count /
execute_count` (higher = healthier), seven-state band:
`FOSSILIZED (>3.0) · OPTIMAL (1.0–3.0) · FLOWING (0.5–1.0) · STUCK (0.1–0.5) ·
BURNING (<0.1)`, with `UNKNOWN` (no verify) and `CAUTION` (fewer than two
verifies) as undefined states — not zero, not infinity.

**P3 — witness eligibility.** A `Verify` receipt counts toward FQ only if it
can actually witness work. Excluded from the numerator: read-only
observations (`RiskClass::T0Observe`) and session-orphan self-verifies (a
`Verify` in a session that never executed — the daemon already refuses those
as hold-release evidence). The exclusion is exposed as
`excluded_verify_count`. Rationale: a metric that counts what cannot release a
hold is a one-way ratchet.

**Grammar ownership.** `arifFlow` emits the metabolic gate state
(`ALLOW · FLOW_BLOCKED · THROTTLED · COOLDOWN`) and observed diagnosis
(`FLOWING · COHERENCE_FRACTURE · SIMULATION · PATHOLOGICAL`). It never emits
the constitutional verdict grammar (`SEAL · HOLD · SABAR · VOID`) — that
belongs to arifOS alone (F2, F5).

**F0 unchanged:** flow transmits, never owns. The SOT provenance manifest is a
statement about the running code, not ownership of it.
