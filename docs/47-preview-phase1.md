# Quasi: Phase 1 Preview (Phase 0 → Phase 1 Handoff)

> Note 47 of the Quasi knowledge base. **Purpose:** translate the phase-0
> freeze (→ 08-roadmap.md "Phase 0 — Spec & syntax freeze") into the phase-1
> scope (→ 08 "Phase 1 — MVP compiler, tiers 1–3 live"): what phase 0 froze,
> what phase 1 consumes from it, and what phase 1 must prove before it may
> claim done. The roadmap is the SSOT for phase scope; this note previews and
> maps, it does not re-decide. Vocabulary per → 44-glossary.md (phase-0
> frozen spelling); trust register per → 43-threat-model.md.
>
> Boundary rule (→ 00-overview.md "Scope", AGENTS.md §1): Quasi is strictly
> compiler/language; orchestration belongs to the wrapping harness.

---

## 1. What phase 0 hands over (frozen inputs)

Every phase-1 deliverable below consumes one of these; the phase-1 work is
*implementation against a frozen surface*, not further design drift.

| Phase-0 deliverable | Path | What phase 1 consumes |
|---|---|---|
| Language spec v0 | `docs/03-language-design.md` | The surface the parser and checkers implement: types, effects (`needs`/`fails`/`provide`), ownership (linear-by-default, call-site modes, no lifetimes), contracts, dialects (`quick` → `contracted` → `proved`). |
| Layer S freeze | `docs/04-verification-system.md` §3a (grammar: quantifiers, datatype induction, predicate library, SMT mapping) + §3b (obligation pipeline) | The contract language `quasi-prove` implements; the 6-step obligation pipeline (lower → obligations → auto-discharge → open-goal printing → identity/invalidation → cache + async track) is the phase-1 verification design. |
| 30-contract benchmark corpus | `corpus/layer-s/NNN-<slug>.quasi` + `MANIFEST.md` (per-contract decidability + discharge verdicts) | The standing D6 measurement surface: phase-1 grammar/diagnostic changes re-run the corpus; the < 60% auto-discharge redesign trigger (→ 09 D6) stays a measured gate, not a plan. |
| Syntax-eval harness | `harness/protocol.md` + `harness/run.sh` + `harness/results/` | The syntax-governance loop phase 1 keeps running: canonical 8-task list (`harness/tasks.tsv` T1–T8), reject / warn-normalize / accept decisions recorded with eval evidence (AGENTS.md §2). |
| Incremental-reproof spike | `spikes/reproof/` | Measured gates: **auto-discharge 97.0%** (32/33 obligations, ≥ 60% trigger) and **re-prove 59 ms** after a single contract edit (< 1 s gate). The encoding patterns — Euclidean-division instance axioms, on-demand datatype/predicate preamble, obligation identity = structural hash — carry into `quasi-prove` / `quasi-store`. |
| Dogfood fixture | `fixtures/generate.sh` + `fixtures/monorepo/` (~100k lines, mixed tiers) | The standing benchmark for the phase-1 "< 1 s check+test after a one-line change" gate; generator is idempotent, output committed. |
| Onboarding surface | `SKILL.md`, `AGENTS.md`, `guides/` (16 cards incl. `15-proofs`, `16-signature-files`) | The agent-facing contract phase-1 CLI and diagnostics must honor: offline `guide`/`map`/`show`, diagnostics that name the fix, signature files as generated artifacts (docs-as-data). |
| Reference examples | `examples/cli-service/`, `examples/paginate/`, `examples/raced-replicas/` | The three apps phase 1's "Done when" must build, check, test, and run — written *in the spec*, so phase 1 proves the spec compiles-looking code out. |
| Stage-0 host | `crates/` — quasi-parse, quasi-hir, quasi-mir, quasi-store, quasi-prove, quasi-codegen, quasi-cli, quasi-lsp | The Rust implementation home for the phase-1 pipeline (→ 15-rust-bootstrap.md). |
| Trust + vocabulary + versioning | `docs/43-threat-model.md`, `docs/44-glossary.md`, `docs/45-deprecation-policy.md` | Phase-1 releases ride these: threat model updated every phase; one canonical spelling per concept; contract-derived version bumps and release channels (`RELEASE.md`, `0.x` alpha tags from phase 1). |

## 2. Gate ledger carried into phase 1

Decisions phase 0 recorded that phase 1 inherits — verdicts live in the
`decisions/` ledger + `PHASE0-REPORT.md`, never absorbed silently.

| Gate / decision | Status at handoff | Phase-1 obligation |
|---|---|---|
| D6 — Layer S quantifiers + induction at tier 3; < 60% auto-discharge forces redesign (→ 09 D6) | **Met by measurement** — spike discharged 97.0% of 33 obligations; no redesign triggered. | Keep `corpus/layer-s/MANIFEST.md` as the regression measurement surface; re-run on grammar/diagnostic changes. |
| D7 — obligation-level caching; < 1 s re-prove after one edit (→ 09 D7) | **Met by measurement** — 59 ms re-prove; D7 fallback (solver-only tier 3) **not** triggered. | Implement obligation identity + invalidation graph in `quasi-store` (→ 04 §3b step 5); the phase-2 blocking named-demo gate still stands. |
| Syntax governance — ≥ 3 recorded iterations | **Met** — 4 recorded: iter-01 named-binding **ACCEPT**, iter-02 intend-blocks **WARN-NORMALIZE**, iter-03 contract-delta **ACCEPT**, iter-04 dialect-escalation **REJECT** (`harness/results/INDEX.md`). | Every phase-1 syntax/format/diagnostic change re-enters the eval loop; decisions recorded, not absorbed. |
| License (D8, → 09) | GPL-3.0-or-later for project code; example code license-neutral. | Phase-1 crates, stdlib, and first-party packages inherit the SPDX choice; code *written in* Quasi is unrestricted. |
| Compiler-vs-harness boundary (→ 00) | Frozen in spec text + AGENTS.md §1. | Phase-1 verbs stay compile/verify/inspect operations; decision surfaces, approvals, and scheduling stay in the harness. |

