# Quasi: The Verification System

Design center: **five tiers, one ladder, all incremental.** An agent climbs at
its own pace; the checker tells it what the next rung costs and what it buys.

**Thesis:** incremental re-verification < 1 s per edit at every tier;
first-time deep-proof cost is amortized via the obligation cache and runs on an
async proof track. The interactive loop only ever waits on *re*-verification;
first-time tier-4/5 work is dispatched to background proving workers
(→ 06 §3) and never blocks the edit–check–prove loop.

```
tier 5  proved        ghost invariants, interface laws, full proofs, axioms registered
tier 4  explored      + property tests (shrinking, seeds, replay) + model checking
tier 3  contracted    requires/ensures on every public function
tier 2  promised      totality attributes (#[total], #[never_panics], #[unconfined])
tier 1  typed         types + effects + ownership (always on, zero ceremony)
```

## Tier 1 — typed (always on)

Types, effects (`needs`/`fails`), ownership (linear-by-default, call-site
modes). No author cost. Guarantees: shape, service surface, memory safety.

## Tier 2 — promised (one attribute)

Rattle's totality levels, verbatim in spirit. Attribute semantics (panic set,
measure obligations, unconfined IO waiver) are canonicalized in → 03 §6 /
→ 10; this table states what the checker holds you to:

| Attribute | Guarantee the checker holds you to |
|---|---|
| `#[never_panics]` | no panic paths — the panic-source set is enumerated (→ 03 §6), and the abort-after-defer model makes this checkable: `defer`/`errdefer` handlers run in reverse order on **every** exit path, including panic (cleanup protocol in → 03 §5) |
| `#[total]` | + terminates. Termination measures are **optional** user annotations; when absent the checker auto-suggests one (loop measure = a decreasing, bounded-below expression) and the author confirms or edits |
| `#[unconfined]` | may perform IO (escape hatch from `#[total]`); exact waiver semantics (IO-purity only vs termination) per → 03 §6 |

Termination proofs use the same measure machinery as Rattle:
`loop-measure = length(items) - i`, decreasing each iteration, ≥ 0. Measures
are the *suggested* default, never a required annotation tax (P0-7): tier 2
stays "one attribute" because auto-suggestion covers the common shapes and
`@budget`-bounded recursion gets a measure for free (→ 11 §4).

## Tier 3 — contracted

`requires` / `ensures` in the spec language. Key design decisions:

### 3a. The spec language: two layers, one surface

- **Layer S (spec core):** first-order + equality + user-defined predicates,
  quantifiers, induction over declared datatypes. Decidable-ish fragments map
  straight to SMT (Z3-style) for auto-discharge. This is what 90% of agent
  contracts need (`result ≡ larger x y`, `index < length self`).
- **Layer D (dependent extensions, optional):** path quantification, length-
  indexed vectors, type-level predicates — for tier 5 work. AnTT-family
  (Lean/Agda-like): proofs are values; `record { ... }` per obligation;
  `λ known.` binds facts at the obligation site.

**Phase 0 exit gate (P1-1).** Layer S is not "one paragraph" at freeze time:
the spec-freeze phase must produce

1. a **frozen minimal Layer S grammar** — quantifier syntax, datatype-
   induction rules, the user-predicate library, and the SMT mapping
   (decidability check per fragment: which Layer S shapes auto-discharge and
   which fall to manual goals);
2. a **30-contract benchmark corpus** (committed, incl. quantifier and
   induction cases) used to measure the auto-discharge rate — the quantitative
   trigger for D6 (< 60% auto-discharge forces a redesign);
3. spec-style drift reconciled against the canonical surface in → 03 / → 10
   (e.g. `length self` vs `self.len()` — one spelling ships).

Rationale: Rattle shows dependently typed proofs scale to real artifacts
(zlib, ray tracer, verified compiler); Blood shows agents need a fast
auto-answer. Layer S gives the fast answer; Layer D is opt-in depth. A single
tactic language (`grind`-style auto + `elim`/case splits) serves both.

