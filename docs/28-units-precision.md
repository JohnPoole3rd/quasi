# Quasi: Units & Numeric Contracts

**Thesis.** Quasi has strong numeric *primitives* — `u8..u128`/`f32`/`f64`, operator obligations, `#[wrap]`/`@nan`, refinement types, duration/size literals, `@budget(cost:)` — but lacks a **unifying named layer making numerics a verifiable dimension**: units as declared type dimensions, precision as a contract property, arithmetic safety as checked facts, numeric drift/coverage as tracked debt. Designed by extending existing seams — the `type` kind, the refinement clause, the obligation pipeline, the drift-family CLI convention, the debt machinery, the law packs. **No new item kinds** (L3); locked stances govern (L1 envelope, L2 coverage-rides-debt, L5 cross-cutting column, L7 compiler-not-platform).

## 0. Premise — the gap this fills

| KB has | Missing (named here) |
|---|---|
| Numeric primitives + operator obligations (10 §6); `#[wrap]`/`@nan`; refinement types; duration/size literals | **Units as a type dimension** — nothing distinguishes `Meters` from `Feet` from `UserId`; no dimensional analysis; no `std.units` |
| Refinement predicates; `std.decimal`/`std.rational`/`std.num` (07 §2) | **Precision/rounding as declared, checked contract property** — `f64` and fixed-point interchangeable at type level |
| Operator obligations (overflow/div/cast) | **Named arithmetic-safety family + declared modes**; no rounding-error obligations; no numeric totality |
| Debt scores tier coverage (11 §8) | **Numeric-declaration coverage** — 100% tier-3 with zero unit/precision declarations is invisible |
| Drift convention landed; derived versioning (11 §2) | **Numeric drift family** — no `--numeric-*` flags; versioning table misses precision weakening |
| `@budget(cost: 0.01)` (11 §4) | **Money as a unit-bearing typed value** — bare number; no currency dimension, precision, exchange contract (its `time`/`wall_clock` keys already use the phase-0 duration vocabulary `ns ms s min h`, 10 §3) |

## 1. Language surface

### 1a. Units as a type dimension — extend the `type` kind

Canonical slot order (fixed, low-entropy, mirrors 10 §2):

```
pub type <Name> : <Base> [unit <dim-expr>] [precision <spec>] [where <pred>]
```

- `unit <dim-expr>` — dimension expression from `std.units` symbols and `*` `/` (ASCII only; no superscripts). Dimensionless = explicit `unit 1`.
- `precision <spec>` — §1b.  `where <pred>` — existing refinement predicate (unchanged).

All optional; base type unchanged (`f64`, `u64`, `std.decimal.Decimal`, …). This is the `UserId : u64` nominal-newtype pattern (10 §3) with a dimensional axis — zero runtime cost, nominal identity, checker-enforced:

```quasi
pub type Meters    : f64 [unit m]
pub type Seconds   : f64 [unit s]
pub type Speed     : f64 [unit m/s]
pub type Mass      : f64 [unit kg]
pub type Count     : f64 [unit 1]                        // explicit dimensionless
pub type Acceleration : f64 [unit m/s/s]                 // dimension algebra at declaration
pub type Force        : f64 [unit kg*m/s/s]              // Newton
pub type PositiveSpeed : f64 [unit m/s] where > 0        // units + refinement compose
```

**Gradual rule** — the dialect table (03 §9 / 10 §14) gains a numeric row:

| Dialect | Numeric declaration demand |
|---|---|
| `quick` | units/precision **optional**; operator violations trap at runtime |
| `contracted` (default) | public numeric params/returns **must** carry `unit(...)` **or** explicit `unit 1`; monetary/float public types **must** carry `precision` |
| `proved` | + ghost numeric invariants + law packs proved |

This is **parse-don't-validate** (10 §3) applied to numerics: dimension the input once at the boundary; the unit-bearing type carries the guarantee downstream.

### 1b. Precision & rounding contracts — the key unifying layer

Numerics without declared precision are unverifiable. Precision is declared **per type** (representation decides rounding):

