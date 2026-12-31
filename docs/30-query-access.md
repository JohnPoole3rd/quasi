# Quasi: Query & Data Access

Design center: **the declarative read surface.** Quasi has landed strong
primitives on three sides of data — *transform* (→ 26-data-persistence.md:
pipeline/stage/shape), *store* (→ 26: schema/storage), *flow* (→
27-event-streaming.md: event/stream) — but had **no named layer for
query/access**: the declarative surface by which a consumer *reads* data
across those three sides with checked shapes, deterministic results, and drift
detection. A grep of the KB confirms zero query constructs, obligations,
verdicts, or flags before this note. This layer is a compiler/language concern:
the query is a verifiable artifact (well-typed, contract-bearing,
deterministic, drift-verifiable); engine choice, caching policy, and runtime
query planning stay with the harness (L7, → 18 §1).

## 1. Language surface

### 1a. The query declaration (slot pattern → 10 §2)

A query is a **slot-pattern declaration** reusing the `fn` clause vocabulary
plus a small, justified query-clause set. Per L3, `query` is an **eval-gated
kind** (→ 18 §11.2): held, not committed — whether it ships as a distinct kind
or a specialized `fn` is an eval hypothesis (→ 05 §5); the invariant
**attributes → keyword → name → structure** never varies. The signature slot
carries the output type; the body is empty — the clauses *are* the query.

```quasi
// A query over a STORE (→ 26 — schema)
pub query recent_notes(limit: u64) -> Vec<Note>
    intend       { goal: "the most recent notes, newest first" }
    reads        Notes                              // the unifying source binding
    where        created_at >= cutoff               // selection (shape-in: filter)
    sort         created_at desc                    // ordering (declared, not ambient)
    shape        { id, title, created_at }          // projection (shape-out)
    ensures      result.len() <= limit
    deterministic                                   // reproducible read
    total                                        // covers the declared source
{ }

// A query over a PIPELINE (→ 26 — shape)
pub query enriched_summary() -> Vec<Summary>
    reads        Pipeline.enriched_rows
    shape        { user_id, total, rank }
    ensures      result.all(s => s.total > 0)
    deterministic
{ }

// A query over a STREAM (→ 27 — event type), point-in-time
pub query error_events() -> Vec<Event>
    reads        Stream.events as_of std.sys.Clock.now   // snapshot (→ 18 §10e)
    where        severity == .Error
    sort         timestamp desc
    shape        { timestamp, kind, message }
    deterministic
{ }
```

### 1b. Clause vocabulary (each grounded in an existing seam)

| Clause | Role | Composes with | New? |
|---|---|---|---|
| `reads <source>` | **the unifying access surface** — names the source whether store, pipeline, or stream | persistence schema / pipeline shape / stream event type | yes — the one truly new clause; "source" is already central to all three |
| `where <pred>` | selection (shape-in: filter) | Layer S spec language (→ 04 §3a); sugar over `requires`/signature — clause-vs-signature is an eval hypothesis | yes |
| `sort <field> asc\|desc` | declared ordering — ordering is a *decision*, not an ambient default | ordering clauses (→ 27), temporal types (→ 18 §10e) | yes |
| `shape { … }` | projection (shape-out) | → 26 `shape` vocabulary; refinement types (→ 03 §2) | reuses landed vocabulary |
| `deterministic` | reproducible-read property | → 26 dataset-determinism + testing seeded fixtures (→ 07 §1 rule 2); could be `#[deterministic]` attribute — eval hypothesis | yes |
| `total` | source-coverage totality | → 04 tier-2 totality, extended to *coverage*; distinct from fn `#[total]` | yes |
| `as_of <instant/duration>` | point-in-time snapshot binding (modifier on `reads`) | temporal types (→ 18 §10e `Instant`/`Duration`) | modifier |

**Boundary rule:** the query reuses `intend`/`requires`/`ensures` unchanged
(→ 03 §5, fixed clause order → 10 §2 / L4 zones) and adds only the clauses
above. Nothing else is invented.

### 1c. Query identity & the manifest

