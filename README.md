<!-- SOT-MANIFEST
federation_release: v2026.11.22
last_verified: 2026-12-31T02:01:37Z
live_commit: 641222a1d261 (repo_sha on the public /health; not in this repository on 2026-12-31, so the running build can differ from the source here)
apex_zen: A2A delegates ⊥ MCP equips ⊥ ACT mutates ⊥ arifOS governs ⊥ F13 decides
organ: arifFlow
role: METABOLISM organ — FQ pulse, receipt metabolism, attention checkpointing
runtime: arifflow.service (HTTP :7073) + a separate MCP server (:7075; 8 tools, host only)
authority: METABOLIZE_ONLY — never judges, never executes
truth_rule: cargo test + curl :7073/health beat any prose below
-->

<p align="center">
  <img src="docs/assets/arifflow-hero.png" alt="arifFlow — many receipts flowing in, metabolized into one FQ pulse signal; a gate, never a verdict" width="100%">
</p>

# arifFlow

### Metabolism before momentum.

**arifFlow is the arifOS federation's metabolism organ.** A Rust daemon on port `7073` ingests every execute/verify/release receipt in the federation, measures the verify-vs-execute pulse (FQ), and gates new execution when truth-metabolism breaks down.

When intelligence is abundant, momentum becomes the disease: agents execute faster than they verify. arifFlow metabolizes what actually happened — and refuses to let the federation outrun its own evidence.

