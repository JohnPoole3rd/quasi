# Quasi: Phase 0 Glossary (Unified Vocabulary)

> **Scope.** This is the **phase-0 freeze vocabulary**: the one canonical list of
> terms and spellings that phase 0 (spec & syntax freeze, → 08-roadmap.md)
> commits to, organized by the four areas the freeze touches — **types, effects,
> contract terms, dialects** — plus the deliverable vocabulary the phase-0 lanes
> produce and consume (corpus, harness, spike, fixture, onboarding, examples).
>
> **Relationship to → 12-glossary.md.** → 12 is the full knowledge-base
> glossary (every term across all notes, thematic). This note is the phase-0
> subset, frozen: if a phase-0 deliverable (corpus contract, harness proposal,
> example, guide card) uses a term, it uses the spelling here. Where this note
> and another note disagree during phase 0, → 18-consolidation-ledger.md wins;
> record the reconciliation here (§6).
>
> **Freeze rule.** One concept, one spelling. Each entry gives the frozen form
> and the note where the term is developed in full. New cross-cutting terms
> introduced by a phase-0 lane are proposed here first (lane-local files may
> carry drafts until reconciled).

---

## 1. Types & declaration surface

### Primitives & type forms

- **Primitives** — `bool`, `u8..u128`, `i8..i128`, `f32`, `f64`, `str` (UTF-8),
  `char` (refined), `void`. No hidden float semantics: NaN-producing ops are
  opt-in (`@nan`). → 03-language-design.md §2
- **Refinement type** — a type carrying a predicate the compiler enforces, in
  the canonical declaration form `type Name : Base where pred`
  (`type Month : u8 where 1..=12`, `type NonEmptyStr : str where len > 0`).
  Boundary rule: parse-don't-validate — validate unknown input once, then the
  refined type carries the guarantee. → 03-language-design.md §2
- **Newtype** — the nominal declaration form `type Name : Base [where pred]`;
  `@newtype(NonEmpty)` is sugar synthesizing the refinement declaration plus
  invariant, constructor contract, and law membership, with a private raw
  constructor. The everyday spelling of a refinement type. → 03 §2, → 10 §3
- **Ghost field / ghost invariant** — a proof-time-only struct field
  (`ghost in_range: { 1 <= n && n <= 12 }`) that vanishes at runtime; the
  constructor must supply the proof, and every mutating path carries a
  ghost-invariant re-establishment obligation. Tier 5. → 04 (tier 5), → 03 §2
- **Struct / enum** — Blood-shaped aggregates (`struct`, `enum`, variant
  shorthand `.Some(x)` / `.Ok(x)`), with optional `ghost` fields and
  `linear struct` / `@derive(Copy)` markers. → 03-language-design.md §2
- **Trait** — interface with optional `needs` and proved `laws`
  (`laws { reflexive, antisymmetric, transitive }`); supports associated types
  (`type Item`), bound lists (`fn f<T: Eq + Show>`), trait-as-value parameters
  (`impl Show`), and opt-in dynamic dispatch (`dyn Show`). → 03 §2
- **Generics** — `<T>` with trait bounds; monomorphized or trait-object per
  `@derive`/perf guide. No type parameters on ownership. → 03-language-design.md §2
- **Linear by default** — every value is owned by exactly one scope at a time;
  every ownership event either transfers or borrows; no hand-off at scope end
  means deterministic free — *used exactly once, no silent leak*. Types opt out
  via `Drop` (custom cleanup) or `@derive(Copy)` (bitwise copy, no ownership
  event). → 03-language-design.md §4
- **Scope-anchored borrow** — a returned `&T`: the referent's owner is pinned
  to at least the caller's enclosing scope. No lifetime syntax anywhere; the
  checker infers the anchor and diagnostics name the fix. → 03 §4
- **Sharing kit** — `Shared<T>` (atomic RC, linear API), `Channel<T>`/`Sink<T>`,
  scoped `fork { ... }` + `x.share()`. → 03-language-design.md §4
- **Duration / Instant** — first-class temporal types. Duration literal grammar
  `<n><unit>` (`5min`, `1h30min`; units `ns ms s min h`); `Instant` is an
  absolute point in time. Temporal contract clause + obligation families
  `temporal-contract` / `temporal-determinism`. → 03 §10e, → 10 §3