- **Query identity = structural hash** of `(source, selection predicate,
  projection shape, ordering, output type, query properties)`. Composes
  directly with the → 06 §3 invalidation graph: a query's contracts become
  proof obligations keyed by this hash; an edit to the source schema or the
  query's shape re-proves only the invalidated subgraph (→ 04 §3b step 5). No
  new identity subsystem.
- **Declared query vs ad-hoc access.** A *declared query* is a named,
  contract-bearing slot-pattern artifact. *Ad-hoc access* is an undeclared read
  (e.g. a `fn` calling `Store.get` directly with no `reads`/`shape`/contract).
  The checker distinguishes them: **ad-hoc access to a declared source is a
  coverage gap, not a violation** — legal but unverified surface.
- **Manifest.** Queries are **source-declared** (like `fn`s). An optional
  `[access]` section (registered, → 18 §10c) may declare the *required query
  surface* (which sources must be queried, minimum coverage) for CI gating; the
  primary declaration stays in source so tooling (`quasi map`, coverage
  reports) enumerates it. The editor surface rides `quasi lsp` (→ 06 §6
  integration group; stage-0 `quasi-lsp` crate stub, → 15 §4) — query-clause
  completion/hover needs no query-specific editor protocol.

## 2. Obligation families (→ 04 §3b; registered names → 18 §5)

Two registered families with entry kinds (L1 granularity), each keyed by the
query's structural-hash identity: **data access without declared contracts is
unverifiable**:

| Family (registered) | Entries | What it proves |
|---|---|---|
| `query-shape-preservation` | `shape-subset`, `refinement-preservation`, `ordering-respected` | output shape ⊆ source schema; **refinements/ghost invariants preserved** (a refined source field is not widened by the projection); declared `sort` holds on the result |
| `query-access` | `determinism`, `totality`, `isolation`, `law-idempotence`, `law-monotonicity` | same source state + query ⇒ same result (no hidden mutable state; time/randomness only if declared); the query covers **all declared relevant sources** (no silent omission); reads a **snapshot**, not a live mutable view (composes with → 42-concurrency-task-model.md); repeated reads under unchanged state are identical; adding filters monotonically narrows the result |

The shape-in → shape-out contract is carried by `query-shape-preservation`;
the access properties by `query-access`. These enter the pipeline exactly like
contract/operator/law obligations (→ 04 §3b), auto-discharge where
solver-decidable (`quasi prove --suggest`), and print as open goals with known
facts otherwise (`quasi prove --goals`; stored proof objects re-checked by
`quasi prove --check`) — **no new verification subsystem**, only new named
obligation families over the existing MIR substrate.

**Query determinism — three mechanisms:** (1) the `deterministic` clause, held
via `query-access.determinism`, with the `@budget`-style check/measure split
(→ 11 §4): check = static proof of no non-determinism; measure = instrumented
run under seeded fixtures (→ 07 §1 rule 2 doubles) verifying reproducibility —
non-deterministic queries must **declare their non-determinism source** and
supply a seeding contract; (2) read isolation — the query reads a *snapshot*;
(3) `as_of` point-in-time binding — guarantees determinism (no drift mid-read).

## 3. Drift & coverage (→ 18 §4; L2 — coverage rides debt)

| Flag | Meaning |
|---|---|
| `--query-delta` | *what changed* in queries: query shape/contract/source deltas, sort changes, projection changes |
| `--query-drift` | *what diverged*: declared query vs actual source schema/shape (e.g. source gained a field the projection omits) |
| `--query-coverage` | the registered reporting surface for query coverage — which queries/sources lack required properties (declared shape, contract, determinism declaration, declared query per source, source-freshness) |

