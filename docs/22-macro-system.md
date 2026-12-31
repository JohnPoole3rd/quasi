# Quasi: Macro System

Thesis: macros are the language's mechanism for **token-level, verifiable code
transformation**. Quasi already owns declaration-driven generation (`@derive`,
→ 03 §7 / → 10 §10) and compile-time execution for constant folding (→ 06 §4);
this note supplies the missing **named macro layer**: a `macro` declaration
construct, the macro-vs-derive-vs-template triad, hygiene/expansion obligations,
and the verdict/drift/ladder surfaces that make expansion checkable and
keep-in-sync.

Ledger ground: → 18-consolidation-ledger.md — L3 (`macro` is one of the seven
new base kinds), L4 (zoned clause order — macro rules compose with, not replace,
fn clauses), L5 (tier × dimension ladder), L6 (naming + drift family), L7
(compiler, not platform); decisions **D209–D215** (§2b, renumbered from
D220–D226).

## 1. Premise — what the KB has, what it lacks

| KB has (landed) | KB lacks (this note designs) |
|---|---|
| `@derive` + `layer` + `@ffi`/`@export` (→ 03 §7, → 10 §10) — declaration-driven generation | No macro declaration construct: no item kind, no pattern/rule syntax, no quasi-quotation, no repetition |
| `quasi new` scaffolding (→ 10 §1) + canonical declaration shapes (→ 10 §2) | "Template" not a named construct — the macro-vs-derive-vs-template distinction has no third term |
| Store verdict kinds (→ 06 §2: type-check … build-artifact) | No macro verdict kind — nothing for expansion/hygiene/determinism |
| 04 §3b obligation families | No expansion-preservation / hygiene / determinism obligations |
| Compile-time execution (→ 06 §4: "small pure functions … with contract checks") | Orphaned from macros — never connected to an expansion model |
| Drift-family CLI convention (L6, → 06 §6) | No `--macro-delta`; the macro surface is absent from the registry |

Design stance (L7): Quasi is a *compiler/language* — macros are the language's
mechanism for token-level, verifiable code transformation; the harness decides
*which* macro to write, macro-library policy, and *when* to expand.

## 2. Language surface

### 2a. `macro` — new base kind (ledger L3; slot pattern → 10 §2)

`macro` joins the 16 base kinds — a **pattern → expansion** declaration,
structurally unlike a signature/type/effect declaration — and honors the
invariant that never varies (→ 10 §2): **attributes → keyword → name →
structure**.

```quasi
#![dialect(contracted)]          // frozen per-file attribute (→ 10 §14); default

pub macro router_for($service: ident, $base: str) {
    rule { $service } => quote {
        @derive(http.Api)
        pub service $service {
            @http.get(path: "$base/items")
            fn items() -> Vec<Item> fails { std.sys.IoError }
        }
    }
}
```

- **Metavariables** are `$name` (Rust-adjacent, transfers model knowledge);
  **quasi-quotation** is `quote { … }`; `$name` splices a matched token/
  expression.
- **Splicing into string literals reuses existing interpolation** (→ 10 §0:
  `"hi $name"`), so `"$base/items"` splices `$base` into a string — one
  spelling, no new string semantics.
- **Repetition/splicing** inside quotes: `$(…)*` (zero-or-more), `$(…)+`
  (one-or-more), `$(…),` (comma-separated) — Rust-adjacent; eval hypothesis
  per 05 §5 (every syntax decision is tested on agents, not chosen by taste).

### 2b. Three categories — usage patterns over ONE declaration shape

Per the "one canonical form per concept" principle (→ 00): the three categories
are *roles* the single `macro` form plays, selected by which clauses appear —
not three syntaxes.

| Category | Clauses used | When | Example |
|---|---|---|---|
| **Syntax macro** | `rule { pattern => quote }` | build new syntactic forms / mini-DSLs | a `choose { … }`-style DSL, a `test_table!` form |
| **Declarative macro** | one-or-more `rule` | boilerplate reduction over declarations | generate service + `layer` + double + test from one name |
| **Compile-time-executing macro** | `rule` whose expansion is an `eval { … }` block | expansion *computed* by pure code | `table_of` computing rows at compile time |

