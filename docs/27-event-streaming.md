# Quasi: Event-Driven & Streaming

Design center: **delivery semantics as declared clauses.** An event system
without declared delivery semantics is unverifiable; in Quasi they are clauses,
and clauses become obligations (→ 04 §3b). The KB had strong *primitives*
scattered across seams — `Channel<T>`/`Sink<T>` hand-offs (→ 03 §4), the
`Stdio.Capture` stream tape, `Tasks.Deterministic`, `@idempotent` convergence,
the `net_transport_is_lossless` axiom precedent (→ 10 §2) — but **no unifying
declared event/stream layer**: no event artifact, no delivery/ordering/
backpressure/dedup vocabulary, no stream laws, no event-schema evolution
machinery, no drift surface, no streaming column. This note fills that layer;
broker choice, scaling, and replay *scheduling* stay with the harness (L7,
→ 18 §1).

## 1. Language surface

### 1a. Events — struct/enum + `@event` attribute (no new kind)

Attributes precede the keyword (→ 03 §8; slot pattern → 10 §2). An event is a
`struct` or `enum` carrying `@event`:

```quasi
@derive(std.Json, Eq, Show)
@event
pub struct OrderPlaced {
    order_id: UserId,               // referenced by the stream's ordering clause
    total:    Decimal,
    ghost in_total: { total > 0 },  // tier-5 opt-in, existing ghost machinery
}

@event
pub enum OrderEvent {               // sum types allowed — the stream's event type
    Placed(OrderPlaced),
    Shipped(OrderShipped),
}
```

`@event` **synthesizes** (same spirit as `@newtype` sugar — "the derive is the
contract author", → 11 §9): a canonical **envelope** (`event_id: EventId`,
`emitted_at: Instant`, `schema: SchemaId` — temporal types per → 18 §10e;
envelope fields are runtime even in `proved`: events cross boundaries, flagged
as an eval hypothesis per → 05 §5); a **structural schema-identity hash**
(field names, types, declared defaults, ghost invariants) — the unit for
evolution checking and stream identity; and a codec that **establishes** ghost
invariants on decode (composes → 10 §10 rule 2).

### 1b. Streams — service extension with a delivery-clause family

A stream is a **service with four delivery clauses** — the unifying move:
delivery/ordering/capacity/dedup become *declared contract properties of a
capability*, so the entire existing effects machinery applies unchanged
(`needs { OrderFeed }` in consumers, `provide { ... }` in tests, layer
conformance proofs, compile-time resolution; → 03 §3, → 10 §4). Fixed
canonical clause order (mirrors the fixed-clause-order discipline, → 10 §2):

```quasi
pub service OrderFeed
    delivers  at_least_once                              // delivery class
    orders    per_key(order_id)                          // ordering guarantee
    dedup     by(EventId)                                // idempotency/dedup
    backpressure bounded(capacity: 10_000, on_full: fail .Overloaded)
    requires  { ... }                                    // optional
    ensures   { ... }                                    // optional sequence contract
    laws      { eventual_delivery, replay_safety }       // optional law-pack membership
{
    fn emit(event: OrderEvent) -> void fails { Overloaded }
    fn next() -> OrderEvent
}
```

Closed vocabularies (low choice entropy; "one form per intent", → 10 §8):

| Clause | Vocabulary | Checker holds you to |
|---|---|---|
| `delivers` | `at_most_once` \| `at_least_once` \| `exactly_once` | the delivery obligations (§2) |
| `orders` | `total` \| `per_key(<field>)` \| `unordered` | ordering obligations; `unordered` must still be *declared* (explicit absence is a decision) |
| `dedup` | `by(<field>)` \| `none` | convergence obligation when a field is named |
| `backpressure` | `bounded(capacity: N, on_full: fail .X \| block \| drop)` | capacity + policy obligations |

**Eval-gated alternative (L3, → 18 §11.2):** a dedicated
`pub stream Name : EventType delivers …` kind is held, not committed — the
service form ships first because it composes with every existing seam for
free; agent evals decide.

**Declared stream vs ad-hoc message-passing:** `Channel<T>`/`Sink<T>` remain
the primitive for *local task hand-off* — legal, but carrying no declared
guarantees. A **declared stream** is a governed artifact (clauses +
obligations + identity hash + double). Promotion is surfaced through the debt
machinery: `quasi check --next` suggests "OrderFeed emits via bare
`Channel<T>`; declaring it as a stream service adds delivery/ordering/
backpressure obligations."