- **Taint / provenance type** — security-by-construction typing: values are
  born `Tainted<T>` at untrusted sources (user input, network, files) and reach
  `Pure<T>` sinks only through a contract-carrying validator that proves the
  upgrade. Graded: runtime wrappers in `quick`, ghost labels in
  `contracted`+. → 11-new-ideas.md §3

### Declaration kinds (16 base kinds + support forms)

- **Base kinds** — `fn`, `struct`, `enum`, `trait`, `type`, `const`, `axiom`,
  `service`, `test`, `macro`, `policy`, `embed`, `refactor`, `resource`,
  `schedule`, `env`. Every top-level item follows the slot pattern
  `[attributes] keyword name [signature] [clauses] { body }`. → 10 §2,
  → 18-consolidation-ledger.md L3
- **Support forms** — `impl`, `layer`, `use` (structural), plus `plugin`
  (extension seam), `tenant` (persistent named isolation scope), `boundary`
  (contract-carrying seam). → 10 §2, → 18 L3

## 2. Effects

- **Effect** — a function's observable interaction with the world (IO, clock,
  process, environment), declared in the signature rather than hidden. No
  hidden I/O, no ambient state, no implicit exceptions. → 03-language-design.md §3
- **Service** — a named capability (`std.sys.Fs`, `std.sys.Clock`,
  `std.tasks.Tasks`, …) that functions `need`. Calls resolve at compile time —
  no runtime dependency injection, no mock framework. Services carry contracts
  and laws, so a double must satisfy the same `requires`/`ensures` as the real
  service. **Naming:** `std.sys.*` = OS-level services; `std.<domain>.*` =
  domain services/helpers. → 03 §3, → 07-stdlib-ecosystem.md §1
- **Capability** — what a service grants: one explicitly named facet of the
  world's access. Default is *no* access; access is granted per signature
  (least privilege). → 03-language-design.md §3
- **`needs`** — signature clause declaring the services a function uses:
  `needs { std.sys.Fs }`. Empty `needs { }` is legal and meaningful (pure).
  → 03-language-design.md §3
- **`fails`** — signature clause declaring the error types a function may
  raise: `fails { std.sys.IoError, Malformed }`. Composes with `f()?`
  (propagate), `f() ?? v` (default), `f() catch { E { .. } => v }` (handle),
  `fail .BadInput` (raise). Generic `fails { E }` type-parameter sets are
  allowed; the caller instantiates. → 03-language-design.md §3
- **`provide`** — scoping form that swaps services for a test scope
  (`provide { std.sys.MemFs } { ... }`). Resolution is at compile time; the
  checker proves double-vs-service conformance at tier 3+. → 03 §3
- **Deterministic double** — a standard, in-repo test implementation of a
  service that behaves reproducibly: `std.sys.MemFs`, `std.sys.Clock.{Test,Fixed}`,
  `std.{tasks,sim}.SimClock`, `std.tasks.Tasks.Deterministic`,
  `std.sys.Stdio.Capture`, `std.sys.Env.Fixed`, `std.sys.Process.Scripted`,
  `std.sys.Net.Loopback`, `std.log.Log.{Null,Capture}`, `std.rand.Tape`,
  `std.testing.TempDir`. Every service has at least one double; doubles are
  standard services, not a framework. → 07-stdlib-ecosystem.md §1,
  → guides/03-effects.md
- **`layer`** — `layer Name.Live: Name { ... }` implements a service; layer
  names follow `<Service>.<Impl>` (`Store.Memory`, `PageApi.Live`). The
  implementation side of the effects model. → 03 §7, → 10 §4
- **Structured concurrency** — `race { ... }`, `parallel { ... }`, time-limited
  `timeout`, scoped `fork { ... }`: a scope waits for all children;
  cancellation is scoped and runs in-scope `errdefer` handlers. → 03 §6
- **Spawn scoping** — `std.tasks.spawn` is valid only inside a structured
  scope (a function body under a task scope, or `fork`/`race`/`parallel`/
  `timeout`); the enclosing scope waits for every spawned child — no detached
  tasks. → 10 §9
- **Lock levels** — `Mutex<T, level>` carries numeric lock levels; `m.lock()`
  returns a scoped guard released on every exit path. Checker obligations:
  non-decreasing acquisition order, no re-entrant acquisition, **no blocking
  service calls while holding a lock** — deadlock freedom proved, not hoped.
  → 03 §6, → 10 §9