The **`eval { … }`** clause is the compile-time-execution hook (§2d); it is the
only new clause — everything else is composition of existing pieces.

### 2c. The triad: macro vs derive vs template

| Mechanism | Input | Output | Contract-aware? | Use for |
|---|---|---|---|---|
| **`macro`** (D209) | arbitrary **tokens** / patterns | arbitrary **tokens** via quasi-quote | via expansion obligations (§3) | custom syntax, DSLs, boilerplate, repeated structural patterns |
| **`@derive` family** (→ 19-derivation-pipeline.md, D179) | a **declaration** (service/struct) | **structured** code | **yes by construction** — inherits invariants/laws | routers/serializers/CLI/SQL generated *from* declarations |
| **`template`** | a name/config | a **set of items** in canonical shape | scaffolding inherits canonical forms (→ 10 §2) | package/module scaffolding; the `quasi new` family |

Premise correction: `template` does not exist as a construct — it **maps to the
existing `quasi new` scaffolding family** (→ 10 §1) + canonical declaration
shapes (→ 10 §2), named explicitly so the triad is complete without a new
subsystem; its config rides the `[template]` manifest section (ledger §10c, →
20-test-and-lifecycle.md).

**Composition rule (the unifying seam):** all three expand into the **same
HIR/MIR pipeline** and emit the **same obligation kinds** (→ 04 §3b) — generated
code is verified identically regardless of mechanism: a **macro may emit a
derive** (the §2a example emits `@derive(http.Api)`); a **derive may be
implemented via macro machinery**; a **template may embed macros** for repeated
parts. **Declared vs ad-hoc:** every transformation is a *declared* macro; an
ad-hoc one-off is a `priv macro` (local scope). Dialects are frozen per-file
inner attributes — `#![dialect(quick | contracted | proved)]`, `contracted`
the default (→ 03 §9, → 10 §14): a macro expands in the dialect of its
**call-site file** (one declaration, expansions graded per call site);
escalation is additive (→ 10 §14 r4) — moving a call-site file from
`#![dialect(quick)]` to `#![dialect(contracted)]` adds obligations to the
expansion, never removes guarantees.

### 2d. Worked example — compile-time-executing macro

```quasi
#![dialect(contracted)]          // file-level grading applies to the expansion too

pub macro table_of($spec) {
    rule { $spec } => quote {
        eval {
            // pure compile-time Quasi — effect-system enforced (→ 03 §3):
            // needs { } empty unless it declares services
            std.text.table_rows($spec)        // computes rows at compile time
        }
        pub enum Table {
            $(row.variant),*                  // repetition splices computed variants
        }
    }
}
```

Expansion semantics: token-level transformation (parse/HIR level); expansion
(pattern match, splicing, `eval`) is compile-time; the **expanded code** runs
at runtime.

## 3. Obligation families (→ 04 §3b step 2; structural-hash identity)

Two named families enter the pipeline (ledger §5 registry), each keyed by a
structural hash of (input tokens + macro-definition hash + solver/config
version):

