# Quasi: Critique Synthesis & Fix List

> Inputs: six independent full-KB critiques (2026-12-29), one per lens:
> **SYN** syntax & language design (03, 10) · **VER** verification & compiler
> feasibility (04, 06, 15) · **WRK** agent workflow & ecosystem (05, 07, 09) ·
> **RMB** roadmap & bootstrap realism (08, 15, 00) · **AIN** AI-native grounding
> & research honesty (13, 14, 01, 02) · **RED** red-team / fresh eyes (all).
> This note is the consolidated, deduplicated, prioritized fix list. Nothing
> has been applied yet — each fix states what changes and where.

**Priority bands**

- **P0 — before the Phase 0 syntax freeze.** Design decisions everything else
  depends on; if these stay ambiguous, the stage-0 Rust compiler will silently
  decide them.
- **P1 — Phase 0 spec deliverables.** What the spec-freeze phase must produce
  or answer.
- **P2 — ecosystem & lifecycle.** Needed before Stage 1 / Phases 2–3, where
  decisions compound.
- **P3 — grounding & honesty upgrades.** KB quality: evidence discipline and
  trade-off honesty. Not blocking, but they raise the plan's credibility.

Convergence tags list which independent critics flagged the same issue
(e.g. `RED+VER+RMB` = 3 critics). High convergence = fix first.

---

## P0 — Pre-freeze decisions

### P0-1. Design the incremental-reproof mechanism (D7) — `RED+VER+RMB+WRK`
The plan's biggest bet has its least design. No obligation identity/keying
(what is hashed: MIR subgraph? spec text? solver version+config?), no
invalidation algorithm — and one `requires` edit invalidates *every caller's*
proof. The stated fallback (solver-only, no persistent proofs) contradicts
tier 5's "proofs are values".
**Fix:** in 04 §3b + 06 §3, define obligation identity as a structural hash of
the obligation statement plus its dependency set; include solver version/config
in cache keys; design the invalidation graph. In 08, make the named demo
(edit a contract → only affected obligations re-prove, < 1 s) a **blocking
Phase-2 gate** and wire D7's fallback trigger. Run the reproof spike
(→ Experiments) before Phase 1 commits.

### P0-2. Restate the < 1 s thesis — `RED+VER`
"< 1 s at every depth" conflates loop *iteration* with *first proof* —
first-time tier-5 law proofs and depth-12 model checks cannot be < 1 s.
**Fix:** restate in 00/04/10: "incremental re-verification < 1 s per edit;
first-time deep-proof cost is amortized via the obligation cache and runs on an
async proof track." Add the async-proof track to 06 (background proving
workers) and 08.

### P0-3. Resolve canonical-form collisions inside the KB — `SYN+RED+WRK+AIN`
The KB violates its own one-canonical-form policy in its signature features:

- **`intend` vs `intent`** — 10 §11 defines an `intend { goal, anchor }` body
  block; 11 §1 defines an `intent { goal, rationale, rejects, anchor }`
  signature clause; 12/13 say `intent`. Two keywords, two locations, two slot
  sets for one concept. **Fix:** pick one — recommended: `intend` as the body
  block carrying all four slots — then reconcile 10 §2/§11, 11 §1, 12, 13, and
  add it to 10 §2's fixed clause order.
- **`verify` triple collision** — cognitive block (10 §11), `quasi verify` CLI
  verb, and `verify "…" (model:…)` item (10 §13): two productions, one
  keyword. **Fix:** rename the model-check item form (e.g. `model "…"`); keep
  `verify` for the cognitive block + CLI verb; state position-based
  disambiguation.
- **`@budget`** — 10 §12 (`@budget(time: 5s, max_heap_allocs: 0, …)`) vs
  11 §4 (`@budget { time < 250 ms, … }` with relational operators); the `5s`
  duration literal is defined nowhere. **Fix:** one form + key set via the eval
  harness; define duration/numeric literal grammar in 10.
- **Newtypes** — three mechanisms: 03 §2 (`Month = u8 where`), 10 §2
  (`pub type Month : u8 where`), 11 §9 (`@newtype` struct form). **Fix:**
  declare `type Name : Base where pred` canonical; `@newtype` is sugar that
  synthesizes it.