### 1c. Stream identity (→ 06 §3)

Stream identity = structural hash of (event-sum schema hash × delivery clauses
× ordering × capacity × dedup key × stream-level requires/ensures text × cited
spec) — exactly the obligation-identity pattern (→ 04 §3b step 5). Consequences
fall out for free: editing `delivers at_least_once` invalidates delivery
obligations only; editing an event payload type invalidates the stream **and
every consumer obligation citing it**; `stream_verdict` entries are store-keyed
by identity hash (additive kinds bump the store minor version per → 06 §2).
Streams enter via **source declaration** — no manifest surgery; signature files
pin the clause surface so the event/stream schema surface cannot drift from
source (docs-as-data, → 05 §7); `quasi map --outline --kind` vocabulary gains
`stream` (registered in → 06 §6).

## 2. Obligation families (→ 04 §3b; registered names → 18 §5)

Two registered families with entry kinds (L1 granularity — one parser reads
every area); IDs are `ob-<family>-…`, keyed by structural hash:

| Family (registered) | Entries | Emitted when | What it proves |
|---|---|---|---|
| `delivery-semantics` | `stream-delivery`, `stream-ordering`, `stream-backpressure` | the delivery clauses | per class: `at_most_once` → no-duplication; `at_least_once` → no-loss ∧ (dedup declared or coverage gap); `exactly_once` → no-loss ∧ no-duplication, discharged via declared `dedup by(…)` **or** a registered transport axiom (an exactly-once claim over an unreliable transport *is* an axiom addition — `net_transport_is_lossless` precedent — hence a review event, → 04 §3c). Ordering: `total` = total order preserved end-to-end; `per_key(field)` = FIFO within each key partition (quantified over partitions, Layer S → 04 §3a). Backpressure: `capacity_bound` statically checkable (effect analysis) **and** measured under deterministic sim (the `@budget` check/measure duality, → 11 §4); `on_full: fail .X` → producer `fails` set covers the variant; `block` → scheduler-fairness obligation relative to `Tasks.Deterministic`; `drop` → convergence obligation that dropped events cannot violate the stream's `ensures` |
| `stream-obligation` | `stream-contract`, `stream-law`, `stream-replay` | stream-level requires/ensures, `laws { }`, schema delta | sequence properties over the event trace (`forall e in self : …` — e.g. "every emitted `Placed` is eventually followed by a `Shipped` with the same key"); law-pack membership; **replay determinism** — every V_n event decodes under V_{n+1} to a value satisfying V_{n+1}'s invariants, auto-emitted on any schema change, keyed by (schema_n, schema_{n+1}) hash |

Backpressure is **not** `fails` and **not** `needs` — it is a *capacity
contract* generating obligations, with on-full behavior expressed *through*
the existing effect vocabulary. Unbounded streams are legal but a **named
coverage gap** in `quasi debt` (declared-vs-defaulted is a decision point:
"explicit at decision points, inferred for mechanics", → 10 §0).

