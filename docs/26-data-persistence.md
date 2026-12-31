# Quasi: Data Modeling, Persistence & Transformation

Design center: **one data spine — model → persist → transform → quality-check.**
Quasi can already *type* values (→ 03 §2) and *contract* functions (→ 04 §3),
but had no named layer making *data itself* a verifiable artifact: no declared-
schema vs ad-hoc-blob distinction, no storage service family, no migration
discipline for data-at-rest, no construct for data *in motion*, no quality-
dimension vocabulary. This note merges three lenses — data-modeling-persistence,
data-quality-integrity, data-transformation-pipelines — into one spine. Every
construct rides an existing seam (slot pattern, obligation pipeline, verdict
store, debt machinery, → 18 §1); scope follows L7: the compiler declares &
checks data, the harness picks backends and decides *when*.

## 1. Language surface

### 1a. Schema — a declared typed artifact (struct/enum body extension)

A schema is **not** a new item kind (L3 growth rule, → 18 §1): a `struct`/`enum`
body carries an optional `schema` block after the fields, declaring the four
facts that make persisted data verifiable — **version, key, binding,
determinism**:

```quasi
@derive(std.Json, Eq, Show)
pub struct Order {
    id:        OrderId,          // refinement (@newtype, → 11 §9) — typed key
    status:    Status,           // enum variant
    total:     Money,
    placed_at: Instant,          // temporal types (→ 18 §10e)

    schema {
        version 2                // additive→minor, breaking→major (composes → 06 §2)
        key     { id }           // typed storage key — refined/*Id-shaped, not ad-hoc
        bind    std.store.Kv     // storage service binding (optional)
        seed    0x0RDER          // deterministic dataset seed (optional)
    }

    migrate V1 => V2 {           // evolution event — verifiable, not silent (→ 17 §3)
        rename amount => total   // mechanical: auto, logged (17 §3 table)
        ensures forall o: V1_Order. maps_to(V2, o).satisfies V2_invariants
    }

    quality {                    // fitness dimensions on the record (§2)
        valid:  total > 0
        timely: age(placed_at) <= 24h
    }
}
```

Declared-schema vs ad-hoc blob is a **coverage gradient, not a binary**: ad-hoc
blob (untyped `Vec<u8>` value) → bound (typed value + service) → declared schema
(`schema` block + refinements + typed key). That gradient is what the `DATA`
column (§5) measures.

### 1b. Storage as a service family (→ 07 §1–2; → 18 §10d)

| Service | Role | Deterministic double |
|---|---|---|
| `std.store.Kv` | key-value persistence | `std.store.Kv.Memory` |
| `std.store.Doc` | document persistence | `std.store.Doc.Memory` |
| `std.store.Sql` | relational (`@derive(sql.Row)`) | `std.store.Sql.InMemory` |

