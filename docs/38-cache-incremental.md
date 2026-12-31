# Quasi: Caching & Incremental Computation

Thesis: caching is a **declared, verifiable concern**. Today it appears only
as the compiler's own verdict cache (→ 06 §2), the `cache` stdlib *package*
("LRU/TTL/single-flight", → 07 §2), and a model-checking example (→ 10 §13)
— there is no language construct by which an agent declares "this fn is a
memoization/incremental unit, with this key, this invalidation policy, this
freshness bound." This note adds that declaration layer: a `cache` clause
(CONCERN zone, ledger L4), four obligation families entering 04 §3b as
**step 2b**, a `cache_verdict` store kind generalizing VER-7 to cache hits,
and a CH0–CH4 completeness column. No new item kind — an optional signature
clause is the lowest-choice-entropy move.

Ledger ground: → 18-consolidation-ledger.md — L1 (envelope verdicts), L2
(coverage rides debt), L4 (zoned clause order), L5 (tier × dimension), L6
(naming), L7 (compiler not platform); decisions **D320–D325** (§2b,
renumbered from D340–D345).

## 1. Premise — gaps the layer fills

| Gap | This note designs |
|---|---|
| No declarative cache surface — nothing says a fn is memoized vs recomputed-every-call | `cache { key / fresh / invalidate / cold-start }` clause; declared-cache vs ad-hoc-recomputation distinction (§2) |
| No staleness-contract vocabulary — temporal (→ 11 fold: TEM types) covers time-dependent contracts, `@budget` covers cost, neither connects a **freshness bound** to a cached value | `fresh` slot: "how stale may a hit be?" as a declared, proved bound (§2, §3) |
| No cold-start concept for computation — the thesis amortizes *proof* cold-start, not *computation* cold-start | `cold-start` slot scoping existing `@budget` keys to the miss path (§2) |
| Cache-hit/miss events are not verdict kinds — VER-7 (skips as store-recorded auditable obligations, → 04 cross-cutting 5) never generalized to cache hits | `cache_verdict` store kind: hit/miss/stale/invalidated (§5) |
| No cache drift surface | `--cache-delta` / `--cache-drift` (§4) |

## 2. Language surface — the `cache` clause

### 2a. Clause position (ledger L4, CONCERN zone)

`cache` sits in the CONCERN zone — between `ensures` and `needs` — as a
*result-reuse policy*: it modifies how the `ensures` is served **across
calls**, not what is promised. Optional like every CONCERN clause; existing
code is unaffected (additive). Full zone order:

```
intend → requires → ensures → schedule → cache → task → needs → fails → on_fail
```

### 2b. Fixed slots (low choice entropy; four slots, fixed order)

```quasi
// src/page/cache.quasi
#[total]
pub fn load_page_cached(i: u64) -> Vec<Row>
    intend { goal: "serve page $i without re-reading the source each call" }
    requires { i >= 1 }
    ensures  { result.len() <= 25 }
    cache {
        key        { i }                                        // entry keyed by structural hash of i
        fresh      { max_age: 5min }                            // staleness contract (Duration grammar, → 10 §3)
        invalidate { on: std.sys.Fs.changed("page-$i.txt") }    // declared trigger (effects vocabulary)
        cold-start { wall_clock: 250ms }                        // first-call (miss) bound
    }
    needs   { std.sys.Fs }
    fails   { std.sys.IoError, Malformed }
{
    let text = std.sys.Fs.read_text("page-$i.txt")?
    std.json.decode<Vec<Row>>(text)?
}
```

Slot semantics — each extends an existing seam, none invents a subsystem:

