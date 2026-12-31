# Quasi: Structural Evolution

**Thesis: structural evolution is how code's *shape* changes while its behavior
contracts are preserved** — declared as operations, checked as equivalences,
recorded as verdicts, drift-audited. Two halves, one note: *refactoring*
(intra-codebase shape change — ops, sessions, equivalence classes) and
*versioning* (change over time — stability levels, deprecation, evolution
modes, preservation facts). Both feed the same evolution-drift machinery.
Distinct from data-persistence (→ 26-data-persistence.md — schema/migration),
hot-reload (→ 17-hot-reload.md — live-heap evolution), and package-level
versioning (→ 21-distribution-registry.md); composes with each at named seams.

Boundary rule (L7): Quasi owns *"is this structural change behavior-preserving,
contract-preserving, drift-verifiable?"*; the harness owns *"which refactor,
when, in what order?"*. Same boundary template as fleet verification (→ 11 §6):
compiler supplies mechanism, harness drives strategy.

## 1. Language surface — the `refactor` kind

New base kind (L3; slot pattern 10 §2: `attributes → keyword → name →
structure`). A refactor **session** = ordered ops + cumulative equivalence
record. Optional in-source; the store-only inferred path needs zero syntax.

```quasi
refactor "page-split" {
    goal: "separate routing from pagination math"        // why — feeds decision log (11 §5)
    rename   PageApi.page => route_page                  // op 1: identifier level
    extract  paginate_rows from route_page               // op 2: decomposition level
    move     paginate_rows => page.api                   // op 3: placement level
    retype   id: u64 => UserId                           // op 4: type level
}
```

- Keyword `refactor`, name slot = string (mirrors `test "name"`), body = one
  op per line (grammar: one statement per line, shallow nesting).
- **Closed op-verb vocabulary (7)** — low choice entropy: `rename`
  (identifier), `extract` (decomposition), `inline` (absorption), `split`
  (partition), `merge` (union), `move` (placement), `retype` (type).
- Each op may carry a **`class:` slot** (equivalence classification, §2).
  Omitted → compiler proposes, author confirms (the `@newtype` "derive asks"
  pattern, 11 §9).

Two placement forms, one artifact: **store-only (default, zero ceremony)** —
the compiler infers ops from the structural diff (mechanical HIR/MIR
comparison) and records `refactor_op` auto-recorded like contract deltas;
**in-source session (optional)** — for sessions worth documenting in the diff.
Declared vs ad-hoc: an *ad-hoc edit* is any structural change with no
author-declared `class:`; the compiler still records the inferred op + proposed
class. The drift flag reports declared-vs-inferred divergence.

## 2. Structural-equivalence classes

Canonical vocabulary (3), **maximal-delta semantics** (`api ⊃ contract ⊃
behavior`):

| Class | Meaning | Routes to |
|---|---|---|
| `behavior` | structure changes; contracts AND public API unchanged | 11 §2 PATCH row ("no contract delta") — the op record is the evidence the PATCH bump is justified |
| `contract` | `requires`/`ensures`/`needs`/`fails`/laws/axioms changed | `--contract-delta` review events (03 §5, 04 §3c) |
| `api` | public surface changed (item set, signatures, exports, module paths) | `api-diff.txt` / `--version-impact` (→ 21-distribution-registry.md) |

`class:` is a **declared classification that is CHECKED, not assumed**: the
compiler diffs the structural change and refuses a class the delta doesn't
support (mismatch → QUASI2720). Visibility-sensitive proposal rule:
public/`@export` surface touched → propose `api`; private-only → propose
`behavior`; the author may declare lower only if the delta supports it.
## 3. Obligation families — structural equivalence

Ledger §5 registers **`structural-equivalence`** entering the 04 §3b pipeline
with structural-hash identity (06 §3). Four check facets:

| Facet | Proves | Substrate |
|---|---|---|
| signature-equivalence | after-signature implies before: types, effects, totality attributes preserved OR deliberately changed-and-classified | MIR (06 §1 trust hinge) |
| contract-equivalence | before's `requires`/`ensures` preserved-or-strengthened (for `behavior`); weakening routes to `--contract-delta` | store contract-diff (03 §5) |
| callsite-equivalence | every caller of a renamed/moved/retyped symbol resolves to the same semantic target; no dangling caller proofs | invalidation graph (06 §3) |
| law-equivalence | trait laws + ghost invariants of touched types re-established (extends ghost-invariant-re-establishment, 10 §3) | MIR + law packs (07 §2) |

