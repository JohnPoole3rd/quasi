# Quasi: Threat Model

> Phase 0 revision (v0) of the Phase 4a deliverable "Threat model published"
> (→ 08); the continuous track requires it **updated with every phase**
> (→ 08 "Continuous tracks"), and `quasi axioms` stays the machine-readable
> audit surface while this file is the human/agent-readable companion
> (→ 12 glossary "Threat model"). Format borrowed from Rattle's
> `THREAT_MODEL.md` (→ 02 §9): known holes are listed, not hidden.
>
> Scope: the language + toolchain surface only. Orchestration, approval
> flows, and autonomy policy around Quasi belong to the wrapping harness
> (→ 00 "Scope") and are out of scope here.

---

## 1. The three statuses

Every stage and every phase-0 surface carries exactly one current status.
Promotion moves right; demotion is a logged event (§5).

| Status | Meaning | Evidence required | Enumerated by |
|---|---|---|---|
| **trusted** | An assumption taken on faith — nothing validates it. Must be *named* here and, where it is a language assumption, registered as an axiom. | A §4 register entry (`A#`). | §4 + `quasi axioms` |
| **trusted-tested** | Assumed correct, continuously exercised by tests: golden tests, differential checks, corpus runs, property tests. Failure surfaces as a test verdict, not a checker refusal. | A named test surface + verdicts recorded in the store (→ 06 §2). | This file + the test surface |
| **proved** | Mechanically verified: an obligation over MIR's formal semantics is discharged and **re-checkable independent of the solver that produced it**. | A proof object in the proof-object IR; `quasi prove --check` re-derives it (→ 06 §3, P1-2). | Proof store + `quasi axioms` |

Notes:

- The word "tested" in the → 06 §1 table is a variant of **trusted-tested**
  (e.g. formal ISA/OS models are tested against real hardware, never proved).
- **Axiomatized** surfaces (FFI/C calls) are **trusted** with a register
  entry: the foreign contract *is* the axiom (→ 02 §9, → 25).
- The one-command answer (→ 02 §9 lesson): "what must I still trust?" is
  answerable per package via `quasi axioms`; this file is the cross-phase,
  prose companion that says *why* and *what would promote it*.

## 2. Trust chain — per stage (verification pipeline)

Extends the stage table in → 06 §1 with Phase-0 evidence and the promotion
path for each stage. The chain bottom-out is intentional and documented:
something at the bottom is always trusted (→ 02 §9).

| Stage | Status | Current evidence (Phase 0) | Promotion path |
|---|---|---|---|
| source → parser → HIR | trusted | one-statement-per-line regular grammar (→ 06 §1); golden parse tests land with the pipeline (Phase 1) | parser conformance suite; interpreter UB-finding tooling (Rattle pattern, → 02 §9) |
| HIR ownership facts | trusted — **assumed sound** (VER-12, → 06 §1) | none yet; registered as A1 | independent verification of the ownership checker |
| MIR (formal semantics) | trusted-tested | MIR is the trust hinge: contracts become obligations over MIR (→ 06 §1); formal-semantics doc is a Phase 1 deliverable | MIR conformance tests + interpreter cross-checks |
| obligations → proof store | trusted-tested | obligation generation per → 04 §3b; structural-hash identity + invalidation graph (P0-1) | golden obligation-set tests; store-recorded verdicts |
| SMT auto-discharge (Z3-class) | trusted | solver answers are models, not checkable proof terms (→ 06 §3); solver version+config captured in obligation hashes | proof-object IR + `quasi prove --check` (P1-2) → **proved** |
| MIR → machine code (LLVM path) | trusted-tested | golden-tested codegen; `bench`/`run` differential checks (→ 06 §1/§7) | backend refinement theorem (Phase 4a) → **proved** |
| machine code → hardware | trusted-tested | formal ISA/OS models run real programs, x86-model style (→ 06 §1) | never proved — documented bottom of the chain (→ 02 §9) |
| FFI / C calls | trusted — **axiom** | contract taken as axiom; listed per package in `quasi axioms` (→ 04 §3c, → 25) | a proved FFI adapter promotes the *boundary*, never the foreign code itself |