- **Refinement spellings** — 03/12 (`= … where`) vs 10 (`: … where`).
  **Fix:** canonize 10's form; correct 03/12.
- **`if let` vs `is`** — `if let .Some(row) = x` (10 §7) vs `if x is .Some(v)`
  (03 §8/15). **Fix:** pick one.
- **Named-binding rule contradicts itself** — 10 §7 requires named args for 3+
  params yet says the formatter normalizes to positional when the call fits
  (two canonical renderings), and its own examples violate the rule
  (`std.num.clamp(self.n + 1, 1, 12)`). **Fix:** one rule (recommended: named
  required for 3+, formatter preserves named); fix examples.
- **Attribute placement drift** — 10 §11 puts `#[never_panics]` after the
  `fails` clause, violating 10 §2's slot pattern. **Fix:** attributes always
  before the keyword, or state clause-tail placement is allowed.

### P0-4. Freeze the canonical CLI registry & service catalog — `WRK+RED`
06 §6 claims to be the canonical registry but omits verbs other notes rely on:
`debt` (11 §8 says it was "added to → 06 §6" — it is not there), `log`
(11 §5), `docs` (11 §7), `pkg version` (11 §2 vs the identical 8-verb pkg
lists in 07/10/15); flags `--intent-drift`, `--version-impact`, `--docs`
appear nowhere. Service catalog: three spellings for the network surface
(`std.sys.Net` / `std.sys.Http` / `std.http.Server`); `std.Tape` top-level in
10 §13 but `std.rand` in 07 §1; `Log` a service in 10 §11 but a "pure helper"
in 07 §1. This breaks the `provide` test story.
**Fix:** make 06 §6 the single source of truth; add the missing verbs/flags;
freeze one service-naming convention (`std.sys.*` for OS-level services,
`std.<domain>.*` otherwise); reconcile 07 §1/10/11 before Stage 1. Extend
docs-as-data: a CI cross-check that notes cannot drift from the registry.

### P0-5. Complete the ownership algebra — `SYN+RED+AIN+VER`
Linear-by-default is asserted but the grammar is incomplete at non-call sites:
when is a move *required* vs inferred (return? assignment? field access?
construction?); how references escape (`-> &T` in 10 §6 returns a borrow of a
by-value receiver with no stated rule); service-method ownership (consume vs
borrow?); who frees linear resources of cancelled `race`/`timeout` siblings.
Also: "linear by default (Rattle)" is mislabeled — 03 §4 describes *Blood's*
model; Rattle's defining "used exactly once, no silent leak" property is never
specified.
**Fix:** add an ownership-semantics section to 03/10: defaults for
let/return/assignment/field-access/construction, reference-escape rules,
boundary transfer rules, cancellation-cleanup protocol. State the ownership
algebra precisely (consumption events, value death, how `Copy`/`Drop` opt-outs
interact with borrow modes) — or drop the "linear by default" label. Resolve
before stage-0 Rust work begins; this ambiguity propagates into 15.

### P0-6. Complete the trait/impl grammar — `SYN`
10 shows `trait` declarations and inherent `impl Month` but never
`impl Ord for Month`, associated types, bound lists (`T: Eq + Show`),
trait-as-value (dynamic dispatch), or generics × effects (generic `fails { E }`,
traits declaring `needs`). 15 says "no `impl`/`dyn` vocabulary split", yet 10
provides no vocabulary for *implementing* or *passing* traits.
**Fix:** add impl-for-trait form, bound-list syntax, trait-as-type rule,
effects-on-traits rule to 03/10.

### P0-7. Make totality checkable — `VER+RED`
"Measure decreases, bounded below" doesn't say who supplies the measure;
auto-inferred termination measures are research-grade, and user-supplied
measures make tier 2 "one attribute + n measures", contradicting the cost
claim. The panic-source set for `#[never_panics]` is undefined (OOM? stack
overflow? recursion depth? unproven operator obligations?). The
`#[unconfined]` example violates `#[total]` (`serve` with `std.sys.Net` doesn't
terminate) and the plan never says whether unconfined waives IO-purity only or
also termination. Termination under a non-deterministic scheduler
(`race`/`timeout`/`async`) is unaddressed.
**Fix:** specify measures as optional user annotations with an auto-suggestion
fallback; enumerate the panic set explicitly with per-item dispositions; state
unconfined semantics precisely (or introduce a `#[total_io]` level); define
scheduler-invariant termination measures tied to the `Tasks` service contract.
Fix the 03/10 examples.

