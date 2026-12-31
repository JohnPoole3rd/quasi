# Quasi: Recovery & Resilience (the full error lifecycle)

Thesis: Quasi's error machinery is a **declaration + handling** story
(`fails`, `?`/`??`/`catch`, `on_fail`, `@idempotent`, `@budget`, `timeout`) —
this note assembles it into a **lifecycle**: raise → classify → recover →
degrade, every stage a declared, obligation-bearing, drift-verifiable
artifact. One merge: the error-recovery-resilience lens and the
error-handling-recovery fold (ledger §2a/§2b) share one note; the **`recover`
vocabulary folds into the `on_fail` clause** as slots (ledger L4, RECOVERY
zone — not a sibling clause).

Ledger ground: → 18-consolidation-ledger.md — L1 (envelope verdicts), L2
(coverage rides debt), L4 (zoned clause order), L5 (tier × dimension), L7
(compiler not platform); decisions **D308–D313** (recovery) + **D105–D109**
(error-handling fold), renumbered from D324–D329 / D92–D96.

## 1. Premise — gaps the lifecycle fills

| Gap | Current KB state | This note designs |
|---|---|---|
| No error taxonomy | `fails { StoreError, IoError }` is a flat type set; the nature of an error (transient? fatal?) is not in the language, so retry/fallback strategies cannot be **verified** | two-axis class tags on error variants (D105) |
| Error-outcome contracts unsyntaxed | `ensures` covers only the success path; → 04 tier 4 presupposes "the error-outcome contract" | `ensures { ok: … err: … }` slots (D107) |
| Structured-scope error semantics undefined | `parallel`/`race` never say what happens when a child fails | fail-fast default + collect option + first-success-wins (D108) |
| Recovery not a declared concern | `on_fail` is immediate compensation; `reflect`'s "retry/fallback" is prose | recovery **slots** inside `on_fail` (D106/D308) |
| No recovery drift/coverage surface | drift family ships `--contract-delta`, `--intent-drift` only | `--recovery-delta`/`--recovery-drift`, `--error-delta`/`--error-coverage` (D310/D109) |
| No completeness scale | tiers measure verification depth, not error-response completeness | **RC0–RC4** cross-cutting column (D312) |

## 2. Error taxonomy (fold: D105)

Errors stay enums (→ 10 §2). The **variant slot** — today `Name [{ fields }]`
— gains an optional two-axis class list, preserving the slot-pattern
invariant `attributes → keyword → name → structure`:

```quasi
pub enum FetchError {
    // variant      [temporal]   [origin]   { fields }
    Timeout { after: u64 }      transient  infra     // may succeed on retry
    Unavailable                 transient  infra
    NotFound { key: str }       permanent  domain    // business fact; retry won't help
    Quota { limit: u64 }        permanent  infra
    Poisoned { at: u64 }        fatal      domain    // severe; escalate/quarantine, not panic
}
```

Fixed closed vocabulary (low choice entropy, one canonical form):

| Axis | Values | Drives |
|---|---|---|
| **Temporal** (exactly one) | `transient` · `permanent` · `fatal` | **recovery**: retryable / needs a different input or path / severe-but-recoverable |
| **Origin** (exactly one) | `domain` · `infra` · `boundary` | **diagnostics & coverage**: which repair to suggest; `boundary` = the error *is* a `requires`/`ensures` breach |

`fatal` ≠ panic: panic remains the *bug* path (abort-after-defer, → 10 §6);
`fatal` is a severe **business** failure that stays in `fails` and must be
escalated/quarantined, not trapped. Gradual by dialect (→ 03 §9): `quick` —
tags optional, untagged counts as a coverage gap; `contracted` — lint expects
tags; `proved` — tags required and participate in obligations. Error variants
may carry ghost fields for proof-time context (→ 10 §3) and may be
refinements/newtypes — fields checked by the same predicate machinery.

## 3. Language surface — the lifecycle in clause order

### 3a. Error-path contract slots (fold: D107)

`ensures` gains optional labeled slots, mirroring the `intend` slot style;
**unlabeled = success slot**, so every existing example migrates with zero
change:

```quasi
pub fn load_user(id: u64) -> User
    ensures {
        ok:  result.id == id                          // success path (today's ensures)
        err: match e {                                 // failure path — `e` is the raised error
             .NotFound { key } => key.len() > 0,        // arms must cover the fails set
             .Poisoned { at }  => at < 1_000_000,      // (catch exhaustiveness discipline, → 10 §8)
             _                => true
        }
    }
```

This formalizes the error-outcome triad → 04 tier 4 already presupposes:
refinements must preserve `ok:`/`err:` slots, not just the success contract.
Failure-path *state* propositions ("state unchanged on failure") ride ghost
fields at tier 5.

### 3b. Propagation semantics (fold: D108)

- **Propagation closure:** every `?` propagates `e` into the enclosing
  `fails` set; `e` ∉ enclosing set ⇒ diagnostic unless enriched. This is the
  **propagation-closure obligation** — effect-checking extended from services
  to errors, riding the existing effect-check verdict (no new pass).
- **Enrichment is a modifier on form 1, not a fourth intent** (the trio
  `?`/`??`/`catch` is preserved; eval hypothesis per → 05 §5):
  `let user = load_user(id)? as .FetchFailed { op: "load_user", cause: e }`.
- **Structured-scope failure semantics**, uniform sync/async (composes with
  → 42-concurrency-task-model.md and the cleanup protocol → 03 §4):

| Scope | Failure semantics |
|---|---|
| `race { a, b }` | **first success wins**; a failed candidate is recorded but cannot win; siblings keep running; if all fail, the race's `fails` = union, propagating per-variant |
| `parallel { … }` | default **fail-fast**: first failure cancels siblings via errdefer/cancellation and propagates |
| `parallel(fail: collect) { … }` | aggregation: all children run to completion; result `Vec<Result<T, E>>`, `E` = union of children's fails |
| `timeout(d) { … }` | expiry raises `.Timeout` into the `fails` set (already → 10 §9); timed-out task runs errdefer; `.Timeout` is just a variant — std tags it `transient infra` |

Aggregation correctness is verifiable: the scope's declared `fails` must
cover the union of children's fails; the invalidation graph re-proves only
the edited scope's propagation obligations.

### 3c. Recovery slots — folded into `on_fail` (D106 + D308; ledger L4 RECOVERY zone)

The `recover` vocabulary is **not a sibling clause**: it folds into `on_fail`
as slots (L4 reconciles the 12+ claimants; `fails–on_fail` is the RECOVERY
zone). `on_fail` keeps its compensation role and carries the ongoing
declared recovery policy:

```quasi
pub fn fetch_page(url: str) -> Page
    needs   { std.sys.Net, Store }
    fails   { FetchError, std.sys.IoError }
    on_fail {
        // --- compensation (landed role) ---
        compensate { std.log.Log.warn("fetch degraded")? }
        // --- recovery policy slots (folded `recover` vocabulary) ---
        retry     { max: 3, backoff: exponential(base: 50ms, cap: 2s), jitter: 0.1,
                    on: [.Transient, .Timeout] }
        circuit   { threshold: 5, window: 30s,
                    half_open: { probe: 1, success_to_close: 3 } }
        fallback  { FetchError.NotFound  => Page.empty(),
                    std.sys.IoError      => fetch_cached,
                    _                    => escalate }   // ordered degradation chain
        degrade   { ensures { result.mode != .Full || result.events > 0 } }
        // temporal-class mapping is derivable: transient→retry, permanent→fallback,
        // fatal→escalate/quarantine (D106 fixed vocabulary, keyed on the taxonomy)
    }
{
    let body = std.sys.Net.get(url)?
    std.json.decode<Page>(body)
}
```

Fixed recovery vocabulary — one strategy per recovery intent (mirrors the
`?`/`??`/`catch` "no fourth" policy), keyed on the temporal axis:

| Slot | Semantics | Composes with |
|---|---|---|
| `retry { max, backoff, jitter, on }` | bounded re-execution; cap is the retry **count** cap | `@idempotent` convergence (→ 10 §12), `schedule` pkg mechanics (→ 07 §2), `@budget(time/wall_clock)` for retry **time** |
| `circuit { threshold, window, half_open }` | service-edge breaker: opens on failure rate, half-open probing declared | effects vocabulary (`needs`/service contracts, → 03 §3) |
| `fallback { variant => alt }` | ordered degradation chain; alt type-checked against the success type | `fails` sets, `choose` exhaustiveness discipline (→ 10 §12) |
| `degrade { ensures … }` | reduced-functionality contract still holds; degraded path total | totality (→ 04 tier 2), `timeout(d)` (→ 10 §9) |

**Dual placement** (consistent with compensation): function-level `on_fail` +
per-`act`-block override (`act [label] { … } [on_fail { … }]`, → 10 §11).

**Declared-vs-ad-hoc rule** (at `contracted`+ dialect): a fn with a non-empty
`fails` set must have (1) recovery slots in `on_fail`, or (2) an explicit
handler for every `fails` variant, or (3) a **recorded** no-recovery decision
(decision-log entry, → 11 §5 — not a bare comment). An undeclared failure
path with no recovery record is **recovery-debt** (§4).

## 4. Obligation families (→ 04 §3b step 2; structural-hash identity)

Ledger §5 registers four families for this area; the finer lens-level
concerns enter as **sub-obligations** under structural-hash identity
(`ob-<family>-…`; dependency set = statement + MIR subgraph + cited policy +
solver/toolchain version + config):