#### 3a-i. Frozen minimal Layer S grammar (v0)

Contracts, axioms, and spec declarations are propositions in the grammar
below. It is deliberately small: one proposition grammar, terms and
propositions unified (the checker sorts by type), and sugar with named
desugarings so the formatter can normalize without new syntax.

```
prop    ::= imp
imp     ::= or { impop or }                     // impop: "=>" | "<=>"
or      ::= and { "||" and }
and     ::= rel { "&&" rel }
rel     ::= arith [ cmpop arith ]               // bare terms are Bool props
cmpop   ::= "==" | "!=" | "<" | "<=" | ">" | ">="
arith   ::= unary { addop unary }               // addop: "+" | "-"
unary   ::= "!" prop | "-" arith | mul
mul     ::= postfix { ("*" | "/" | "%") postfix }
postfix ::= primary { suffix }
suffix  ::= "." name [ "(" args ")" ]           // field access / method (len)
          | "[" arith "]"                       // indexing (Seq/Array theory)
primary ::= quant | ite | variant | atom
quant   ::= ("forall" | "exists") binder [ "|" prop ] "." prop
binder  ::= name ":" type                       // type: base, datatype, Vec<T>,
          //                            or "T -> T" (predicate variable, → F6)
ite     ::= "if" prop "then" prop "else" prop
variant ::= "." name [ "{" field [ ":" term ] { "," ... } "}" ]
atom    ::= INT | BOOL | name | name "(" args ")" | "(" prop ")"
          | arith "in" range
range   ::= arith (".." | "..=") arith
args    ::= [ term { "," term } ]
```

Frozen readings and desugarings (the checker lowers these before SMT):

- **`result`** is the postcondition variable inside `ensures`; `self` inside
  methods; parameters and `self` are the precondition variables inside
  `requires`.
- **Free spec variables are implicitly universally quantified** — in axioms
  and in contract propositions alike (`pub axiom f_eq_g : f(x) == g(x)`
  quantifies `x`). Explicit `forall`/`exists` binders shadow this.
- **Sugar:** `a => b` ≡ `!a || b`; `a <=> b` ≡ Boolean equality of props;
  `x in lo..hi` ≡ `lo <= x && x <= hi`; `x in lo..=hi` ≡ `lo <= x && x <= hi`
  (inclusive); `x in xs` ≡ collection membership (→ 3a-iii).
- **Quantifier form:** `forall x: T | guard . prop` ≡
  `forall x: T . guard => prop`. The binder type `T` is a base type, a
  declared datatype, `Vec<T>`, or a function type `T -> T` (predicate
  variable — an F6/higher-order shape, → 3a-iv).
- **Sorts:** `i*`/`u*` → integer arithmetic (bit-width range obligations are
  the operator layer's job, → 03 §5, not Layer S's); `f*` → real arithmetic;
  `bool` → Boolean; declared datatypes and `Vec<T>` → datatype/sequence
  theories (→ 3a-iv).
- **Match in spec bodies** uses the canonical `match` surface (→ 10 §7):
  `match xs { .Nil => 0, .Cons { head, tail } => head + sum(tail), }` —
  exhaustive by construction, arms separated by commas.

#### 3a-ii. Datatype induction (frozen rules)

- **Declared datatypes** (`pub enum`, → 10 §3) with recursive variants are
  the induction domain. v0 freezes **structural induction only**: each
  recursive datatype gets an auto-generated induction principle — base case
  per nullary variant, step case per variant with one induction hypothesis
  per recursive field. The principle is checker-internal (not author syntax);
  authors write the *contract*, the checker closes the induction.
- **Spec functions** are `pub fn` declarations used inside propositions:
  no body → an uninterpreted symbol (F1); with a body → a definition,
  structurally recursive when its body references itself (the recursive call
  must be on a strict field subterm — the checker enforces structural
  descent, so termination is free at tier 3).