| Slot | Declares | Composes with |
|---|---|---|
| `key { … }` | the dependency set whose structural hashes identify a cache entry; default when omitted: all value parameters + ghost-visible state, inferred ("explicit at decision points, inferred for mechanics", → 10 §0) | invalidation graph (→ 06 §3): entry identity = structural hash of (key dep set + fn MIR subgraph + policy + toolchain/schema version) — parallel to P0-1 obligation identity |
| `fresh { … }` | the **staleness contract** — declared freshness bound; a cached value must never exceed it | temporal types (`Duration` literals `5min`, `1h30min`, → 10 §3); `@budget(wall_clock)` |
| `invalidate { … }` | declared triggers, expressed in the **effects vocabulary** (`needs` services): `on: <Service>.changed(…)` — extends effects to *eviction* | → 06 §3: structural-change triggers are automatic (hash change evicts); event triggers declared here |
| `cold-start { … }` | first-invocation (miss) bound — **scopes existing `@budget` keys to the cold path**, no new keys (D18 key set preserved: time/memory/allocs/io/tasks/wall_clock/cost) | → 11 §4 `@budget` grammar |

### 2c. `@derive(Memo)` sugar (compiler drafts, author approves — → 11 §10)

`@derive(Memo)` synthesizes a default `cache` clause: `key` = all value
params, `fresh` = unbounded (lint-warns), `invalidate` = structural,
`cold-start` = the fn's `@budget`. Mirrors `@newtype` synthesizing contracts
(→ 11 §9). The hand-written clause is canonical; the derive is the
low-ceremony on-ramp. Eval hypothesis per → 05 §5.

### 2d. Declared-cache vs ad-hoc-recomputation (the unifying distinction)

- **Declared cache** — fn carries a `cache { }` clause → checker emits the
  cache obligation family (§3), records `cache_verdict` store events (§5),
  counts toward the CH ladder (§6).
- **Ad-hoc recomputation** — no `cache` clause → no cache record; each call
  is a fresh computation. The debt machinery may flag an expensive
  computation (has `@budget`, or is a service call) as a "memoization-worthy
  computation without cache declaration" (CH0 gap); `quasi check --next`
  suggests promoting it.

## 3. Obligation families (→ 04 §3b **step 2b**; structural-hash identity)

Four named families enter the pipeline as a new step **2b — cache
obligations** (ledger §5 registry), alongside step 2's contract/operator/law
obligations, each carrying structural-hash identity in the → 06 §3
invalidation graph (`ob-cache-…` IDs; dependency set = cache-clause
statement + key dep set + policy + fn MIR subgraph hash + solver/toolchain
version + config):

| Family (ledger §5) | Guarantee | Composes with |
|---|---|---|
| `cache-correctness` | `cached(key) ≡ f(key)` — a served hit equals a fresh computation for the same key | refinement workflow (→ 04 tier 4: "differential guarantee is a proof, not a fuzz"); equivalence over MIR |
| `invalidation-completeness` | every dependency change triggers invalidation — the declared `key`/dep set covers *every* input the body reads (no hidden inputs) | → 06 §3; effects (`needs`) — "every service call declared in needs," applied to caching |
| `staleness-boundedness` | a cached value never exceeds its declared `fresh` bound — hit path serves age ≤ bound, else recomputes | temporal types; `@budget(wall_clock)` |
| `cold-start-totality` | first invocation (miss) is bounded + total — satisfies the fn's totality attributes (`#[total]`, `#[never_panics]`) and the `cold-start` budget | → 04 tier 2; 40xx budget family |

**Invalidation-graph grounding (→ 06 §3)** — narrow edits re-prove narrow
subgraphs, preserving the < 1 s loop thesis:

- Editing `fresh { max_age: 5min }` → `10min` invalidates **only** that
  cache's staleness-boundedness obligation (staleness hash changed) — not
  cache-correctness (body hash unchanged), not unrelated caches.
- Editing the fn **body** invalidates cache-correctness +
  invalidation-completeness (body hash feeds key coverage) — not the
  freshness policy.
- Editing a `requires` invalidates the callee's precondition obligations
  *and* any cache-correctness obligation citing the changed predicate
  (caller-citation rule, → 04 §3b step 5).