### P0-8. Define operator-obligation semantics per dialect — `VER`
The default is "proofs replace runtime checks", but the plan never says what
happens at runtime in `quick` (trap? wrap?) or what an *unproven* obligation
does to a build verdict. Float→int cast fit (NaN, range) is unspecified.
**Fix:** define per-dialect default numeric semantics (quick =
trap-on-violation; contracted/proved = proof obligation; wrap as opt-out) and
state that any unproven operator obligation fails `quasi check` at ship gate.
Lands in 03 §6/10 §6.

---

## P1 — Phase 0 spec deliverables

### P1-1. Freeze a minimal Layer S grammar + benchmark corpus — `RED+VER`
Layer S is one paragraph. Quantifiers + datatype induction at tier 3 are
undecidable in general; SMT auto-discharge with quantifiers is flaky; the 60%
baseline has no corpus. The spec surface is already unsettled: `length self`
(03/02) vs `self.len()` (10 §6).
**Fix:** freeze a minimal Layer S grammar + a 30-contract benchmark corpus
(incl. quantifiers/induction) as a Phase 0 exit gate; check SMT decidability;
reconcile the spec-style drift. Lands in 04 §3a/09 D6.

### P1-2. Specify the proof-object IR — `VER`
SMT solver *answers* are models, not checkable proof terms; the plan never
mentions proof-producing solvers, a re-check path, or how first-order SMT goals
embed into a later dependent kernel. "One tactic language serving both layers"
is a substantial project treated as a detail.
**Fix:** specify in 04/06: (a) a proof-producing or re-checkable solver path;
(b) the IR's calculus — at least a typed term format with axiom/lemma/reference
nodes; (c) solver config captured inside proof objects; (d) a small end-to-end
example: goal → SMT → proof object → kernel check.