Identity machinery, extended don't-invented: an **item structural signature** =
HIR/MIR shape (kind, name, signature types/effects/totality, clauses, body
structure), hashed. A **`refactor_op` record** is keyed by
`(before_hash, after_hash, op_verb, class)`. The invalidation graph gains a
**refactor node kind**: applying a refactor invalidates obligations by the op's
dependency set — same semantics as any edit, but the record ties the
invalidation to a declared transformation. Payoff: re-running the same refactor
(e.g. on a branch) hits **cached equivalence verdicts** — content-addressed, no
re-proof; a session's cumulative record = a chain of op records, answering
*"is this session's final shape equivalent to its initial shape, and in which
class?"* as one queryable fact.

## 4. Sessions & composition

- **Sessions as ordered artifacts:** a session is an ordered op list with a
  cumulative equivalence record — each op's equivalence obligation chains
  (op *n+1*'s before-signature = op *n*'s after-signature); the session's final
  shape is checked equivalent to its initial shape **in the declared class**,
  as one queryable fact.
- **Commutativity is a store-recorded per-op-pair property, not a theorem:**
  disjoint ops (disjoint symbol sets) commute trivially; overlapping ops are
  order-dependent and the session **fixes the order**. Commutativity matters
  only for parallel sessions (fleet) or harness reordering — an optimization
  record, never a correctness requirement.
- **Atomicity:** a partial refactor (session declared, fewer ops applied) = a
  coverage gap, detected by `--refactor-drift` as "incomplete session"
  (QUASI2721). Mirrors 04 §3c review events + 11 §8 named gaps.
- **Boundary composition** (hot-reload / migration seam): when a refactor
  crosses a runtime/schema boundary, the equivalence obligation set **extends**
  — the compiler *detects* the crossing (is the symbol `@hot`? does it carry
  `@derive(sql.Row)` / persisted fields?) and adds the migration obligations:
  - `split`/`merge`/`retype` on a `@hot` type → must carry a `migrate` contract
    (10 §17, → 17-hot-reload.md); the equivalence record references it;
    `quasi hot --check`'s swap-ready verdict consumes the refactor equivalence
    record.
  - refactor changing a persisted schema → must reference a schema-migration
    plan (→ 26-data-persistence.md); the equivalence record links it.

## 5. Versioning fold — how code changes over time

Per ledger §9 (fold map), versioning integrates into this note + 11 §2
(contract-derived versioning) + 07 §3 (pkg lifecycle). Phase-0 anchors these
folds concretely: the repo's own canonical version line is `0.1.0-alpha`
(`VERSION`, SSOT), release channels and the tag scheme live in
`RELEASE.md` §1–§2 (nightly/canary/alpha/beta/stable; tags
`v0.<phase>.0-<channel>.<n>`), and the deprecation rules this fold's
`#[deprecated]` anchors are specified in 45-deprecation-policy.md. Five
constructs, all attributes/blocks inside the slot pattern — per L4, `evolve`
and `since` land as **attributes**, not `fn` clauses:

**(1) Stability levels — `#[stable(level)]`** (promise attribute;
change-tolerance promise parallel to `#[total]`):

```quasi
#[stable(experimental)]            // shape may change freely; no compat promise
pub fn paginate(...) -> ...

#[stable(beta)]                    // additive only; weakening = review event (default for pub items)
pub trait Store { ... }

#[stable(locked)]                  // signature frozen until next MAJOR; change = MAJOR
pub struct Row { id: u64, title: str }
```

The checker holds the item to its level: `locked` refuses signature/shape
change without a MAJOR-equivalent delta; `beta` allows extension, flags
weakening as review event (rides `--contract-delta`); `experimental` is free.
Item-level companion to D10's "no back-compat before 1.0". The three levels
mirror the `RELEASE.md` §1 channel ladder at item scope: `experimental` ≈
pre-channel freedom (nightly/canary — floating builds, no stability promise),
`beta` ≈ the additive promise carried by alpha/beta cuts, `locked` ≈
stable-channel semver semantics (from 1.0 on, phase 4c). Promotion between
channels stays a harness event (RELEASE.md §3) — the attribute only fixes
each item's change-tolerance floor.