```quasi
pub type Price : std.decimal.Decimal                     // fixed-point: exact scale
    [unit USD, precision { decimals: 2, round: half_even }]

pub type Ratio : f64                                     // float: tolerance contract
    [unit 1, precision { eps: 1e-6 }]

pub type InvoiceTotal : std.decimal.Decimal              // the full composition
    [unit USD, precision { decimals: 2, round: half_even }]
    where > 0
```

- `decimals: n` — decimal places (fixed-point scale). `scale` is an alias but **one canonical form ships**: `decimals` (agent-friendlier, 10 §0 rule 3).
- `round: <mode>` — closed set: **`half_even` (default), `half_up`, `down`**. Banker's-vs-commercial is a *product* choice → harness; the language makes it declarable and checked.
- `eps: <literal>` — float tolerance; rounding-error obligation becomes `|result − exact| ≤ eps` (Layer S predicate, 04 §3a).

The `precision` slot **is** the fixed-vs-float declaration: `decimals` → fixed-point; `eps` → float-with-tolerance; neither but a `unit` → dimension-only (precision undeclared = coverage debt, §4). Precision is part of the type's **structural hash**: `decimals: 2 → 3` invalidates every obligation citing `Price` (06 §3) — only that subgraph re-proves. **Precision changes are contract deltas:** weakening (scale 4 → 2, dropping `round`) is a review event feeding `--contract-delta` (03 §5 / 04 §3c) **and** derived versioning (11 §2): weakening = MAJOR, strengthening = MINOR.

### 1c. Unit algebra — dimensional analysis as a compile-time check

Operators on unit-bearing types **produce unit-derived types**; the checker emits a `units_match` obligation per operation:

| Operation | Rule | Example |
|---|---|---|
| `a + b`, `a - b` | same dimension required | `Meters + Seconds` → **QUASI1801** |
| `a * b` | dimensions multiply | `Speed * Seconds = Meters` |
| `a / b` | dimensions divide | `Meters / Seconds = Speed`; `Meters / Meters` → `unit 1` |
| `a * scalar` | scalar is `unit 1` | `Meters * 2.5 = Meters` |
| cast `x as T` | compatible dimension or explicit conversion | `Meters as Feet` → **QUASI1805** (needs `std.units.convert`) |
| comparison | same dimension required | `Meters < Seconds` → **QUASI1801** |

Not a new subsystem — the existing operator-obligation pipeline (10 §6) with a dimension axis.

### 1d. Arithmetic safety — declared modes

`#[arith(mode)]` subsumes landed `#[wrap]`/`@nan` (shorthand retained — folding is an eval hypothesis, 05 §5):

| Mode | Disposition | Composes with |
|---|---|---|
| `proof` (default) | prove no overflow/underflow/div-zero | operator obligations (10 §6) |
| `saturating` | clamp at type bounds — no failure path | safety fold (SF rungs) |
| `wrapping` | wrap modulo 2ⁿ — `#[wrap]` shorthand | landed |
| `raising` | numeric variant into `fails` | error fold (→ 36-recovery-resilience.md) |

```quasi
#[arith(saturating)]                       // counter never overflows; clamps
pub fn bump(credits: u32, delta: u32) -> u32 { credits + delta }

pub fn split(total: Money) -> (Money, Money)
    #[arith(raising)]                      // .PrecisionLoss joins fails on rounding
    fails { std.num.PrecisionLoss }
```

`raising` adds `.Overflow`/`.Underflow`/`.DivByZero`/`.PrecisionLoss` to the `fails` set as enum cases (10 §8) — handled with `?`/`??`/`catch`. **Numeric totality** is compositional: `#[total]` + discharged arithmetic obligations = *bounded total* computation (terminates, never panics, **and** covers all inputs in declared range).

### 1e. Stdlib, manifest & composition folds