### P1-3. Ownership/cancellation/defer protocol — `RED`
"Abort without unwinding" yet "defer runs on EVERY exit path" — mechanism
unspecified; cancellation-ownership rules undefined.
**Fix:** specify the cleanup protocol (e.g. unwind-to-defer-then-abort) and
cancellation-ownership rules in 10 §5/§8/§9 and 09 D4. (→ Experiments #2.)

### P1-4. Operationalize the eval harness — `WRK+AIN+RMB`
D9 recommends 8 tasks but cites "from `05` §5", which lists 6; 08 Phase 0 says
"6–10". The four metrics have no measurement protocol: who counts
turns-to-done, what "failed-verify" covers (check? test? prove?), how
form-consistency and diagnostic-comprehension are scored, what delta triggers
reject-vs-accept. The corpus never exercises dialect escalation, FFI, taint, or
intent — the very hypotheses 11 says the harness tests. Phase 2's "< 5 agent
turns per rung" has no measurement procedure.
**Fix:** write the harness protocol (task schema, scoring, thresholds, corpus
coverage matrix incl. 11's hypotheses) as a Phase 0 deliverable; sync
D9 ↔ 05 §5 ↔ 08 to one list; bind D6's quantitative trigger (< 60%
auto-discharge).

### P1-5. Diagnostic-code scheme — `WRK`
`QUASI####` codes are promised but no range-allocation scheme exists (which
family covers types vs effects vs ownership vs contracts vs budgets vs taint
vs lint?). Type errors and effect errors — the two most common classes — have
no worked example anywhere. The machine-readable diagnostic JSON schema
(code, severity, obligation ID, suggested fixes) is undefined.
**Fix:** specify code ranges + the diagnostic schema in 05 §4; add worked
examples for type and effect errors; reuse 11 §12's causal-trace anatomy for
all verdict kinds.

### P1-6. Resourcing & scope — `RMB+VER`
No team size or timeline appears anywhere; Phase 1 alone (parser→HIR→MIR,
incremental store, three checkers, LLVM+WASM backends, CLI, LSP×4 editors, std
core) is realistically 6–18 person-years. No MVP cut list; no explicit v1
minimum; Phase 4 is a research black hole (verified backend + self-hosting +
interop + cloud in one phase).
**Fix:** add a resourcing section to 08: headcount assumption, calendar
estimate per phase, explicit MVP cut list (e.g. 1 editor, WASM deferred); name
the v1 minimum (tiers 1–3, SMT-only) as the cut line; split/de-risk Phase 4.

### P1-7. Canonical stage × tier × phase matrix — `RMB`
06 §5 has three bootstrap stages; 15 §3 has four with different content per
number; tier assignments clash (08 Phase 1 "tiers 1–2 live" vs 15 §3 Stage 0
"tiers 1–3"). Stage 3's exit criteria reference an undefined "stage-1 binary".
**Fix:** one canonical matrix referenced by 06/08/15; rename binaries by
function (`qtc0` / `qtc-quasi`); add "reproducible-build infra: pinned
toolchain manifest, hermetic CI" as a Stage-2 deliverable.

### P1-8. Phase 0 dogfood fixture — `RMB`
The "< 1 s check+test on a 100k-line dogfood repo" gate has no corpus in
Phases 0–1.
**Fix:** add a synthetic benchmark monorepo fixture (generated, committed) as
a Phase 0 deliverable; restate the gate against it. Lands in 08/15.

### P1-9. Ghost invariants must survive mutation — `VER`
"Never re-checks the range" holds only if mutating calls re-establish
invariants; the interaction with `f(mut x)` exclusive-borrow mutation, derives
on enum variants, and generics is unspecified.
**Fix:** specify that every mutating path carries a ghost-invariant
re-establishment obligation; extend the rule to enum variants and generic
params. Lands in 03/10.

### P1-10. Complete the type/syntax surface — `SYN`
No rules for: `str` indexing/concatenation/escapes, whether `len` counts bytes
or chars, char literals, hex/binary/duration numerics; no recursive or mutual
recursion examples; `#[total]` measure machinery described only for loops;
generic call syntax (`std.json.decode<Vec<Row>>(text)`) never defined with
inference rules (15 warns "no turbofish spaghetti" without offering the
alternative); brace-path expansion (`std.{tasks,sim}.SimClock`) used but no
grammar.
**Fix:** add literals, recursion/measure rules, generic-call syntax +
inference rules, and brace-path grammar to 10.

### P1-11. Concurrency syntax gaps — `SYN+VER`
`Mutex<T, level>` is declared but lock/acquire syntax never appears;
`std.tasks.spawn` (10 §5) contradicts §9's "no detached tasks" unless spawn is
scoped — unstated; 03 §6's `Mutex<T, Leveled>` placeholder vs 10's numeric
level. Lock levels alone don't prove deadlock freedom (blocking-while-holding,
re-entrant acquisition, async/channel hand-off).
**Fix:** add lock syntax + spawn-scoping rule to 03/10; add obligations for
"no blocking service calls while holding a lock"; define scheduler-termination
relative to `Tasks.Deterministic`.

### P1-12. `unsafe` obligations — `RED`
"Verified like the rest" is circular; no obligation set (aliasing, invariant
maintenance).
**Fix:** enumerate unsafe obligations before Phase 3. Lands in 10 §5/04 tier 5.

---

## P2 — Ecosystem & lifecycle (before Stage 1 / Phases 2–3)

### P2-1. Publishing & deprecation lifecycle — `WRK+RED`
No `pkg publish`/registry-upload verb, no catalog-refresh verb (how does the
offline catalog itself update?), no signing/provenance, no yank/deprecate;
11 §2's contract-derived versioning assumes "published versions" — the
lifecycle it extends is missing; no post-1.0 deprecation policy.
**Fix:** add a publishing + deprecation lifecycle section to 07 §3/06 §6/10
§15; decide the registry model (same-repo-only vs external) explicitly.

