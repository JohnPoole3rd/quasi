# Quasi: Open Questions & Decisions

Tracked decisions. Each has a recommendation (from the research) and what
would change it.

## D1. Name
- **Status: RESOLVED — "Quasi"** (confirmed by john, 2026-12-29).
- CLI verb: `quasi` (lowercase). Package files `package.quasi` /
  `workspace.quasi`. Store at `~/.cache/quasi`.
- File extension: **`.quasi` locked** (confirmed by john, 2026-12-30, after a
  collision sweep — `.qs` collides with Q#, `.qua` with Quaver/Avira/QuArK;
  `.quasi` is clean). Source files (e.g. `src/page/api.quasi`) and manifest
  files all use it.
- Residual action: verify `quasi` on crates/npm/py/github doesn't collide
  before the Phase 0 tag; rename only if a major conflict surfaces.

## D2. Proof assistant strategy
- Question: embed a small AnTT-family dependent kernel, integrate Lean/Agda,
  or go SMT-first with a proof-object IR?
- **Recommendation:** SMT-first (Z3-class) + proof-object IR that a dependent
  kernel can check later. Rationale: tier 3 must stay < 1 s (Blood's loop
  budget); Rattle proves dependent depth is worth having at tier 5; the IR
  keeps both doors open. The IR is now specified (P1-2): typed term calculus
  with axiom/lemma/ref/rule/goal nodes, solver config captured inside proof
  objects, `quasi prove --check` re-check path (→ 06 §3).
- Changes if: evals show agents struggle with SMT-only goal answering, or
  tier-5 law proofs need genuine dependent types earlier than Phase 3.

## D3. Syntax family
- Question: Rust-adjacent (model knowledge transfers) vs Blood-minimalist
  (fewer rules) vs hybrid?
