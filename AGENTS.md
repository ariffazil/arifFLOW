<!-- CANONICAL: /root/AGENTS.md -->
<!-- Status: DERIVED — organ-specific extension -->
<!-- truth_rule: cargo test + curl :7073/health beat any prose below -->

# AGENTS.md — arifFlow | arifOS Federation

> **DITEMPA BUKAN DIBERI**  
> **Φ flow engine — schedules, checkpoints, channels, never judges.**  
> **Trinity:** `arifOS (law/Python) · arifFlow (flow/Rust) · A-FORGE (hands/TypeScript)`  
> **Canonical Port:** `7073` (`arifflow.service`) | Authority Ceiling: `METABOLIZE_ONLY`

---

## 1. ATTENTION MEMBRANE — Arif is NOT a Coder (F13 BINDING)

**MUHAMMAD ARIF BIN FAZIL = F13 SOVEREIGN.**
- **NEVER** ask Arif Rust compilation errors, async channel design, FQ weighting, or low-level config questions.
- **When hitting technical uncertainty:** Musyawarah with 333-AGI and 555-ASI, choose the reversible path, execute, and log the receipt.
- **Escalate to Arif F13-class questions ONLY:** Flow graph topological mutations, irreversible receipt retention policy, breaking protocol changes. Single binary ask.
- **NEVER** ask him to copy-paste cargo commands, curl payloads, or terminal logs.

---

## 2. ARIFOS::ANTI_BANGANG_ENGINEERING::v1

Jangan jadi engineer yang pandai menyusahkan manusia. Flow first. Human first.
- **Satu Masalah, Satu Owner, Satu Jalan:** arifFlow owns metabolism, receipts, and execution flow checkpoints. It does not judge and does not execute.
- **Action > Documentation:** Working Rust binary + passing `cargo test` > elaborate scheduler theory.
- **Final Test:** *Adakah hidup manusia lebih lancar dan tenang selepas aliran ini distabilkan?*

---

## 3. Identity

Governed parallel execution engine — constitutional BSP (Bulk Synchronous Parallel) scheduler.
Replaces LangGraph's role under arifOS constitutional law.

**Authority chain:** `arif_judge 888` → `arifFlow schedule` → `A-FORGE execute` → `arif_seal 999`

**3 topologies:** Fan-out (1→N parallel), Pipeline (sequential stages), Cascade (escalation chain)

---

## 4. Declared vs Observed (Reality Map — 2026-08-10)

The constitutional audit of 2026-08-10 surfaced a significant gap between declared architecture
and observed runtime. This section is the honest reconciliation.

### What arifFlow IS at runtime (observed)
- HTTP daemon on :7073 (GET /health, POST /ingest, POST /check, POST /release, POST /enforce, POST /flow)
- Receipt accumulator (in-memory + disk-persisted to `/var/lib/arifflow/receipts.jsonl`)
- Flow Quotient (FQ) monitor — six-state band per Arif F13 spec (v2.1 formula)
- Invariant enforcer (F0-F6 flow-plane, with auto-enforcement cycle every 10s)
- Chain-aware ingest since 2026-08-10 (rejects receipts with invalid previous_receipt_hash)
- Fail-CLOSED advisory gate (Python client default since 2026-08-10)

### What arifFlow IS NOT at runtime (observed)
- BSP scheduler is compiled but not invoked from daemon (lives in `stdin_protocol_loop` only)
- Cross-organ coordination bridges (arifOS :8088, A-FORGE :7071) are compiled but not called
- VAULT999 sealing IS wired to runtime ingest (vault999.rs invoked in /ingest; arifflow_sealed.jsonl hash-chained, chain_position 415+ — stale claim corrected 2026-09-07 FI-008 audit)
- Merkle checkpointing is computed in scheduler path only (dead code at daemon runtime)

### What arifFlow WAS DESIGNED TO BE (aspirational)
- Governed parallel execution engine
- Federation nervous system
- Constitutional BSP scheduler with cross-organ coordination