### P2-2. Name every std double — `WRK`
Stdio ("capture/replay streams") and Env/Process ("fixed-env,
scripted-process doubles") have no names, artifacts, or contracts — violating
07 §5 rule 2 ("every service has at least one deterministic double"); both are
also missing from 08 Phase 1's deliverables.
**Fix:** name every double, give each a service-conformance contract (tier 3),
add them to Phase 1 (07/08). Also fix `std.r#test.TempDir` →
`std.testing.TempDir` (Rust raw-identifier leak, against 15 §6's own
guardrail).

### P2-3. Ship-gate completeness — `WRK`
`check && test && prove && lint` (05 §3, echoed in 00/12) never runs
`quasi verify`, so a tier-4 package can ship un-model-checked; debt ceilings
and `bench` are outside the gate.
**Fix:** extend the finish gate per dialect/tier, or state explicitly that
`verify`/`debt` are opt-in gates with defaults. Lands in 05/00/12.

### P2-4. Store schema lifecycle — `RED+RMB`
Shared `~/.cache/quasi` across toolchain versions; only "v1 frozen" — no
evolution/migration plan, and the decision log adds verdict kinds.
**Fix:** version the schema + migration policy from day one. Lands in 06 §2/15 §3.

### P2-5. Anti-accretion forcing function — `RMB`
Nothing stops the Rust host from gaining every Phase 3/4 feature (LSP, codegen,
pkg) with the Quasi-written compiler quietly staying a subset; 15's only
retirement mechanism is Stage 3's "bootstrap seed" status.
**Fix:** add a sunset rule per stage — from Stage 2 onward, new compiler
features land Quasi-first with Rust parity only as fallback — plus a go/no-go
gate at the end of Stage 2. Lands in 15 §3/§6.

### P2-6. Language-vs-implementation split — `RMB`
Rust-ism guardrails are process assertions, not mechanisms; the largest leak
vector — language semantics implicitly defined by Rust implementation choices
(crate layout, HIR/MIR content, cargo-like verbs) — is unguarded; the plan
itself leaks (`#[total]` Rust-style vs `@`-forms).
**Fix:** add a "language vs implementation" split doc to 15: which decisions
are normative (spec-gated) vs host-only; a stage-gate check that every host
decision maps to a spec entry.

### P2-7. Release channels & community loop — `RMB`
No alpha/beta/canary tags, no external-user feedback mechanism, no dogfooding
vehicle beyond the fixture name.
**Fix:** add a continuous track: per-phase alpha→beta tags and one non-
reference dogfood app per phase. Lands in 08.

### P2-8. Self-hosting porting order — `RMB`
15 §4 says backends/harness/LSP are "re-implementable in Quasi" but never
states which crates port first or per-crate exit criteria.
**Fix:** add a porting sequence with a "done when" per crate (15 §4).

### P2-9. FFI attribute reconciliation — `WRK`
15 §5 introduces `@ffi` (generated bindings), but 07 §2's FFI/ABI row and 10
§10's derive table list neither `@ffi` nor `@export`; `blood_core`-style
naming in 07 §2 is a source-language leftover.
**Fix:** reconcile FFI attributes across 07/10/15; remove source-language
naming leftovers.

### P2-10. Decision-registry hygiene — `WRK+AIN`
09 is stale relative to 11's own instruction: named operators, diagnostic-code
ranges, eval protocol, publishing model, service naming all lack D-entries;
D5's watch metric ("ownership-diagnostic comprehension rate") is absent from
05 §5's metric list; fleet verification (11 §6) adds store-concurrency
questions not tracked in 09.
**Fix:** add D12+ entries for each 11 hypothesis; fold D5's metric into 05 §5;
add the store-concurrency question.

### P2-11. Runtime & text semantics — `RED+SYN`
No `quasi run` sandbox/privilege model; unicode is one line (no
normalization/identifier rules).
**Fix:** add a runtime-permission section (06 §6) and text/i18n rules
(03 §2/10 §3).

### P2-12. Minor cleanup sweep — `WRK+SYN+RMB`
Guide-card count 14 (08 Phase 0) vs 15 (05 §2/12); `laws`/`axioms` are both
verbs and package names; 15 §3's Stage-0 CLI list omits `lsp`/`guide`/`show`/
`map`/`new` that 15 §4 and 08 Phase 1 require; 03 vs 10 drift in the
"first program" material (`usize` not in 10's primitive table; `length self`
vs `self.len()`; `random.pick(1000)` vs `pick(1..=1000)`; `per_page: u8` vs
`u64`).
**Fix:** one cleanup pass aligning 03/05/08/10/12/15 to the canonical forms
decided in P0.

---

## P3 — Grounding & honesty upgrades

### P3-1. Make the cognitive loop enforced — or honestly optional — `AIN`
The keyword claim ("verbs the model already uses in its own chain of thought")
has no citation in 14's evidence base; the nearest grounding (14 §4 #5) is
about *supervision practice*, not language keywords. All six blocks are
optional with no cross-block rule (order, completeness, even
verify-before-return is unchecked), so "code written in the loop *is* the loop"
is unverifiable — the keywords are decoration unless the checker enforces
something. The plan never states *when* an agent should skip scaffolds.
**Fix:** cite the actual source (ReAct / plan-and-execute literature) or label
the vocabulary an eval hypothesis; add optional lint/checker rules (e.g.
"agent-shaped fn without a `verify` block"); add decision criteria for scaffold
use. Lands in 13/10/14.

### P3-2. Trade-off-table honesty — `AIN`
13 §6 omits the costs that matter most: (a) **token spend** — verbose names +
named-only binding + redundant types increase tokens-per-edit, the agent's
actual currency (14 asserts "meaning-per-token beats brevity" but never
quantifies it); (b) **verification cost itself** — tier-5 proof *authoring*
latency (an agent answering 20+ goals) is a different clock than check latency
and is never budgeted; (c) **human learnability/onboarding** and ecosystem
adoption cost.
**Fix:** add these rows with rough cost estimates or eval metrics. Lands in
13 §6.

### P3-3. Evidence discipline in 14 — `AIN`
14 conflates design-doc opinion with empirical evidence: §2's "large context,
weak causal tracking" and much of §3 derive from Overt DESIGN.md (an opinion
artifact), and §1's human-cognition claims are uncited commonplaces. §5 mixes
studies, blog posts, and DESIGN.md without weight distinctions. Unsourced
superlatives ("off-by-one/positional-swap is the *dominant* LLM failure mode")
are never reconciled with cited sources that disagree (ilo *uses* positional
args).
**Fix:** tag each §5 source by evidence tier (study / design-doc claim /
anecdote); cite or soften superlatives; note where Quasi deliberately departs
from a cited language.