## 3. Phase 0 surfaces — per artifact

Phase 0 is document/corpus/spike-heavy: the stage-0 host (`crates/`) is
stubs at this phase (→ 15). Statuses below describe the trust class each
Phase 0 artifact carries **into** Phase 1, and what validates it today.

| Artifact | Path | Status | What validates it (Phase 0) | Promotion path |
|---|---|---|---|---|
| Language spec v0 | `docs/03-language-design.md` | trusted | human review; exercised by the eval harness against candidate syntax (→ 05 §5) | spec claims become trusted-tested when Phase 1 gates run them |
| Layer S freeze + SMT mapping | `docs/04-verification-system.md` §3a | trusted | frozen minimal grammar recorded (quantifiers, datatype induction, predicate library, SMT mapping); decidability checked per fragment | corpus runs through the mapping (§3a exit gate) |
| 30-contract benchmark corpus | `corpus/layer-s/` + `MANIFEST.md` | trusted-tested | per-contract decidability + discharge verdicts **measured** by running each contract through the solver; D6 gate (< 60% auto-discharge forces redesign, → 09 D6) | contracts that earn proof objects become proved |
| Syntax-eval harness | `harness/` (protocol + `run.sh` + `results/`) | trusted | scoring rules/thresholds are human choices (→ 05 §5); decisions recorded reject / warn-normalize / accept across ≥ 3 syntax iterations | — (the harness measures *syntax*, never correctness) |
| Incremental-reproof spike | `spikes/reproof/` | trusted-tested | gate numbers measured on the fixed pagination example (~20 Layer-S contracts, Z3): ≥ 60% auto-discharge AND < 1 s after a single contract edit; a miss logs the D7 fallback (→ 09 D7), never silence | product-level reproof gate is the Phase 2 blocking demo (→ 08) |
| Dogfood fixture | `fixtures/generate.sh` + `fixtures/monorepo/` | trusted-tested | generator idempotent — byte-identical on re-run; ~100k-line mixed-tier monorepo committed | — (benchmark corpus, not verified code) |
| Onboarding docs | `SKILL.md`, `AGENTS.md`, `guides/` (15 cards) | trusted | docs-as-data CI (`scripts/`) cross-checks signature files + guide cards against source (→ 06 §6, → 05 §7) | CI-checked accuracy is the trusted-tested path |
| Reference examples | `examples/cli-service/`, `examples/paginate/`, `examples/raced-replicas/` | trusted | "paste this prompt" onboarding test passes on paper (→ 08 Phase 0); examples are license-neutral (→ 09 D8) | Phase 1 build/check/test gates run the three apps |
| Stage-0 Rust host | `crates/` (8 crates) | trusted-tested | `cargo build` / `cargo test` green on the workspace; golden tests land with the pipeline (Phase 1) | self-hosting + backend refinement (→ 15, Phase 4) |
| Incremental store | `crates/quasi-store/` | trusted-tested | content-addressed verdicts; selective re-execution tests (→ 06 §2); schema versioning from day one (P2-4) | invalidation-graph soundness proof |
| Runtime permission model | `quasi run` default-deny sandbox (→ 06 §6, P2-11) | trusted — **design** | `needs` set *is* the permission set; no ambient authority; profile grants recorded in the store — decided in Phase 0, enforcement is Phase 1 | enforcement tests + sandbox-profile verdicts → trusted-tested |
| Privacy posture | → 05 §8 | trusted — **commitment** | no telemetry / no auto-update checks; SHA-256-verified installer, home dir, no root; `--frozen` / `--offline` / `--read-only-store` for hermetic runs | — |

## 4. Registered assumptions (the hole list)

Every "we assume" in the Phase 0 design, with blast radius, mitigation, and
what would promote it. Language-level assumptions also get a `quasi axioms`
register entry; adding an axiom is a flagged review event (→ 04 §3c, → 12).