### Why the gap exists
The deployment shipped the metabolism plane first. The governance plane (scheduler, bridges,
Merkle, VAULT999) exists in source code as a compiled but inactive capability. Two interpretations
are documented:

**Interpretation A (phased deployment):** Build the whole architecture, ship metabolism first,
activate governance plane when needed.

**Interpretation B (deployment drift):** The scheduler was meant to be active but was never
wired into the daemon.

Resolution deferred to F13 SOVEREIGN verdict. Until then: this section is the SOT for actual
behavior.

### Audit Reference
- Full audit: `/root/forge_work/ariflow-audit/` (8 files, 1141 lines)
- Verdict: SABAR (Hold and Investigate)
- 2 assumptions FALSIFIED, 3 WEAKENED, 0 fully SUPPORTED
- Meta-audit verdict (apex-888): SEAL on audit quality

## Invariants

### Flow-Plane (F0-F6) — AUTOMATED ENFORCEMENT LIVE

| ID | Name | Rule | Enforcement |
|----|------|------|-------------|
| F0 | Transmit, Never Own | Flow transmits, never originates intent | Architecture |
| F1 | Schedule, Never Authorize | Scheduling ≠ permission | Architecture |
| F2 | Checkpoint, Never Judge | Verdict grammar belongs to arifOS | Architecture |
| F3 | Observe, Never Interpret | FQ measurement, drift detection | **AUTO** — FQ gate |
| F4 | Route, Never Execute | Execution belongs to A-FORGE | Architecture |
| F5 | Receipt, Never Own Memory | VAULT999 authority: ARIFFAZIL/arifOS | Architecture |
| F6 | Connect, Never Collapse | Organs are independent | Architecture |

### Execution (A1-A6) — enforced in scheduler

| ID | Name | Rule |
|----|------|------|
| A1 | Constitutional-First | No execution without valid lease + 888_JUDGE |
| A2 | Plane-Isolated | Intelligence ↔ Execution planes: signed envelopes only |
| A3 | Checkpoint-with-Verdict | Every super-step: Merkle root + verdict logged |
| A4 | Verifiable-Reduction | Merge functions are deterministic + auditable |
| A5 | Metabolic-Closure | Every run ends: cooling receipt, leases closed |
| A6 | Flow Observes, Never Interprets | Same as F6 — enforced at both planes |

### Claim (R1) — agent-applied, NOT machine-enforced

**R1 · INV-RESOLUTION-001 · Observed ≠ Resolved.** A measurement is not evidence about an
object until object resolution is verified; absence observed on an unresolved reference is
not absence of reality. Canonical form, four failure classes and the falsifier live in
`ARIFLOW_KERNEL_CANON.md` § Claim Invariants (R1).

This is **not** in the FQ gate. `/check` does not enforce it, and must not be read as if it
does — that misreading is the failure mode the invariant exists to catch.

## Invariant Enforcement (FQ Gate)

The daemon (:7073) automatically enforces F0-F6:

| Trigger | Threshold | Action |
|---------|-----------|--------|
| FQ < fq_required (risk-weighted) | per risk_class: T0=0.1, T1=0.3, T2=0.5, T3=1.0 | **HOLD** — verify before execute |
| FQ < 0.1 (BURNING) | extreme under-verification | **WARN** — throttle recommended |
| >5 consecutive executes | no verify between | **HOLD** — mandate verification |
| actor `held: true` | anti-simulation lock | **BLOCK** — must GET /truth first |

### Endpoints

| Endpoint | Method | Purpose |
|----------|--------|---------|
| `/health` | GET | Status + FQ + invariant health + restricted actors |
| `/ingest` | POST | Ingest flow receipt, update actor FQ |
| `/check` | POST | **Invariant gate** — check if actor can execute |
| `/release` | POST | Release hold on actor after verification |
| `/enforce` | POST | Trigger enforcement cycle manually |

### Agent Execution Flow (ALL agents MUST follow)