### P3-4. Ground the ungrounded pillars — `AIN`
Reversibility (13 §5: `@idempotent`/`@reversible`/`on_fail`/`@budget`),
taint/provenance (11 §3 — no security/injection finding exists in the evidence
base), and 11 §9's invented name vocabulary (`Non*`/`Port`/`Email` — opinion,
partially justified only by 14 #15) have no rows in 14 §4's findings→moves
mapping.
**Fix:** add grounding rows to 14 §4 or explicitly mark these as hypotheses in
13/11.

### P3-5. Guard against test reward hacking — `AIN`
03 §5 guards contract edits, but nothing guards *test* quality (trivial
`assert true`, blanket `_` arms, seed-tuning to pass). 11 §5's decision log
records decisions, not exploration history — failed attempts (what an agent
already tried and rejected) are lost across sessions.
**Fix:** add a test-quality metric to the eval harness; extend the decision
log with attempt/attempt-outcome entries. Lands in 05/11.

### P3-6. Cross-file & session-level consistency — `AIN`
14 §2 says AI "struggles to hold global architectural consistency", yet every
mapped move is *local* (labels, signatures); no workspace-level consistency
mechanism exists beyond per-file dialects. The human–agent handoff artifact
(05 §6 is referenced but unspecified in 13/14) and the AIware collaboration
finding (agents better at docs, worse at behavior change) inform no design
move.
**Fix:** add a cross-file/session section to 13 (or extra mapping rows in 14):
workspace-level consistency checks, session memory via the store, handoff
artifact spec.