**Stream laws** — pack `std.stream.laws` (→ 07 §2 law machinery):
`eventual_delivery` (liveness relative to the fair-scheduler contract),
`replay_safety` (replaying a captured sequence yields the same final state —
composes with the `Stdio.Capture` double-contract precedent),
`duplication_safe` (composes with `@idempotent`), `order_respected`,
`total_emission` (stream totality as a *law*, not a family — keeps the family
count small), `no_silent_drop`. The spec predicate library gains `eventually` /
`followed_by` / `within(Duration)` — a **dependency** on the temporal types
(→ 18 §10e), not a duplication. Tooling: `quasi laws --stream OrderFeed`
extends the existing `laws` verb (`--trait Ord` precedent); `quasi prove
--goals` lists open stream goals with known facts. An `intend { anchor }` block
may cite stream properties ("goal: every placed order ships; anchor:
eventual_delivery holds") — the anchor mechanism (→ 11 §1) makes this a proof
obligation at tier 3+; no new machinery.

**Event-schema evolution:** event types are governed artifacts — the schema
identity hash is the registry unit. Additive: new field **with declared/derived
default** (mirrors the → 17 §3 migrate table); new enum variant (exhaustiveness
is structural, → 10 §7 — wire-level variant additions are safe by construction
when types are shared). Breaking: field removal without a migration mapping,
type change without a `migrate`-style mapping, ghost-invariant strengthening
without proof. Breaking = **review event** + decision-log entry + version-impact
(schema rows in the derivation table, → 11 §2 via → 33-structural-evolution.md).
The event layer **consumes** the persistence lens's `migrate` vocabulary
(→ 26-data-persistence.md) rather than inventing a second one; replay
*determinism* is compiler-owned, *when* to replay production events is harness.

## 3. Drift & coverage (→ 18 §4; L2 — coverage rides debt)

| Flag | Meaning |
|---|---|
| `--stream-delta` | *what changed*: added/removed/retyped streams, delivery-class / ordering / capacity / dedup changes, event-schema deltas classified additive/breaking (breaking flagged as review events) |
| `--stream-drift` | *what diverged*: declared stream properties vs verified/measured behavior (citing store verdicts — test-result, model-check — from deterministic-sim runs, **not** production telemetry, which is harness/observability territory), plus coverage gaps |

Both registered in the → 06 §6 SSOT. **Reuse, don't reinvent:** `--grades`,
`--next`, `--contract-delta`, `--version-impact`, `--intent-drift` compose
unchanged; no new verbs. Coverage rides the debt machinery (L2): per-stream
property set — typed payload, delivery class, ordering, backpressure, dedup,
sequence contract, law pack, deterministic double — scored, trended, and priced
as named gaps ("OrderFeed: no sequence contract; adding `ensures` costs 2
obligations"). Dialect-graded: a `quick`-dialect stream missing clauses is
*legal debt*, not a violation (→ 11 §8). Library-design-rule extension
(→ 07 §5): **every declared stream ships a delivery class, ordering,
backpressure policy, dedup declaration (or explicit `dedup none`), and a
deterministic double.**

## 4. Machine-readable verdicts (L1; → 18 §6)

Drift surfaces use the generic envelope; the area store kind is
**`stream_verdict`** (JSON snake_case / prose kebab-case, L6):

```json
{
  "kind": "drift_verdict",
  "area": "stream",
  "artifact": { "name": "pub service OrderFeed", "hash": "sh-9f2c…" },
  "entries": [
    { "kind": "delivery-class-changed", "change": "at_most_once → at_least_once",
      "review_event": true },
    { "kind": "schema-additive", "event": "OrderPlaced",
      "change": "+coupon: Option<CouponCode> = .None",
      "replay_obligation": "ob-stream-replay-…" }
  ]
}
```

```json
{
  "kind": "stream_verdict",
  "stream": "OrderFeed",
  "identity": "sh-9f2c…",
  "delivery": "at_least_once", "ordering": "per_key(order_id)",
  "backpressure": { "capacity": 10000, "on_full": "fail.Overloaded" },
  "dedup": "by(EventId)",
  "obligations": { "discharged": 4, "open": ["ob-stream-order-1"] },
  "coverage": { "delivery_class": true, "ordering": true, "backpressure": true,
                "dedup": true, "contract": false, "double": false },
  "fixes": [ { "action": "add stream-level ensures for the sequence contract",
               "estimated_obligations": 2 } ]
}
```

All additive → store minor-version bump (→ 06 §2). **`std.stream` doubles**
(→ 18 §10d): `std.stream.InMemory` (bounded buffer; conformance contract
ensures the capacity bound), `std.stream.Replay` (seeded/captured tape —
replayed sequence ≡ recorded; determinism seam mirroring `std.rand.Tape`),
`std.stream.Capture` (assertion sink recording emitted events),
`std.stream.Tape` (the seeded/captured event-sequence type). Each is a `layer`
implementing the stream service — the existing `provide` + double-conformance
proof machinery works unchanged.

## 5. Completeness ladder (L5 — tier × dimension; → 18 §7 `STR1–STR5`)

Cross-cutting column on `quasi check --grades` + `quasi debt`, beside the tier
spine — no new tiers, no parallel axis (the tier correspondence already
exists: delivery clauses ≈ tier-2 promise, stream contracts ≈ tier-3, stream
laws ≈ tier-5):

```
tier1: 62%  tier3: 31%  tier5: 7%  |  stream: STR1 30%, STR2 25%, STR3 15%, STR4 10%, STR5 5%
```

| Rung | streaming (`STR`) |
|---|---|
| 1 | event-typed — `@event` struct/enum with schema-identity hash |
| 2 | delivery-declared — class + ordering + dedup declared |
| 3 | capacity-declared — backpressure contract present |
| 4 | sequence-contracted — stream-level requires/ensures |
| 5 | law-proved — law packs discharged + replay determinism proved |

(Rung names allocated here under the → 18 §7 prefix.) Measured through the
existing debt/coverage machinery (→ 11 §8): `quasi debt` gains a stream
coverage line; `--stream-drift` reports the same per-stream. Streams inherit
the service weight (×3, → 11 §8) since a stream *is* a service. `contracted`-
dialect floor: delivery class + ordering + backpressure + dedup all declared.

## 6. Diagnostic bands (→ 18 §3; assigned once, never reused)

Primary **4050x–4059x** (streaming); dormant fallbacks 51xx, 59xx (promote
only per the → 18 §3b collision-audit convention):

| Code | Diagnostic |
|---|---|
| 4050 | missing `delivers` class (contracted+ requires it) |
| 4051 | missing `orders` declaration |
| 4052 | backpressure undeclared / unbounded without declaration |
| 4053 | `dedup` undeclared under at_least_once / exactly_once |
| 4054 | exactly_once claimed without dedup mechanism **or** transport axiom (axiom addition = review event) |
| 4055 | stream-contract violation (sequence property unproven; causal-trace anatomy, → 11 §12) |
| 4056 | stream-law violation (law-pack obligation open) |
| 4057 | replay-determinism violation on a schema delta |
| 4058 | breaking event-schema change without migration / review event |
| 4059 | ad-hoc `Channel<T>` passing where a declared stream is recommended (lint; `--next` suggests promotion) |

General effect/obligation diagnostics stay in the existing 22xx (effects/
services) and 20xx (obligations) families — the stream family is additive, not
a re-partition.

## 7. Decisions (→ 18 §2, renumbered)

- **D244** — event & stream layer: events = struct/enum + `@event`
  (synthesized envelope + schema-identity hash); streams = `service` extension
  with the `delivers/orders/dedup/backpressure` clause family (fixed order);
  `pub stream` held as the eval-gated alternative (L3).
- **D245** — delivery semantics as declared clauses: closed vocabularies
  (three delivery classes; total/per_key/unordered; by(field)/none; bounded
  capacity + on_full fail|block|drop); backpressure = capacity contract +
  effect, not ambient assumption.
- **D246** — stream obligation families into 04 §3b (`delivery-semantics`,
  `stream-obligation` + entries); liveness relative to the fair-scheduler
  contract; temporal predicate dependency (`eventually`/`followed_by`/
  `within(Duration)`).
- **D247** — event-schema evolution: additive/breaking classification;
  auto-emitted replay-determinism obligations; consumes → 26's `migrate`
  vocabulary; schema rows in the version-derivation table.
- **D248** — streaming CLI/verdict surface: `--stream-delta`/`--stream-drift`
  on `quasi check` (→ 06 §6); `stream_verdict` store kind; `quasi laws
  --stream`; `quasi map --outline --kind stream`; `std.stream` doubles
  (InMemory/Replay/Capture/Tape) + `std.stream.laws` pack.
- **D249** — streaming ladder placement: `STR1–STR5` cross-cutting column
  measured through the debt machinery; no new tiers; `contracted`-dialect
  stream floor.

## 8. Language vs harness (L7)

| Quasi (compiler) | Harness |
|---|---|
| event/stream declarations, clause vocabularies, envelope synthesis | broker/queue selection (which `layer` runs in prod) |
| delivery/ordering/backpressure/dedup clauses → obligations | scaling policy; partitioning beyond the declared key |
| stream contracts, law packs, totality laws | when/what to replay (determinism = compiler; scheduling = harness) |
| schema-evolution classification, replay-determinism obligations | retention policy; dead-letter routing *policy* |
| drift verdicts, doubles, signature files | production telemetry consumption/alerting on stream health |
| stream identity hashing → invalidation graph | orchestrating fleet proof work (→ 11 §6) |

## 9. Worked example (the layer in one file)

```quasi
// src/order/feed.quasi — the event layer, tiers 1→5
#![dialect(contracted)]

@derive(std.Json, Eq, Show)
@event
pub struct OrderPlaced { order_id: UserId, total: Decimal }

@event
pub enum OrderEvent { Placed(OrderPlaced), Shipped(OrderShipped) }

pub service OrderFeed
    delivers  at_least_once
    orders    per_key(order_id)
    dedup     by(EventId)
    backpressure bounded(capacity: 10_000, on_full: fail .Overloaded)
    ensures   { forall e in self : e is .Placed(_) =>
                   exists e2 in self : e2 is .Shipped(_) && e2.order_id == e.order_id }
    laws      { eventual_delivery, replay_safety }
{
    fn emit(event: OrderEvent) -> void fails { Overloaded }
    fn next() -> OrderEvent
}

// consumer: effects-as-services applies unchanged
pub fn summarize(feed: OrderFeed) -> Summary
    needs { OrderFeed, std.sys.Clock }
{ ... }

// test: deterministic double via provide — no broker, no socket
test "replay preserves the contract" {
    provide { std.stream.Replay } {
        // seeded tape ⇒ same interleaving ⇒ contract holds (Tasks.Deterministic pattern)
        ...
    }
}
```

`quasi check --stream-delta` after adding `coupon: Option<CouponCode> = .None`
to `OrderPlaced`: additive classification (+coupon, default declared) +
auto-emitted `stream-replay` obligation (every V1 event decodes under V2
preserving invariants). `quasi debt` reports OrderFeed at full coverage;
`quasi laws --stream OrderFeed` lists the two declared laws with discharge
status.

## 10. Stdlib palette — the frozen surface this layer plugs into

> Consolidated from the phase-0 stdlib-palette lane: **one canonical catalog
> of what the stdlib stub surface *is* at the phase-0 freeze.** The stdlib
> policy (→ 07-stdlib-ecosystem.md) says batteries included, every item
> contract-carrying, every service doubled; the palette is the frozen,
> by-name surface phase 0 (spec & syntax freeze, → 08-roadmap.md) commits to,
> on three axes: **effect vocabulary** — services + deterministic doubles
> (§10.1); **predicate library** — the Layer S user-predicate surface (§10.3,
> → 04 §3a); **guide palette** — the one-screen cards that teach the surface
> (§10.4). At phase 0 the stdlib ships as **stubs**: names, clauses, and
> contracts are frozen (machine-readable signature files, generated +
> CI-checked, §10.5); implementations and double bodies land in phase 1
> (→ 47-preview-phase1.md). One concept, one spelling: the phase-0 glossary
> is the authority (→ 44-glossary.md); where this note and another note
> disagree, the consolidation ledger wins (→ 18-consolidation-ledger.md).
> The streaming layer above is one palette domain: the `std.stream` doubles
> (§4) and the temporal predicates (§2) ride the seams frozen here.

### 10.1 Effect vocabulary — services & doubles

The frozen effects model (→ 03-language-design.md §3, → 44 §2): every
function declares `needs { services }` + `fails { errors }`; tests swap
services with `provide { ... }` — resolution at compile time, no runtime DI,
no mock framework. Naming rule: `std.sys.*` = OS-level services;
`std.<domain>.*` = domain services/helpers. Implementations are
`layer <Service>.<Impl>: <Service>` (→ 10-pseudocode.md §4). Empty
`needs { }` is legal and meaningful — pure.

| Service (palette) | Named doubles (each a tier-3 conformance double) |
|---|---|
| `std.sys.Fs` | `std.sys.MemFs` (in-memory), `std.testing.TempDir` (temp-dir fixture) |
| `std.sys.Clock` | `std.sys.Clock.{Test,Fixed}`, `std.{tasks,sim}.SimClock` |
| `std.sys.Stdio` | `std.sys.Stdio.Capture` (stream-tape record/replay) |
| `std.sys.Env` | `std.sys.Env.Fixed` (fixed-env snapshot) |
| `std.sys.Process` | `std.sys.Process.Scripted` (scripted stdout/exit/timing) |
| `std.sys.Net` | `std.sys.Net.Loopback` (in-process socket pair) |
| `std.tasks.Tasks` | `std.tasks.Tasks.Deterministic` (reproducible concurrency) |
| `std.log.Log` | `std.log.Log.{Null,Capture}` (drop / buffered-sink assertion) |
| `std.rand.Tape` | seeded tape generators — the determinism seam for property tests |

Rules (→ 07 §1/§5, → 44 §2):

1. **Every service has at least one deterministic double** — no service goes
   effect-only without one; doubles ship in phase 1.
2. **Every double is a service with a tier-3 conformance contract** — it must
   satisfy the same `requires`/`ensures` as the real service; the checker
   proves double-vs-service conformance at tier 3+ (→ 04-verification-system.md).
3. **Doubles are standard services, not a framework** — name the double, keep
   the contract; `provide { std.sys.MemFs } { ... }` is the whole test story.
4. **Totality interacts:** a `#[total]` function may not need IO services
   unless marked `#[unconfined]` (→ 04 tier 2).

The phase-0 reference examples exercise exactly this surface
(`examples/cli-service`, `examples/paginate`, `examples/raced-replicas`:
`std.sys.{Fs,Stdio,Net}`, `std.tasks.Tasks`, `std.rand.Tape`,
`std.sys.MemFs`, `std.tasks.Tasks.Deterministic`,
`std.{tasks,sim}.SimClock`) — palette and examples are one set.

### 10.2 Pure helper palette

Everyday pure helpers (→ 07 §1): `std.text`/`std.bytes` (UTF-8 safe,
char-boundary aware), `std.num` (parse/min/max/clamp — `std.num.clamp`),
`Vec`/`Map`/`Set` (+ `OrderedMap`, `SecureMap` for untrusted keys),
`Option`/`Result` with `?`/`??`/`catch`, `std.json` (+ cursor API,
`std.json.decode`), `std.path`, `std.time`, `std.url`, `std.mime`, `std.enc`
(hex/base64), `std.compress.{gzip,deflate,zstd}`, `std.sort`,
`std.sync.{Mutex,SingleFlight,Channel,Waker}`, `std.Redacted`.

Consolidation surfaces (→ 18 §10d) — new stdlib domains, each with a
deterministic double per rule 1 above: `std.flow` (data-transformation
pipelines), `std.feedback` (typed feedback/reward), `std.perf.*`
(performance posture), `std.cost` (economic modeling), `std.quality`
(data-quality dimensions), `std.comm.*` (communication protocols),
`std.a11y` (accessibility/i18n), `std.build.*` (build graph), `std.store.*`
(store access), `std.units` (units/precision), `std.stream` (streaming —
§1–§5 of this note), `std.schedule` (scheduling), `std.tenant`
(multi-tenancy), `std.env` (constrained environments).

Boundary: the palette is the **stdlib core**. First-party packages (UI, SQL,
HTTP, formats, archives, …) live in the same repo and version together but
are cataloged in → 07 §2 — they *consume* the palette, they are not it.

### 10.3 Predicate library — Layer S user predicates

The frozen minimal Layer S grammar (→ 04-verification-system.md §3a) is
first-order + equality + user-defined predicates, quantifiers, induction over
declared datatypes; decidable-ish fragments map straight to SMT (Z3-style)
for auto-discharge. The palette's predicate surface:

- **Spec types:** `Int` (the numeric spellings `u64`/`i64`/`u32`/`i32`/`u8`/
  `usize`/`isize` all map to `Int`), `List` (inductive datatype
  `nil | cons(item, next)`), `Bool`/`bool`.
- **Quantifiers:** `forall x: T. …`, `exists x: T. …` (binder names are
  capture-safe; the encoder renames binders as needed).
- **Core predicate library** — declared with **structural defining axioms**,
  so quantifier-free and constructor-level goals auto-discharge:
  `length`, `append`, `take`, `nth`, `head`, `sorted`, `mem`. (`nth` is
  total: the index clamps at the empty-list default.)
- **Division:** `a / b` encodes as Euclidean `qdiv` with per-occurrence
  quotient/remainder instance axioms (`a = q*b + r`, `0 <= r < |b|`, guarded
  by `b != 0`) — Z3's built-in `/` is uninterpreted (measured).
- **Extension rule:** an unknown application name becomes an uninterpreted
  function symbol — extend the library by *declaration* (with defining
  axioms), never by naming convention.
- **Induction:** datatype induction over declared datatypes (the `List`
  nil/cons step cases are the shape the corpus exercises); deep induction
  goals may fall to manual proof (Layer D depth, → 04 §3a).
- **Domain additions ride existing seams:** the temporal predicates
  `eventually` / `followed_by` / `within(Duration)` (§2 of this note) are a
  **dependency** on the temporal types (→ 03 §10e), not a duplication.

Corpus coverage requirement: arithmetic, quantifier, datatype-induction, and
predicate-library cases must all be represented across the 30-contract
Layer-S corpus (→ 51-corpus-guide.md, → 08-roadmap.md); per-fragment
decidability is recorded per contract in `corpus/layer-s/MANIFEST.md`.

### 10.4 Guide palette — one-screen cards

Every surface area ships a `quasi guide <topic>` card — offline, one screen
(→ 05-agent-workflow.md §7, → 07 §4). The phase-0 card set is 16 cards at
`guides/NN-<topic>.md` (the roadmap requires ≥ 15 topics incl. proofs, →
08-roadmap.md / → 44 §5):

| Card | Palette slice it teaches |
|---|---|
| `01-language` | item kinds + slot pattern — where stdlib items are declared |
| `02-ownership` | linear-by-default values crossing service boundaries |
| `03-effects` | §10.1 surface: needs/fails/provide, doubles, QUASI22xx codes |
| `04-bytes` | byte-level data + encodings (`std.bytes`, `std.enc`) |
| `05-packages` | the module/manifest model the palette lives in (`package.quasi`) |
| `06-concurrency` | structured scopes + `Tasks.Deterministic` |
| `07-testing` | property tests, seeds, `std.rand.Tape`, doubles |
| `08-ui` | first-party UI surface (packages, not std core) |
| `09-perf` | `std.perf.*` posture + budget vocabulary |
| `10-ffi` | service boundaries crossing FFI |
| `11-style` | formatting / canonical-form rules |
| `12-naming` | no-stutter names (`csv.parse`), `as_`/`to_`/`into_` conventions |
| `13-traps` | common agent mistakes on the palette |
| `14-upgrading` | contract-derived versioning + migration |
| `15-proofs` | tier ladder + Layer S predicates in contracts |
| `16-signature-files` | the stub-surface format spec (§10.5) |

Discovery commands: `quasi guide std` (everyday signatures, exact),
`quasi map --sig 'std.*<kw>*'` (matching records across std + loaded
packages), `quasi show --docs SYM` (definition + docs + callers).

### 10.5 What every palette item ships

The stub-surface promise (→ 07 §1/§5, guides/16-signature-files.md):

1. **Exact signature** — machine-readable sig file (`std.sig`), generated
   from the store, committed, versioned with the compiler, CI-checked.
2. **Docs** — one-line `///` doc rides in the sig record.
3. **Contract** — tier-3 minimum (`requires`/`ensures` in Layer S).
4. **Law pack** where applicable (trait/service laws; the `laws` first-party
   package, → 07 §2).
5. **Test double** where the item is a service (§10.1 table).

Phase-0 posture: items ship as **frozen-name stubs** — signature, clauses,
and contract text are the freeze; bodies + doubles land in phase 1
(→ 47-preview-phase1.md). Extending the palette: a new stdlib domain enters
through the consolidation surfaces (§10.2) with a deterministic double;
naming is no-stutter (→ 49-naming-conventions.md); dialects stay
`quick`/`contracted`/`proved` (→ 44 §4); weakening a contract or adding an
axiom is a review event (→ 04 §3c, `quasi check --contract-delta`).

## See also

- → 26-data-persistence.md (event schemas consume the schema/migrate vocabulary;
  a stream is an unbounded `Stream<T>` shape) · → 29-governance-audit.md
  (breaking schema change = governance review event) ·
  → 30-query-access.md (`reads Stream.events` point-in-time queries)
- → 03-language-design.md (effects/services) · → 04-verification-system.md
  (obligation pipeline) · → 06-compiler-architecture.md (store, invalidation,
  CLI) · → 07-stdlib-ecosystem.md (doubles, law packs)
- → 42-concurrency-task-model.md (`on_full: block` cites Tasks.Deterministic;
  cancellation runs errdefer) · → 41-scheduling-automation.md (replay
  scheduling) · → 18-consolidation-ledger.md (SSOT)
- → 44-glossary.md (frozen effects & doubles vocabulary, §10.1) ·
  → 47-preview-phase1.md (what the stubs become, §10.5) ·
  → 49-naming-conventions.md (palette naming rules) ·
  → 50-quickref.md · → 51-corpus-guide.md (palette corpus coverage, §10.3)
- guides/03-effects.md · guides/16-signature-files.md — cards for the palette
  surface (§10.1, §10.5)