- **Spec predicates** are `pub pred Name(params)` — Bool-valued symbols,
  uninterpreted unless given a body or axioms. Assumptions about them are
  declared as first-class `pub axiom Name : prop` items (→ 03 §5), so every
  discharge verdict names the axioms it used (`quasi axioms` lists them).
- **Induction-shaped contracts** (∀ over a datatype whose property must
  hold at every depth) are exactly the cases the auto-generated principle
  closes; the SMT-only path alone returns `unknown` on them — that gradient
  is measured in the corpus (→ 3a-v).

#### 3a-iii. User-predicate library (frozen v0 set)

| Group | Members | SMT mapping |
|---|---|---|
| logic | `!` `&&` `\|\|` `if..then..else` `=>` `<=>` | Boolean connectives, `ite` |
| equality/order | `==` `!=` `<` `<=` `>` `>=` | `=`/`<`… over the term sort |
| arithmetic | `+` `-` `*` `/` `%` | integer/real `+ - * / mod` (Euclidean for `/`,`%`) |
| ranges | `a..b` `a..=b`, `x in range` | bounded comparisons (→ F3) |
| collections | `xs.len()` (u64), `xs[i]`, `x in xs`, `Empty(xs)` ≡ `xs.len() == 0`, `NonEmpty(xs)` ≡ `xs.len() > 0`, `Sorted(xs)` ≡ `forall i j . 0 <= i < j < xs.len() => xs[i] <= xs[j]`, `NoDup(xs)` ≡ `forall i j . i < j < xs.len() => xs[i] != xs[j]` | sequence/array theory: `len`, `nth`, membership as `exists`-index; `Sorted`/`NoDup` are definitional (the desugarings above ship, not axioms) |
| user | `pub pred P(...)` + `pub axiom A : prop` | uninterpreted function symbols + asserted axioms |

One spelling ships for collections: `xs.len()` / `x in xs` (method form;
`length xs` is abolished — see the v0 header in → 03).

#### 3a-iv. SMT mapping & decidability per fragment

Each Layer S shape maps to a solver fragment. "Auto" = the auto-discharge
pass decides it silently; "manual" = it becomes a printed open goal (agent
answers, or Layer D / induction principle closes it).

| Fragment | Layer S shape | Theory | Decidable? | Discharge |
|---|---|---|---|---|
| **F0** | QF linear integer/real arithmetic + `ite` + ranges | LIA/LRA | yes (complete) | auto |
| **F1** | QF equality over uninterpreted fns/preds, incl. congruence; collections via Seq/Array (`len`/`nth`/membership) | EUF + Seq/Array | yes (congruence closure; Seq is decidable for QF shapes) | auto |
| **F2** | ∃-prefix only (∃ over arithmetic/datatype domains, QF body) | LIA/LRA + datatypes | yes (Presburger; datatype witness instantiation) | auto |
| **F3** | bounded ∀ (`forall x \| x in range/guard . P`) | bounded expansion → QF | yes | auto |
| **F4** | unbounded ∀ over numeric domains, linear body (Presburger, no UF mixing) | LIA/LRA | yes | auto |
| **F5** | ∀/∃ over declared datatypes + structural recursion | datatypes + recursive-fn axioms + auto-generated induction principle (3a-ii) | yes for structural shapes; induction goals need the principle | auto with principle; solver-alone `unknown` on deep-induction goals → manual |
| **F6** | ∃∀ alternation across mixed domains, ∀ over predicate variables (`T -> T` binders), nested alternation with UF | — | not in general | manual (Layer D / AnTT track) |

Boundary rules (frozen): quantifier alternation beyond one level, UF mixing
with unrestricted quantifiers, and predicate-variable quantification are
the undecidable escapes — they land on the manual track rather than being
rejected, so an agent can still ship a tier-3 contract in F6 shape by
answering the open goal.

#### 3a-v. Corpus & measurement (the D6 instrument)