| Family (ledger §5) | What it proves | Sub-obligations (hash-keyed) |
|---|---|---|
| `recovery-totality` | every `fails` variant (every temporal class present) has a declared recovery path — retry/fallback/escalate — or a recorded no-recovery decision | retry-convergence (target `@idempotent`/`@reversible`+compensation before retry; bounded `max` ⇒ termination measure), escalation-closure (escalated errors ∈ caller's `fails`), error-class-coverage |
| `degrade-bounded` | degraded mode satisfies the reduced contract and is bounded — degradation is total (terminates, never panics) and fits the enclosing budget | degradation-totality, fallback-fit (alt type = success type; effects ⊆ `needs`; fails ⊆ declared), budget-fit (worst-case retry cost: max × per-attempt + backoff wall-clock ⊆ `@budget(time/wall_clock)`) |
| `error-taxonomy` | every variant of every `fails` type carries a temporal + origin tag; vocabulary is closed | exhaustiveness discipline |
| `error-path-contract` | the `err:` slot is exhaustive across the declared `fails` set | catch-exhaustiveness rule |

Mostly auto-dischargeable — the phase-0 incremental-reproof spike
(`spikes/reproof/`, `spikes/reproof/run.sh`) measures the exact gates these
families ride: **≥ 60% Z3 auto-discharge AND < 1 s re-prove** after a single
contract edit; measured **97.0% auto-discharge, 56 ms re-prove** (31 of 33
verdicts cache hits — only the edited contract's obligations go back to Z3;
`spikes/reproof/README.md`). Obligation identity is the spike's FNV-1a
structural hash (statement + dependency set + solver config), so a `on_fail`
edit re-proves only that fn's recovery sub-obligations (→ 06 §3); a gate miss
fires the logged D7 fallback (→ 09 D7) — never silence.
Circuit-conformance rides `recovery-totality` at service edges. Gradual:
`quick` — defaults (escalate); `contracted` — slots expected; `proved` — all
proved. **Stdlib (→ 07):** the `schedule` package implements recovery
policies (slots declare intent); new double **`std.testing.Faulty`** —
fault-injection wrapper (`Faulty.wrap(std.sys.Fs, policy)` fails the k-th
call with a declared class, seeded via `std.rand.Tape`) — must satisfy the
wrapped service's requires/ensures/**fails** (extends → 07 §1).
**Dogfood corpus:** recovery declarations are validated against the synthetic
monorepo `fixtures/monorepo/` (~100k lines), regenerated deterministically by
`fixtures/generate.sh` — idempotent, byte-identical on re-run (fixed
vocabulary tables + integer arithmetic only; no clock, no RNG, no
filesystem-order dependence). The generator's fixed error vocabulary
(Malformed/NotFound/Conflict/Unavailable/Invalid/Timeout/Denied/Corrupt) and
service bindings give the §2 taxonomy and §3c recovery slots a standing
scale corpus; regenerate with `./fixtures/generate.sh` after any vocabulary
knob change (ad-hoc `MONOREPO_OUT` runs are scratch, gitignored).

## 5. Drift & coverage (ledger L2, §4a)

**Flags for change detection** (register in 06 §6 SSOT):

| Flag | Surface |
|---|---|
| `--recovery-delta` | *what changed*: added/removed/modified recovery slots (retry policies, circuit breakers, fallback chains, degrade contracts). Weakening = review event, decision-log entry (→ 03 §5, → 11 §5) |
| `--recovery-drift` | *what diverged*: `fails` grew but fallback chain didn't; retry cap silently raised; circuit threshold drifted; `degrade` contract weakened without a decision entry |
| `--error-delta` | taxonomy/propagation review events: untagged variants, `fails`-set narrowing, `??`-swallow introduction, recovery removal |
| `--error-coverage` | score + named gaps with prices — thin projection over the debt-gap data |

**Coverage rides the debt machinery** (L2): recovery/error coverage is a
debt dimension — "which failure modes lack recovery declarations" is exactly
→ 11 §8's "named gaps with prices"; `quasi check --next` proposes the
cheapest close ("fetch_page has a `fails` set with no recovery slots — add
`on_fail { retry … }`, ~1 obligation, auto-dischargeable"). Registered
coverage flags are aliases over the same data — never a third verdict
surface. **Cross-links:** the contract-derived versioning table (→ 11 §2)
gains a `fails` row — **widening a public `fails` set = MAJOR**, narrowing =
MINOR; `quasi hot --check` (→ 17) — the phase-0 flow composes incremental
re-verification (the spike's measured edit flow), contract-delta detection,
and selective testing into a `swap-ready` verdict — gains **error-delta as a
fourth pre-swap component**: a fails-set widening under a swap breaks live
callers. Recovery also rides the swap's lifecycle: rollback = `on_fail`
compensation + inverse migration (→ 17 §4), and the edit-and-see loop
(`quasi run --watch`, → 17 §8) swaps recovery-slot edits into a running
program without restart — swap events logged, verdicts store-recorded.

## 6. Machine-readable verdicts (ledger L1, §6b)

Drift surface: the two generic envelope kinds (L1) — `delta_verdict` /
`drift_verdict` with `area: "recovery"` or `"error"`, payload
`{ area, artifact, entries }`; entry fields keep per-concern granularity
(retry/circuit/fallback/degrade/taxonomy/propagation). JSON snake_case /
prose kebab-case (L6). Storage per structural hash (→ 06 §2, schema-
versioned); invocation via the flags above (→ 06 §6).

| Store verdict kind (ledger §6b) | Records |
|---|---|
| `recovery_verdict` | recovery-slot discharge facts per artifact (retry/circuit/fallback/degrade) |
| `degrade_verdict` | degraded-mode contract facts (reduced functionality held, bounded) |
| `error_verdict` | taxonomy + propagation facts (variant tags, closure violations, coverage score) |

```json
{ "kind": "drift_verdict", "area": "recovery",
  "artifact": "pub fn fetch_page — on_fail.retry",
  "entries": [
    { "kind": "class-coverage-gap", "expected": "bounded retry, backoff declared, jitter in range",
      "actual": "max: 8 declared, no backoff shape; Timeout not in fails set",
      "obligations": ["ob-recovery-totality-77b2…"],
      "fixes": ["add .Timeout to fails or to retry.on", "record no-fallback decision"] } ] }
```

Every entry rides the causal-trace anatomy (→ 11 §12). Test verdicts
(`test_verdict`, → 05 §4.2) may carry an optional `error_flow` field —
raise site → propagation chain → handler/recovery site — replayable under
`Tasks.Deterministic` + `--replay`.

## 7. Completeness ladder — RC0–RC4 (ledger L5, §7)

Recovery completeness is a **cross-cutting column** — orthogonal to
verification depth (a `quick` fn can have full recovery declaration, a
`proved` fn none) — reported on `quasi check --grades` + `quasi debt`:
`tier1: 62%  tier3: 31%  tier5: 7%  |  rc: RC1 35%, RC2 40%, …`. Folding
into the error-*type* axis would conflate taxonomy with response; folding
into the safety dimension (SF rungs, ledger §7; safety-robustness is a
fold lens) would conflate robustness properties with recovery *pattern*
declaration. Prefix `RC` collision-audited against R0–R2
runtime tiers (→ 06 §8), tiers 1–5, SE/PL/CH/RES (ledger §7).

| Rung | Name | What holds | Maps to tier |
|---|---|---|---|
| **RC0** | undeclared | failure path in `fails` but no recovery artifact — only ad-hoc `?`/`??`/`catch` (legal floor; recovery-debt) | any |
| **RC1** | handled | every `fails` variant has an explicit handler, but no declared policy | 1+ |
| **RC2** | policy-declared | `on_fail` carries recovery slots (retry/circuit/fallback/degrade); recovery obligations discharged | 2+ |
| **RC3** | policy-tested | recovery verified by property tests / model checking under fault injection (`std.testing.Faulty`) | 4+ |
| **RC4** | policy-proved | degradation guarantee proved: reduced functionality satisfies the contract; degraded-path totality proved; axioms registered | 5 |

## 8. Diagnostic bands (ledger §3b)

**Primary: `QUASI4011`–`QUASI4019`** — recovery/retry/timeout/circuit-
breaker diagnostics inside the 40xx budgets family, clear of resource
402x–404x, streaming 4050–4059, query fallback 406x–409x, and the
illustrative 4010 `@budget` nesting example. Ledger §3b records **no dormant
fallback** for this band (a contested range re-runs the §3 collision audit).
Codes assigned once, never reused; guide card per code.

| Code | Fires when | Artifact |
|---|---|---|
| `QUASI4011` | `fails` declared but no recovery slots and no recorded no-recovery decision (recovery-debt) | declared-vs-ad-hoc rule |
| `QUASI4012` | retry cap unbounded or retry envelope exceeds `@budget(time/wall_clock)` | retry + budget |
| `QUASI4013` | backoff undeclared/malformed, or jitter outside declared range | retry |
| `QUASI4014` | retryable action not `@idempotent` (convergence unproven) | retry + `@idempotent` |
| `QUASI4015` | circuit threshold undeclared | circuit |
| `QUASI4016` | circuit opens but half-open probing undeclared | circuit |
| `QUASI4017` | fallback-coverage gap: a `fails` variant has no fallback and no explicit decision | fallback + `fails` |
| `QUASI4018` | degradation guarantee missing — no `degrade` slot | degrade |
| `QUASI4019` | `.Timeout` in `fails` but no timeout/recovery budget declared | timeout + budget |

The **error-handling fold** (taxonomy, propagation, `ok`/`err` slots) holds
no dedicated band in ledger §3b — its diagnostics ride the existing families:
`QUASI20xx` (obligations/contracts — error-path-contract, taxonomy
obligations) and `QUASI22xx` (effects/services — propagation-closure).
The fold lens's original 27xx/28xx/29xx claims are superseded: 27xx/29xx
belong to structural evolution (→ 33-structural-evolution.md, ledger §3b).

## 9. Decisions (ledger §2 — D308–D313 + fold D105–D109)

| # | Decision |
|---|---|
| **D105** | Error taxonomy: two-axis fixed vocabulary (temporal: transient/permanent/fatal; origin: domain/infra/boundary) as variant-level class tags; fatal ≠ panic; gradual by dialect. |
| **D106** | Recovery vocabulary (retry/fallback/escalate keyed on temporal class) **folds into `on_fail` as slots** (ledger L4 RECOVERY zone); dual placement (fn + `act` block); circuit/degrade slots extend the fixed set. |
| **D107** | Error-path contract slots: `ensures { ok: … err: … }` (unlabeled = ok, zero-migration); `err` exhaustive across `fails`; formalizes the 04 tier-4 error-outcome triad. |
| **D108** | Propagation semantics: propagation-closure for `?`; `? as .Variant { cause: e }` enrichment (modifier on form 1, not a fourth form — eval hypothesis); structured-scope failure semantics (race = first-success-wins; parallel fail-fast default + `parallel(fail: collect)`; timeout → `.Timeout`); uniform sync/async. |
| **D109** | Error coverage & drift surface: `error_verdict` store kind; `--error-delta` / `--error-coverage` flags (06 §6); fails-set delta feeds contract-derived versioning (widening = MAJOR); error-delta joins the `quasi hot --check` gate (→ 17). |
| **D308** | Recovery layer as unifying named layer inside `on_fail`: fixed slots retry/circuit/fallback/degrade (+ compensation); declared-vs-ad-hoc rule with recorded no-recovery decisions. |
| **D309** | Recovery obligation families `recovery-totality` / `degrade-bounded` enter 04 §3b step 2 with structural-hash identity; sub-obligations (retry-convergence, circuit-conformance, fallback-fit, escalation-closure, budget-fit) hash-keyed beneath. |
| **D310** | Drift/coverage CLI: `--recovery-delta` / `--recovery-drift` on `quasi check` (06 §6); coverage rides `--grades`/`debt` (L2); recovery weakening is a review event. |
| **D311** | Verdict kinds: generic envelope (L1) for the drift surface; store kinds `recovery_verdict` / `degrade_verdict` / `error_verdict` (ledger §6b); band claim 4011–4019. |
| **D312** | Ladder: RC0–RC4 cross-cutting column (collision-audited; L5), reported via `--grades`/`debt`/`--next`. |
| **D313** | Retry-budget interaction: retry **count** cap in the recovery slots; retry **time** budget rides existing `@budget(time/wall_clock)` — no new `@budget` key (landed key set preserved, D18). |

## 10. Language-vs-harness boundary (ledger L7)

| Quasi (compiler) declares & checks | Harness decides & orchestrates |
|---|---|
| taxonomy as syntax; checked vocabulary; tag coverage | whether the taxonomy fits the product domain |
| recovery slots + obligation families; strategy well-formedness | *which* of several valid strategies to choose; runtime policy beyond the declared envelope |
| `escalate` propagation closure (compile-time) | when/how a human is paged after escalation; autonomy levels |
| declared policy envelope (max, backoff) verified against budgets | scheduling actual retries across runs/deploys |
| coverage verdicts + scores + named gaps | setting coverage ceilings (mirrors `debt --budget`) |
| drift review events + decision-log entries | approving/rejecting error-handling deltas |
| `std.testing.Faulty` double + conformance contract | deciding which faults to inject per eval task |

Rule of thumb: "is this error lifecycle well-classified, recoverable,
degradable, and drift-verifiable?" → **Quasi**. "what should the system do
after escalation?" → **harness**.

Composes with: → 35-resource-lifecycle.md (retry loops must release per
`resource-release`; `.Timeout` interacts with quota TTLs),
→ 42-concurrency-task-model.md (scope failure semantics, cancellation),
→ 27-event-streaming.md (`delivery-semantics` vs at-least-once retry),
→ 39-edge-constrained.md (`degradation-totality` under constrained envs),
→ 17-hot-reload.md (error-delta as pre-swap gate component).

## See also

- → 18-consolidation-ledger.md (L1–L7; §2a D105–D109, §2b D308–D313; §3b bands; §4a flags; §5 obligations; §6b verdicts; §7 rungs)
- → 03-language-design.md §3/§5/§9 (effects, contracts, dialects)
- → 04-verification-system.md §3b + tier 4 (obligation pipeline; error-outcome triad)
- → 05-agent-workflow.md §4/§5 (diagnostics; eval hypotheses)
- → 06-compiler-architecture.md §2/§3/§6 (store, invalidation, CLI registry)
- → 07-stdlib-ecosystem.md §1–§2 (doubles, `schedule` pkg) · → 10-pseudocode.md §8/§11/§12 · → 11-new-ideas.md §2/§5/§12
- → 17-hot-reload.md §4–§5/§8 (rollback = `on_fail` + inverse migration; `quasi hot --check` swap-ready gate; edit-and-see loop)
- → `spikes/reproof/README.md` — phase-0 reproof gates (§4: ≥ 60% auto-discharge, < 1 s re-prove; measured 97.0% / 56 ms) · → `fixtures/generate.sh` — idempotent regeneration of the dogfood monorepo §4 rides