### P3-7. Name the slot-pattern exceptions — `AIN+SYN`
13 §2 says "every top-level item is `keyword name : type ...`", but 10 §2's
supporting forms (`impl`, `layer`, `use`, string-named `test`) don't follow it.
**Fix:** extend the slot pattern to cover them or weaken the claim. Lands in
13 §2/10 §2.

---

## Convergence heatmap (top repeated findings)

| Issue | Critics | Band |
|---|---|---|
| Incremental reproof has no mechanism (D7) | RED, VER, RMB, WRK | P0-1 |
| Canonical-form collisions (intend/intent, verify, @budget, newtype, named binding) | SYN, RED, WRK, AIN | P0-3 |
| Ownership/trait grammar incomplete | SYN, RED, AIN, VER | P0-5/6 |
| CLI registry + service catalog drift | WRK, RED | P0-4 |
| Thesis overclaims ("< 1 s at every depth") | RED, VER | P0-2 |
| Totality checkability (measures, panic set, unconfined) | VER, RED | P0-7 |
| Layer S underspecified | RED, VER | P1-1 |
| Eval harness not operationalized | WRK, AIN, RMB | P1-4 |
| Resourcing/scope absent | RMB, VER | P1-6 |
| Proof-object IR hand-wavy | VER | P1-2 |
| Publishing lifecycle missing | WRK, RED | P2-1 |
| Rust accretion / language-vs-implementation split | RMB | P2-5/6 |
| Cognitive loop unenforced; grounding gaps | AIN | P3-1/4 |

## Strongest points (keep — do not change)

- **Five-tier ladder** with per-file dialects + per-function upgrade: a
  genuinely good, low-risk adoption story (RED, SYN, AIN).
- **Effects-as-services** with compile-time `provide` + mandatory
  deterministic doubles: "signature is the testability story" (SYN, WRK).
- **MIR as the stable proof substrate** with a staged trust chain; host-vs-
  program axiom separation (VER, WRK).
- **Contract hygiene**: contract-delta review, axiom register,
  contract-derived versioning — directly targets the documented "agent weakens
  the spec" failure (VER, AIN, WRK).
- **Eval-hypothesis posture**: "syntax is a hypothesis" with
  reject/warn-normalize/accept governance (all six critics).
- **Store-as-memory / decision log** as a novel response to documented
  forgetting (AIN).

## De-risking experiments (run before/at Phase 0–1)

1. **Incremental-reproof spike** (validates/kills D7 + D6). Build the
   pagination example with ~20 Layer-S contracts + Z3 auto-discharge; measure
   discharge rate (gate ≥ 60%) and wall-clock after a single contract edit
   (gate < 1 s, subgraph invalidation). If reproof blows the budget or
   discharge is thin, redesign the ladder before Phase 1. (RED, VER, RMB)
2. **Cleanup/cancellation semantics sketch.** Formalize abort-without-unwind +
   `defer`/`errdefer` + linear ownership under `race`/`timeout` cancellation
   (paper or small Rust mock); have 2–3 agents write linear-typed,
   service-using, async functions; measure checker-rejection rate. (RED, SYN)
3. **Spec-language + grammar-collision eval.** Freeze a minimal Layer S
   grammar, write 30 contracts (incl. quantifiers/induction), check SMT
   decidability; run the 6–10-task agent corpus against candidate syntax
   (`verify`/`intent`/`@budget` forms); measure form-consistency. Make this an
   explicit Phase 0 exit gate. (RED, WRK)

## See also

- → 00-overview.md — map & principles (thesis restatement lands here)
- → 03-language-design.md, → 10-pseudocode.md — where the P0 syntax fixes land
- → 04-verification-system.md, → 06-compiler-architecture.md — where the
  P0/P1 verification fixes land
- → 05-agent-workflow.md, → 07-stdlib-ecosystem.md — where the P1/P2 ecosystem
  fixes land
- → 08-roadmap.md, → 15-rust-bootstrap.md — where the P1/P2 roadmap fixes land
- → 13-ai-native-design.md, → 14-human-vs-ai-coding.md — where the P3 grounding
  fixes land
- → 09-open-questions.md — D-entries to add (P2-10)
- → 11-new-ideas.md — hypotheses needing D-entries + grounding rows (P3-4)