- **Zoned clause order** — canonical `fn` clause zones; the relative order of
  what is present never varies: `intend` (INTENT) → `requires`/`ensures`
  (PROMISE) → `schedule`/`cache`/`task` (CONCERN) → `needs`/`fails` (EFFECT)
  → `on_fail` (RECOVERY). `recover` vocabulary (retry/fallback/escalate) folds
  into `on_fail` as slots, not a separate clause. → 03 §10a, → 18 L4,
  → 36-recovery-resilience.md

## 3. Contract terms

- **Contract** — a `requires`/`ensures` pair on a function, written as a
  proposition in the spec language that never executes. Zero runtime cost:
  proofs replace runtime checks; the guarantee holds for *every input*.
  → 03-language-design.md §5
- **`requires`** — the precondition half: what the caller must establish
  before the call (caller proves). → 03-language-design.md §5
- **`ensures`** — the postcondition half: what the callee guarantees after the
  call (`result` and state; callee proves). → 03-language-design.md §5
- **Spec language (Layer S / Layer D)** — the two-layer language of contracts.
  **Layer S** (spec core, frozen in phase 0): first-order + equality +
  user-defined predicates, quantifiers, induction over declared datatypes;
  decidable-ish fragments map straight to SMT (Z3-style) for auto-discharge —
  what 90% of agent contracts need. **Layer D** (dependent extensions,
  optional, tier 5): path quantification, length-indexed vectors,
  type-level predicates; AnTT-family (proofs are values), `record { ... }` per
  obligation, `λ known.` binds facts at the obligation site. One surface, one
  tactic language. → 04-verification-system.md §3a
- **Spec arithmetic** — unbounded integer arithmetic inside contracts: no
  overflow obligations inside contract text (they would be noise, not signal).
  → 10 §6
- **Obligation** — a named proof burden emitted by the checker: pre/post-
  conditions, operator obligations, invariant preservation, law satisfaction,
  plus the named **obligation families** from the consolidation pass (cache,
  tenant, schedule, edge, concurrency, data-quality, streaming, units,
  governance, …). Every obligation has a stable identity: structural hash of
  statement + dependency set (MIR subgraph, spec text, solver version +
  config). Registry SSOT: → 18 §5. → 04 §3b
- **Operator obligations** — no overflow, nonzero divisors, in-range indices,
  fitting casts (including float→int: not NaN, in target range, fraction
  dropped). Per dialect: in `quick` a violation **traps at runtime**; in
  `contracted`/`proved` they are proof obligations — unproven ones fail
  `quasi check` at the ship gate. `#[wrap]` / `@nan` opt into the relaxed
  semantics explicitly. → 03 §5, → 10 §6
- **Auto-discharge** — the pass that silently resolves routine obligations:
  borrow-checker facts and solver-decidable (SMT) goals are discharged without
  agent involvement; only open goals remain. The measured rate on the
  Layer-S corpus is the D6 trigger (< 60% forces a redesign). → 04 §3b
- **Open goal / proof goal** — an unsolved obligation, printed with the facts
  known at that point in the code and given a stable ID (`quasi prove --goals`).
  The agent answers them one at a time, copying goal names from the output —
  never guessing. → 04 §3b, → 05-agent-workflow.md §2
- **Tactic** — a proof maneuver in the one tactic language shared by both spec
  layers: `grind`-style auto plus `elim`/case splits. → 04 §3a
- **Axiom** — an assumption a proof accepts without proof (e.g. a C-FFI
  contract taken as given). Declared as a first-class item —
  `pub axiom Name : <proposition>` — registered per package; adding one (or
  weakening a contract) is a flagged **review event**. → 10 §2, → 04 §3c
- **Axiom register** — the per-package allow-list of every assumption
  accepted; `quasi axioms [--package P]` enumerates it. The one-command answer
  to "what do I still have to trust?". → 04 (tier 5)
- **Totality** — the vocabulary of behavioral promises (no panic, termination,
  IO allowed) expressed as attributes the checker holds you to, not runtime
  checks. The tier-2 rung. → 04 (tier 2)
- **`#[never_panics]`** — attribute: no panic paths; discharges exactly the
  enumerated panic set {allocation failure, stack exhaustion, unproven
  operator obligations, explicit abort}. Checkable because the panic model is
  abort-without-unwind with a statically known cleanup set. → 04 (tier 2)