The frozen grammar is measured, not asserted: `corpus/layer-s/` ships
**30 contracts** (`NNN-<slug>.quasi`, one obligation each, spanning F0–F6
including quantifier and induction cases) plus `MANIFEST.md` (per-contract
fragment, SMT theory, decidability, and *measured* discharge verdict) and
`check.sh` — a self-contained POSIX shell + awk Layer S → SMT-LIB
translator that drives the provisioned `z3` binary, checks
`requires ⇒ ensures` validity per contract, and reports the
auto-discharge rate. **D6 trigger (→ 09):** a measured rate below 60%
forces a Layer S redesign (fewer auto-dischargeable shapes, richer
predicate library, or tactic-language investment); the run must pass or
the fallback decision must be logged (→ 04 §3b D7 wording). Run it with
`sh corpus/layer-s/check.sh`.

### 3b. The obligation pipeline (per function)

1. Compiler lowers function to MIR (formal semantics — `06`).
2. Contract → proof obligations over MIR: preconditions (caller side),
   postconditions (callee side), operator obligations (overflow/div/index/cast),
   invariant preservation, law satisfaction, and — for concurrent code —
   **no-blocking-service-call-while-holding-a-lock** obligations (lock levels
   alone don't prove deadlock freedom: blocking-while-holding, re-entrant
   acquisition, and async/channel hand-off each get a named obligation; →
   03 §6 lock syntax) and **scheduler-termination** obligations measured
   relative to the `std.tasks.Tasks.Deterministic` contract (spawned tasks
   must respect the termination measure of their scheduler; → 03 §6/§9). The
   consolidation pass adds ~50 named **obligation families** (cache, tenant,
   schedule, edge, concurrency, data-quality, streaming, units, governance, …)
   entering this same step, each with structural-hash identity (step 5); the
   full registry is → 18 §5 (SSOT).
3. **Auto-discharge pass:** borrow-checker facts + solver-decidable goals are
   discharged silently (Rattle: "the compiler does the routine proofs").
4. Remaining **open goals are printed with the facts known at that point in
   the code** — the agent answers them one at a time, copying goal names from
   the output, never guessing (Rattle skill rule).
5. **Obligation identity & invalidation (P0-1).** Every obligation has a
   stable identity: a **structural hash of the obligation statement plus its
   dependency set** — the MIR subgraph nodes it reads, the spec text it cites,
   and the solver version + config. Cache keys include solver
   version/config, so a toolchain or solver upgrade re-proves rather than
   reuses stale verdicts. The **invalidation graph** is the dependency graph
   over those hashes: an edit recomputes hashes transitively and re-proves
   only obligations whose statement-or-dependency hash changed. One
   `requires` edit invalidates the callee's precondition obligations *and*
   every caller proof that cites the changed predicate — but callers citing
   unchanged obligations keep their cached proofs (the common case: a narrow
   contract edit re-proves a narrow subgraph, not the package).
6. **Proof cache + async track.** Obligations are content-addressed; an edit
   re-proves only the invalidated subgraph, synchronously (< 1 s gate).
   First-time deep proofs (tier 4/5, depth-heavy model checks) are dispatched
   to the **async proof track** — background proving workers (fleet-shaped,
   → 11 §6) — so the interactive loop never blocks on first-time work.
   **Proofs must be as incremental as checks** — this is Quasi's biggest
   synthesis requirement and neither source language fully delivers it
   (Rattle's incremental checker exists but proof depth is the open question;
   Blood has no proofs at all).

