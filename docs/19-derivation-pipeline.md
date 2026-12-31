# Quasi: Derivation Pipeline

Thesis: **derivation is a first-class pipeline stage, not an attribute afterthought.**
Every `@derive` is a *declared family* with a version and a generation contract;
every derived item is a *store-first-class artifact* with derivation-hash identity;
every source edit re-derives only the invalidated derivations (< 1 s thesis); every
regeneration that would weaken a contract is a *review event*, never a silent swap.
Quasi already owns the *mechanisms* (`@derive` usage → 03 §7, the fixed derive
table → 10 §10, the slot pattern → 10 §2); this note adds the **unifying named
layer** — declare → generate → verify → keep-in-sync — that makes derivation
checkable, cacheable, and drift-verifiable. In the stage-0 host the four stages
land in the crate pipeline — `quasi-parse` → `quasi-hir` → `quasi-mir` →
`quasi-codegen`, with `quasi-prove` + `quasi-store` as the verify and
keep-in-sync engines (§10; → 06 §9a, → 15 §3–4).

Ledger ground: → 18-consolidation-ledger.md — L1 (generic verdict envelope),
L3 (16 base kinds; `derive` is a support form, not a kind), L4 (zoned clause
order), L5 (tier × dimension ladder), L6 (naming + drift family), L7 (compiler,
not platform); decisions **D179–D185** (§2b, renumbered from D164–D170).

## 1. Premise — what the KB has, what it lacks

| KB has (landed) | KB lacks (this note designs) |
|---|---|
| `@derive` usage + fixed derive table (→ 03 §7, → 10 §10) — the *mechanism* | No **declaration** mechanism for derive families: no version, generates-list, family-level law, config |
| "Invariants transfer" (→ 10 §10 r2, → 07 §5 r4) — one sentence | No named **generation-contract obligation families**; no entry into the 04 §3b pipeline |
| Store + invalidation graph (→ 06 §2–3) | Derived items not store-first-class: no derivation verdict kind, no derive node in the invalidation graph |
| Drift-family CLI convention (L6, → 06 §6) | No derive-staleness/regression drift surface; no drift-state vocabulary |
| Byte-identical rebuild goal (→ 06 §5) | No derivation **determinism** rule: no derive cache key, no byte-stable-output requirement |
| Ladder + debt machinery (→ 04, → 11 §8) | No derivation completeness column; `--grades`/`--next` never count derived items |

Distinction the layer must establish — **declared derivation vs ad-hoc codegen**:
declared derivation (`derive` family + `@derive`) gets a derivation verdict,
derivation-hash identity, drift tracking, and derive obligations; ad-hoc codegen
(handwritten `impl`/`layer`, compile-time execution → 06 §4) gets ordinary checks
(contract/totality/type) but no derivation verdict — *unless* it fills a family
slot, in which case the family laws apply regardless of writer.

## 2. Language surface

### 2a. `derive FamilyName { … }` — slot-pattern support form

`derive` joins the support-form set (`impl`/`layer`/`use`/`plugin`/`tenant`/
`boundary`, ledger L3) — a **generation template + contract declaration**: no
runtime interface (so not `trait`), no effects (so not `service`), therefore not
a 17th base kind (L3 growth rule: one new base kind per lens only if no existing
construct expresses it). Fixed slot order (low entropy, mirrors → 10 §2):

```quasi
derive csv.Row {
    version   : "1.0"                        // family version — part of the derivation hash
    generates : encode, decode, wire_types   // named generated-surface slots
    establish : {                            // generation-contract laws (Layer S, → 04 §3a)
        decode(encode(x)) ≡ x                //   wire round-trip law
    }
    requires  : std.text                     // families this derive assumes
    config    : delimiter: char = ','        // annotation knobs with defaults
    floor     : contracted                   // min dialect for generated code
    emit      : store                        // store | source (default: store)
}
```

### 2b. Built-ins become first-party families

The → 10 §10 table (`std.Json`, `Eq`, `Show`, `Hash`, `Copy`, `Drop`,
`cli.Command`, `http.Api`, `sql.Row`) stops being a privileged list and becomes
*examples* of the declaration form, shipped in std (batteries-included).
`@newtype` (→ 11 §9) is formalized as a built-in family
(`newtype.SelfExplanatory`; establish = constructor establishes the invariant +
law membership). `@ffi`/`@export` absorbed as built-in families (`ffi.In`/
`ffi.Out`; establish = foreign contract is an axiom, → 10 `axiom`, →
25-ffi-interop.md). New families named per the `std.<domain>.*` no-stutter
convention (→ 07): `csv.Row`, `protocol.Loopback`, `ui.Accessible`,
`telemetry.Span`.