- **`#[total]`** — attribute: terminates **+** never panics. Termination
  measure is a decreasing, bounded-below expression — auto-suggested by the
  checker; `#[measure(expr)]` is an optional user override. May not `need` IO
  services unless marked `#[unconfined]`. → 04 (tier 2)
- **`#[unconfined]`** — attribute: waives **only** the no-IO restriction of
  `#[total]`; termination is still required, relative to a fair-scheduler
  contract on the needed services (`std.tasks.Tasks` / `std.sys.Clock`).
  → 04 (tier 2)
- **Property test** — a test with generated inputs
  (`test "..." (seed: u64, mut random: std.rand.Tape)`); a tier-4 rung.
  Failures **shrink** to minimal counterexamples and print `--replay TOKEN`;
  same seed ⇒ same failure, always. CLI: `--seed N | --seeds N |
  --seed START:COUNT | --fuzz N|Ns | --replay TOKEN`, `--trials N`,
  `--shrink-probes N`, `--timeout`. → 04 (tier 4)
- **Model checking** — a condition is tested in *every reachable state of a
  finite model*. Item form `model "name" (…)`; CLI verb `quasi verify`;
  results cached in the store. Model-extraction semantics (bounded params,
  state-space bounds, heap/string abstractions) are part of the item's
  identity. Scenarios (state machine + reachable-state assertions, D19–D21)
  ride the same explorer. → 04 (tier 4)
- **Refinement workflow** — write a readable reference implementation with its
  contract, then replace it with N optimized implementations — all must
  satisfy the *same* contract, including the error-outcome contract. Stated at
  MIR-level-or-higher (VER-10); the differential guarantee is a proof, not a
  fuzz. `quasi refine --against REF`. → 04 (tier 4)
- **Review event** — an edit flagged for separate human review: weakening a
  `requires`/`ensures` or adding an axiom. Guards the "fix the test by
  deleting the test case" failure mode. Surface: diff annotation +
  `quasi check --contract-delta`. → 03 §5, → 04 §3c
- **Contract-derived versioning** — package semver computed from contract
  diffs: weakening a contract or adding an axiom is automatically MAJOR
  (downstream proofs inherit the change). `quasi pkg version` +
  `--version-impact` CI gate. → 11-new-ideas.md §2
- **Speculative proof generation** — the compiler proposes candidate proofs for
  simple contracts (`quasi prove --suggest`): auto-discharge results, tactic
  scripts, lemma candidates. Approval is a store write; unapproved proposals
  stay `suggested` in the axiom register. → 11-new-ideas.md §10

## 4. Dialects & tiers

- **Dialect** — a graded per-file verification setting (`#![dialect(...)]`),
  frozen for phase 0 as exactly three:

  | Dialect | For | Guarantees |
  |---|---|---|
  | `quick` | prototypes, scripts, agent throwaways | types + effects + ownership; operator violations **trap at runtime**; panics allowed |
  | `contracted` | normal production code | + totality + `requires`/`ensures` (auto-discharged); operator violations are **proof obligations** — unproven ones fail `quasi check` at the ship gate |
  | `proved` | critical modules | + ghost invariants, laws, full proofs, axioms registered |

  Dialects call each other freely; upgrade is per-function. → 03 §9
- **Verification ladder / Tier** — five graded rungs, one ladder, all
  incremental: **1 typed** (types + effects + ownership, always on),
  **2 promised** (totality attributes), **3 contracted** (`requires`/`ensures`
  on every public function), **4 explored** (+ property tests, model
  checking), **5 proved** (ghost invariants, laws, full proofs, axioms
  registered). Every function can sit at any rung; mixing grades is legal.
  → 04-verification-system.md
- **Grade mix** — the per-package report of the tier distribution
  (`quasi check --grades`, e.g. `tier1: 62%, tier3: 31%, tier5: 7%`). With
  the consolidation pass, tier × dimension reporting adds cross-cutting
  columns on the same surface (→ 18 L5) — the ladder stays the spine.
  → 04 (cross-cutting 6)
- **Edit–check–prove loop** — the inner loop of agent work and Quasi's
  headline metric: edit code + contracts → `quasi check` (incremental) →
  `quasi test` (selective) → `quasi prove` (open goals) → fix → loop. Budget:
  < 1 s per edit at every tier; first-time deep proofs run on the **async
  proof track** (background proving workers), off the interactive clock.
  → 00-overview.md, → 04 §3b