```
Before execute:
    POST /check {"actor_id": "333-AGI"}
    → 200 allowed=true  → proceed
    → 403 allowed=false → HOLD — send Verify receipt, then release

After execute:
    POST /ingest {step_type: "Execute", ...}

After verify:
    POST /ingest {step_type: "Verify", ...}
    POST /release {"actor_id": "333-AGI"}

Failed inference (402 / 429 / dead pool):
    POST /ingest {step_type: "Route", ...}   # cost_ns=0 — NEVER a costed Execute.
    Route is not counted as work by FQ (receipt.rs counts_as_work = Execute|Seal|Merge).
    Supply failure must stay weightless in FQ: starvation ≠ indiscipline.
```

### Client Libraries

**Shell:**
```bash
source /root/arifFlow/scripts/check.sh
arifflow_check "333-AGI"    # returns 0 if allowed, 1 if blocked
arifflow_release "333-AGI"  # release hold
```

**Python:**
```python
from arifflow.client import check, ingest, release

result = check("333-AGI")
if not result.allowed:
    raise SystemExit(f"HOLD: {result.reason}")

# ... execute ...

ingest("333-AGI", session_id, "Execute", "Observation", cost_ns)
```

## Build & Test

```bash
cargo build --release
cargo test                    # all tests (see CI for count)
cargo clippy                  # lint
cargo fmt                     # format
```

## Protocol

STDIN/STDOUT JSON-L protocol — arifOS sends commands, arifFlow streams verdict requests and results:

1. `configure {topology, lease_id, actor_id, chain_id}` → setup
2. `seed {channel, data}` → inject seed data
3. `step {nodes}` → run super-step → emits `need_verdict`
4. `verdict {class: SEAL|HOLD|VOID|SABAR, ...}` → commit verdict
5. `stop` → emits `cooling {total_steps, final_root, leases_closed}`

## Publish path — documentation goes through a PR (F13 order 2026-11-30)

Documentation and canon changes reach `main` by **pull request**, never by a direct push.

**Why.** On 2026-11-30 a direct `main` push landed `afc81b5..9c3042c` while printing
`Bypassed rule violations for refs/heads/main: Required status check "cargo check --locked && cargo build --locked" is expected`.
The ref moved and the required check never ran. The same workflow already lists `pull_request` in its
triggers, so a PR makes that check a precondition of merge instead of something bypassed after it.

**How.**

```
git switch -c docs/<slug>
git commit -am "docs(...): ..."
git push origin docs/<slug>
gh pr create --base main --fill
gh pr checks --watch          # cargo check --locked && cargo build --locked + arifFlow CI
gh pr merge --squash --delete-branch
```

**Direct push to `main` is reserved for a hotfix that cannot wait for a PR.** If a bypass still happens,
record it as a bypass — with a local run of the exact check command as substitute evidence — and never
as "CI green". A bypassed check did not run.

## Federation Pointers

| What | Where |
|------|-------|
| arifOS kernel | `/root/arifOS/` — port 8088 |
| A-FORGE executor | `/root/A-FORGE/` — port 7071 |
| arifFlow daemon | systemd `arifflow.service` — port 7073 |
| Invariant enforcement | `/root/arifFlow/src/governance/invariants.rs` |
| Client (Python) | `/root/arifFlow/src/py/arifflow/client.py` |
| Client (Shell) | `/root/arifFlow/scripts/check.sh` |
| Canon | `/root/arifFlow/ARIFLOW_KERNEL_CANON.md` |
| Federation landing | `/root/AAA/CLAUDE.md` |

## Versioning

**Iron Rule — date-stamped only.** Tags: `vYYYY.MM.DD`. No semver.
## APEX-ZEN Alignment (canonical)
> **Governance chain:** BUILD → VERIFY → JUDGE → SEAL → ACT → WITNESS
> **Invariant:** CAPABILITY ≠ AUTHORITY
> **Doctrine:** Govern capabilities, not implementations.
> **Canonical ref:** `/root/AAA/canon/APEX-ZEN-CANONICAL-COMPRESSION.md`
> **Motto:** DITEMPA BUKAN DIBERI ⚒️