**Fallback trigger (D7).** If the Phase 0 reproof spike (→ 16-critique-fixes.md
experiments #1) or the Phase 2 blocking demo (→ 08) misses the gate —
auto-discharge < 60% or reproof ≥ 1 s — tier 3 falls back to solver-only
checking (no persistent proof objects) with tier-5 proofs cached separately;
the fallback decision is logged in → 09 D7, not silently absorbed.

### 3c. Contract hygiene rules (encoded in tooling)

- Specs can't depend on proofs; proofs can't add axioms silently.
- Weakening a contract or adding an axiom is flagged as a **review event**
  (diff annotation + `quasi check --contract-delta`), guarding against the
  "fix the test by deleting the test case" agent failure mode.
- `quasi axioms [--package P]` lists every assumption a package accepts
  (Rattle's per-crate axiom allow-list, generalized).

## Tier 4 — explored

### Property tests (from Blood, kept whole)

- Test signature declares generators: `test "..." (seed: u64, mut random: std.rand.Tape)`.
- Failures **shrink** to minimal counterexamples and print `--replay TOKEN`.
- CLI: `--seed N | --seeds N | --seed START:COUNT | --fuzz N|Ns | --replay TOKEN`,
  `--trials N`, `--shrink-probes N`, `--timeout`.
- Determinism: same seed ⇒ same failure, always. An agent can bisect any
  failure across runs.

### Model checking (from Blood's `verify`)

- A condition is tested in **every reachable state of a finite model**.
- Model-check items are declared `model "name" (…)` (the `verify` keyword is
  reserved for the cognitive body block and the `quasi verify` CLI verb —
  canonical forms in → 10 §13); results cached in the store.
- **Model-extraction semantics (VER-7).** "Finite model" is defined, not
  hand-waved: the extractor records, per model item —
  - **bounded parameters** — which function arguments/types are concretized
    and their bounds (`per_page: 1..=4`, `rows: Vec<Row>` with `len ≤ 8`);
    unbounded params get a declared default bound;
  - **state-space bounds** — max states / transition depth / task count
    before the explorer stops, reported alongside the verdict;
  - **heap & string modeling** — the abstraction chosen for non-finite
    surfaces (heap → finite uninterpreted regions with aliasing facts;
    `str` → bounded alphabet and length, or symbolic length with a declared
    max); each abstraction is part of the model item's identity, so changing
    a bound invalidates the cached verdict.
- Same CLI surface as tests (`quasi verify`), results cached in the store.
- Sweet spot for agent-written state machines: protocols, caches, schedulers.

### Refinement workflow (from Rattle's zlib example)

- Write a ~readable **reference implementation** with its contract.
- Agent replaces it with N optimized implementations (algorithm change,
  SIMD, even assembly) — all must satisfy the *same* contract, including the
  error-outcome contract (success / invalid / too-small style triads).
- **Scope (VER-10): refinements are stated at MIR-level-or-higher.** The
  differential guarantee is a proof over MIR semantics (→ 06 §1), so every
  implementation — reference or optimized — must be expressible at MIR level
  or above. An assembly- or SIMD-level optimization participates only with a
  MIR-level refinement mapping (or by being lifted to MIR); hand-written
  lower-level code without that mapping is benchmark-only, not
  contract-bearing.
- Differential guarantee is a proof, not a fuzz: "the fast version gives the
  same answers as the reference, for every input the contract admits."
- Tooling: `quasi refine --against REF` sets up the obligation set automatically.

### Scenario model-check (simulation-scenarios, D19–D21)

Scenarios are a declared, model-checkable surface: a scenario names a state
machine plus a set of reachable-state assertions, checked by the same
`quasi verify` explorer as §"Model checking" (declared as a `model` item with a
scenario shape — no new base kind, → 18 L3). `--scenario-delta` /
`--scenario-coverage` (coverage rides debt, §"Cross-cutting" 7); the
`scenario-model-check` obligation family enters §3b. Simulation probes are the
agent-facing surface (→ 05 §5).

## Tier 5 — proved

Everything above, plus:

- **Ghost fields / invariants** (Rattle): `ghost in_range: { 1 <= n && n <= 12 }`
  — proof-time only, zero runtime bytes; constructor must supply the proof.
- **Interface laws** (Rattle): trait implementations prove declared laws
  (Ord: reflexive/antisymmetric/transitive; Monoid: assoc/identity; ...).
  Std lib ships law packs; `quasi laws --trait Ord` shows what's required.
- **Verified unsafe:** `unsafe { ... }` blocks carry obligations like any code;
  a fully proved package with no foreign code has no UB.
- **Axiom register:** every assumption (including C-FFI contracts taken as
  axioms) is listed per package; `quasi axioms` is the audit surface.
- **Aspiration (from Rattle):** two O3 builds of the whole system match byte
  for byte — the strongest available signal that the compiler is deterministic
  and the proofs mean what they say.

## Cross-cutting: what makes the ladder work for agents

1. **Every tier's verdict is machine-readable** (`--json`): grade mix, open
   goals, obligation names, shrink tokens, axiom lists.
2. **Every tier is incremental.** Edit → re-check only the invalidated
   subgraph (obligation identity per §3b), at whatever tier the function sits
   at. Budget: tier-1 recheck < 100 ms per changed function (Rattle's
   incremental goal), tier-3 reproof < 1 s for typical contract edits,
   tier-4/5 cached per obligation; first-time deep proofs run on the async
   proof track (§3b), off the interactive clock.
3. **The ladder is visible:** `quasi check --grades` prints the tier mix per
   package; `quasi check --next` suggests the cheapest rung that would close a
   named gap (e.g. "page_count has no contract; adding `ensures` costs 1
   obligation, auto-dischargeable").
4. **Failure messages name the fix** (Blood's diagnostics policy): every
   refusal includes the obligation, the known facts, and 1–3 concrete repair
   options — because the reader is usually an agent in a loop.
5. **Tests and proofs are the same currency:** property tests, model checks,
   and contracts all live in the store as verdicts; `quasi test` may skip a
   property test whose *contract* already covers it — but the skip is a
   **store-recorded, auditable obligation** (VER-7): the verdict names the
   covering contract and its hash, is queryable with `--json`, and a wrong
   skip is as reviewable as a wrong proof (→ 06 §2).
6. **Tier × dimension reporting (→ 18 L5).** Every area's completeness is a
   **cross-cutting column** reported alongside the 5-tier ladder on
   `quasi check --grades` and `quasi debt` — not a parallel ladder axis, not
   folded into an existing axis. Reporting shape:
   `tier1: 62% tier3: 31% tier5: 7% | <dim>: <rung> N%, …` — the tier ladder
   stays the spine; each dimension adds its rung distribution as a column.
   Ladder prefixes are collision-audited (→ 18 §7); the one mandatory re-anchor
   is reflection `R0–R4` → **`RL0–RL4`** (collides with the runtime tiers
   R0–R2, → 06 §8).
7. **Coverage rides the debt machinery (→ 18 L2).** Coverage/completeness is
   **not** a dedicated `--<area>-coverage` flag and **not** a third verdict
   kind — it rides the existing debt machinery: `quasi debt` scores it,
   `quasi check --grades` reports it as a column, `quasi check --next` proposes
   the cheapest rung; named gaps carry prices with an `area` discriminator
   inside the existing `debt_verdict`. The principled split: **flags for change
   detection** (delta/drift), **debt machinery for scoring** (coverage). One
   recorded exception: refactoring keeps a `--refactor-coverage` flag (coverage
   as an *event*) via the flag-vs-metric split (→ 18 L2).

## Hot-reload: the pre-swap gate

Hot-reload (→ 17-hot-reload.md) extends the ladder to a *running* program: new
code is verified **before** it lands in a live heap. `quasi hot --check`
composes three existing mechanisms into a **`swap-ready` verdict**:

1. **Incremental re-verification** of the changed MIR subgraph (< 1 s budget,
   → 06 §2) — obligation hashes cover only the changed subgraph, so there is no
   full re-proof.
2. **Contract-delta detection** — no silent weakening of `requires`/`ensures`
   (→ 03); a weakened contract is a review event, not a silent swap.
3. **Selective testing** — only re-test what the change could break; skipped
   verdicts are store-recorded and auditable (VER-7).

The gate is the ladder's "every tier is incremental" rule applied to live code:
the swap lands only after the changed parts re-verify, the contract is
preserved, and the affected tests pass. State migrates in place (→ 17 §3) so
identity and references survive the swap.
