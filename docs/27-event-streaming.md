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