**(2) Code-level deprecation — `#[deprecated(...)]`** (semantics attribute;
complements catalog `pkg deprecate`, doesn't replace it):

```quasi
#[deprecated(since: "2.3.0", successor: Store.get_v2, note: "returns typed value")]
pub fn get_legacy(key: str) -> Option<Vec<u8>> { ... }
```

Fixed slots `since`/`successor`/`note`, mirroring `@budget(key: value)`.
`quasi lint` warns on use; the verifier checks successor existence +
conformance + lifecycle. Deprecation becomes a compile-time fact an agent can
grep, not just a catalog annotation. The full policy — the three-stage
lifecycle (Mark → Keep → Remove), the ≥ 2-minor keep window on the stable
channel and its pre-1.0 relaxation (successor + `note` still required,
QUASI2310 if absent), and the channel mapping for derived bumps — lives in
45-deprecation-policy.md; this attribute is its compile-time anchor
(principle 1 there: deprecation is a grep-able fact in code *and* catalog).

**(3) Evolution modes — `#[evolve(mode, note)]`** (attribute per L4; the
lens's `evolve { … }` clause is re-anchored here):

```quasi
#[evolve(mode: extend, note: "additive: new fns/variants may be added")]
pub trait Store { ... }
```

| Mode | Meaning | Routes to |
|---|---|---|
| `extend` | additive only (new fn/type/variant/field); existing contracts unbroken | additive check + `--contract-delta` |
| `refine` | impl changes, contract preserved | `quasi refine --against REF` (04 tier 4) |
| `replace` | new impl under same contract, old deprecated | `replace type` / hot-reload (→ 17) |
| `deprecate` | marked `#[deprecated]` with successor | successor-conformance facet |

Most-optional construct (D24): could be dropped if eval shows `#[stable]` +
`#[deprecated]` + existing `replace`/`migrate`/`refine` forms suffice.

**(4) Preservation — `migrate { keeping … }`** (extends the existing `migrate`
block, 10 §17; makes migration preservation explicit and checkable instead of
implied):

```quasi
@hot
pub struct Session {
    user: str,
    theme: Theme = Theme.Auto,

    migrate {
        rename user => username,
        keeping {
            identity,        // object address preserved (Shared<T> handles stay valid)
            invariants,      // ghost invariants still hold after migration
            references,      // references to this object remain valid
        }
    }
}
```

Default keeping set (`identity`, `invariants`, `references`) is auto; explicit
`keeping` states/adds them and routes to a `migration-plan` obligation (shared
with → 26-data-persistence.md).

**(5) Version metadata — `#[since(X.Y.Z)]`** (attribute per L4; the lens's
`@since` is re-anchored here): records when an item/field was introduced;
auto-suggested from package version, confirmable by the agent. Enables "added
in 2.1 but no contract" detection, deprecation-lifecycle counting,
API-surface diffs between versions, and schema evolution (`@derive(...,
schema: N)` field add/remove/rename reuses the `migrate` table +
migration-plan obligations):

```quasi
#[derive(std.Json, schema: 2)]
#[since(2.1.0)]
pub struct Row {
    id: u64,
    title: str,
    #[since(2.2.0)] score: f64 = 0.0,   // added field, declared default
}
```

Phase-0 items carry the repo's own line: `#[since(0.1.0)]`. `VERSION` holds
the canonical `0.1.0-alpha` pre-release; `package.quasi` and `Cargo.toml`
carry the `0.1.0` semver base (prerelease < base in semver), and the
`version-derivation` facet keeps manifest and derived version in agreement —
mismatch is QUASI2300 (§12), checked by `quasi check --version-impact` per
`RELEASE.md` §2.

## 6. Drift & coverage

Refactoring keeps a dedicated coverage flag — the single L2 exception (ledger
§11 item 6): coverage-as-*event* (change history) is distinct from
`--grades`/debt coverage-as-*metric* (current surface); conflating them loses
the drift signal. The metric still feeds the debt machinery as named gaps with
prices.

| Surface | Job |
|---|---|
| `quasi check --refactor-delta` | *what changed structurally* — ops detected/declared between two store states; feeds `--contract-delta` for `contract`-class ops |
| `quasi check --refactor-drift` | *what diverged* from declared equivalence — undeclared changes, class mismatches, incomplete sessions, boundary gaps |
| `quasi check --refactor-coverage` | equivalence-record coverage + SE composition — fraction of structural changes with (a) op record, (b) class, (c) discharged equivalence; trend-tracked as store verdict; feeds `quasi debt` + `--next` |
| `quasi check --evolution-delta` | (versioning fold) what changed between versions — API surface, contracts, schemas, deprecations, stability — classified safe vs breaking, with obligation refs + migration notes; generalizes `--version-impact` from "contract delta only" to "full evolution delta" |
| `quasi check --evolution-coverage` | (versioning fold) coverage view: fraction of public items carrying evolution metadata (`#[stable]`, `#[since]`, successor/deprecation); rides debt |

Drift kinds (each a named gap with a price, 11 §8): undeclared structural
change (QUASI2700/2701); classification mismatch (QUASI2720); incomplete
session (QUASI2721); boundary gap (QUASI2731/2732). `quasi log --refactors`
extends the decision-log query seam (alongside `--attempts`); `quasi rewrite`
consumes `api`-class refactor deltas for `api-diff.txt`/`UPGRADE.md`.

## 7. Machine-readable verdicts

Generic envelope (L1) + per-area store kinds `refactor_verdict` /
`structural_equivalence` / `evolution_verdict` (ledger §6b; additive minor
bump, no migration):

```json
{ "kind": "delta_verdict", "area": "refactor", "artifact": "page-split",
  "entries": [ { "op": "extract", "target": "pub fn paginate",
                 "before": "sh-…", "after": "sh-…", "class": "behavior",
                 "class_declared": true } ] }

{ "kind": "drift_verdict", "area": "refactor", "artifact": "pub fn paginate",
  "entries": [ { "code": "QUASI2711", "gap": "contract-equivalence",
                 "expected": "after-ensures at least as strong as before",
                 "actual": "after-ensures dropped the upper bound",
                 "fixes": [ "restore the bound", "reclassify: class: contract" ] } ] }
```

The `refactor_op` store record (per detected/declared operation) carries the
full shape:

```json
{ "kind": "refactor_op", "id": "rop-8f3a…", "name": "page-split", "op": "extract",
  "target": "pub fn paginate",
  "before": { "structural_hash": "sh-…", "signature": "…" },
  "after":  { "structural_hash": "sh-…", "signature": "…" },
  "class": "behavior", "class_declared": true,
  "equivalence": { "status": "discharged", "obligations": ["eq-…"] },
  "session": "sess-…" }
```

Versioning fold: `--evolution-delta` verdicts use the envelope with
`area: "versioning"`; the semver-derivation verdict rides the existing
`--version-impact` gate (derivation is *verified, not declared*: the
`version-derivation` facet). JSON `kind` snake_case / prose kebab-case (L6).
Coverage never becomes a verdict kind (L2) — it rides `debt_verdict` with
`area` discriminator (`--refactor-coverage`/`--evolution-coverage` are views).

## 8. Completeness ladder — SE1–SE4

L5: structural evolution is a **cross-cutting column**, not verification
tiers — a structural change can happen at any tier. Ledger §7 prefix:
`SE1–SE4`; the versioning ladder **folds into SE** (ledger §7: avoids the
near-duplicate VER-EVOL column — versioning and refactoring are both
"evolution" dimensions; this note carries both).

| Rung | Property |
|---|---|
| SE1 — detected | structural changes recorded as `refactor_op` (before/after signatures) |
| SE2 — classified | each op carries an equivalence class (`behavior`/`contract`/`api`) + versioning metadata (`#[stable]`/`#[since]`/deprecation) |
| SE3 — equivalence-checked | equivalence obligations discharged (structural-hash identity); stability-conformance holds |
| SE4 — session- + boundary-complete | multi-op sessions with cumulative records; hot/schema crossings carry migrate/migration refs; evolution-drift clean |

Reporting shape (L5): `tier1: 62%  tier3: 31%  tier5: 7%  |
structural-evolution: SE2 45%, SE3 33%, SE4 12%`. `--refactor-coverage` reports
the SE composition (`se_mix`). `--grades` stays verification-tier-only; the SE
column is a parallel axis (change-record completeness).

## 9. Worked example — page-split, then versioned

```quasi
// Phase 1 — the refactor session (SE1→SE3):
refactor "page-split" {
    goal: "separate routing from pagination math"
    rename   PageApi.page => route_page           class: behavior
    extract  paginate_rows from route_page         class: behavior
    move     paginate_rows => page.api             class: api        // module path moved
    retype   id: u64 => UserId                     class: api        // deliberate surface change
}
// compiler checks: callsite-equivalence for every caller of PageApi.page
// (QUASI2712 if dangling), law-equivalence for UserId's ghost invariant
// (QUASI2713 if not re-established).

// Phase 2 — the same package evolves over versions (versioning fold):
#[stable(beta)]
#[evolve(mode: extend, note: "additive: new fns/variants may be added")]
#[since(2.1.0)]
pub trait Store {
    #[deprecated(since: "2.3.0", successor: Store.get_v2, note: "returns typed value")]
    fn get_legacy(key: str) -> Option<Vec<u8>>;   // kept ≥ 2 minors, removed in MAJOR
    fn get(key: str) -> Option<Row>;
    fn get_v2(key: str) -> Result<Row, StoreError>;
}
```

(The Phase-2 versions are illustrative of a published package's lifecycle;
the quasi repo's own phase-0 line is `0.1.0-alpha` — `VERSION` — and its
tagged cuts follow `v0.<phase>.0-<channel>.<n>`, `RELEASE.md` §2. No tags
before Phase 1: phase 0 ships docs/corpus/harness results, not a tagged
toolchain.)

Diagnostic anatomy when the class doesn't hold (causal-trace, 11 §12):

```text
QUASI2711  error  contract-equivalence-violation        src/page/api.quasi:14
  refactor "page-split" declares class: behavior on `pub fn paginate`
  expected:  after-`ensures` at least as strong as before (result.items.len() <= per_page)
  actual:    after-`ensures` dropped the upper bound
  derivation:
    before-ensures: result.items.len() <= query.per_page   [fact: before-signature]
    after-ensures:  result.items.len() > 0                 [derived: after-signature]
    ⚠ upper bound dropped — caller guarantee weakened     [derived: contract-delta]
  fixes:
    1. restore the bound: ensures { result.items.len() <= per_page && … }
    2. reclassify: class: contract (routes to --contract-delta review; avoids QUASI2720)
```

## 10. Language-vs-harness boundary

| Quasi (compiler) owns | Harness owns |
|---|---|
| Infer refactor ops from structural diffs (mechanical) | which refactor to apply, when, in what order |
| Emit + discharge structural-equivalence obligations | scope of a refactor session (which symbols/modules) |
| Check declared `class:` against detected delta (mismatch → diagnostic) | approval routing for `api`-class refactorings (human review of surface change) |
| Drift/coverage verdicts + flags; SE column | scheduling parallel refactor sessions (fleet orchestration) |
| Session artifacts (ordered ops, cumulative records); price the gaps | refactor prioritization / debt-paydown planning (compiler prices, harness chooses) |
| Versioning: derive semver from contract delta; check `#[stable]`/`#[since]` metadata | when to bump, release cadence, whether to publish; which items to deprecate |
| Verify `#[evolve(mode)]` + `keeping` facts; report evolution drift | accept/reject a breaking change; when/whether migrations run in production |

Rule of thumb: `quasi check --refactor-drift` / `--evolution-delta` **report**;
the harness **decides**. Quasi never runs an approval lifecycle.

## 11. Decisions (ledger §2 renumbered)

**Refactoring — D287–D294:**

| ID | Decision |
|---|---|
| **D287** | Refactor operations as store artifacts: every structural change gets a `refactor_op` record with before/after structural signatures; compiler infers, author classifies; declared vs ad-hoc distinguished by presence of author `class:` |
| **D288** | Structural-equivalence classes: `behavior`/`contract`/`api` canonical vocabulary; maximal-delta semantics; visibility-sensitive proposal; declared classifications checked against detected deltas (mismatch → QUASI2720); `behavior` routes to the 11 §2 PATCH row |
| **D289** | `structural-equivalence` obligation family (ledger §5) in 04 §3b: signature/contract/callsite/law facets, structural-hash identity per 06 §3; equivalence verdicts content-addressed + cached; refactor nodes in the invalidation graph |
| **D290** | Refactor sessions as ordered-op artifacts: 7-verb vocabulary; cumulative equivalence records; commutativity is a store-recorded per-op-pair property; atomicity gaps = drift |
| **D291** | Drift/coverage triplet: `--refactor-delta` / `--refactor-drift` / `--refactor-coverage` on `quasi check` (ledger §4a); the dedicated coverage flag is the single L2 exception — change history vs current surface; feeds debt machinery as named gaps with prices |
| **D292** | Refactor verdict kinds: `refactor_verdict` / `structural_equivalence` store kinds (ledger §6b) + envelope-compatible payloads (`delta_verdict`/`drift_verdict`, `area: "refactor"`); additive store schema |
| **D293** | SE ladder as cross-cutting column: `SE1–SE4` (ledger §7), not verification tiers; versioning ladder folds into SE (no VER-EVOL column); reported via `--refactor-coverage` (`se_mix`) |
| **D294** | Boundary composition: hot-crossing refactors carry `migrate` obligations (→ 17); schema-crossing refactors carry migration plans (→ 26); equivalence records reference them; `quasi hot --check` consumes them |

**Versioning fold — D22–D27:**

| ID | Decision |
|---|---|
| **D22** | Stability levels: `#[stable(experimental|beta|locked)]` item-level change-tolerance promise; `beta` default for public items |
| **D23** | Code-level deprecation: `#[deprecated(since, successor, note)]` + successor-conformance + deprecation-lifecycle facets; complements catalog `pkg deprecate`, doesn't replace it |
| **D24** | `#[evolve(mode, note)]` attribute (L4: attribute, not clause): `extend|refine|replace|deprecate`; optional, eval-gated — drop if `#[stable]` + `#[deprecated]` + existing forms cover the cases |
| **D25** | `migrate { keeping }` + migration-plan obligation: explicit preservation facts; default keeping set = {identity, invariants, references} |
| **D26** | `#[since(X.Y.Z)]` version metadata on items/fields (L4 attribute form), auto-suggested; schema facet via `@derive(..., schema: N)` |
| **D27** | Evolution-drift detection: `--evolution-delta` / `--evolution-coverage` (ledger §4a) + `version-stability` / `evolution-drift` families (ledger §5; facets: stability-conformance, successor-conformance, deprecation-lifecycle, migration-plan, version-derivation); `evolution_verdict` store kind; scope = API surface + contracts + schemas + deprecations + stability |

## 12. Diagnostic bands

Ledger §3b: refactoring primary **270x–273x**, fallback **290x–299x** dormant;
versioning shares **23xx** with simulation-scenarios (sub-band split per the
34xx convention — versioning claims 230x–235x). Codes assigned once, never
reused.

| Sub-band | Family | Example codes |
|---|---|---|
| 270x | declaration & artifacts | 2700 undeclared structural change (ad-hoc, no equivalence record); 2701 refactor op missing before/after signature; 2702 session without ops |
| 271x | structural equivalence | 2710 signature-equivalence violation; 2711 contract-equivalence violation (weakened requires/ensures in a `behavior` refactor); 2712 callsite-equivalence violation (dangling caller after rename/move); 2713 law-equivalence violation (ghost invariant not re-established) |
| 272x | classification & drift | 2720 class mismatch (declared class contradicts detected delta); 2721 incomplete refactor session; 2722 unclassified structural change (coverage gap) |
| 273x | composition & boundaries | 2730 non-commutative op sequence without fixed order; 2731 hot-crossing refactor without `migrate` contract; 2732 schema-crossing refactor without migration plan |
| 230x–235x | versioning (shared 23xx) | 2300 version-derivation mismatch (manifest ≠ derived semver); 2310 deprecation without successor; 2315 stability violation; 2320 schema evolution without migration plan; 2330 breaking evolution without review event; 2340 missing evolution metadata (lint); 2350 deprecation-lifecycle violation |

The versioning band implements the rules in 45-deprecation-policy.md (2310 =
no successor, QUASI2310 there; 2350 = deprecation-lifecycle violation of the
Mark → Keep → Remove stages) and `RELEASE.md` §2 (2300 = manifest disagrees
with the contract-derived version; bump table in §2 / 11 §2: weakened
contract → MAJOR, strengthened/additive → MINOR, refactor-only → PATCH).

## See also

- → 18-consolidation-ledger.md (L2/L3/L4/L5; §3b bands, §4a flags, §5 families, §6b verdict kinds, §7 SE column + versioning-fold note)
- → 04-verification-system.md §3b (obligation pipeline) · → 06-compiler-architecture.md §2/§3 (store, invalidation) · → 11-new-ideas.md §2 (contract-derived versioning — gets its positive layer here)
- → 10-pseudocode.md §2/§17 (slot pattern, `migrate` block) · → 17-hot-reload.md (runtime-boundary seam) · → 26-data-persistence.md (schema/migration seam) · → 21-distribution-registry.md (package lifecycle)
- → 31-collaboration.md (merge classification shares additive/breaking vocabulary) · → 32-embedding-sdk.md (api-class refactors drive sdk evolution) · → 34-reflection-learning.md (refactor sessions cite learned lessons)
- → 45-deprecation-policy.md (deprecation lifecycle + channel mapping; `#[deprecated]` is its compile-time anchor) · `RELEASE.md` §1–§3 (channels, `v0.<phase>.0-<channel>.<n>` tag scheme, harness-driven promotion) · `VERSION` (canonical `0.1.0-alpha`; phase-0 items carry `#[since(0.1.0)]`)