- **`std.units`** (ledger §10d) ships as regular `pub type` items (07 §1 pure-helpers policy): SI base dimensions (`m s kg A K mol cd`), prefixes (`k m c µ n`), derived units (`N J W Hz C`). Every entry is a dimensional newtype carrying a contract (07 §5 rule 1); `std.units.convert` carries a tier-3 contract.
- **Manifest:** one optional key pins the dimension registry — `units = "si"` (default). The *choice* of system is harness policy; the compiler needs a default registry to check against. Registered per manifest-schema governance (→ 20-test-and-lifecycle.md D193); docs-as-data cross-checked.
- **Literal sugar (eval hypothesis):** extend the phase-0 duration/size literal grammar — duration units `ns ms s min h`, combinable (`5ms`, `2min`, `1h30min`); size `b kb mb gb tb` (10 §3) — so **any declared unit** accepts a suffix: `1.5km`, `25 USD`, `0.5 pct`. Semantic layer is the type; literal is ergonomics. Eval-gated per 05 §5, not settled.
- **Folds:** temporal — the phase-0 temporal types (`Duration`/`Instant`, 03 §10e; literal vocabulary `ns ms s min h`, combinable `1h30min`) become **instances** of the unit machinery: `Duration` carries dimension `s`; `Instant` a time origin offset by `Duration`s; `Distance / Duration = Speed`. Time-bound declarations stay in duration units — `@budget(time: 250 ms, wall_clock: 1 s)` (11 §4) and the bench gate (`bench/run.sh --gate-ms 1000`: one-line edit → < 1 s check+test on the ~100k-line fixture, → 46-testing-strategy.md) are both ms-denominated duration claims, measured in the same vocabulary. Cost — `Money` is unit-bearing fixed-point with currency + precision (`USD + USD = USD`; `USD / EUR` needs a declared rate contract; `@budget(cost:)` becomes Money-typed). Data pipelines (→ 26-data-persistence.md) — unit-bearing struct fields; stage-contract dimensions; mismatch is a checked obligation. Data quality — ranges/tolerances as refinements: `Price … where > 0`.

## 2. The composition law — unit ⊥ precision ⊥ predicate