All three registered in the → 06 §6 SSOT under `check`, composing with the
drift-family convention (`--<area>-delta` = what changed, `--<area>-drift`
what diverged; L6). Per L2, coverage is **not** a third verdict kind and not a
parallel metric system: it rides the debt machinery — `quasi debt` scores the
query-coverage dimension (score/trend/named gaps with prices), `quasi check
--grades` reports the column (§5), `quasi check --next` proposes the cheapest
rung ("add `deterministic` clause to `recent_notes` — ~1 obligation,
auto-dischargeable"). Named gaps carry an `area: "query"` discriminator inside
the existing `debt_verdict`.

## 4. Machine-readable verdicts (L1; → 18 §6)

Drift surfaces use the generic envelope; the area store kind is
**`query_verdict`** (check results). The ledger also registers
**`query_delta`** / **`query_drift`** as the store-recorded forms of the
delta/drift surfaces (storage half of L1's storage/invocation split — verdicts
recorded per structural hash, → 06 §2). JSON snake_case / prose kebab-case
(L6); causal-trace anatomy (→ 11 §12):

```json
{
  "kind": "drift_verdict",
  "area": "query",
  "artifact": { "name": "pub query recent_notes", "hash": "sh-71b3…" },
  "entries": [
    { "kind": "source_schema_changed", "source": "Notes",
      "expected_shape": "{ id, title, created_at }",
      "actual_shape": "{ id, title, created_at, priority }",
      "divergence": "Notes schema added field 'priority'; query projection omits it",
      "code": "QUASI3103" }
  ]
}
```

```json
{
  "kind": "query_verdict",
  "query": "pub query recent_notes",
  "source": "Notes",
  "result": "pass",
  "shape": { "in": "filter+params", "out": "Vec<Note>", "sort": "created_at desc" },
  "obligations": ["ob-query-shape-…", "ob-query-access-…"],
  "checks": { "shape_preservation": "pass", "determinism": "pass",
              "totality": "pass", "isolation": "pass" },
  "fixes": []
}
```

Coverage output rides `debt_verdict` with `area: "query"` (L2) — e.g. gaps
`[{ item: "pub query recent_notes", missing: ["determinism", "contract"] },
{ item: "source: Notes", missing: ["declared_query"], note: "read ad-hoc" }]`.

## 5. Completeness ladder (L5 — tier × dimension; → 18 §7 `QRY1–QRY5`)

Cross-cutting column on `quasi check --grades` + `quasi debt` — no new rung
set; measured per existing tier (the column maps onto the ladder's tier
correspondence):

```
tier1: 62%  tier3: 31%  tier5: 7%  |  query: QRY1 45%, QRY2 30%, QRY3 22%, QRY4 9%, QRY5 4%
```

| Rung | query (`QRY`) |
|---|---|
| 1 | shaped — declared shape (shape-in → shape-out, `reads` bound) |
| 2 | deterministic — `deterministic` + `total` declared |
| 3 | contracted — `requires`/`ensures` (shape + refinement preservation) |
| 4 | tested — property tests (shape preservation under seeded fixtures, determinism replay) |
| 5 | law-proved — idempotence/monotonicity laws proved, ghost invariants preserved |

(Rung names allocated here under the → 18 §7 prefix.) `quasi check --next`
suggests the cheapest rung to close each query gap. Each rung rides an
existing inner-loop verb — shape/determinism declared on `quasi check`
(obligations), rungs 3/5 discharged by `quasi prove`, rung 4 measured by
`quasi test --seed` (seeded fixtures) / `--replay` (determinism replay) — no
query-specific check/test/prove commands. Folds cleanly into → 04's
ladder + → 11 §8's debt machinery — no new ladder subsystem.

## 6. Diagnostic bands (→ 18 §3; assigned once, never reused)

Primary **31xx (310x–319x)** — query & data access; dormant fallback 406x–409x
(promote only per the → 18 §3b collision-audit convention):

| Code | Topic |
|---|---|
| 3100 | query shape mismatch — declared output shape doesn't compose with source schema |
| 3101 | query missing contract — no `requires`/`ensures` at contracted+ |
| 3102 | query determinism violation — non-determinism undeclared |
| 3103 | query source drift — source schema/shape changed, query invalidated |
| 3104 | query totality gap — doesn't cover all relevant sources |
| 3105 | query isolation violation — observes partial writes |
| 3106 | query law violation — monotonicity/idempotence not discharged |
| 3107 | undeclared access — ad-hoc read bypassing the declared query surface |
| 3108 | query projection loss — drops required fields/refinements |
| 3109 | query snapshot binding missing — deterministic point-in-time read undeclared |

Every code gets a guide card (→ 05 §4.1).

## 7. Decisions (→ 18 §2, renumbered)

- **D265** — query as slot-pattern declaration (`query` keyword), reusing the
  `fn` clause vocabulary; distinct-kind-vs-fn-extension is an eval hypothesis
  (L3 eval-gated; no ordinal claim staked).
- **D266** — query clause vocabulary: `reads` / `where` / `sort` / `shape` /
  `deterministic` / `total` / `as_of`; `reads` is the one truly new clause (the
  unifying source binding); `sort` makes ordering a declared decision.
- **D267** — query obligation families: `query-shape-preservation` +
  `query-access` (+ entries) enter → 04 §3b, keyed by → 06 §3 structural hash.
- **D268** — query CLI flags: `--query-delta` / `--query-drift` /
  `--query-coverage` on `quasi check`, registered in → 06 §6; coverage rides
  the debt machinery (L2).
- **D269** — query verdict kinds: `query_verdict` (check results) +
  `query_delta` / `query_drift` store-recorded surfaces (snake_case JSON /
  kebab-case prose), registered in → 06 §2; generic envelope for drift output.
- **D270** — query diagnostic band: 31xx primary, 406x–409x fallback (claim +
  fallback recorded per the → 18 §3b convention).
- **D271** — query ladder as cross-cutting column `QRY1–QRY5` (no new rung
  set), per the L5 precedent.
- **D272** — query identity = structural hash of (source, predicate, shape,
  ordering, output type, properties), composing with the → 06 §3 invalidation
  graph.
- **D273** — declared-query vs ad-hoc-access distinction; ad-hoc access is
  legal-but-unverified coverage gap, not a violation.

## 8. Language vs harness (L7)

| Quasi (compiler) | Harness |
|---|---|
| `query` declaration syntax; `reads`/`where`/`sort`/`shape`/`deterministic`/`total`/`as_of` clauses | which **query engine** to use |
| query contract verification (shape/determinism/totality/isolation/law obligations) | **caching policy** (which results to materialize/keep — composes → 38-cache-incremental.md) |
| query identity (structural hash, → 06 §3 invalidation graph) | **runtime query planning** / optimization strategy |
| drift/coverage detection (`--query-delta/drift/coverage`; debt dimension) | **materialization strategy** (when to execute vs defer); query scheduling across sources |
| read-path measurement (`quasi bench`; verdicts ride the store, → 06 §2) | **measurement policy** — which read paths to bench, regression budgets (`quasi bench --compare`; measurement, not a gate) |

Rule of thumb: "is this query well-typed, contract-bearing, deterministic, and
drift-verifiable?" → Quasi. "what should the agent/system do or decide?" →
harness.

## 9. Worked example (declaration → drift → verdict)

```quasi
// src/notes/query.quasi
pub query recent_notes(limit: u64) -> Vec<Note>
    reads        Notes                    // → 26 schema (std.store.Doc binding)
    where        created_at >= cutoff
    sort         created_at desc
    shape        { id, title, created_at }
    ensures      result.len() <= limit &&
                 result.all(n => n.created_at >= cutoff) &&
                 result.all(n => n.in_range)   // refinement preserved through projection
    deterministic
{ }
```

A schema edit adds `priority` to `Note`. `quasi check --query-drift` reports
the projection gap (`QUASI3103`, entry kind `source_schema_changed` above);
`quasi check --query-delta` on the query edit classifies the shape change;
`quasi debt` prices the closure ("add `priority` to the projection, or declare
the projection explicit — ~1 obligation, auto-dischargeable"). The structural
hash over `(Notes, predicate, shape, ordering, output)` means only the citing
`query-shape-preservation` obligations re-prove — not the package.

## See also

- → 26-data-persistence.md (`reads` binds to schemas; `[access]` manifest
  composes with `[storage]`) · → 27-event-streaming.md (`reads Stream.events`
  point-in-time queries) · → 29-governance-audit.md (query-surface changes
  governed by policy)
- → 03-language-design.md (refinement types) · → 04-verification-system.md
  (§3b obligation pipeline) · → 06-compiler-architecture.md (§2 store, §3
  invalidation, §6 CLI registry) · → 07-stdlib-ecosystem.md (deterministic
  doubles) · → 38-cache-incremental.md (materialization is harness-side)
- → 42-concurrency-task-model.md (read isolation under concurrent mutation)
- → 18-consolidation-ledger.md (SSOT)