**Measured grounding (phase-0 reproof spike, `spikes/reproof/`)** — the
spike ran this exact identity machinery on a ~20-contract Layer-S subset:
after a single contract edit, **56 ms** re-prove with 31 of 33 verdicts
cached, at **97.0%** auto-discharge (32/33 obligations, ≥ 60% gate;
`spikes/reproof/README.md`, gates → 08). The cache families'
structural-hash identity therefore rides a *measured* incremental
mechanism, not an assumed one — and the "auto-dischargeable" CH0 → CH1
climb (§6) rests on a measured 97.0% discharge rate.

**Async track composition (→ 04 §3b step 6):** a heavy CH4 cache-correctness
proof (tier 4/5) dispatches to the **async proof track** — declaring a cache
with a deep correctness proof never blocks the interactive loop. Fleet-
shaped (→ 11 §6): cache-correctness proofs are leased by hash like any
obligation.

## 4. Drift & coverage (ledger L2, §4a)

**Flags for change detection** (register in 06 §6 SSOT):

- `--cache-delta` — *what changed* in cache declarations: added/removed
  `cache` clauses, key-set changes, policy changes, freshness-bound changes.
  Parallels `--contract-delta` (→ 03 §5). **Hygiene rule** (composes with
  contract hygiene): *widening* a freshness bound (allowing staler values)
  is a **weakening → review event**, flagged + decision-log entry (→ 11 §5);
  *tightening* is always safe to apply directly.
- `--cache-drift` — *what diverged*: declarations vs actual behavior/store
  records. Parallels `--intent-drift`. Examples: a declared `fresh` bound
  the invalidation policy can't enforce; a key set that no longer covers the
  body's dependencies after an edit; a served hit violating the staleness
  contract; a declared-but-never-hit (dead) cache; ad-hoc recomputation of
  something memoization-worthy.

**Coverage rides the debt machinery** (L2 — events get flags, metrics ride
debt); caching owns no dedicated coverage flag in the ledger §4a registry.
Cache coverage is precisely → 11 §8's "unverified surface tracked as a
metric… every gap gets a name and a price":

```
quasi debt
  cache-gap: pub fn load_page — no cache declaration (recomputes per call)
         cheapest close: add `cache { key { i } fresh { max_age: … } }` (1 obligation, auto-dischargeable)
  cache-gap: pub fn load_page_cached — no fresh bound (unbounded staleness)
         cheapest close: add `fresh { max_age: … }`
```

`quasi check --grades` gains the CH column (§6); `quasi check --next`
proposes the cheapest rung with an estimated obligation count. A dedicated
`--cache-coverage` flag stays reserved as an eval hypothesis only if debt
output becomes crowded.

## 5. Machine-readable verdicts (ledger L1, §6b)

Drift surface: the two generic envelope kinds (L1) — `quasi check
--cache-delta --json` emits `delta_verdict`, `--cache-drift --json` emits
`drift_verdict`, both with `area: "cache"` and the `{ area, artifact,
entries }` payload skeleton; entries are cache-specific. Why envelope for
caching specifically: caching is **cross-cutting** (every fn can be a cache
unit) and owns no CLI verb or grade axis — it rides `check` + the store.
Payload is designed so a triplet consolidation is a **mechanical re-wrap**
(only the kind wrapper differs). JSON snake_case / prose kebab-case (L6).

```json
// quasi check --cache-delta --json  (what changed)
{ "kind": "delta_verdict", "area": "cache",
  "entries": [
    { "artifact": "pub fn load_page_cached", "change": "freshness_bound_widened",
      "from": "1min", "to": "5min", "review_event": true } ] }

// quasi check --cache-drift --json  (what diverged)
{ "kind": "drift_verdict", "area": "cache",
  "entries": [
    { "artifact": "pub fn load_page_cached", "drift": "staleness_violation",
      "detail": "served age 7min > declared 5min", "code": "QUASI9121",
      "fixes": ["tighten invalidation trigger", "widen fresh bound (review event)"] } ] }
```

**Dedicated store verdict kind — `cache_verdict`** (ledger §6b; additive
schema change → minor bump, no migration, → 06 §2). This **generalizes
VER-7** (skips as store-recorded, auditable obligations) to cache hits, so a
wrong/stale serve is reviewable like a wrong proof:

```json
{ "kind": "cache_verdict", "item": "pub fn load_page_cached",
  "event": "hit",                                  // hit | miss | stale | invalidated
  "key_hash": "k-9f2c…",                           // structural hash of key deps
  "served_hash": "v-31a7…",                        // hash of served value
  "age": "42s",                                    // measured age at serve time
  "fresh_bound": "5min",                           // declared bound served against
  "invalidation_trigger": null,                    // or the trigger that evicted
  "schema_version": 2 }
```

Queryable with `--json` / `--db`; branch-aware (`--store-branch`); prunable
(`cache prune`). Under fleet verification (→ 11 §6), hit records and
correctness proofs are leased by hash. Coverage never becomes a verdict kind
(L2); entries ride the causal-trace anatomy (→ 11 §12).

## 6. Completeness ladder — CH0–CH4 (ledger L5, §7)

Caching is a **cross-cutting column**, not a new ladder axis — it folds into
the store/invalidation + `@budget` machinery, with a rung set to *measure
and report* cache-completeness on `quasi check --grades` + `quasi debt`:
`tier1: 62%  tier3: 31%  tier5: 7%  |  cache: CH2 78%, CH0 22%`. Prefix
`CH` collision-audited against R0–R2 runtime tiers (→ 06 §8), SE/PL/RC/RES/
CE/TI/SC (ledger §7). Rungs (ledger §7 registry):

| Rung | Name | What holds |
|---|---|---|
| **CH0** | recompute | no cache declaration — ad-hoc recomputation, no cache record. Legal; tracked as a coverage gap |
| **CH1** | declared | `cache { }` clause present, key declared; cache-correctness obligation emitted; store records cache events |
| **CH2** | invalidation-complete | declared key/dep set proven to cover every body read (`invalidation-completeness` discharged); drift-checkable |
| **CH3** | staleness-bounded | freshness contract declared and bounded (`staleness-boundedness` discharged); temporal composition |
| **CH4** | cache-proved | `cache-correctness` *proved* (cached ≡ fresh for every input the contract admits — tier 4/5 evidence: model check + proof); `cold-start-totality` proved |