| Family (ledger §5) | What it holds | Facets | Dialect behavior |
|---|---|---|---|
| `macro-expansion` | the expanded code satisfies the **same contracts/invariants** as the source pattern (derived code inherits ghost fields/refinements — the macro analog of `@derive` contract-awareness); same input tokens ⇒ same expansion, **byte-stable**; if the macro carries `#[total]`/`@budget`, the **expansion inherits** the measure/budget | preservation · determinism · totality | `#![dialect(quick)]`: runtime check; `#![dialect(contracted)]`/`#![dialect(proved)]`: proof obligation, unproven fails ship gate |
| `macro-hygiene` | macro-introduced identifiers (loop vars, temporaries, gensym'd names) are **renamed to avoid capture**; no hidden capture — a macro-introduced name cannot shadow (or be shadowed by) a source name unless the author explicitly opts in (`@capture($name)`) | hygiene | always checked; failure is a diagnostic (371x) |

Obligation IDs are `ob-macro-…` (ledger §5 naming rule). Editing a macro's
rules invalidates only the expansions whose statement-or-dependency hash
changed — one rule edit re-expands a narrow subgraph, not the package (mirrors
04 §3b step 5 exactly; → 06 §3). Expansion verdicts are content-addressed
(→ 06 §2); re-expansion happens only when input or macro definition changes —
the < 1 s loop is preserved.

## 4. Drift & coverage (ledger L2, §4a)

**Flags for change detection** on `quasi check` (register in 06 §6 SSOT):

- **`--macro-delta`** (registered, ledger §4a) — *what changed*: macro-definition
  changes that alter expansion (byte-diff of expansion), hygiene regressions,
  contract drift in expanded code, determinism regressions. L6 note: the drift
  side of the macro area (declared-vs-actual) rides the same flag's `entries` —
  macro drift is expansion-internal (definition → expansion), so the registry
  holds one macro flag; coverage is *not* a flag (L2).
- Composes with the in-flight drift flags `--contract-delta`, `--intent-drift`,
  `--version-impact` (→ 06 §6) — a member of the same drift family, not a new
  category.

**Coverage rides the debt machinery** (L2 — no dedicated coverage flag):
**macro debt** = public macros missing (a) a declared hygiene rule, (b) a
contract on the expansion, (c) a determinism declaration. Reported by
`quasi debt` alongside verification debt (→ 11 §8), with trend (store verdict)
— "debt that rises must carry a recorded decision." `quasi check --next` becomes
macro-aware: *"macro `router_for` has no hygiene declaration — adding one costs
1 obligation, auto-dischargeable."* Suggested metric surface rides `--grades`:
`hygiene: 80%, contract: 60%, deterministic: 90%` (mirrors the tier mix).

## 5. Machine-readable verdicts (ledger L1, §6b)

Generic envelope (L1): `delta_verdict` / `drift_verdict`, payload `{ area,
artifact, entries }` — `area: "macro"`; per-artifact granularity via
`entry.kind`. Store verdict kind (ledger §6b): **`macro_expansion`** — records
input hash, output hash, hygiene facts, determinism status:

```json
{
  "kind": "delta_verdict",
  "schema_version": "1.0",
  "area": "macro",
  "artifact": { "name": "router_for", "hash": "5d2a…" },
  "entries": [
    {
      "kind": "macro_expansion",
      "change": "definition-edited",
      "input_hash": "77be…",
      "output_hash": "c190…",
      "hygiene": { "introduced": ["__items_0"], "capture_conflicts": 0 },
      "determinism": "byte-stable",
      "contract": "preserved",
      "obligations": ["ob-macro-expansion-3f1a…"]
    }
  ]
}
```

Naming (L6): JSON `kind` snake_case / prose kebab-case ("macro expansion").
Store schema versioning (→ 06 §2): adding verdict kinds is an **additive**
change → minor schema bump, no migration. All verdicts share the one diagnostic
anatomy (→ 05 §4.2 / → 11 §12 causal trace). **Check/measure split** (mirrors
`@budget`, → 11 §4): **check** = static — expansion correctness, hygiene,
determinism, contract preservation, no runtime needed (sub-1 s loop preserved);
**measure** = instrumented — expansion cost (time, allocs) under `@budget`, via
deterministic sim services (→ 03 §6), verdict cached in store keyed by input
hash.

## 6. Completeness ladder — cross-cutting column (ledger L5)

Macros fold into a **cross-cutting column, not a new rung set**: a macro is a
*mechanism that generates code verified by the existing ladder*, not a new
verification tier.

- **Column** (proposed `MAC1–MAC4` for §7 registration, collision-audited):
  `MAC1 declared` (macro kind + rules) → `MAC2 hygienic` (`macro-hygiene`
  discharged) → `MAC3 contracted` (contract on the expansion) → `MAC4
  deterministic` (byte-stable expansion, re-expansion check).
- **Reporting shape** (L5): `tier1: 62%  tier3: 31%  tier5: 7%  |  mac: MAC1
  100%, MAC2 80%, MAC3 60%, MAC4 90%` — the tier ladder stays the spine; the
  column reports the hygiene/contract/determinism distribution alongside
  `--grades` and `quasi debt`; metrics ride the debt machinery (L2), `--next`
  proposes the cheapest close.

## 7. Diagnostic bands (ledger §3b)

Band **37xx/85xx — macros & metaprogramming**: primary **370x–373x**, dormant
fallback **85xx** (promote only if 37xx is taken; re-run the §3 collision
audit). Codes assigned once (→ 05 §4.1); causal-trace anatomy (→ 11 §12).

| Sub-band | Topic | Example fires-when |
|---|---|---|
| 370x | expansion/syntax | pattern-match failure, quasi-quote error, repetition/splice error |
| 371x | hygiene | capture conflict, shadowing, introduced-identifier collision |
| 372x | determinism | non-deterministic expansion, byte-instability |
| 373x | coverage/debt | missing hygiene/contract/determinism declaration |

## 8. Decisions (ledger §2b — renumbered)

| # | Decision |
|---|---|
| **D209** | **Macro item kind + triad** — `macro` as a base kind (L3); three categories (syntax/declarative/compile-time-executing) as usage patterns over one shape; macro-vs-derive-vs-template distinction with `template` mapped to the `quasi new` family (+ `[template]` manifest section). |
| **D210** | **Hygiene + expansion obligations** — hygienic identifiers (default, verifiable, `@capture` escape); `macro-expansion` / `macro-hygiene` families enter 04 §3b (facets: preservation · determinism · totality); structural-hash identity in 06 §3. |
| **D211** | **Compile-time-executing model** — `eval { … }` clause; pure compile-time code (effect-system enforced); deterministic byte-stable expansion, verifiable + cached. |
| **D212** | **`--macro-delta` + macro coverage** — registered in 06 §6 (ledger §4a); composes with the L6 drift family; macro debt folds into 11 §8; no dedicated coverage flag (L2). |
| **D213** | **Macro verdict kinds + check/measure split** — `macro_expansion` (JSON snake / prose kebab); check = static, measure = instrumented under `@budget` via deterministic doubles, cached by input hash. |
| **D214** | **Macro ladder = cross-cutting column** — `MAC1–MAC4` (proposed §7) reported alongside `--grades`/debt; not a new rung set. |
| **D215** | **Macro band/flag allocation recorded** — primary 37xx / fallback 85xx and `--macro-delta` recorded with claim + fallback in the allocation registry (→ 23-cli-tooling-registry.md), so claims can't drift between notes. |

## 9. Language-vs-harness boundary (ledger L7)

| Compiler (Quasi) declares & checks | Harness decides & orchestrates |
|---|---|
| `macro` declaration syntax + three categories | **which** macro to write vs hand-code |
| hygiene rules; expansion semantics (quasi-quotation, repetition) | macro-library policy (which macros to publish/reuse) |
| `eval` compile-time-execution model; deterministic-expansion checking | **when** to expand / re-expand (orchestration, scheduling) |
| macro verdict kinds; macro drift/coverage metrics | macro-selection strategy per task |
| macro ladder as a cross-cutting column; 37xx band | autonomy level for expansion-heavy changes |

Rule of thumb: the language guarantees the macro is hygienic and its expansion
is verifiable and deterministic; the harness decides macro selection, library
governance, and expansion scheduling.

## See also

- → 18-consolidation-ledger.md (L3/L4/L5/L6; D209–D215; §3b 37xx/85xx; §4a `--macro-delta`; §5 `macro-hygiene`/`macro-expansion`; §6b `macro_expansion`)
- → 10-pseudocode.md §2/§10 (item-kind list + metaprogramming — `macro` joins the kinds; triad lands here)
- → 04-verification-system.md §3b (obligation pipeline), → 06-compiler-architecture.md §2/§4/§6 (store, compile-time execution, CLI registry)
- → 19-derivation-pipeline.md (the derive half of the triad), → 20-test-and-lifecycle.md (`[template]` scaffolding section)
- → 03-language-design.md §9 / → 10-pseudocode.md §14 (dialects — frozen per-file `#![dialect(...)]` attribute; `quick`/`contracted`/`proved`), → 11-new-ideas.md §4/§8 (`@budget`, debt machinery), → 12-glossary.md (macro, quasi-quotation, hygiene, expansion, template, dialect)