- **Ship gate** — the finish command sequence before shipping:
  `quasi check && quasi test && quasi prove && quasi lint` (+ verify & debt
  gates per tier). → 00-overview.md, → 05-agent-workflow.md §3
- **Verification debt** — the unverified portion of a codebase: behavior at a
  lower tier than its criticality warrants. Surfaced by the grade mix and
  `quasi check --next` (the cheapest rung that would close a named gap).
  Coverage rides the debt machinery (`quasi debt`), not dedicated flags
  (→ 18 L2). → 04 (cross-cutting 7)

## 5. Phase-0 deliverable vocabulary

Terms for the phase-0 artifacts themselves — the words used in the roadmap
exit criteria, the corpus MANIFEST, harness decisions, and PHASE0-REPORT.md.

- **Layer-S benchmark corpus** — the committed set of ≥ 30 contracts at
  `corpus/layer-s/NNN-<slug>.quasi` + `corpus/layer-s/MANIFEST.md`, incl.
  quantifier and induction cases, with per-contract **decidability** and
  **discharge verdicts**. The quantitative input to the D6 trigger.
  → 04 §3a, → 08-roadmap.md
- **Decidability (per fragment)** — the phase-0 check that each Layer-S shape
  (quantifier pattern, datatype-induction schema, predicate-library entry)
  maps to a decidable SMT fragment: which shapes auto-discharge and which fall
  to manual goals. Recorded per contract in the MANIFEST. → 04 §3a
- **Auto-discharge rate** — the measured fraction of corpus contracts the
  solver discharges without manual goals. **D6 trigger: < 60% forces a Layer-S
  redesign** (→ 09-open-questions.md D6); a miss is logged, not absorbed.
  → 04 §3a, harness/protocol.md §5
- **D7 fallback** — if the reproof spike (or Phase 2 demo) misses its gate —
  auto-discharge < 60% or reproof ≥ 1 s — tier 3 falls back to **solver-only
  checking** (no persistent proof objects) with tier-5 proofs cached
  separately. The fallback decision is logged in → 09 D7, not silently
  absorbed. → 04 §3b
- **Incremental-reproof spike** — the self-contained phase-0 experiment
  (`spikes/reproof/`, cargo package + `run.sh`): the pagination example, ~20
  Layer-S contracts, Z3 auto-discharge. Gates: **≥ 60% auto-discharge AND
  < 1 s wall-clock after a single contract edit**; a miss triggers the D7
  fallback log. → 08-roadmap.md
- **Syntax-eval harness** — the agent-eval harness that gates every syntax,
  formatting, and diagnostics change (`harness/protocol.md` + `run.sh` +
  `results/`): representative agent tasks run against candidate syntax
  versions; decisions recorded **reject / warn-normalize / accept**. Phase 0
  requires **≥ 3 recorded iterations** showing all three decision kinds.
  → 05-agent-workflow.md §5, harness/protocol.md
- **Canonical 8-task list** — the harness's fixed eval corpus: T1 scaffold a
  CLI · T2 add a service + test · T3 paginate a list · T4 race two requests ·
  T5 prove a contract · T6 fix a failing property test · T7 migrate a package
  version · T8 read-under-specification. Machine-readable form:
  `harness/tasks.tsv`. → harness/protocol.md §1
- **Iteration** — one candidate syntax form (`harness/proposals/iter-NN-<slug>.prop`)
  evaluated over the full canonical task list, producing recorded per-task and
  aggregate decisions. Per-task decision rule (mechanical): **reject** =
  turns-to-done worsened ≥ 10% or ≥ 1 blocking acceptance-gate failure;
  **warn-normalize** = form-consistency < 90% with verdicts unaffected;
  **accept** = not rejected and form-consistency ≥ 90%. → harness/protocol.md §4–5
- **turns-to-done / form-consistency / failed-verify** — the three gated
  harness metrics. turns-to-done: agent turns (one turn = one message that
  edits a file or runs a CLI verb) until the acceptance gate passes.
  form-consistency: fraction of generated items matching the canonical form,
  scored from the store's canonical-form verdicts. failed-verify: blocking
  acceptance verbs that fail, per verdict kind. Telemetry (not gated in phase
  0): diagnostic-comprehension, test quality, token spend.
  → harness/protocol.md §3
- **Coverage matrix** — the harness table mapping every → 11 hypothesis to
  the task or probe that exercises it; the four phase-0 rows must show
  explicitly: dialect escalation, FFI, taint/provenance, `intend` layer.
  → harness/protocol.md §6