- **Recommendation:** hybrid as drafted in `03` — Rust-adjacent surface
  (struct/enum/trait/fn/impl), Blood call-site ergonomics (`mut`/`move`),
  Blood smallness rules (one statement/line, no block comments, no trailing
  `;`). Validate via the Phase 0 eval harness; the harness decides, not
  taste (Blood's AGENTS.md policy).
- Changes if: evals show form-consistency collapse (agents mixing dialects).

## D4. Panic model
- Question: abort-without-unwind (Rattle) vs unwind vs effects-only errors?
- **Recommendation:** abort without unwinding + `defer`/`errdefer` for cleanup
  (both sources converge here); `fails { ... }` carries recoverable errors.
  Simplest model for agents to reason about; totality attributes stay
  checkable. Canonical cleanup protocol decided in → 03 §5 / → 10 (P0):
  abort-after-defer, `defer`/`errdefer` handlers run in reverse order on
  **every** exit path including panic; the panic-source set for
  `#[never_panics]` is enumerated there (P0-7).
- Changes if: dogfood shows cleanup-on-panic pain in long-running services.

## D5. Ownership for agent-authored code
- Question: is linear-by-default + no-GC too much for agents? (Blood proves
  it works at 3.6M lines; Rattle proves it works with proofs.)
- **Recommendation:** keep linear-by-default (Blood's zero-RC buffers +
  Rattle's Drop/Copy opt-ins); mitigate with call-site modes + fix-naming
  diagnostics + `quasi check --grades` visibility.
- Watch metric: ownership-diagnostic comprehension rate in agent evals —
  folded into the eval harness protocol (D14) and scored per → 05 §5, so the
  metric has a measurement procedure, not just a name.
- Changes if: evals show agents repeatedly fighting the checker instead of
  the problem — then consider a `@derive(Copy)`-everywhere default for small
  types.

## D6. Spec language surface (Layer S)
- Question: how much first-order logic? Quantifiers yes/no at tier 3?
- **Recommendation:** quantifiers + equality + user predicates + datatype
  induction at tier 3 (Rattle's `ensures { result ≡ specs.larger x y }` needs
  them); SMT-decidable fragments auto-discharged; Layer D (dependent) stays
  opt-in tier 5.
- **Quantitative trigger (P1-1/P1-4 bound):** the frozen minimal Layer S
  grammar + 30-contract benchmark corpus (incl. quantifiers/induction) is a
  Phase 0 exit gate (→ 04 §3a, → 08 Phase 0); auto-discharge rate is measured
  against that corpus — **< 60% forces a redesign** (fewer auto-dischargeable
  shapes, richer predicate library, or tactic-language investment).
- **Phase 0 status (synced 2026-12-30):** the trigger is now a measured
  gate, not a plan. The frozen minimal Layer S grammar (→ 04 §3a) is the
  corpus's grammar of record; the 30-contract benchmark corpus (incl.
  quantifier/induction cases) lands under `corpus/layer-s/` with
  per-contract decidability + discharge verdicts in
  `corpus/layer-s/MANIFEST.md`; the reproof spike re-checks the same
  ≥ 60% auto-discharge gate on ~20 contracts (`spikes/reproof/run.sh`
  prints the numbers). The verdict — gate met vs the < 60% redesign
  trigger — is recorded in the `decisions/` ledger + `PHASE0-REPORT.md`,
  never absorbed silently.
- Changes if: the corpus auto-discharge gate misses and the redesign options
  above are exhausted.

## D7. Incremental proofs
- Question: can obligation-level caching hit < 1 s reproof on typical edits?
  (Neither source fully delivers: Blood has no proofs; Rattle has an
  incremental checker but proof depth is the open question.)
- **Mechanism designed (P0-1):** obligation identity = structural hash of the
  obligation statement + dependency set (MIR subgraph, cited spec text,
  solver version + config); invalidation graph re-proves only changed
  statement/dependency hashes (→ 04 §3b, → 06 §3). First-time deep proofs run
  on the async proof track, off the interactive clock (→ 06 §3).
- **Status:** the named demo (edit a contract → only affected obligations
  re-prove, < 1 s) is a **blocking Phase-2 gate** (→ 08 Phase 2 "Done
  when"); the reproof spike runs in Phase 0, before Phase 1 commits
  (→ 16-critique-fixes.md experiments #1).
- **Phase 0 status (synced 2026-12-30):** the spike is the gate's measuring
  instrument and runs as a Phase 0 deliverable: pagination example, ~20
  Layer-S contracts, Z3 auto-discharge; `spikes/reproof/run.sh` prints the
  gate numbers — auto-discharge rate and wall-clock after a single contract
  edit — and exits non-zero on a miss unless the fallback below is logged.
  Gates: ≥ 60% auto-discharge AND < 1 s re-prove. A miss fires the logged
  fallback (solver-only tier 3, not a silent grade drop); the Phase 2
  blocking demo remains the named-demo gate. Verdicts are recorded in
  `decisions/` + `PHASE0-REPORT.md`.
- **Fallback trigger (wired):** if the Phase 0 spike or the Phase 2 blocking
  demo misses — auto-discharge < 60% or reproof ≥ 1 s — tier 3 degrades to
  solver-only checking (no persistent proof objects) with tier-5 proofs
  cached separately. The degradation is logged here as a decision, not
  absorbed silently; thesis wording survives because the async track +
  obligation cache still amortize first-time cost.

## D8. License & governance
- Question: MIT (Blood) vs Apache-2.0 (Rattle)? Single-owner vs foundation?
- **Status: RESOLVED — GPL-3.0-or-later** (decided by john, 2026-12-29).
  The language spec, stage-0 Rust toolchain, stdlib, and first-party packages
  are licensed under GNU GPL v3 or later (SPDX: `GPL-3.0-or-later`). Code
  *written in* Quasi is unrestricted — its license belongs to the project
  using Quasi. Supersedes the earlier Apache-2.0 recommendation; GPL v3's
  express patent grant (§11) covers the verification-language concern.
- Governance: **resolved for now — single-owner (john)** (decided by john,
  2026-12-30): "for now all governance will be done by me." A foundation /
  community handoff (Rattle's model: community-maintained, public checklists,
  open RFCs) can be revisited later; nothing blocks on it.
- Changes if: a future governance model requires a different instrument.

## D9. Eval corpus contents
- Question: which agent tasks gate syntax changes?
- **Status: RESOLVED for Phase 0 — list frozen as the canonical syntax-gate
  corpus and landed in the harness** (one list across → 05 §5.2 / → 08
  Phase 0 / this note — `harness/protocol.md` §1; machine-readable
  `harness/tasks.tsv` T1–T8): scaffold CLI · add service+test · paginate a
  list · race two requests · prove a contract · fix a failing property test ·
  migrate a package version · read-under-specification (couplet-style).
  Metrics: turns-to-done, failed-verify rate, form-consistency,
  diagnostic-comprehension. Publish harness + summaries (Blood keeps theirs
  private; Quasi doesn't).
- **Phase 0 iterations recorded (→ `harness/results/INDEX.md`):** 4
  iterations covering all three decision kinds — named-binding → ACCEPT;
  intend-blocks → WARN-NORMALIZE (T2 form-consistency 87% < 90% →
  formatter/lint normalization); contract-delta → ACCEPT; dialect-escalation
  → REJECT (T4/T6 gate failures → rework the count-triggered escalation).
  The ≥ 3-iteration Phase 0 requirement is met; the list — not taste —
  gates future syntax changes.
- **Protocol (P1-4):** the harness is specified as a Phase 0 deliverable —
  task schema, scoring rules, thresholds, and a corpus coverage matrix that
  exercises → 11's hypotheses (dialect escalation, FFI, taint, `intend`),
  not just the basic loop; "failed-verify" is defined per verdict kind
  (check / test / prove / verify). See D14.

## D10. Backward compatibility policy
- Both sources commit to "no back-compat before 1.0" + mechanical migration
  tooling (`rewrite`, `api-diff`, `UPGRADE.md`).
- **Recommendation:** same policy; the store + rewrite tooling carry
  migrations, not frozen APIs. Announce 1.0 criteria in Phase 4.

## D11. Bootstrap host
- **Status: RESOLVED — bootstrapped off Rust** (decided by john, 2026-12-29).
- Stage-0 compiler + toolchain implemented in Rust (LLVM via `inkwell`, Z3
  bindings, `tower-lsp`); staged path to a self-hosted Quasi compiler with a
  byte-identical rebuild goal. Binaries named by function: `qtc0` (Rust
  stage-0) / `qtc-quasi` (Quasi-written). Full plan in → 15-rust-bootstrap.md;
  canonical stage×tier×phase matrix in → 15 §3; phases mapped in →
  08-roadmap.md.
- Guardrail: keep the incremental store and proof engine language-neutral so
  self-hosting is never blocked by the Rust host.

## D12. Named operators (→ 11 §11)
- Question: infix vs named operator forms — where does each live?
- **Recommendation:** infix for fixed-meaning primitives (`+`, `*`, `==`,
  `<`, `&&`, `x?`, `for`, `if`); named methods (`add`/`mul`/`equals`/`lt`/
  `and`) where meaning is type-dependent; formatter + machine-readable output
  (`quasi map --sig`, signature files, guide cards) normalize to named forms.
- **Status:** open — eval hypothesis, decided by turns-to-done and
  form-consistency in the harness (D14), not by taste.

## D13. Diagnostic-code scheme (→ 11 §12, → 05 §4)
- Question: how are `QUASI####` codes allocated, and what is the
  machine-readable diagnostic schema?
- **Recommendation:** range-allocation scheme (types / effects / ownership /
  contracts / budgets / taint / lint families) + JSON schema (code, severity,
  obligation ID, suggested fixes); worked examples for type and effect errors;
  causal-trace anatomy (→ 11 §12) reused for all verdict kinds.
- **Status:** the range-allocation scheme is now **landed**: top-level families
  in → 05 §4.1, and the full sub-band allocation registry (every lens's claim,
  collision resolutions, dormant fallbacks) in → 18 §3 (SSOT). JSON schema +
  causal-trace anatomy in → 05 §4. Tracked here so the range allocation can't
  drift between notes.

## D14. Eval harness protocol (P1-4)
- Question: what exactly does the harness measure, and what deltas trigger
  reject vs warn-normalize vs accept?
- **Recommendation:** task schema (input repo state, task statement, expected
  artifacts), scoring rules per metric (turns-to-done counting, failed-verify
  per verdict kind, form-consistency against the canonical registry → 06 §6,
  diagnostic-comprehension via repair-suggestion acceptance), thresholds,
  and a corpus coverage matrix incl. → 11's hypotheses (dialect escalation,
  FFI, taint, `intend`). Phase "< 5 agent turns per rung" gates (→ 08) are
  measured by this protocol.
- **Status: landed for Phase 0 (→ 08 Phase 0)** — the design is now the
  shipped harness: task schema + scoring + thresholds + coverage matrix in
  `harness/protocol.md` (§§2–6), canonical task list in `harness/tasks.tsv`
  (syncs D9 ↔ → 05 §5 ↔ → 08 into one list), mechanical
  reject/warn-normalize/accept decisions in `harness/run.sh` +
  `harness/results/`. Phase-0 mode scores recorded eval inputs (protocol
  dry-runs against the docs/18 canonical forms); the runner is unchanged
  when real `quasi` telemetry lands (protocol.md §7).

## D15. Publishing & registry model (P2-1)
- Question: same-repo-only registry vs external package registry; signing /
  provenance; yank/deprecate lifecycle.
- **Recommendation:** v1 = **same-repo-only** (batteries-included, → 07 §3);
  `pkg publish` (signed artifact: SHA-256 + signature; provenance recorded in
  the store), `pkg refresh` (offline-catalog update), `pkg yank` (deprecate
  without deleting history); external registry deferred past 1.0. Verbs and
  flags live in the canonical registry → 06 §6.
- **Status:** open until Phase 1 ships the pkg surface; contract-derived
  versioning (→ 11 §2) assumes published versions, so the lifecycle must land
  with the package system, not after it.

## D16. Service naming convention
- **Status: RESOLVED** (coordinator decision, 2026-12-29): `std.sys.*` for
  OS-level services (std.sys.Net, std.sys.Fs, std.sys.MemFs,
  std.sys.Clock); `std.<domain>.*` for domain services (std.http.Server,
  std.rand.Tape, std.log.Log, std.testing.TempDir, std.tasks.Tasks). One
  spelling ships; the registry cross-check (→ 06 §6) keeps notes from
  drifting.

## D17. Store concurrency under fleet verification (→ 11 §6)
- Question: parallel proving workers (agents or processes) write proof
  objects and verdicts into the shared store — what is the concurrency model?
- **Recommendation:** leases by obligation hash (→ 11 §6): first-writer-wins
  with hash dedupe (identical proofs merge trivially), lease timeout +
  reclaim, branch-aware (`--store-branch`) so fleet work survives rebases.
  Open sub-questions: lease-store transactionality across toolchain versions
  (schema versioning, → 06 §2), and whether `--fleet-summary` state is itself
  a verdict kind.
- **Status:** open — must be answered before Phase 2's async proof track
  ships (→ 08 Phase 2).

## D18. Canonical keyword forms (P0-3)
- **Status: RESOLVED** (coordinator decisions, 2026-12-29): ONE keyword
  `intend` — optional block `intend { goal / rationale / rejects / anchor }`
  after the declaration header (doubles as the cognitive-loop "intend" step;
  `intent` abolished). `verify` = cognitive body block + `quasi verify` CLI
  verb; model-check item form is `model "name" (…)`. `@budget(key: value, …)`
  with upper-bound keys time/memory/allocs/io/tasks/wall_clock/cost.
  Newtypes: `type Name : Base where pred` canonical (`@newtype(...)` is
  sugar). Pattern binding: `if x is .Some(v)`. Named args required for 3+
  params (positional ≤ 2); formatter preserves named. Attributes precede the
  keyword. Syntax lands in → 03 / → 10 / → 12; this note records the decision
  so the KB can't re-litigate it.

## D19–D355. Consolidation decisions (50-lens pass — → 18 §2)

The 50-lens discovery + consolidation pass added **337 new decisions,
D19–D355**, renumbered collision-free into two contiguous blocks:
- **Fold block D19–D178** — 25 extension lenses with no standalone note; their
  content integrates into existing notes or the map (→ 18 §9).
- **Standalone block D179–D355** — 25 area lenses, one contiguous block per
  standalone note 19–42 (→ 18 §2b).

The ledger → 18-consolidation-ledger.md is the **SSOT** for these; this note
tracks only D1–D18 plus the consolidation open items below. The contested
stances locked in the pass are → 18 §1 (L1–L7): generic verdict envelope,
coverage-rides-debt, 16 base kinds + support forms, zoned clause order,
tier×dimension ladder, naming conventions, scope boundary.

### Consolidation open items (→ 18 §11)

1. **File extension** (D1 residual): **RESOLVED — `.quasi` locked** (john,
   2026-12-30). Collision sweep run beforehand: `.qs` collides with **Q#**
   (Microsoft Quantum Dev Kit — `.qs`/`.qsc` program files, VS Code QDK
   extension); `.qua` collides with **Quaver** beatmaps (YAML `.qua`),
   **Avira** quarantine files, and **QuArK** maps; `.quasi` has no known
   collision. Local workspace clean (no `.qs`/`.qua` files exist). D1 updated;
   00/10 already use `.quasi` consistently — no further note changes needed.
2. **Eval-gated kinds** (→ 18 L3): `stream`, `query`, and a lightweight
   `schedule`-clause-on-`fn` are held, not committed; decided by the agent-eval
   harness (→ 05 §5), not taste. *In plain terms: three new declaration types
   — for event streams, data queries, and scheduled automation — may become
   first-class language features; we decide by testing whether AI agents
   actually use them well, not by guessing now.*
3. **Fold-path viability** (→ 18 L3): `resource`→`struct` and `schedule`→
   `fn`-clause fold-paths recorded; evals decide whether the base kind or the
   fold-path ships. *In plain terms: two concepts (`resource`, `schedule`) can
   be expressed either as new top-level features or as variants of existing
   ones (structs, fn clauses) — testing decides which ships.*
4. **Dormant fallback promotions:** any promoted band fallback (e.g. plugin
   90xx, reflection 4020x–4049x, cli 47xx/49xx) must re-run the → 18 §3
   collision audit before use. *In plain terms: reserved diagnostic-error-code
   ranges sit on standby; if one is ever used we check it doesn't collide with
   existing codes first. Internal bookkeeping — no action needed from you.*
5. **Governance model** (D8 residual): **RESOLVED — single-owner (john) for
   now** (john, 2026-12-30): "for now all governance will be done by me."
   Foundation/community question revisitable later; nothing blocks on it.
6. **`--refactor-coverage` exception** (→ 18 L2): refactoring's dedicated
   coverage flag is the single dissent; if consolidation ever unifies coverage
   onto debt only, this flag retires to a debt column. *In plain terms: one
   command-line flag (for refactoring) deviates slightly from the naming
   convention everything else follows — recorded as a deliberate exception. No
   action needed from you.*
7. **Concurrency ladder prefix** `CONC1–CONC5` (→ 18 §7): recorded as its own
   column (→ 42); revisit if `--grades` columns crowd. *In plain terms: how
   "concurrency completeness" is reported gets its own column — an internal
   reporting detail. No action needed from you.*