**Current frontier.** arifFlow metabolizes receipts reliably. What it does **not** yet do is close the loop from a recorded consequence back into a later decision — the inheritance half. That half is measured, not assumed: [The inheritance layer](#the-inheritance-layer--arifflows-half).

[30-second proof](#30-second-proof) · [What it does](#what-it-does) · [The inheritance layer](#the-inheritance-layer--arifflows-half) · [Current verified state](#current-verified-state) · [Known gaps](#evidence--known-gaps) · [Canon](./ARIFLOW_KERNEL_CANON.md)

**Declared role** [![Authority: METABOLIZE_ONLY](https://img.shields.io/badge/authority-METABOLIZE__ONLY-8b7cf6?style=flat-square)](#the-invariant) [![Rust edition](https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2Fariffazil/arifFLOW%2Fmain%2FCargo.toml&query=%24.package.edition&label=Rust%20edition&style=flat-square)](./Cargo.toml) [![License: AGPL-3.0 (file)](https://img.shields.io/badge/license-AGPL--3.0%20(see%20LICENSE)-blue?style=flat-square)](./LICENSE)

**Checked by machines** [![CI](https://img.shields.io/github/actions/workflow/status/ariffazil/arifFLOW/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/ariffazil/arifFLOW/actions/workflows/ci.yml) [![Cargo lock](https://img.shields.io/github/actions/workflow/status/ariffazil/arifFLOW/cargo-lock-invariant.yml?branch=main&label=cargo%20lock&style=flat-square)](https://github.com/ariffazil/arifFLOW/actions/workflows/cargo-lock-invariant.yml) [![Public health](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Farifflow.arif-fazil.com%2Fhealth&query=%24.status&label=public%20health&style=flat-square)](https://arifflow.arif-fazil.com/health) [![Issues](https://img.shields.io/github/issues/ariffazil/arifFLOW?style=flat-square)](https://github.com/ariffazil/arifFLOW/issues) [![Pull requests](https://img.shields.io/github/issues-pr/ariffazil/arifFLOW?style=flat-square)](https://github.com/ariffazil/arifFLOW/pulls)

**Repository activity** [![Last commit](https://img.shields.io/github/last-commit/ariffazil/arifFLOW/main?style=flat-square)](https://github.com/ariffazil/arifFLOW/commits/main) [![Commits per month](https://img.shields.io/github/commit-activity/m/ariffazil/arifFLOW?style=flat-square)](https://github.com/ariffazil/arifFLOW/commits/main) [![Top language](https://img.shields.io/github/languages/top/ariffazil/arifFLOW?style=flat-square)](https://github.com/ariffazil/arifFLOW) [![Repo size](https://img.shields.io/github/repo-size/ariffazil/arifFLOW?style=flat-square)](https://github.com/ariffazil/arifFLOW) [![Contributors](https://img.shields.io/github/contributors/ariffazil/arifFLOW?style=flat-square)](https://github.com/ariffazil/arifFLOW/graphs/contributors) [![Forks](https://img.shields.io/github/forks/ariffazil/arifFLOW?style=flat-square)](https://github.com/ariffazil/arifFLOW/forks)

<sub>Declared-role badges state a design limit or the licence text, not a measurement; GitHub could not identify the licence file when this was written (see the licence PR), so that badge is static. The rest are read live. Live counts are in [Current verified state](#current-verified-state).</sub>

## In 30 seconds

| | |
|---|---|
| **The problem** | Agents execute faster than they verify, and nobody notices until the evidence has fallen behind. |
| **What arifFlow does** | Reads every execute, verify and release receipt, measures the verify-versus-execute pulse (FQ) and signals when truth is not keeping up. |
| **Who decides** | arifOS judges. arifFlow only measures and gates tempo; it never judges or executes. |
| **Try it** | `curl -s http://127.0.0.1:7073/health` on the host (read-only). |
| **What is not proven yet** | That a recorded consequence feeds back into a later decision. That half is measured separately: [The inheritance layer](#the-inheritance-layer--arifflows-half). |

### The invariant

> **It metabolizes. It never judges. It never executes.**
> FQ is a gate, not a verdict — verdict grammar belongs to arifOS. Execution belongs to A-FORGE.

**What arifFlow is not:** not a judge (arifOS judges) · not an executor (A-FORGE executes) · not a memory owner (VAULT999 is arifOS-owned; arifFlow only seals a witness trail) · not a transport layer · not the brain — it is the nerve.

| Audience | What you get |
|---|---|
| **Human** | A pulse for the federation's honesty: are agents verifying what they execute, or drifting into execution dominance? |
| **Agent / A2A** | A check/ingest/release protocol — `POST /check` before execute, `POST /ingest` after, `POST /release` after verify. Held means held |
| **Developer** | A Rust daemon (`cargo build --release`), shell + Python clients, and a JSON health surface to wire into your loop |
| **Auditor** | [Current verified state](#current-verified-state) · [`ARIFLOW_KERNEL_CANON.md`](./ARIFLOW_KERNEL_CANON.md) · [`FLOW_OWNERSHIP_LEDGER.md`](./FLOW_OWNERSHIP_LEDGER.md) · hash-chained receipts |

Live: `https://arifflow.arif-fazil.com/health` · daemon `:7073` · sister organs [arifOS](https://github.com/ariffazil/arifOS) · [A-FORGE](https://github.com/ariffazil/A-FORGE) · [WELL](https://github.com/ariffazil/WELL) · [FRAME](https://github.com/ariffazil/FRAME) · [CHRON](https://chron.arif-fazil.com/)

---

## Where arifFlow sits in the loop

The federation loop is: human purpose, [arifOS](https://github.com/ariffazil/arifOS#how-the-federation-works) judges, [A-FORGE](https://github.com/ariffazil/A-FORGE#the-loop-with-arifos) executes, then [FRAME](https://github.com/ariffazil/FRAME#where-frame-sits-in-the-loop) and [CHRON](https://chron.arif-fazil.com/) check what happened. arifFlow reads the receipts those steps leave behind and measures whether verification is keeping pace with execution.

Observed through the public address, 2026-12-31 (`/health`): 1000 receipts held, 7 execute and 65 verify events in the window, verdict `FLOWING`, no barriers. These are counts from the running daemon, not a judgement about whether any single action was right.

## What works today

- **The metabolism daemon is live** — health, ingest, check, release, enforce, flow endpoints on `:7073` (observed 2026-10-16).
- **Chain-aware receipt ingestion** — receipts with an invalid `previous_receipt_hash` are rejected; the receipt stream is tamper-evident by construction.
- **FQ gating** — an actor whose checks fall behind is marked held, and `POST /check` then answers `allowed: false`. The answer is advice to the caller: the daemon does not stop an agent by itself.
- **VAULT999 sealing wired into the runtime ingest path** — sealed receipts append to `arifOS/VAULT999/arifflow_sealed.jsonl` as a hash chain (`src/main.rs`, `vault_sealer.seal(...)`). Earlier README text claiming "not wired" was stale and is corrected here (also corrected by the 2026-09-07 FI-008 audit).
- **Auto-enforcement cycle** for the flow-plane invariants, running on an interval in the daemon.

## What is not yet proven

- **BSP scheduler at runtime** — compiled, but invoked only from the `stdin_protocol_loop`, not the daemon path.
- **Cross-organ coordination bridges** (arifOS `:8088`, A-FORGE `:7071`) — compiled, not called from the daemon.
- **Merkle checkpointing at daemon runtime** — computed in the scheduler path only.
- **Stopping power of a hold** — a hold works only if the agent's own hook asks `/check` first and obeys the answer. Since [#60](https://github.com/ariffazil/arifFLOW/pull/60) a held agent's execute receipts are set aside, but no measurement published here shows a held agent stopping.
- **Gaming-resistance of the FQ formula** — no adversarial evaluation published.
- **Independent audit / stranger reproducibility** — self-measurement and maintainer observation only.

The declared-vs-observed gap is documented, not hidden; resolution is deferred to F13 SOVEREIGN verdict ([Evidence & known gaps](#evidence--known-gaps)).

---

## 30-second proof

One read-only command against the public surface:

```bash
curl -s https://arifflow.arif-fazil.com/health | jq '{verdict, fq: .fq.quotient, actors: .fq.metric_frame.actors_tracked}'
```

Expected shape: `{"verdict": …, "fq": …, "actors": …}` — a top-level flow verdict, the window FQ quotient, and the tracked-actor count. Current values are quoted in [Current verified state](#current-verified-state). On the box itself, `curl -s http://127.0.0.1:7073/health | jq .` returns the full vector.

---

## What it does

arifFlow compresses into four user jobs:

1. **Metabolize receipts.** Every execute, verify and release step across the federation is ingested, hash-linked to the previous receipt, and persisted (`/var/lib/arifflow/receipts.jsonl`).
2. **Measure the FQ pulse.** Per-actor verify-vs-execute quotient plus a seven-dimension vector constellation (the health verdict) — measurement, not interpretation.
3. **Gate execution.** `POST /check` before you execute; the answer is `allowed` or `HOLD`. Risk-weighted `fq_required` per risk class; execution-dominance patterns (consecutive executes without verify) trigger holds. After verifying: `POST /release`.
4. **Enforce flow-plane invariants and seal a witness trail.** F0–F6 auto-enforcement cycles, and sealed receipts appended to the VAULT999 hash chain — flow transmits, never owns memory.

### Agent execution contract (all agents follow this)

```
before execute:  POST /check   {"actor_id": "…"}   → 200 allowed=true | 403 HOLD
after execute:   POST /ingest  {step_type: "Execute", …}
after verify:    POST /ingest  {step_type: "Verify", …}
                 POST /release {"actor_id": "…"}
```

Clients: [`scripts/check.sh`](./scripts/check.sh) (shell) · [`src/py/arifflow/client.py`](./src/py/arifflow/client.py) (Python).

---

## The inheritance layer — arifFlow's half

Metabolism is not inheritance. arifFlow reliably *records* what happened; the harder question is whether a recorded consequence *comes back* and changes a later decision. That is arifFlow's half of the inheritance chain, and it is the half that is not yet closed.

**Where it stands, measured 2026-11-28T19:25:16Z** (read-only instrument: [`ariffazil/arifOS` → `scripts/measure_inheritance.py`](https://github.com/ariffazil/arifOS/blob/0eab5ba6797b1ac77acc13a25e858be59dead0a6/scripts/measure_inheritance.py); the same measurement is recorded in [`FLOW_GRAPH.json`](./FLOW_GRAPH.json) under `inheritance_loop`. These are dated counts and the ledger moves — re-run the instrument, it is the source of truth, not this table):

| Link | Owner | Status | Evidence |
|---|---|---|---|
| Every governed act is recorded here | arifFlow | **LIVE** | 183,763 receipts in the ledger, hash-linked and persisted |
| A receipt carries a consequence payload | arifFlow | **LIVE** | 52,576 receipts carry `consequence` |
| A consequence binds to the scar that caused it | arifFlow | **PARTIAL** | **3** receipts carry `scar_binding` — 3 of 52,576 consequences |
| A bound consequence becomes a policy naming its enforcement surface | arifFlow | **LIVE** | `POST /scar_policies` → 3 active policies, all naming `arifOS:8088` judge P3-5 recall + A-FORGE deploy receipt |
| A receipt marks a governance event | arifFlow | **ABSENT** | **0** receipts carry `governance_event` |

```text
   consequence         bind            policy              enforce
  ───────────         ────            ──────              ───────
  52,576 receipts  →  3 scar_binding  →  3 policies    →   ???
  (payload present)   (0.006%)        (enforcement_       no receipt
                                         surface named)    records that a
                                                            policy changed
                                                            a decision
```

**The metric this half would satisfy** is the Consequence Survival Index:

```text
CSI = (decisions altered by an inherited consequence)
     / (applicable inherited consequences)
```

The denominator half of that ratio is arifFlow's to provide — it knows how many consequences were recorded and how many bound to a scar. The numerator half is not arifFlow's to provide: nothing in the federation currently records *"a prior consequence was recalled and changed this verdict"*. So CSI at federation scale is `UNKNOWN`, and the instrument reports it that way rather than guessing.

**The risk worth naming** is not unsafe execution — it is *governance theatre*: 183,763 receipts, 52,576 consequences, 3 policies, 0 governance events. Every node of the chain is real and instrumented, and the behaviour barely moves, because the edge from consequence to decision is unwitnessed.

**Transmission latency and revision, measured** (`POST /fq_graph`): `scar_to_policy_ms` up to ~465,043 ms (~7.8 min) and `policy_to_invoice_ms` up to ~14,520,000 ms (~4.0 h); revision rate 5.44e-06 (1 belief superseded of 183,763 receipts). A consequence that takes eight minutes to become a policy is a consequence that arrives after the decision it might have changed.

### Read-only query surfaces

The inheritance chain is inspectable without mutating anything. All are `POST`; the body is `{}` unless noted:

| Surface | Method | Returns |
|---|---|---|
| `/fq_graph` | POST | Ledger shape + transmission latency (`scar_to_policy_ms`, `policy_to_invoice_ms`) |
| `/scar_policies` | POST | Active consequence policies, with `enforcement_ref` + `enforcement_surface` |
| `/gov_events` | POST | Governance events recorded in the ledger |
| `/consequences` | POST | Recorded consequences |
| `/lineage` | POST | Receipt lineage (hash chain) — body requires `{"receipt_id": "<id>"}` |
| `/health` | GET | Status + FQ vector (the one `GET` surface) |

---

## Current verified state

**Observed at: 2026-12-31T02:01:37Z** — method: `curl https://arifflow.arif-fazil.com/health`, from outside the production host.

- Status: `ok-v3-vector` · flow verdict: **FLOWING**
- FQ quotient (window): **1.19** (a gated average over the actors, not 65 ÷ 7; the 100-receipt window held `verify=65`, `execute=7`; `receipts=1000` in memory)
- Actors tracked: **25** · held: **2** · release `2026.11.22` · formula `qg.v0.3.1-vector`
- Running build: `641222a1d261`, started `2026-12-31T01:50:34Z`. That commit was not in this repository when this was written. Since [#60](https://github.com/ariffazil/arifFLOW/pull/60), execute receipts above T0 from a held actor go to a separate file and are not counted, so the numbers above leave that work out.

Dynamic state is generated by probe. If this section conflicts with the live endpoint, the endpoint wins.

---

## Concepts (compressed)

**The FQ gate.** FQ compares verification against execution over a recent receipt window. The scalar quotient is a diagnostic; the **vector constellation** (seven dimensions — FQ, G, J, C_dark, dS, Ω, W3 — each with producer, epistemic class and freshness) is the health verdict. Gates are risk-weighted: each actor carries an `fq_required` per risk class, and consecutive executes without verification trigger a HOLD regardless of the quotient.

**Flow-plane invariants (F0–F6)** — the constitutional ceiling in one line each; full rules in [`ARIFLOW_KERNEL_CANON.md`](./ARIFLOW_KERNEL_CANON.md):

| ID | Rule | ID | Rule |
|---|---|---|---|
| F0 | Transmit, never own | F4 | Route, never execute |
| F1 | Schedule, never authorize | F5 | Receipt, never own memory |
| F2 | Checkpoint, never judge | F6 | Connect, never collapse |
| F3 | Observe, never interpret (auto-enforced) | | |

**Position in the federation.** arifOS is the law (`:8088`) · A-FORGE the hands (`:7071`) · arifFlow the nerve (`:7073`) · FQ the pulse · VAULT999 the structure. Organs call arifFlow through the bridge adapter; no organ imports another to reach the flow engine.

### Endpoints

| Endpoint | Method | Purpose |
|---|---|---|
| `/health` | GET | Status + FQ vector + invariant health + restricted actors |
| `/ingest` | POST | Ingest flow receipt, update actor FQ |
| `/check` | POST | Invariant gate — may this actor execute? |
| `/release` | POST | Release hold after verification |
| `/enforce` | POST | Trigger enforcement cycle manually |
| `/fq_graph` · `/scar_policies` · `/gov_events` · `/consequences` · `/lineage` | POST | Read-only query surfaces over the receipt ledger — see [The inheritance layer](#the-inheritance-layer--arifflows-half) |

---

## Evidence & known gaps

| Gap | Risk | Status |
|---|---|---|
| BSP scheduler not on the daemon path | The governed parallel-execution design is unexercised at runtime | **Compiled, inactive** — lives in `stdin_protocol_loop` only (observed 2026-08-10 audit) |
| Cross-organ bridges not called | arifOS/A-FORGE coordination is one-way at runtime | **Compiled, inactive** |
| Merkle checkpointing at daemon runtime | Scheduler-path only | **Dead code at daemon runtime** |
| FQ formula gaming-resistance | A determined actor could pad verify receipts | **Open** — no adversarial evaluation published |
| Consequence inheritance — a consequence must change a later decision | Measured today: 52,576 consequences recorded, 3 bound to a scar, 0 governance events; no receipt records a consequence changing a verdict | **Open** — CSI numerator has no signal; see [The inheritance layer](#the-inheritance-layer--arifflows-half) and `FLOW_GRAPH.json` finding `D6` |
| Independent audit | Self-measurement only | **Open** |
| Interpretation of the declared/observed gap | Phased deployment vs deployment drift | **Deferred to F13 SOVEREIGN verdict** — see pre-doctrine archive §"What arifFlow Is at Runtime" |

Detail preserved verbatim: [`docs/archive/README-2026-10-16-pre-doctrine.md`](./docs/archive/README-2026-10-16-pre-doctrine.md) · historical audit: `/root/forge_work/ariflow-audit/` (verdict SABAR — 2 assumptions falsified, 3 weakened).

---

## Development

```bash
git clone https://github.com/ariffazil/arifFLOW.git
cd arifFlow
cargo build --release
cargo test
cargo clippy && cargo fmt

# run the daemon (port via env; production pins ARIFLOW_PORT=7073)
ARIFLOW_PORT=7073 ./target/release/arifflow --daemon

# probe
curl -s http://127.0.0.1:7073/health | jq .vector.diagnosis
```

Prerequisites: Rust 2024 edition (1.85+), Tokio runtime. Release tags are date-stamped `vYYYY.MM.DD` (never semver).

### Operational gates

| Workflow | What it guards |
|---|---|
| [ci](./.github/workflows/ci.yml) | build + test |
| [cargo-lock-invariant](./.github/workflows/cargo-lock-invariant.yml) | `cargo check --locked` on every PR |
| [dependabot-ci](./.github/workflows/dependabot-ci.yml) | unprivileged verdict on Dependabot PRs |
| [auto-merge-dependabot](./.github/workflows/auto-merge-dependabot.yml) | constitutional packages require F13 review (denylist in pre-doctrine archive §CI Governance) |

See [`CONTRIBUTING.md`](./CONTRIBUTING.md).

---

## External Footprint & Discovery

arifFlow is the metabolic telemetry and FlowReceipt recording organ of the arifOS federation.

- **Discoverable:** YES (GitHub repository)
- **Installable / Callable:** YES (Internal HTTP :7073 service)
- **Inspectable & Forkable:** YES
- **Independent Validation:** NOT YET ESTABLISHED

Canonical Witness Ledger: [EXTERNAL_WITNESS_LEDGER.md](https://github.com/ariffazil/arifOS/blob/main/docs/EXTERNAL_WITNESS_LEDGER.md)

---

## Security & license

Disclosure policy and threat model: [`SECURITY.md`](./SECURITY.md).

**AGPL-3.0** ([`LICENSE`](./LICENSE)) — when deployed over a network, the complete source code must be made available to all users interacting with the service. Sovereign: **Muhammad Arif bin Fazil** (F13 SOVEREIGN).

---

*Revision 2026-11-29 — Added **The inheritance layer** section: arifFlow's half of the consequence-inheritance chain, measured live (183,763 receipts · 52,576 consequence payloads · 3 scar bindings · 3 active policies naming an enforcement surface · 0 governance events), the Consequence Survival Index with its numerator honestly reported as absent, measured transmission latency (`scar_to_policy_ms` up to ~465 s), and the read-only query surfaces that expose the chain — each surface's request body measured live on 2026-11-29 (`/lineage` requires `receipt_id` and answers HTTP 400 `receipt_id is required` otherwise; the other four accept `{}`). [`FLOW_GRAPH.json`](./FLOW_GRAPH.json) gained an `inheritance_loop` segment (with its own re-measurement stamp — the 2026-10-01 file/flow derivation was **not** regenerated) and finding `D6`. Counts corrected on 2026-11-29 against a single instrument snapshot (2026-11-28T19:25:16Z) after an independent verifier found cross-file numeric drift between this README, [`FLOW_GRAPH.json`](./FLOW_GRAPH.json) and the arifOS README. Prior revision: 2026-10-16 — restructured under AGENTIC-README-DOCTRINE v1 (attention layer for humans, agents and institutions; dynamic state probed and dated, never hand-carried). Pre-doctrine text preserved verbatim in [`docs/archive/README-2026-10-16-pre-doctrine.md`](./docs/archive/README-2026-10-16-pre-doctrine.md).*

**DITEMPA BUKAN DIBERI** — Forged, Not Given. *Flow observes. arifOS judges. A-FORGE executes. The pulse never commands.*

<!-- FEDERATION-STANDARD v2026-12-13 START :: 333-AGI federation alignment :: source: earlier audit rows kept as written + live probes 2026-12-13 :: previous: v2026-11-18 333-AGI audit :: source: live probes + git :: regenerate: re-run probe -->
## 🔗 Federation Identity (re-verified 2026-12-31)
| Field | Value |
|---|---|
| Organ | `arifflow` · METABOLISM · federation_metabolism |
| Ports | 7073 (HTTP) · 7075 (MCP, 8 tools, host only) |
| Unit | arifflow.service |
| Authority ceiling | METABOLIZE_ONLY |
| Live (public probe 2026-12-31) | UP (`ok-v3-vector` · `FLOWING`) |
| Origin `main` | `d45943d` on 2026-12-31; the running build reports `641222a1d261` |
| Public Health | https://arifflow.arif-fazil.com/health |
| Rollback | /opt/arifflow/bin/ROLLBACK.md (3-tier) |
| Federation overview | The whole federation in plain language: [arifOS README](https://github.com/ariffazil/arifOS/blob/main/README.md), section "One federation, distinct responsibilities". The ratified boundaries are in [FEDERATION_CONTRACT.md](https://github.com/ariffazil/arifOS/blob/main/FEDERATION_CONTRACT.md). |
| Agent discovery (A2A) | https://aaa.arif-fazil.com/.well-known/agent.json - AAA owns the federation's single discovery card; no component publishes a competing copy |
| Flow graph | [FEDERATION_CONTRACT.md](https://github.com/ariffazil/arifOS/blob/main/FEDERATION_CONTRACT.md) section 4 authority chain and section 2 organ map (ratified, public). The older link to AAA's own mirror was not publicly readable (checked 2026-12-13). |
<!-- FEDERATION-STANDARD v2026-12-13 END -->


---

## v2026.11.22 — what changed on the surface

Three additions to the live HTTP surface, all **additive** (no existing key
changed meaning, no consumer breaks):

| Surface | Addition | Why |
|---|---|---|
| `GET /health` | `sot` | Machine-readable provenance manifest: `repo_sha`, `release_id`, `binary_digest_hex` (+ `digest_algorithm`), `formula_version`, `policy_version`, `receipt_format_version`, `deployed_at`, `witnessed_by`. One block that says which code is actually running. |
| `GET /health` | `capabilities` | Explicit state of every daemon path that used to be "compiled but inactive": `cross_organ_bridge_arifos`, `cross_organ_bridge_aforge`, `merkle_checkpointing`, `bsp_scheduler`. Each carries `status`, `enabled`, and a `reason`. **No silent claim drift** — the gap table below is now machine-readable too. |
| `GET /health` | `metric_semantics` | What each FQ-shaped number measures: population, unit, formula, direction. The federation had three FQ numbers over three populations; unlabelled they were read as one. |
| `GET /health` | `fq.per_actor[*].excluded_verify_count` | How many verifies were **excluded** from that actor's FQ numerator (P3). The exclusion is auditable, not invisible. |
| `POST /check` | `gate_state` | Canonical metabolic gate state: `ALLOW` / `FLOW_BLOCKED` / `THROTTLED` / `COOLDOWN`. The old `action` field is retained and flagged `action_deprecated: true`. |
| `POST /check`, `GET /health` | `grammar` | Which vocabulary belongs to whom: `metabolic_gate_state` (arifFlow), `constitutional_verdict` (arifOS — never emitted here), `observed_diagnosis` (arifFlow). |
| `POST /ingest` | witness gate | A receipt declaring `payload.receipt_state = "OUTCOME_WITNESSED"` is **rejected (400)** unless it names an external witness in `payload.witnessed_by`. A builder cannot witness its own outcome. |

### One formula, one source of truth (P1)

`receipt::classify_quotient(verify_count, execute_count)` is now the ONLY place
an FQ band is decided. Previously the threshold table existed twice — once in
`receipt.rs` (system window) and once in `governance/invariants.rs` (per-actor
enforcer) — so the health surface could answer two different things for the
same actor. Both paths now call the canonical function, and
`tests/fq_single_formula.rs` proves the two agree across the full boundary
matrix (execute 0–4 × verify 0–6) so they can never drift again.

An actor with no steps now reports `Unknown` (undefined), not the legacy
`Balanced` alias — claiming a healthy balance for an actor that never ran is
the same class of drift as the docstring/runtime divergence.

`GET /health` → `metric_semantics` now also carries the canonical descriptor
(`fq_version`, `quotient_type`, `producer`, `authority_ceiling`) so an auditor
does not have to read source to know what FQ is.

### P3 — verify padding can no longer inflate health

The FQ numerator counted every `Verify` receipt, including two classes that
cannot witness work:

- **read-only observations** (`RiskClass::T0Observe`), and
- **session-orphan self-verifies** — a `Verify` in a session that never executed.

The daemon already *refused* those as hold-release evidence (an orphan verify
cannot clear a hold). Counting them in the numerator while refusing them as
evidence created a **one-way ratchet**: they could push an actor into
`FOSSILIZED` (verify:execute > 3:1) but never release it. This is the
measured cause of healthy actors sitting frozen (`fi-008` held at q≈7.3 while
its real paired ratio was ≈0.8).

Since v2026.11.22 both classes are **excluded from the numerator**
(`excluded_verify_count` exposes how many), and the system-level window
applies the same rule as the per-actor one. The docstring at the top of
`receipt.rs` also no longer describes a cost-based formula the code stopped
implementing in v2.1.

### Lifecycle (WS4) — v1 scope

Declared: `PROPOSED → AUTHORIZED → EXECUTED → DEPLOYED → OUTCOME_WITNESSED →
HUMAN_ACCEPTED|HUMAN_REJECTED|HUMAN_DEFERRED → CLOSED`.

**Enforced in v1:** the `DEPLOYED → OUTCOME_WITNESSED` edge requires an
external witness (`payload.witnessed_by`), evaluated before any state
mutation — a rejected receipt leaves no trace in the ledger, the enforcer, or
the vault.

**Not yet enforced:** ordering across the other edges. That needs per-session
lifecycle state in the daemon and is deferred to v2. `HumanDisposition`
remains strictly human-sourced: a disposition may not be derived from a
verdict, witness score, or status.

### Known gaps — now surfaced, not just documented

**Replay rejection — known gap.** `ReceiptStore::push_chain_aware` accepts a
receipt whose chain link resolves even if that exact receipt is already stored;
de-duplication happens downstream (`duplicates.jsonl` in the persist dir). This
release does NOT change that: rejecting replays alters the daemon's ingest
semantics for every emitter and needs a gated window (F13/888), not a commit.
`tests/adversarial_fq.rs` pins the current behaviour as a characterization
test so a future fix flips it visibly.

`GET /health` → `capabilities` reports, with reasons: cross-organ bridges
(`compiled_inactive`), Merkle checkpointing (`scheduler_path_only`), BSP
scheduler (`experimental_non_daemon`). These are deliberately **not** wired
into the live ingest/enforce path in this release: doing so changes the live
authorization and execution paths and needs a gated production window
(F13/888), not a silent commit.