### 2c. Composition rules

1. **Commutative by default** — `@derive(A, B, C)`: each derive adds its own
   generated surface; list order = expansion order (readability only).
2. **`requires` is checked** — an undelivered required family → diagnostic
   (QUASI3402); required families must also be derived on the same item.
3. **Handwritten overrides derived; laws bind regardless** — a hand-written
   `encode` wins (derived skipped, recorded in the verdict), **but** the family's
   `establish` laws apply to the *surface*: a hand-written `decode` that breaks
   round-trip fails the same obligation. Derivation produces the surface; the
   family owns the law.
4. **Config is part of identity** — `@derive(std.Json(style: "camel"))`: config
   values enter the derivation hash; a config change re-derives.
5. **Dialect** — derived code follows the source file's dialect; `floor` sets
   the minimum. Escalation is additive (→ 10 §14 r4): `quick` may trap;
   `contracted`/`proved` make totality a proof obligation.

### 2d. Worked example

```quasi
// src/page/row.quasi — family declaration, application, zoned contract (L4 order)
derive csv.Row {
    version   : "1.0"
    generates : encode, decode, wire_types
    establish : { decode(encode(x)) ≡ x }
    requires  : std.text
    config    : delimiter: char = ','
    floor     : contracted
    emit      : store
}

@derive(csv.Row, std.Json)
pub struct Row {
    title: str,
    page:  u64,
    ghost in_page: { page > 0 },              // ghost invariant survives derivation
}

pub fn row_loader(path: str) -> Row
    intend   { goal: "one CSV row in, one validated Row out" }
    requires { std.sys.Fs.readable(path) }
    ensures  { result.title.len() > 0 }       // family establish carries page > 0
    needs    { std.sys.Fs }
    fails    { Malformed, std.sys.IoError }
{
    csv.parse_one(path)?                      // decode slot: re-establishes in_page
}
```