The three type-declaration axes are **orthogonal and commute**: `unit` = dimension (what quantity); `precision` = representation (how exact, how rounded); `where pred` = value (which values legal). A value carries all three; order fixed by the canonical slot order. `Meters` ↔ `Price` compose freely — a `Price` refines `where > 0` without touching unit/precision; a `Speed` gets `precision { eps: 1e-3 }` without touching dimension. Stated as a **composition rule** so agents never wonder whether the axes interfere (they don't — except where a dimension implies natural precision, e.g. currency ⇒ fixed-point: *convention*, not constraint).

**Tier-5 opt-ins:** unit polymorphism — `fn scale<T: Dim>(x: T, k: f64) -> T` (dependent-extension territory, 04 Layer D; not day-one). **Ghost numeric invariants** (10 §3): `ghost balanced: { sum(entries) == total }` on a `Ledger`; `ghost positive: { amount > 0 }` on `Money` — dimensional ghosts are free (units structural), ghost fields carry *relational* facts. **Law packs** (07 §2, 04 tier 5) gain numeric packs via `quasi laws --pack`: `Dimensional`, `Rounding` (idempotence; `|round(x) − x| ≤ 0.5 ulp`), `Precision` (`|result − exact| ≤ eps`), `Money` (currency consistency; exchange as declared rate contract), `NumericOps`. They ride existing law machinery (proved-or-auto-discharged).

## 3. Obligation families (→ 04 §3b; ledger §5 names two)

Two families enter at step 2 with structural-hash identity (statement + dependency set + solver config, 06 §3); the lens's five numeric concerns fold into these two as members:

| Family | Members | Dependency-set inputs (invalidation) |
|---|---|---|
| `unit-preservation` | `units_match` (operator dimension algebra), `units_declared` (public surface carries unit or explicit `unit 1`), `units_convert` (substitution requires conversion), dimension-aware operator obligations: `arith_overflow`, `arith_underflow`, `arith_div_zero`, `arith_cast_fit` | unit declarations, dimension expressions, arithmetic mode, base type, MIR subgraph |
| `precision-fit` | `rounding_error` (≤ 0.5 ulp at scale n / ≤ eps), `precision_loss`, fixed-point scale-fit (value fits `decimals`), rounding-mode declaration present | precision declarations (`decimals`/`round`/`eps`), spec text |

A precision edit invalidates `precision-fit` obligations citing that type; a unit-rename invalidates `unit-preservation`. Not a new subsystem — the existing operator/contract pipeline with family names + structural-hash identity on the numeric axes. Numeric totality rides existing totality attributes (04 tier 2); law satisfaction rides existing law machinery. Arithmetic obligations emit the **existing** `obligation-discharge` verdict kind.

## 4. Drift & coverage

**Flags** (ledger §4a; area = `numeric`, covering units + precision + arithmetic safety; registered in 06 §6 so docs-as-data covers them):

| Flag | Answers | Feeds |
|---|---|---|
| `--numeric-delta` | **what changed** in unit/precision/arithmetic declarations | derived versioning (11 §2) + `--contract-delta` review events |
| `--numeric-drift` | **what diverged** — dimension mismatches, silent unit substitutions, precision regressions, bare-number creep | drift review + repair loop |

**Coverage rides existing machinery** (L2 — no new coverage flags): `quasi debt` gains a **numeric-declaration coverage** sub-metric:

```
quasi debt
  score: 34% (was 41%, −7)
  numeric-coverage: 62% (was 58%, +4)
  gap: pub fn price_of — bare f64 return, no unit/precision declaration
       cheapest close: declare Price : std.decimal.Decimal
                       [unit USD, precision { decimals: 2, round: half_even }]
  gap: pub fn distance — returns bare f64, no unit
       cheapest close: declare Meters : f64 [unit m]  (QUASI1803)
```

`quasi debt --budget N%` ceiling can include the numeric sub-metric (same posture as 11 §8). `quasi check --next` proposes the cheapest rung per named gap with an estimated obligation count. Grade visibility: `quasi check --grades --numeric` → `tier1: 62%, tier3: 31%, tier5: 7% · numeric: units 71%, precision 54%, safety 88%, drift clean` — the ladder stays visible; numerics is a column, not a new ladder.

## 5. Machine-readable verdicts & the ladder

**Verdict surface.** L1 governs drift surfaces: `delta_verdict`/`drift_verdict` envelopes, `{ area, artifact, entries }`, `area: "numeric"` (JSON snake / prose kebab). Store kind (ledger §6b; additive, minor bump, 06 §2): **`unit_verdict`** — per-type unit/precision declaration state. The lens's three proposed kinds subsume: delta/drift → generic envelope `area: "numeric"`; coverage → `debt_verdict` with `area` discriminator (L2 — coverage never a verdict kind). Worked `drift_verdict`:

```json
{
  "kind": "drift_verdict",
  "area": "numeric",
  "artifact": { "name": "pub fn delivery_fee", "hash": "sha256:…" },
  "entries": [
    {
      "kind": "dimension_mismatch",
      "concern": "pub fn delivery_fee",
      "change": "expected Meters / std.units.Seconds — actual f64 (bare, no unit)",
      "since": "0.4.0",
      "code": "QUASI1802",
      "fixes": [
        { "action": "declare the dimension", "patch": "pub fn delivery_fee(...) -> Speed" },
        { "action": "mark dimensionless explicitly", "patch": "... -> f64 [unit 1]" }
      ]
    },
    {
      "kind": "precision_regression",
      "concern": "pub type Price",
      "change": "expected decimals 2, half_even — actual bare f64 (no precision)",
      "code": "QUASI1906",
      "fixes": [
        { "action": "declare precision", "patch": "precision { decimals: 2, round: half_even }" }
      ]
    }
  ]
}
```

Delta form (feeds versioning): entries carry `version_impact` — e.g. `{ "kind": "precision_change", "concern": "pub type Price", "change": "decimals 2 → 3 (strengthened)", "version_impact": "MINOR", "contract_delta": true }`.

**Completeness ladder (L5): cross-cutting column, not a rung set.** Every tier's verdict reports numeric-declaration facts; the column reports a rung distribution per L5's shape:

| Tier | Numeric guarantee | Column rung (claimed `NUM1–NUM5` for ledger §7; collision-audited — `NUM` unused) |
|---|---|---|
| 1 typed | unit dimensions on public numeric surface (or explicit `unit 1`) | NUM1 dimensioned |
| 2 promised | arithmetic modes declared; operator obligations dischargeable under totality | NUM2 arith-moded |
| 3 contracted | precision/rounding on monetary/float types; obligations in pipeline; dimensional consistency checked | NUM3 precision-contracted |
| 4 explored | numeric property tests (dimension-aware generators/shrinking); rounding coverage | NUM4 numerically-tested |
| 5 proved | ghost numeric invariants; `Dimensional`/`Rounding`/`Money` law packs proved | NUM5 law-proved |

Folds numerics into the type-system axis + contract ladder — "prefer extending existing seams". Verdict surface: `--grades --numeric` + `unit_verdict` + `debt_verdict` numeric entries.

## 6. Diagnostic bands (ledger §3b)

**Primary: QUASI18xx/19xx — units & precision (180x–199x). Fallback (dormant): QUASI13xx** — promoted only if 18xx is taken. Boundary note: *unproven* numeric obligations at the ship gate surface as the **existing** 20xx obligation-violation family (2031); 18xx/19xx cover declaration + dimensional side and quick-dialect runtime traps.

| Band | Topic | Examples |
|---|---|---|
| QUASI18xx | units & dimensions | 1801 unit mismatch on operator (`Meters + Seconds`); 1802 dimension mismatch on assignment/return; 1803 missing unit declaration (contracted+); 1804 invalid dimension expression; 1805 unit substitution without conversion; 1806 bare-number literal in unit-required position |
| QUASI19xx | precision, rounding & arithmetic safety | 1901 precision obligation unproven; 1902 rounding mode not declared (contracted+); 1903 precision weakening (review event); 1904 fixed-point scale overflow; 1905 float→fixed without rounding policy; 1906 precision missing on monetary/float public type (debt); 1910–1913 quick traps: overflow / underflow / div-by-zero / cast-fit |

Codes assigned once, never reused (ledger §3); causal-trace anatomy (11 §12) reused.

## 7. Worked example — a monetary package

```quasi
// package.quasi: units = "si" (registered manifest key)
// std.units provides: USD, conversion helpers

pub type Price : std.decimal.Decimal
    [unit USD, precision { decimals: 2, round: half_even }]
    where > 0

pub type DeliveryDistance : f64 [unit m]

pub fn delivery_fee(base: Price, distance: DeliveryDistance) -> Price
    #[arith(raising)]
    @budget(time: 250 ms)                   // phase-0 duration vocabulary (10 §3); bench gates measure in the same units
    requires { distance >= 0 }
    ensures  { result >= base }
    fails    { std.num.PrecisionLoss }
{
    // per-km rate: dimensions checked — USD/m × m = USD
    let rate = 0.50[USD] / 1000[m]
    base + rate * distance
}
```

`DeliveryDistance` composes with `Speed` (`Distance / Duration = Speed`) via the algebra; `Price` carries currency + precision + value predicate on three orthogonal axes. After an edit drops the unit on a public return:

```
$ quasi check --numeric-drift
numeric drift (paginate)
  dimension_mismatch: pub fn distance returns bare f64, no unit (QUASI1802)
    fixes: declare Meters : f64 [unit m] — cheapest close, 1 obligation
  precision_regression: pub type Price — decimals 2 → undeclared (QUASI1906)
    fixes: declare precision { decimals: 2, round: half_even }
  verdict: drift_verdict area=numeric — 2 entries, both mechanical

$ quasi check --numeric-delta
numeric delta (pub type Price): precision decimals 2 → 3 (strengthened)
  version_impact: MINOR   contract_delta: true
```

## 8. Decisions (ledger §2 renumbered)

| D# | Decision |
|---|---|
| **D250** | Units as a type dimension: extend `type` with `unit(<dim-expr>)`; no new item kind; `std.units` as regular `pub type` items; manifest `units = "si"` default registry (governed key). Gradual: `quick` bare numerics, `contracted`+ declared dimension or explicit `unit 1` |
| **D251** | Unit algebra checked at compile time: dimensional analysis (`m/s × s = m`) as named `unit-preservation` obligations; operators produce unit-derived types; substitution requires conversion |
| **D252** | Precision/rounding as contract property: `precision { decimals, round }` (fixed) / `{ eps }` (float) on `type`; modes `half_even`/`half_up`/`down`; precision changes are contract deltas feeding `--contract-delta` + derived versioning (weakening = MAJOR) |
| **D253** | Arithmetic-safety modes as declared family: `#[arith(proof\|saturating\|wrapping\|raising)]` subsumes `#[wrap]`/`@nan` (shorthand retained, eval-gated); named obligations `arith_overflow`/`underflow`/`div_zero`/`cast_fit`/`rounding_error`/`precision_loss`; numeric totality = `#[total]` + discharged arithmetic obligations |
| **D254** | Numeric refinement composition law: `unit` ⊥ `precision` ⊥ `where pred` (orthogonal, commute); canonical slot order `Base [unit] [precision] [where]`; ghost numeric invariants + law packs `Dimensional`/`Rounding`/`Precision`/`Money`/`NumericOps` |
| **D255** | Numeric drift & coverage machinery: `--numeric-delta` + `--numeric-drift` on `quasi check` (06 §6); coverage rides `quasi debt` / `--next` / `--grades --numeric` (no new coverage flags); drift via generic envelope (`area: "numeric"`), store kind `unit_verdict` (L1/L2) |
| **D256** | Numerics as cross-cutting column, not rung set: declaration-coverage column across the 5-tier ladder (NUM1 dimensioned → NUM5 law-proved, claimed for ledger §7); reported via `--grades --numeric` + `unit_verdict` + debt entries (L5) |

## 9. Language-vs-harness boundary (L7)

| Quasi (compiler) | Harness (coding agent) |
|---|---|
| `unit(...)` / `precision {...}` declarations on `type` | **Which** unit system a project adopts — `units = "si"` is the default registry; the *choice* is harness policy |
| Dimensional analysis as compile-time obligations | Product-level rounding policy (e.g. "invoices half-up, display half-even") |
| `#[arith(mode)]` declared modes | Precision-budget tuning (how much precision to buy where) |
| Numeric obligation families + drift/coverage verdicts | Whether to enforce a numeric-debt ceiling in CI policy (`quasi debt --budget`) |
| `std.units` registry + law packs | Unit-conversion service selection; which units a package exports (API surface — compiler-checked) |

Rule of thumb: *"is this numeric code unit-safe, precision-contracted, drift-verifiable?"* → Quasi. *"what should the agent/system decide?"* → harness.

**Eval hypotheses (05 §5):** `§numerics` coverage-matrix row — probe "declare a monetary type with currency unit + precision; fix a dimension mismatch; resolve a precision drift"; metrics: turns-to-done, form-consistency (canonical slot order), diagnostic-comprehension (fixing 18xx/19xx at root cause). Syntax hypotheses eval-gated: arbitrary-unit literal sugar (`1.5km`, `25 USD`); `#[arith(mode)]` folding of `#[wrap]`/`@nan`; `decimals` vs `scale`; the two `precision` slot-set shapes.

## See also

→ 18-consolidation-ledger.md (SSOT) · → 03-language-design.md §2/§4/§10e (refinements, opt-ins, dialects, temporal semantics) · → 04-verification-system.md (tiers, Layer S, obligations) · → 06-compiler-architecture.md §2/§3/§6 · → 07-stdlib-ecosystem.md §2 (`std.units`, law packs) · → 10-pseudocode.md §3/§6 (types, duration/size literal grammar, operator obligations) · → 11-new-ideas.md §4 (`@budget(cost:)`, time keys in duration units) · → 20-test-and-lifecycle.md (manifest-key governance) · → 26-data-persistence.md (data-quality fold; unit-bearing shapes) · → 46-testing-strategy.md (bench gate: edit workload < 1000 ms via `bench/run.sh`) · → 12-glossary.md (dimensional newtype, precision-fit)