Reported as a column on existing surfaces, not a new verb;
`quasi check --next` proposes the cheapest climb (CH0 → CH1: "adding
`cache { key { i } fresh { … } }` costs 1 obligation, auto-dischargeable").

## 7. Diagnostic bands (ledger §3b)

**Primary: `91xx`** — computation-&-caching family (05 §4.1 reserves
QUASI8/9### for experimental; plugin's 90xx fallback is adjacent but
distinct). **Fallback `402x`–`404x` was re-anchored out** (ledger §3b
collision resolution: 40xx is crowded — resource holds 402x–404x); cache's
91xx primary stands, no active dormant fallback — a contested range re-runs
the §3 collision audit. Codes assigned once, never reused; guide card per
code. Sub-bands (ledger §3b: 910x–913x):

| Sub-band | Topic | Example codes |
|---|---|---|
| **910x** | cache declaration & key | 9101 missing cache key; 9102 key/dependency ambiguity; 9103 non-canonical cache clause |
| **911x** | correctness & invalidation | 9111 equivalence violation (cached ≠ fresh); 9112 invalidation-incomplete (key misses a dependency); 9113 hidden-input read (body reads a service not in key/needs) |
| **912x** | staleness & cold-start | 9121 freshness bound exceeded; 9122 unbounded staleness (no `fresh` declared); 9123 cold-start budget exceeded; 9124 cold path not total |
| **913x** | drift & coverage | 9131 declaration drift (policy changed without re-verification); 9132 dead cache (declared, never hit); 9133 coverage gap (memoization-worthy computation without declaration); 9134 stale cache record (parallels → 06 §2 "stale-major record invalidated, never silently reinterpreted") |

All cache diagnostics reuse the causal-trace anatomy (→ 11 §12) so an agent
learns one format.

## 8. Decisions (ledger §2b — renumbered D320–D325)

| # | Decision |
|---|---|
| **D320** | Cache artifact surface: `cache { key / fresh / invalidate / cold-start }` optional clause on `fn` (CONCERN zone, ledger L4 — between `ensures` and `needs`; no new item kind); `@derive(Memo)` sugar synthesizes a default clause; declared-cache vs ad-hoc-recomputation distinction. |
| **D321** | Cache obligation families `cache-correctness` / `invalidation-completeness` / `staleness-boundedness` / `cold-start-totality` enter 04 §3b as new **step 2b**, each with structural-hash identity in the → 06 §3 invalidation graph; heavy proofs dispatch to the async track. |
| **D322** | Drift/coverage CLI: `--cache-delta` / `--cache-drift` on `quasi check` (06 §6 registry); coverage rides `--grades`/`debt` (L2 — no dedicated coverage flag); freshness **widening** is a review event, tightening is safe. |
| **D323** | Verdict kinds: `cache_verdict` store record (→ 06 §2 additive; hit/miss/stale/invalidated; generalizes VER-7 to cache hits); drift/delta output uses the generic `delta_verdict`/`drift_verdict` envelope with `area: "cache"` + `{area, artifact, entries}` skeleton (L1, envelope-compatible payload). |
| **D324** | Completeness ladder: CH0–CH4 cross-cutting column (not a new ladder axis; L5), reported via `--grades`/`debt`/`--next`; prefix collision-audited. |
| **D325** | Diagnostic codes: `91xx` computation-&-caching family (primary, sub-bands 910x–913x); the 40xx budgets sub-band fallback re-anchored out per ledger §3b (40xx crowded). |

## 9. Language-vs-harness boundary (ledger L7)

| Quasi (compiler) declares & checks | Harness decides & orchestrates |
|---|---|
| the `cache` clause syntax + slots | *what* to cache (which computations are memoization-worthy — judgment call; the checker *suggests* via `--next`) |
| the four obligation families; structural-hash identity for cache entries | cache **sizing/capacity**, eviction policy, TTL **values** (the harness picks the numbers; the compiler checks the declared bound is bounded and enforced) |
| `cache_verdict` store records; hit/miss/stale events | cache **warming** / cold-start prefetch scheduling |
| `--cache-delta` / `--cache-drift` flags; CH0–CH4 column; 91xx diagnostics | cross-service cache coordination; deployment-specific freshness posture |
| cold-start budget obligations | retry-of-cold-path orchestration across runs |

Rule of thumb: "is this cache well-declared, invalidation-complete,
staleness-bounded, and drift-verifiable?" → **Quasi**. "what should the
agent/system cache, at what size, warmed when?" → **harness**.

Composes with: → 35-resource-lifecycle.md (resource TTLs bound cached
entries; `quota` keys vs cache bounds), → 36-recovery-resilience.md
(`fetch_cached` fallback alternative is a cache hit; `.Timeout` retries
re-enter the cold path), → 26-data-persistence.md (schema-change triggers
for `invalidate`), → 24-build-graph.md (the compiler's own verdict cache is
the internal instance), → 41-scheduling-automation.md (warm schedules),
→ 39-edge-constrained.md (cold-start bounds under constrained envs),
→ 19-derivation-pipeline.md (derived artifacts are prime cache units).

## See also

- → 18-consolidation-ledger.md (L1–L7; §2b D320–D325; §3b bands; §4a flags; §5 step-2b obligations; §6b verdicts; §7 rungs)
- → 04-verification-system.md §3b + cross-cutting 5 (obligation pipeline; VER-7)
- → 06-compiler-architecture.md §2/§3/§6 (store, invalidation graph, CLI registry)
- → 07-stdlib-ecosystem.md §2 (`cache` package) · → 10-pseudocode.md §2/§3/§13 · → 11-new-ideas.md §4/§8/§10
- → `spikes/reproof/README.md` — measured incremental-reproof gates (97.0% auto-discharge, 56 ms re-prove) backing §3's structural-hash invalidation thesis