Generated slots are emitted as regular items (fn/struct/impl — "generated code
is first-class Quasi", → 10 §10 r1) and addressable as `<SourceItem>.<slot>`
(`Row.encode`, `Row.wire_types`); provenance is **store-recorded, not source
syntax** — inspect via `quasi show`/`quasi map --derived`.

## 3. Obligation families (→ 04 §3b step 2; structural-hash identity)

Two named families enter the pipeline (ledger §5 registry), each keyed by a
**derivation hash** reusing the 04 §3b step 5 structural-hash machinery verbatim:

```
derive#( source_item_structural_hash, family_name@version, config_hash, solver_version+config )
```

| Family (ledger §5) | What generated code must establish | Facets | Dependency set (hash keys on) |
|---|---|---|---|
| `derive-contract` | per source invariant, the generated constructor/decoder **establishes** every ghost field / refinement predicate (or fails); generated impls satisfy **trait laws + family `establish` laws** (`Eq ⟺ Hash`, `Ord` laws, round-trip laws); the source's **totality/dialect promise** holds (`#[total]` source ⇒ generated total; panic-set discharge if `#[never_panics]`) | establish · satisfy · total | source item MIR subgraph + family statement + cited law text + solver version/config |
| `derive-composition` | composition invariants: multi-derive commutativity, `requires` delivered on the same item, handwritten-override legality, config identity stable across regenerations | compose | family set + config hashes + item declaration hash |

Obligation IDs are `ob-derive-…` (ledger §5 naming rule). Heavy proofs dispatch
to the async track (→ 04 §3b step 6). **The invalidation graph (→ 06 §3) gains a
derive node**: an edit to `Row` re-derives only `Row`'s derivations, not the
package (the incremental thesis, < 1 s); a family version bump re-keys verdicts
exactly like a solver upgrade re-proves (→ 04 §3b step 5). The phase-0 spike
measured this exact machinery — obligation identity = structural hash of
statement + dependency set + solver config; after a single contract edit,
**56 ms** re-prove with 31 of 33 verdicts cached and **97.0%** auto-discharge
(`spikes/reproof/README.md`; gates → 08) — so the derivation hash rides a
*measured* incremental mechanism, not an assumed one.

## 4. Drift & coverage (ledger L2, §4)

**Flags for change detection** on `quasi check` (L6 drift pair — registration in
06 §6 mandatory) + the already-registered inspection flags (ledger §4b):

| Flag | Role |
|---|---|
| `--derive-delta` | *what changed*: stale/regressed/orphaned derivations + regeneration review events. Fails CI on regression (same posture as `--contract-delta`). Triggers re-derivation of stale items automatically. |
| `--derive-drift` | *what diverged*: declared family slots vs actual generated surface (handwritten-override divergence, config drift between annotation sites) |
| `--derive` / `--derives` | inspection (registered, ledger §4b): per item — which families derived, open derive obligations, emit mode, drift state |

**Drift states** (the pipeline's freshness contract):

| State | Fires when | Handling |
|---|---|---|
| `fresh` | source + family + config hashes match the verdict | none |
| `stale` | source changed, no re-derivation | auto-regenerate — pipeline stage inside `check`/`build` |
| `regressed` | re-derivation changes output or **weakens** a contract/law | **review event** — diff annotation + `--derive-delta` + decision-log entry (→ 11 §5) |
| `orphaned` | family removed or upgraded beyond support | flag for family migration (QUASI3422) |

Regeneration is **a pipeline stage inside `check`/`build`, not a separate verb**
— like obligation generation, automatic and incremental; it writes to the
*store* (`quasi-store` — content-addressed verdicts, → 06 §2), not source files
(respects 05 §3 "never edit files"); `emit: source` is the opt-in for teams
wanting checked-in generated code. Coverage rides the debt
machinery (L2 — no dedicated coverage flag): **derivation-debt** = weighted
fraction of derived surface with unproven `derive-*` obligations, folded into the
verification-debt score (→ 11 §8); weights inherit from kind (fn ×2, service ×3);
trend via store verdicts; `--next` proposes the cheapest derivation close ("add
`@derive(Eq)` to `Row` — 1 obligation, auto-dischargeable").

## 5. Machine-readable verdicts (ledger L1, §6)

Generic envelope (L1): `delta_verdict` / `drift_verdict`, payload `{ area,
artifact, entries }` — `area: "derivation"`; per-artifact granularity via
`entry.kind`, so one parser reads every area. Store verdict kind (ledger §6b):
**`derive_verdict`** — written by the pipeline to the content-addressed store
(`quasi-store`; `~/.cache/quasi`, → 06 §2), queryable with `--json` like every
other verdict kind; keyed by derivation hash; records source symbol +
structural hash, family `name@version` + config hash, generated surface (symbols
+ hashes), obligation IDs discharged/open, output hash (determinism audit),
drift state + emit mode:

```json
{
  "kind": "derive_verdict",
  "schema_version": "1.0",
  "artifact": { "name": "Row", "hash": "9c1e…" },
  "entries": [
    {
      "kind": "derivation",
      "family": "csv.Row@1.0",
      "config_hash": "a7f2…",
      "generates": ["Row.encode", "Row.decode", "Row.wire_types"],
      "obligations": { "discharged": ["ob-derive-41b2…"], "open": [] },
      "output_hash": "e83d…",
      "drift_state": "fresh",
      "emit": "store"
    },
    {
      "kind": "derivation",
      "family": "std.Json@1.0",
      "config_hash": "11aa…",
      "generates": ["Row.to_json", "Row.from_json"],
      "obligations": { "discharged": [], "open": ["ob-derive-9f04…"] },
      "output_hash": "b2c7…",
      "drift_state": "stale",
      "emit": "store"
    }
  ]
}
```

Naming (L6): JSON `kind` snake_case, prose kebab-case ("derive verdict"),
one-to-one hyphen↔underscore mapping. **Check/measure split** (→ 11 §4 duality):
**check** = static derivation verification (the `derive-*` obligations over MIR);
**measure** = reproducibility/determinism audit — re-derive and byte-compare
output hashes; report derivation cost (generation time, artifact size,
obligation count per derive) within `--derives`.

## 6. Completeness ladder — cross-cutting column (ledger L5)

Derivation gets **no new rung set** — it is a cross-cutting dimension over the
existing axes (the fold precedent, L5 tier × dimension):

- **Column** (proposed `DRV1–DRV4` for §7 registration, collision-audited):
  `DRV1 declared` (family + `@derive` applied) → `DRV2 contracted` (establish
  laws declared) → `DRV3 deterministic` (byte-stable audit passes) → `DRV4
  drift-guarded` (`--derive-delta`/`--derive-drift` enforced; all fresh).
- **Reporting shape** (L5): `tier1: 62%  tier3: 31%  tier5: 7%  |  drv: DRV1 8%,
  DRV2 44%, DRV3 31%, DRV4 17%` — the tier ladder stays the spine; a derived
  item's tier = max tier of its `derive-*` obligations.
- Derived public-surface items **inherit completeness obligations** — a derived
  router/client cannot be "less complete" than the source service; counted in
  `--grades`/debt at their kind's weight. **cfg axis**: `config` + `floor` +
  `emit`.
- **Hot-reload** (→ 17): derived items are reload-table eligible; `swap-ready`
  keyed by `(derivation hash, content hash)`; a derived change altering a public
  contract is a contract-delta review event, additive regeneration
  auto-swappable.

## 7. Diagnostic bands (ledger §3b)

Band **34xx — derivation & concurrency**, sub-band split: **340x–343x
derivation/codegen** (344x–349x concurrency, → 42-concurrency-task-model.md).
Codes assigned once, never reused (→ 05 §4.1); each documented in its guide
card; causal-trace anatomy (→ 11 §12).

| Sub-band | Topic | Example codes |
|---|---|---|
| 340x | declaration & registry | 3401 unknown/undeclared derive family · 3402 `requires` unsatisfied / conflicting config · 3403 family-version drift (verdict keyed to old version) |
| 341x | generation contracts | 3410 invariant not established by generated code · 3411 family/trait law violated (incl. handwritten override) · 3412 generated code fails `quasi check` (not first-class) |
| 342x | drift & staleness | 3420 stale derivation · 3421 regressed (re-derivation weakens contract — review event) · 3422 orphaned (family removed/upgraded) |
| 343x | determinism & reproducibility | 3430 non-deterministic derivation (byte-unstable) · 3431 reproducibility-audit failure |

## 8. Decisions (ledger §2b — renumbered)

| # | Decision |
|---|---|
| **D179** | **Derive-family declaration form** — `derive FamilyName { version / generates / establish / requires / config / floor / emit }` as slot-pattern support form; built-ins (`std.Json`, `Eq`, `Show`, `Hash`, `Copy`, `Drop`, `cli.Command`, `http.Api`, `sql.Row`, `newtype.SelfExplanatory`, `ffi.In`/`ffi.Out`) are first-party declarations — examples, not a privileged list. |
| **D180** | **Derive composition rules** — commutative by default; `requires` checked; handwritten overrides derived but family `establish` laws bind the surface regardless of writer; config is part of derivation identity; declared-derivation vs ad-hoc-codegen distinction. |
| **D181** | **Generation-contract obligation families** — `derive-contract` / `derive-composition` enter 04 §3b; derivation-hash identity `(source_hash, family@version, config_hash, solver+config)`; derive node in the 06 §3 invalidation graph. |
| **D182** | **Derived-artifact store & drift** — `derive_verdict` kind; drift states fresh/stale/regressed/orphaned; `--derive-delta` + `--derive-drift` (+ registered `--derive`/`--derives`) in 06 §6; regeneration is a check/build pipeline stage; `emit: store\|source`. |
| **D183** | **Derivation determinism & reproducibility** — same source + family version + config ⇒ byte-identical output; determinism audit = re-derive + byte-compare; no time-dependent data in output except via declared config; composes with the 06 §5 byte-identical rebuild goal. |
| **D184** | **Derivation ladder fold** — no new rung set; `DRV1–DRV4` cross-cutting column (proposed §7); derivation-debt folded into the 11 §8 verification-debt score; derived items counted in `--grades`/`--next`/debt; derived surface inherits completeness obligations. |
| **D185** | **Verdict-kind naming convention** — prose kebab / JSON snake, one-to-one mapping; reconciles `test-result` ↔ `test_verdict` drift; registered in 06 §2 / 05 §4.2 (landed as ledger L6). |

## 9. Language-vs-harness boundary (ledger L7)

| Compiler (Quasi) declares & checks | Harness decides & orchestrates |
|---|---|
| `derive` family declaration + slots | which families/configs to apply per item |
| generation pipeline: generate → obligation → verdict → store | when to regenerate (CI cadence, retry policy) |
| derivation hash, drift detection, determinism rules | drift-response policy (auto-regen vs flag-for-review) |
| `--derive-delta`/`--derive-drift`/`--derives`; `derive_verdict` | approval flows for derived-surface changes (compiler records review events; harness decides) |
| 34xx band; debt/grades integration | custom codegen style preferences (per-package config policy) |

Rule of thumb: the compiler answers *"is this generated code correct,
contract-satisfying, and in sync?"*; the harness answers *"what should the agent
do about it?"*.

## 10. Phase-0 crate mapping — where the layer lands

The stage-0 host is a cargo workspace of **eight crates — one per pipeline
stage** (→ 06 §9a, → 15 §3–4). The derivation layer adds **no new crates**: it
is a pipeline stage that fills the existing boundaries, so the declare →
generate → verify → keep-in-sync lifecycle maps onto the scaffold crates as
follows (all eight are stage-0 scaffolds today — §2–§6 define what gets wired
into each seam):

| Lifecycle stage | Stage-0 crate | What lands there |
|---|---|---|
| **declare** | `quasi-parse` | `derive FamilyName { … }` parses as a slot-pattern support form (§2a); generated slots are ordinary items (§2d) |
| | `quasi-hir` | Family names resolve against the derivation registry; `requires` delivery + config normalization (§2c) — resolved names, effects, ownership facts (→ 06 §9a) |
| **generate** | `quasi-codegen` | Generated slots emitted as first-class items; `emit: store\|source` (§4); backend targets per 06 §4 (native / wasm / gpu) |
| **verify** | `quasi-mir` | `derive-contract` / `derive-composition` obligations generated over the MIR subgraph — structural-hash identity (§3; MIR is the contract/proof substrate, 06 §1) |
| | `quasi-prove` | Z3 auto-discharge of derive obligations; proof-object IR; open-goal printing (`quasi prove --goals`, 06 §3) |
| **keep-in-sync** | `quasi-store` | `derive_verdict` records keyed by derivation hash; drift states fresh/stale/regressed/orphaned; the derive node in the invalidation graph (§4–§5; → 06 §2–3) |
| | `quasi-cli` | Regeneration as a `check`/`build` pipeline stage (§4); `--derive-delta` / `--derive-drift` / `--derive` / `--derives` in the verb registry (→ 06 §6) |
| **inspect** (cross-cutting) | `quasi-cli` + `quasi-lsp` | `quasi show` / `quasi map --derived` and editor services address derived slots as `<SourceItem>.<slot>` (§2d) — provenance is store-recorded, never source syntax |

Two phase-0 facts keep the mapping honest:

- **Scaffolds, not implementations.** Every crate is a stage-0 scaffold today
  (→ 15 §3; e.g. `quasi-parse` ships a `scaffold()` stub). The derivation layer
  is the *design layer* those scaffolds fill — the crate boundaries already
  anticipate it, so wiring `derive` in touches no existing seam.
- **Host-independent by construction.** The store schema and proof IR are plain
  serde/JSON data (→ 15 §4, §6 guardrail), so `derive_verdict` — a
  JSON-documented, `schema_version`-carrying record (§5) — stays portable
  across the self-hosting stages; the porting order (→ 15 §4 P2-8) makes store
  and parse data-first, so derivation verdicts round-trip before behavior ports.

The incremental thesis is measured, not assumed: the phase-0 reproof spike
(`spikes/reproof/`) verifies the same obligation-identity machinery —
structural hash of statement + dependency set + solver config, cache-hit
re-prove after a single edit — at **97.0% auto-discharge** (32/33 obligations,
≥ 60% gate) and **56 ms re-prove** (< 1 s gate; `spikes/reproof/README.md`,
gates → 08). Derivation hashes re-key verdicts exactly like that machinery
re-proves (§3), so the < 1 s re-derivation budget inherits a proven mechanism.

## See also

- → 18-consolidation-ledger.md (L1/L3/L4/L5/L6; D179–D185; §3b 34xx; §4b `--derive`/`--derives`; §6b `derive_verdict`)
- → 04-verification-system.md §3b (obligation pipeline), → 06-compiler-architecture.md §2/§3/§6/§9a (store, invalidation, CLI registry, phase-0 crate pipeline)
- → 15-rust-bootstrap.md §3–4 (stage-0 host; crate pipeline + porting order), → 10-pseudocode.md §10 (metaprogramming — derive table becomes declaration examples), → 03-language-design.md §7
- → 22-macro-system.md (macro-vs-derive-vs-template triad), → 17-hot-reload.md (swap-ready gate composition)
- → 11-new-ideas.md §8 (debt machinery), → 12-glossary.md (derivation, family, drift state)
- `spikes/reproof/README.md` — measured incremental-reproof gates (97.0% auto-discharge, 56 ms re-prove) backing the < 1 s derivation thesis