Each is a `service` (signatures only) with `layer` impls named
`<Service>.<Impl>` (→ 10 §4). Every double carries a tier-3 conformance
contract **and round-trips the bound schema** (parse-don't-validate, → 10 §10).
**Taint at the boundary (→ 11 §3):** data read from `std.store.*.get` is born
`Tainted` unless written through a validated path; the upgrade crosses the
schema's refinements / `@derive(std.Json)` decoder that establishes ghost
invariants.

Manifest `[storage]` (→ 18 §10c) is **declarative-only** — generated from
in-code `schema` blocks, CI-checked by `quasi check --schema-drift`
(docs-as-data, → 05 §7); it *names* what persists, it does not pick backends.
It is one of the optional `package.quasi` sections (→ 10 §15) and slots into
the standard manifest layout — the `name`/`version`/`quasi`-pin header +
`[deps]` + `[project]` (the root workspace manifest ships those; a member
package's `[storage]` appears once its `schema` blocks declare persisted
data):

```toml
# package.quasi — member package with a declared schema
# (header: name / version / quasi pin / license — → 10 §15)
[deps]
std     = "1.2"            # std ships with the toolchain; pinned like any dep

[storage]                  # optional section (→ 10 §15; → 18 §10c)
Order = { bind = "std.store.Kv", version = 2 }
```

Stage-0 host: the store layer lives in `crates/quasi-store` — content-hashed
facts and schemas, the incremental store (scaffold per → 15 §4; crate role in
→ 06 §2). Declared schemas and the verdicts recorded against them (§4) are
persisted there as content-addressed, schema-versioned entries; the store
schema is plain JSON data by construction (→ 15 §4, §6 guardrail).

### 1c. Migration as verifiable evolution (extends → 17 §3 to data-at-rest)

- **Additive** (field with default, rename) → auto, logged (17 §3 table,
  unchanged).
- **Breaking** (type change, split/merge, key-type change, dropped refinement)
  → **review event** (→ 04 §3c) + migration obligations (§2) + decision-log
  entry (→ 11 §5) + MAJOR schema-version bump (contract-derived versioning;
  the versioning fold lives in → 33-structural-evolution.md).
- The triangle completes: verdict store (→ 06 §2) ↔ application schema (this
  note) ↔ live heap state (→ 17). Same `migrate` vocabulary on all three —
  schema declares the evolution, runtime executes it, obligations prove it
  preserves.

### 1d. Pipelines — data in motion (`pipeline` spelling, folds to `fn`)

Under the L3 growth rule, `pipeline` claims **no 17th base kind**: it is a
slot-pattern spelling that folds onto `fn` (recorded fold-path) — the signature
slot carries the flow type, the body is a **flat labeled stage sequence** (the
same `label: expr` shape as `decompose` steps, → 10 §12):

```quasi
pub pipeline ingest : Vec<RawRow> -> Report
    intend {
        goal:    "raw CSV rows in, daily report out"
        rejects: "loading the whole CSV into memory — O(feed) per run"
    }
    requires { source.len() > 0 }                 // entry condition on source shape
    ensures  { result.rows <= source.len() }      // exit condition on sink shape
    needs    { std.sys.Fs, std.log.Log }
    fails    { CsvError }
    #[quality(complete: result.imported + result.rejected == result.reported)]
    #[budget(memory: 64mb)]                       // whole-pipeline envelope (→ 11 §4)
{
    source    rows:    std.csv.read(path: "in.csv")     // source stage
    validate  valid:   validate_row(rows)               // contract-carrying fn stage
    dedupe    deduped: std.flow.dedupe(valid, key: row.id)
    summarize report:  std.flow.summarize_by(deduped, by: day_of)
    emit      _:       std.log.Log.emit(report)         // sink stage
}
```

Desugars (compiler-facing, not surface) to a **typed edge chain over MIR**
(→ 06 §1): each stage line is an MIR node, each `label: expr` a typed edge —
giving stable structural-hash identity for the invalidation graph (→ 06 §3) and
the drift unit for `--flow-delta`.

**`std.flow` vocabulary** (closed set, → 18 §10d) — recognized **by declared
law, not by name**; a custom stage is any contract-carrying `fn` and gets the
same checking:

| Op | Cardinality law | Type effect |
|---|---|---|
| `source` | — (entry) | → InShape |
| `map` | N → N (preserves) | `T → U` |
| `filter` | N → ≤N (shrinks) | predicate total — no silent drops |
| `reduce`/`fold` | N → 1 | monoid law if aggregating |
| `aggregate`/`group` | N → M ≤ N | key-extraction + group completeness |
| `reshape` | N → N | element multiset preserved |
| `window` | N → N (overlaps) | coverage law (every item in ≥ 1 window, or declared) |
| `join` | N×M → K | key-match law (inner/left/outer **declared**) |
| `tap` | N → N | purity — no effect leakage |
| `dedupe` | N → ≤N | uniqueness on the key |
| `sink` | N → 0 (consumes) | sink contract on arrival |

**Flow shapes are std types, not a new type keyword:** `Stream<T>` (per-item,
lazy), `Batch<T>`/`Vec<T>` (whole collection), `Map<K, V>` (keyed grouping).
Cardinality rides Layer S predicates (→ 04 §3a) — no new logic. **Execution
profile is the shape choice:** `Stream<T>` vs `Batch<T>` in the signature *is*
the per-item vs per-batch declaration; no separate `@profile` clause (one
concept, low entropy). Scoping/lifecycle: module-scoped `pub/priv pipeline`;
**source → transform → sink required** (sink-exhaustiveness enforced);
intermediate stages optional but labeled (stable handles for `quasi map
--outline`); per-stage dialect interop (a `quick`-dialect fn may be a stage
inside a `contracted` pipeline, → 03 §9).

## 2. Obligation families (→ 04 §3b; registered names → 18 §5)

Five registered families enter the pipeline; each carries **entry kinds** for
per-artifact granularity (L1 — one parser reads every area). Identity =
structural hash of (obligation statement + dependency set: MIR subgraph, cited
spec, declaration hashes, solver/toolchain version + config) (→ 04 §3b step 5,
→ 06 §3); IDs are `ob-<family>-…`:

| Family (registered) | Entries (sub-kinds) | What it proves |
|---|---|---|
| `schema-preservation` | `schema-identity`, `binding-conformance` | schema `(name, version, fields, types, refinements, key)` is a stable typed artifact; the bound service's double round-trips it (`decode(encode(v)) ≡ v`, refinements preserved) |
| `migration-plan` | `migration-preservation`, `migration-determinism`, `dataset-determinism` | every V1 value maps to a valid V2 (key uniqueness/order preserved if declared); same old schema + migration ⇒ same new schema; `restore(snapshot(seed, ops)) ≡ stored` |
| `data-quality-dimension` | `quality-satisfiability`, `quality-conformance`, `quality-model-conformance`, `quality-double-conformance`, `quality-measurement`, `quality-aggregation` | dimensions jointly satisfiable with `requires`/`ensures`/invariants; implementations (fn bodies, service layers, derived decoders) establish them; declared quality conforms to the `std.quality` model (every `@measure` carries seed/trials); doubles satisfy service quality clauses; measured dimensions verified under seeded workloads; aggregates preserve source dimensions or re-declare them |
| `flow-shape` | `flow-edge`, `flow-stage`, `flow-card`, `flow-taint` | edge output ≡ next input (type + cardinality + refinements); stage contracts compose to the pipeline `ensures`; declared cardinality holds; taint labels compose elementwise along edges |
| `flow-scoping` | `flow-sink`, `flow-budget`, `flow-swap` | every path terminates at a declared sink (exhaustiveness, mirrors `match`); pipeline `#[budget]` composes stage budgets; `@hot` stage swap preserves edge shapes (→ 17) |

`schema-preservation` is the **root seam**: it *is* the structural hash the
invalidation graph keys on — a field/type/key edit recomputes the hash and
invalidates only the citing `binding-conformance` + `migration-*` obligations
(narrow re-proof, → 04 §3b step 5). Auto-discharge first: `flow-edge`/
`flow-card` for `std.flow` combinators are solver-decidable and discharge
silently; only custom-stage edges surface as open goals with known facts
(→ 05 §2). Editing one stage invalidates `flow-stage` for that stage + the
`flow-edge` obligations of its **two adjacent edges only** — not the pipeline.

**Quality dimensions** (`std.quality` pack, closed-but-extensible; the six are
an eval hypothesis): `valid`, `complete`, `consistent`, `accurate`
(`@measure`), `timely`, `unique`. Declaration surface per L4: `#[quality(...)]`
**attribute on `fn`** (keeps fn clauses lean — quality is *not* a new fn
clause) + `quality { ... }` **body block on `struct`/`service`** (struct bodies
already carry non-field blocks like `migrate`; service clauses cover
cross-record commitments a single record cannot express, e.g. `unique` on a
stored key set). Package commitment rides the file attribute seam:
`#![quality(complete, valid, timely, unique)]`. `@measure(seed: N, trials: N)`
entries mirror the `@budget` check/measure split (→ 11 §4): check-mode = static
proof; measure-mode = seeded deterministic workloads
(`std.quality.Oracle.Fixed(golden_set)`, `std.quality.Workload.{Conforming,
Defective(seed, defect_rate)}`, `Clock.Fixed`/`SimClock` pinning time for
`timely`). Quality deltas feed contract-derived versioning: weakening a
dimension = MAJOR in the version table.

## 3. Drift & coverage (→ 18 §4; L2 — coverage rides debt)

| Flag | Area | Meaning |
|---|---|---|
| `--schema-delta` | persistence | *what changed*: field/type/key/binding diffs + additive-vs-breaking migration classification per schema |
| `--schema-drift` | persistence | *what diverged*: declared schema vs the bound service's realized shape; declared `version`/`migrate` history vs actual evolution; manifest `[storage]` vs in-code `schema` blocks |
| `--quality-delta` | quality | *what changed/weakened*: dimension dropped, predicate loosened, threshold raised, or measured-quality regression vs the cached verdict (same seed) |
| `--flow-delta` | pipelines | *what changed*: stage inserted/removed/reordered, edge-shape changed, stage contract weakened along flow, sink removed, cardinality law changed |

Weakening along any surface is a **review event** (→ 04 §3c) with a decision-log
entry, rationale pre-filled from `intend` (→ 11 §5) — "data that declines must
carry a recorded decision". Coverage is **not** a flag and **not** a verdict
kind (L2): it rides the debt machinery — `quasi debt` scores it, `quasi check
--grades` reports it as a column, `quasi check --next` proposes the cheapest
rung, named gaps carry prices with an `area` discriminator inside the existing
`debt_verdict`.

## 4. Machine-readable verdicts (L1; → 18 §6)

Drift surfaces emit the two generic envelope kinds; area granularity comes from
the `area` discriminator + `entries`, each entry keeping its own `kind` for
grep-ability. JSON `kind` snake_case / prose kebab-case (L6). *Storage* =
verdicts recorded per structural hash in `crates/quasi-store`
(content-addressed, schema-versioned; → 06 §2, → 15 §4); *invocation* = the
flags above (→ 06 §6):

```json
{
  "kind": "delta_verdict",
  "area": "schema",
  "artifact": { "name": "pub struct Order", "hash": "sh-8f3a…" },
  "entries": [
    { "kind": "migration", "change": "amount => total",
      "classification": "breaking", "review_event": true,
      "decision_log": "dec-8f3a…" }
  ]
}
```

```json
{
  "kind": "drift_verdict",
  "area": "quality",
  "artifact": { "name": "pub struct Order", "hash": "sh-8f3a…" },
  "entries": [
    { "kind": "quality-weakened", "dimension": "timely",
      "change": "age(placed_at) <= 24h → <= 72h", "code": "QUASI5320" }
  ]
}
```

Store verdict kinds (additive, minor schema bump per → 06 §2):
**`schema_verdict`** (per-schema assurance grade + migration/dataset entries)
and **`quality_verdict`** (per-dimension status: `discharged` / `open` with
facts / measured `pass` with value, threshold, seed, replay token). Pipeline
check results ride the same envelope with `area: "flow"` (no flow-specific
store kind is registered in → 18 §6b) — edge entries carry per-edge
granularity. Coverage never becomes a verdict kind (L2) — it rides
`debt_verdict` with an `area` discriminator.

## 5. Completeness ladder (L5 — tier × dimension; → 18 §7)

Two registered columns (`DATA1–DATA5`, `Q1–Q5`), reported on `quasi check
--grades` + `quasi debt` as columns beside the 5-tier spine — not parallel
ladder axes, not folded into an existing axis:

```
tier1: 62%  tier3: 31%  tier5: 7%  |  data: DATA1 40%, DATA2 25%, DATA3 10%, DATA4 5%  |  quality: Q1 18%, Q2 34%, Q3 41%, Q4 7%
```

| Rung | data persistence (`DATA`) | quality (`Q`) |
|---|---|---|
| 1 | typed — `schema` block, version + typed key | dimensioned — dimensions declared on the public data surface |
| 2 | bound — `std.store.*` + deterministic double (binding-conformance discharged) | constrained — every declared dimension has ≥ 1 concrete constraint |
| 3 | evolved — migration history declared; breaking changes reviewed | checked — check-mode obligations discharged/proved |
| 4 | deterministic — seeded dataset + snapshot/restore | measured — measured dimensions verified under seeded workloads |
| 5 | proved — preservation + determinism proved, replay-verified | guarded — quality deltas gated in CI; regression carries a recorded decision |

(Rung names allocated here under the → 18 §7 prefixes.) Q0 *unmodeled* is the
legal default — the metric tracks the plan, not dogma (→ 11 §8 posture).
Pipelines claim **no dedicated column** (→ 18 §7 registers none): stage
completeness rides the tier ladder (every stage is a contract-carrying fn) and
flow-shape/scoping coverage rides `quasi debt` named gaps (L2) — e.g. "pipeline
`ingest`: 2 of 5 stages lack `ensures`; cheapest close: add ensures to
`dedupe` + `summarize` (~1 obligation each, auto-dischargeable)."

## 6. Diagnostic bands (→ 18 §3; assigned once, never reused)

| Band | Topic | Example codes |
|---|---|---|
| `36xx` (360x–364x) | data modeling & persistence | 3601 schema missing typed key · 3603 ad-hoc blob w/o `schema` block · 3611 binding to undeclared service · 3613 taint leak at storage boundary · 3621 breaking migration unreviewed · 3631 schema-drift (declared vs bound) · 3641 unseeded dataset generation |
| `53xx` (530x–539x) | data quality | 5310 quality-unsatisfiable · 5320 quality-weakened (review event) · 5330 quality-obligation-open · 5340 quality-regression · 5360 quality-double-nonconformance · 5370 quality-model-violation |
| `12xx` (120x–125x) | data pipelines & flow | 1201 pipeline missing sink · 1202 edge-shape mismatch · 1203 stage contract weakened along flow · 1204 cardinality-law violation · 1205 taint leak along path · 1206 stage budget exceeds envelope · 1208 dangling stage |

Dormant fallbacks (→ 18 §3b): quality 15xx (promote only if 36xx taken);
pipelines 52xx. Every code gets a guide card (→ 05 §4.1) and the causal-trace
anatomy (→ 11 §12).

## 7. Decisions (→ 18 §2, renumbered)

**Data-modeling (D237–D243):**
- **D237** — schema as declared typed artifact (`schema` block on struct/enum:
  version/key/bind/seed; declared-vs-ad-hoc is a coverage gradient; no new kind
  claimed).
- **D238** — storage as service family (`std.store.{Kv,Doc,Sql}` + deterministic
  doubles + taint at the storage boundary).
- **D239** — migration as verifiable evolution event (additive/breaking
  classification; preservation + determinism obligations; breaking ⇒ review
  event + MAJOR bump + decision-log entry; reuses → 17's `migrate` vocabulary).
- **D240** — persistence drift + coverage (`--schema-delta`/`--schema-drift`;
  coverage via `--grades` + `quasi debt`, no new coverage flag).
- **D241** — dataset determinism (seeded generation + snapshot/restore as a
  persistence concern; composes with testing fixtures, simulation replay,
  → 17 hot-reload). Phase-0 instance: the committed dogfood fixture
  (`fixtures/generate.sh` → `fixtures/monorepo/`, ~102k lines / 788 files)
  regenerates byte-identically — fixed vocabulary tables + integer arithmetic
  only, no clock, no RNG — and every generated package manifest follows the
  same `package.quasi` layout (§1b); generated `needs` sets already include
  `std.store`.
- **D242** — persistence ladder = cross-cutting column (`DATA1–DATA5`; folds
  into type-system/quality/memory-state axes, no new tiers).
- **D243** — diagnostic band claim (36xx primary; 15xx–17xx recorded dormant).

**Quality fold (D90–D95):**
- **D90** — quality-dimension vocabulary (six canonical dims; `std.quality`
  pack; eval hypothesis on the set).
- **D91** — quality as clause extension, not item kind (`#[quality]` attribute
  on fn per L4 + `quality` body block on struct/service + file attribute).
- **D92** — Q1–Q5 rungs + debt integration (a facet of `debt_verdict`, not a
  new kind; debt-aware `--next` suggestions).
- **D93** — measurement determinism defaults (`@measure(seed, trials)` syntax;
  `Oracle.Fixed` / `Workload.{Conforming,Defective}` doubles).
- **D94** — quality-drift governance (flagged by default, gated opt-in; quality
  weakening = MAJOR in the versioning table; joins the `quasi hot --check`
  gate).
- **D95** — quality × domain seam (coexist: invariants carry semantic
  structure — → 18 §2a domain fold; quality clauses carry fitness dimensions;
  entries cross-cite).

**Pipelines fold (D55–D60):**
- **D55** — pipeline representation (slot-pattern spelling folding to `fn`;
  flat `label: expr` stage body; typed-edge-chain desugar; no 17th kind).
- **D56** — `std.flow` closed vocabulary, recognized by declared law; custom
  stages as contract-carrying fns (eval hypothesis vs open method chains).
- **D57** — flow shapes as std types (`Stream`/`Batch`/`Map`) + cardinality as
  spec predicates; no new type keyword.
- **D58** — scoping & lifecycle (module-scoped `pub/priv`; source→transform→
  sink required; per-stage dialect interop; sink-exhaustiveness obligation).
- **D59** — drift & coverage gating (`--flow-delta`; weakening-along-flow =
  review event + decision log; flow coverage feeds `quasi debt` named gaps).
- **D60** — execution profile by shape (the signature shape *is* the per-item/
  per-batch declaration; budget-envelope composition extends to pipelines).

## 8. Language vs harness (L7)

| Concern | Quasi (compiler) | Harness |
|---|---|---|
| Schema | `schema` block: version/key/bind — well-typed? | naming conventions, when to version |
| Storage | `std.store.*` family + doubles + taint rule | which backend (Kv vs Sql vs Doc) at deploy |
| Migration | classify additive/breaking; prove preservation + determinism | when to migrate; accept/reject approval |
| Quality | dimension vocabulary, obligations, seeded measurement mechanism | which dimensions matter; thresholds; remediating bad data |
| Pipelines | flow shapes, laws, edge/budget obligations | when to run which pipeline; split/merge judgment |
| Drift/coverage | verdicts + flags + debt columns | act on gaps; set retention/debt ceilings |

Rule of thumb: "is this data model well-typed, migration-safe, drift-verifiable?"
→ Quasi. "what should the agent/system do or decide?" → harness.

## See also

- → 27-event-streaming.md (event schemas consume the `schema`/`migrate` vocabulary)
  · → 30-query-access.md (`reads` binds to these schemas) ·
  → 29-governance-audit.md (schema weakening = governance review event)
- → 03-language-design.md · → 04-verification-system.md §3b ·
  → 06-compiler-architecture.md §2/§3/§6 · → 07-stdlib-ecosystem.md ·
  → 15-rust-bootstrap.md (stage-0 store crate) ·
  → 17-hot-reload.md (migrate vocabulary) · → 33-structural-evolution.md
  (versioning fold) · → 35-resource-lifecycle.md (stored-resource lifecycle)
- → 18-consolidation-ledger.md (SSOT)