| # | Assumption | Blast radius | Mitigation | Promotion condition |
|---|---|---|---|---|
| A1 | **Ownership facts assumed sound** (VER-12, → 06 §1): the HIR borrow/move analysis feeding MIR is assumed correct | every proof over MIR inherits it | registered here, not hidden; diagnostics name the fix (→ 04 cross-cutting 4) | ownership checker independently verified |
| A2 | **SMT solver correctness** (Z3-class): solver answers trusted as discharge evidence | every auto-discharged tier-3 goal | solver version+config captured in obligation hashes (P0-1); re-check-on-demand required (P1-2) | proof-object IR re-check path shipped |
| A3 | **Parser/lowering fidelity** (source→MIR translation correct) | everything downstream of MIR | golden tests; interpreter UB-finding tooling (Rattle pattern) | MIR conformance suite green |
| A4 | **LLVM backend preserves meaning** | executable semantics vs contract semantics | golden-tested codegen + differential `bench`/`run` | refinement theorem, Phase 4a (→ 08) |
| A5 | **Hardware/OS semantics** | execution itself | formal ISA/OS models tested against real hardware | never proved — documented bottom (→ 02 §9) |
| A6 | **FFI contracts** taken as axioms | foreign code behavior | per-package `quasi axioms` allow-list; `quasi check --ffi-delta` flags boundary changes (→ 06 §6a, → 25) | proved FFI adapters per boundary |
| A7 | **Fixture representativeness**: the ~100k-line monorepo stands in for "real" scale for the < 1 s gates | Phase 1–2 performance claims | generator idempotent + committed; mixed tiers | — (assumption stands; benchmarks ship in repo, → 08) |
| A8 | **Harness scoring validity**: task schema, scoring rules, thresholds are human choices | every syntax decision (reject/warn-normalize/accept) | canonical 8-task list (→ 05 §5.2, synced with → 09 D9); ≥ 3 iterations recorded in `harness/results/` | — (process assumption; decisions are the record) |
| A9 | **Gate thresholds are policy numbers**: D6 < 60% auto-discharge, D7 < 1 s reproof — chosen, not derived | tier-3 grade decisions | misses are logged decisions in → 09 (D6/D7), not silent grade drops; D7 fallback degrades tier 3 to solver-only *with a log* | — (thresholds revisited only via a logged decision) |

## 5. Update protocol

1. **Every phase updates this file** (→ 08 "Continuous tracks": *Threat model
   updated with every phase; `quasi axioms` kept honest*). The phase's
   "Done when" audit (e.g. `PHASE0-REPORT.md`) checks the threat-model row.
2. **Promotion/demotion is a recorded event.** A status change requires
   evidence — a named test surface, a corpus verdict, or a proof object —
   under the same review discipline as contract weakening or axiom addition
   (→ 04 §3c, → 12): diffs, not hand-edits.
3. **New assumptions get an `A#` entry here** and, when language-level, a
   `quasi axioms` register entry. Proofs can't add axioms silently; specs
   can't depend on proofs (→ 04 §3c).
4. **Fallbacks are demotions.** The D7 fallback (tier 3 → solver-only, no
   persistent proof objects) is logged in → 09 D7 and reflected in §2/§3 —
   never absorbed silently.
5. **Holes stay visible.** Rattle's lesson (→ 02 §9): a documented threat
   model lists known holes *including in the proof tooling itself* (A2 is
   exactly such a hole in Quasi's own chain).

## 6. Boundary rule

Quasi is a compiler, not a platform (→ 00): this model covers the language,
its toolchain, and the phase-0 verification surfaces. Deciding, approving,
coordinating, and scheduling *around* Quasi is the harness's job; harness
trust policies (autonomy levels, trust scoring) are out of scope and must
not be folded into `quasi axioms`.

---

*Links: → 00-overview.md (principles 5, 10) · → 02-research-rattle.md §9
(trust-chain pattern) · → 04-verification-system.md (tiers, §3a–3c) ·
→ 05-agent-workflow.md (§5 evals, §8 privacy) · → 06-compiler-architecture.md
(§1 trust chain, §2 store, §3 proof engine, §6 permissions) ·
→ 08-roadmap.md (Phase 0 + continuous tracks) · → 09-open-questions.md
(D6, D7) · → 12-glossary.md (axiom, threat model) · → 15-rust-bootstrap.md
(stage-0 host) · → 25-ffi-interop.md (FFI boundary).*