## 3. Phase-1 scope preview (MVP compiler, tiers 1–3)

From → 08 "Phase 1", mapped to the phase-0 input that constrains each item
and the stage-0 crate that hosts it.

1. **Parser → HIR → MIR with formal semantics doc** — `crates/quasi-parse`,
   `quasi-hir`, `quasi-mir`; MIR is the trust hinge (ownership facts assumed
   sound, → 06 §1); the semantics doc is the phase-1 deliverable that the
   spike's obligation encoding already exercises informally.
2. **Store-backed incremental engine** — `crates/quasi-store`; verdicts,
   schema versioning + migration policy (→ 06 §2), selective tests, cache
   outside the project, `--json` on every verb; measured against
   `fixtures/monorepo/`.
3. **Ownership checker** — linear-by-default, call-site modes, no lifetimes
   (→ 03); diagnostics name the fix (the onboarding surface's promise).
4. **Effects** — `needs`/`fails`/`provide`, compile-time service resolution,
   `?`/`??`/`catch`, `defer`/`errdefer` (reverse-order handlers on every exit
   path — → 03 §5).
5. **Totality attributes** — `#[total]`/`#[never_panics]`/`#[unconfined]`
   with measure-based termination checking; measures optional,
   auto-suggested (→ 04 tier 2).
6. **Contracts** — `requires`/`ensures` on Layer S + SMT auto-discharge +
   open-goal printing (tier 3 at minimum depth; → 04 §3a/§3b). The spike is
   the reference pattern: quantifier-free scripts where possible, on-demand
   datatype + predicate preamble, Euclidean division axioms.
7. **`quasi` CLI** per the registry (→ 06 §6): new/check/test/build/run/lint
   + `guide`/`map`/`show`/`pkg search` offline; `quasi test <filter>` for
   single-test iteration; every verb machine-readable (`--json`).
8. **Backends** — native (Clang/LLVM) + WASM; install scripts (SHA-256, home
   dir, no root); macOS arm64 + Linux x86-64/arm64.
9. **Std core services + doubles** — std.sys.MemFs, std.sys.Clock.Test/Fixed,
   std.tasks.Tasks.Deterministic, std.sim.SimClock, std.testing.TempDir +
   pure helpers (Blood's everyday set; → 07).
10. **LSP + editor matrix** — `crates/quasi-lsp`; VS Code first-party,
    Zed/Neovim/Sublime validated via the same protocol (MVP cut per → 08
    "Resourcing").

**v1 cut line (→ 08 "Resourcing"):** tiers 1–3 (typed → promised →
contracted), SMT-only auto-discharge (no dependent kernel), native backend
(LLVM), store-backed incremental engine, CLI + LSP, std core + doubles.
Everything else is phase-scheduled, not v1-blocking; a phase overrunning by
> 1 quarter cuts from the MVP cut list before adding headcount.

## 4. Phase-1 "Done when" — and the instruments that already measure it

| Phase-1 exit criterion (→ 08) | Phase-0 instrument that measures it |
|---|---|
| The three reference apps build, check, test, and run | `examples/cli-service/`, `examples/paginate/`, `examples/raced-replicas/` exist *in the spec*; phase 1 makes them compile. |
| One-line change → < 1 s check+test on the ~100k-line fixture | `fixtures/monorepo/` is the committed benchmark corpus; the spike already proved the sub-1 s clock at obligation granularity — phase 1 extends it to full check+test via the store engine. |
| `--grades` reports tier mix | The 5-tier ladder vocabulary is frozen (→ 04); guide card `15-proofs` + signature-file format (`16-signature-files`) define the agent-facing report surface. |
| Continuous: evals gate every syntax change | `harness/run.sh` (exit 0 = all iterations recorded) + `harness/results/` accumulate per freeze cycle (AGENTS.md §2). |
| Continuous: threat model + release channels | → 43 updated with the phase; `RELEASE.md` channels (`0.x` alpha from phase 1, beta at each "Done when" gate) per → 45. |

## 5. Open items carried into phase 1

- **Corpus activation:** harness T5 (prove a contract) draws its obligation
  set from `corpus/layer-s/` when the corpus is present
  (`harness/protocol.md` §1); the spike's 20 contracts are the measured
  subset until the full 30-contract corpus lands with its MANIFEST verdicts.
- **Decision record:** D6/D7 gate verdicts and the syntax-iteration ledger
  are recorded in `decisions/` + `PHASE0-REPORT.md` (wave-2 lanes); phase 1
  inherits the ledger discipline — verdicts or logged fallbacks, never
  silence.
- **Dogfood app:** the non-reference phase-0 app under `apps/` exercises the
  new rung; the per-phase dogfood pattern (→ 08 "Continuous tracks")
  continues through phase 1.
- **D9 task list is frozen:** the canonical 8-task syntax-gate corpus
  (`harness/tasks.tsv`) is one list across → 05 §5.2 / → 08 / → 09 D9;
  phase-1 changes extend it only through the harness, not ad-hoc.

---

*Sources: → 08-roadmap.md (phase scope SSOT), → 03-language-design.md,
→ 04-verification-system.md §3a/§3b, → 06-compiler-architecture.md,
→ 09-open-questions.md D6/D7/D8/D9, → 15-rust-bootstrap.md, → 43, → 44,
→ 45; `harness/protocol.md`, `harness/results/INDEX.md`,
`spikes/reproof/README.md`.*