- **Dogfood fixture** — the synthetic ~100k-line benchmark monorepo
  (`fixtures/generate.sh`, idempotent, committed output under
  `fixtures/monorepo/`): many packages, mixed tiers. → 08-roadmap.md
- **Onboarding docs** — repo-root `SKILL.md` (the agent's API manual),
  `AGENTS.md` (agent contributor policy), `guides/NN-<topic>.md` guide cards
  (≥ 15 topics incl. `proofs`), and the generated signature-file format spec
  (`guides/16-signature-files.md`). → 05-agent-workflow.md §1–2/§7
- **Reference examples** — the three phase-0 example apps written *in the
  spec*: `examples/cli-service/` (CLI w/ effects), `examples/paginate/`
  (paginated API w/ contract), `examples/raced-replicas/` (concurrency test).
  Living-example policy: executable, first-class, kept in sync. → 11-new-ideas.md
- **Stage-0** — the first bootstrap phase of the compiler, before any
  self-hosting: establish the language with a reference implementation in
  Rust (the 8-crate cargo workspace under `crates/`), after which the
  Quasi-in-Quasi subset becomes the stage-1 compiler. → 15-rust-bootstrap.md

## 6. Frozen spellings & abolished forms

One spelling ships per concept. These are the phase-0 freeze decisions on
surface forms; drift flagged elsewhere (→ 16-critique-fixes.md) is reconciled
here and in → 18-consolidation-ledger.md.

| Concept | Frozen form | Abolished / not used |
|---|---|---|
| Goal declaration | `intend { goal / rationale / rejects / anchor }` — optional block after the declaration header | `intent` as a separate keyword |
| Pattern matching | one pattern grammar: `if x is .Some(v)`, `match` | `if let` |
| Spec equality | `==` (formatter normalizes `≡`) | mixing both in committed corpus |
| Length in specs | `self.len()` (method-call form, as in → 03 §5 / → 10 §6) | `length self` (→ 02/→ 04 research prose only) |
| Range sampling | `random.pick(1..=1000)` — inclusive range form | bare-count `pick(1000)` |
| Attribute placement | attributes always precede the keyword: `#[total] pub fn …` | attributes after the name |
| Named binding | named args REQUIRED for 3+ params; positional allowed ≤ 2; formatter preserves named form | forced positional |
| Model-check item | `model "name" (…)` declaration; `quasi verify` CLI verb | `verify` as an item keyword (reserved for the cognitive body block) |
| Statements | one per line; no trailing semicolons inside blocks | semicolon style choices |
| Comments | `//` and `///` only | `/* */` |
| Lifetimes | none — scope-anchored borrows inferred | lifetime parameters anywhere |
| Clause order | zoned: intend → requires/ensures → schedule/cache/task → needs/fails → on_fail | free-order clauses |
| Recovery | `on_fail { ... }` with retry/fallback/escalate slots | a separate `recover` clause |
| Dialects | exactly `quick` / `contracted` / `proved` | other dialect names |
| Tiers | exactly 1 typed / 2 promised / 3 contracted / 4 explored / 5 proved | — |
| Naming | no stutter (`csv.parse`); `as_`/`to_`/`into_`/`from_*` conventions; `Owner.Companion` builders | stuttering names |
| Literals | duration `<n><unit>` (`ns ms s min h`, combinable `1h30min`); size `<n><unit>` (`b kb mb gb tb`, binary) | — |
| Text | `str.len()` counts bytes; `str.chars()` counts code points; interpolation `"hi $name (${expr})"`; raw `r"..."`, triple `"""..."""` | — |

## See also

- → 00-overview.md — vision, design principles, knowledge-base map
- → 03-language-design.md — the fused language (types, effects, ownership, contracts)
- → 04-verification-system.md — the five-tier ladder, Layer S freeze detail
- → 05-agent-workflow.md — harness, skills, diagnostics, eval policy
- → 10-pseudocode.md — the entire language in pseudocode (canonical surface)
- → 12-glossary.md — the full knowledge-base glossary (this note is the phase-0 subset)
- → 18-consolidation-ledger.md — SSOT for locked stances, registries, decision renumbering
- → 08-roadmap.md — phase 0 exit criteria ("Done when")
- → 09-open-questions.md — tracked decisions (D6/D7/D9/D14 bindings)
