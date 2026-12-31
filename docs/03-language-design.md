# Quasi: Language Design (the fusion)

> **Spec v0 — FROZEN (Phase 0, 2026-12-30).** This note *is* the language
> spec v0. The five v0 pillars and where each lives:
>
> | Pillar | Section | Frozen content |
> |---|---|---|
> | types | §2 | primitives, refinements, structs/enums, traits+laws, generics |
> | effects | §3 | `needs`/`fails`/`provide`, services with contracts, totality interplay |
> | ownership | §4 | linear-by-default algebra, call-site modes, cleanup protocol |
> | contracts | §5 | `requires`/`ensures`, operator obligations, auto-discharge, review events |
> | dialects | §9 | `quick` / `contracted` / `proved`, per-function upgrade |
>
> The **Layer S spec language** (the grammar contracts are written in) is
> frozen in → 04 §3a; its 30-contract benchmark corpus ships at
> `corpus/layer-s/` with a `MANIFEST.md` of per-fragment decidability and
> measured auto-discharge verdicts. v0 covers tiers 1–3 in depth; Layer D
> depth (tier 5) and the proof-object IR (P1-2, → 16) are deferred to
> Phase 1+ and do not block the Phase 0 gate.
>
> **One spelling ships:** collection length and membership use the method
> form `xs.len()` / `x in xs` (not `length xs`); the formatter preserves the
> form as written. (Drift reconciliation per P1-1, → 16-critique-fixes.md.)

Goal: one language where **Blood's loop speed** and **Rattle's proof depth**
coexist, and an agent can climb the verification ladder one function at a time.

Syntax philosophy: small, regular, Rust-adjacent (so model knowledge transfers)
but with Blood's call-site ergonomics and fewer punctuation rules. Every
construct below is graded: `quick` (no contracts) → `contracted` → `proved`.

These choices are not aesthetic — each one is grounded in how AI agents actually
write and think (→ 14-human-vs-ai-coding.md), following the AI-native stance in
→ 13-ai-native-design.md. The full syntax reference is → 10-pseudocode.md, and
the toolchain bootstraps from Rust (→ 15-rust-bootstrap.md).

---

## 1. A first program (the whole ladder in one file)

```quasi
// tier 2: a contract, auto-discharged by the solver
#[total]                                  // proves: terminates, never panics
pub fn page_count(rows: u64) -> u64
    requires { rows >= 0 }                // trivially true for u64; shown for style
    ensures  { result * 25 >= rows }      // "all rows fit on the pages"
{
    (rows + 24) / 25                      // ceil division; obligation: no overflow
}

// tier 1: effects only — services declared, swappable in tests
pub fn load_page(i: u64) -> Vec<Row>
    needs   { std.sys.Fs }
    fails   { std.sys.IoError, Malformed }
{
    let text = std.sys.Fs.read_text("page-$i.txt")?
    std.json.decode<Vec<Row>>(text)?
}

// tier 3+: property test with generated inputs, shrinking, replay
test "pagination covers every row" (seed: u64, mut random: std.rand.Tape) {
    let rows = random.pick(1..=1000)
    assert page_count(rows) * 25 >= rows       // also discharged by the contract
    assert page_count(rows) > 0 || rows == 0
}

// tier 5: ghost invariant + proved law — the top rung, optional per type
pub struct Month {
    n: u8,
    ghost in_range: { 1 <= n && n <= 12 },     // vanishes at runtime
}
```

Reading of the tiers (detail in `04-verification-system.md`):

| Tier | Rung | Cost to author | What's guaranteed |
|---|---|---|---|
| 1 | types + effects | free | shape + service surface |
| 2 | totality attributes | one attribute | terminates / no panic |
| 3 | contracts | `requires`/`ensures` | every-input correctness (auto-discharged where possible) |
| 4 | + property tests & model checking | test blocks | empirical + exhaustive-on-finite-model |
| 5 | + ghost invariants, laws, full proofs | AnTT-style proof effort | everything above, proved, axioms registered |

## 2. Type system

**Primitives:** `bool`, `u8..u128`, `i8..i128`, `f32`, `f64`, `str` (UTF-8),
`char` (refined), plus `void`. No hidden float semantics: NaN-producing ops
are opt-in (`@nan`), matching Rattle's "ask for it explicitly" rule.

**Refinement types (from Blood):** a type may carry a predicate the compiler
enforces, in the canonical declaration form `type Name : Base where pred`:
`Month : u8 where 1..=12`, `NonEmptyStr : str where len > 0`. The `@newtype(NonEmpty)`
attribute is sugar that synthesizes exactly this declaration — plus the
invariant, a constructor contract, and law membership, with a private raw
constructor so the predicate can't be bypassed. Boundary rule: validate
unknown input once, then the refined type carries the guarantee
(parse-don't-validate).

**Text & i18n:** `str` is UTF-8; `str.len()` counts **bytes**, `str.chars()`
counts/iterates code points (`u32`); concatenation is `+`; char literals are
`'a'` / `'\n'` / `'💡'`; string escapes include `\n \t \" \\ \$` (escape
interpolation) and `\u{...}`; raw strings `r"..."` never escape. Text compares
as raw UTF-8; `std.text.normalize` offers NFC/NFD for i18n work. Identifiers
accept Unicode letters, digits, and `_`, and may not start with a digit.

**Dependent extensions (tier 5, optional):** path/length-level refinements
(`Vec<T, n>`) and index ranges available when the author opts into the proof
tier. Day one these are solver-friendly subsets, not full dependent types.

**Structs / enums:** Blood-shaped (`struct`, `enum`, `.Some(x)` / `.Ok(x)`
variant shorthand), with optional `ghost` fields (Rattle) and
`linear struct` / `@derive(Copy)` markers. **Ghost invariants survive
mutation:** every mutating path — including `f(mut x)` exclusive-borrow
mutation, `@derive`d methods on enum variants, and generic instantiation —
carries a ghost-invariant re-establishment obligation (§4, → 10 §3).

**Traits (interfaces) with laws (from Rattle):** implementing a trait may
require proving its laws. Full grammar — impl-for-trait form, bound lists,
associated types, trait-as-value, and effects on traits:

```quasi
pub trait Ord {
    type Item                                    // associated type
    fn cmp(self, other: Self) -> Ordering
    needs { std.sys.Clock }                       // optional: traits may declare needs
    laws { reflexive, antisymmetric, transitive } // proved or auto-discharged
}

impl Ord for Month { ... }                        // impl-for-trait form
pub fn order<T: Ord + Eq>(a: T, b: T) -> Ordering // bound list
fn render(w: impl Show)                           // trait-as-value parameter
fn render_dyn(w: dyn Show)                        // dyn Trait — opt-in dynamic dispatch
```

A generic function's `fails` set may carry type parameters
(`pub fn first<T, E>(...) -> Result<T, E> fails { E }`); the caller
instantiates. Law-carrying traits mean any conforming implementation is
usable without reading it — composition safety for agent-written code.

**Generics:** `<T>` with trait bounds (`fn f<T: Eq + Show>(...)`);
monomorphized or trait-object per `@derive`/perf guide; no type params on
ownership (see §4).

## 3. Effects: `needs` / `fails` / `provide` (from Blood, extended)

- Every function declares `needs { services }` and `fails { errors }`.
- Services are capabilities: `std.sys.Fs`, `std.sys.Clock`, `std.sys.Stdio`,
  `std.sys.Env`, `std.sys.Process`, `std.tasks.Tasks`, ... plus first-party
  doubles: `std.sys.MemFs`, `std.sys.Clock.Fixed`, `std.tasks.Tasks.Deterministic`.
- `provide { ... }` swaps services for a test scope; resolution at compile time.
- Error composition: `f()?` propagates, `f() ?? v` defaults,
  `f() catch { E { .. } => v }` handles, `fail .BadInput` raises.
- **New in Quasi:** services themselves carry contracts and laws
  (`07-stdlib-ecosystem.md`), so a fake must satisfy the same `requires`/
  `ensures` as the real service — swapping a service can't silently change
  semantics. The checker proves double-vs-service conformance at tier 3+.
- Totality attributes interact: a `#[total]` function (terminates **and** never
  panics) may not `need` IO services unless marked `#[unconfined]` — which
  waives **only** the no-IO restriction; termination is still required,
  relative to a fair-scheduler contract on the services it needs
  (`std.tasks.Tasks` / `std.sys.Clock`).

## 4. Ownership & memory (fusion of Blood + Rattle)

The model is Blood's ownership-without-lifetimes ergonomics carrying Rattle's
linearity guarantee — **used exactly once, no silent leak** — stated as a
precise algebra rather than a slogan:

- **Linear by default, precisely:** every value is owned by exactly one scope
  at a time; every ownership event either transfers the value or borrows it;
  a value whose owner leaves scope without a hand-off is deterministically
  freed. Types opt into `Drop` (custom cleanup) or `@derive(Copy)` (bitwise
  copy — no ownership event at all). No GC, no hidden RC: single owner frees
  at scope end; small buffers inline (≤ 24 B); `Box<T>` 8 B.
- **Defaults:** `let x = e` **takes ownership** of `e`'s value unless the type
  is `@derive(Copy)`; assignment `a = b` moves `b`; `return e` transfers the
  return value to the caller; field access `x.f` borrows (shared or exclusive,
  per the surrounding mode); construction `T { ... }` moves each field value
  into the new owner.
- **Call-site modes** (Blood): `f(x)` shared borrow / `f(mut x)` exclusive
  borrow / `f(move x)` transfer. Method dot-`mut` automatic. Receiver modes
  mirror the call-site modes — `self` / `mut self` / `move self` (consume).
- **Reference escape:** a returned `&T` is a **scope-anchored borrow** — the
  owner of the referent is pinned to at least the caller's enclosing scope.
  No lifetime syntax anywhere; the checker infers the anchor and diagnostics
  name the fix ("extend `x`'s scope" / "return an owned `T` instead").
- **Boundary transfer:** values crossing a package/service boundary transfer
  by default; borrows crossing them must be scope-anchored (reference-escape
  rule above) or explicitly shared via the kit below.
- **Sharing kit:** `Shared<T>` (atomic RC, linear API), `Channel<T>`/`Sink<T>`,
  scoped `fork { ... }` + `x.share()`.
- **Cleanup protocol (reconciling abort with defer):** `defer`/`errdefer` run
  in reverse registration order on **every** exit path — normal completion,
  `?`/fail propagation, and cancellation. A panic **aborts without unwinding,
  after the in-scope defer handlers have run**: the cleanup set is statically
  known to the checker, so "abort" and "defer on every exit" are the same
  mechanism — no stack unwinding, no resume semantics.
- **Cancellation ownership:** a cancelled `race`/`timeout` sibling runs its
  in-scope `errdefer` handlers and deterministically releases its resources —
  no unwind, no leak.
- **Escape hatches, all explicit:** `unsafe { ... }` blocks carry an
  enumerated obligation set — **aliasing** (no shared borrow live while an
  exclusive borrow exists), **invariant maintenance** (every ghost invariant
  and refinement predicate of the types touched still holds), and the same
  guarantees the checker would have inferred — discharged like any other
  obligation (§5). Numeric opt-ins: `#[wrap]` (wrapping arithmetic) and
  `@nan` (NaN-producing float ops).

## 5. Contracts (from Rattle, made agent-friendly)

```quasi
pub fn at(self, index: u64) -> &T
    requires { index < self.len() }        // caller proves
    ensures  { result == self[index] }      // callee proves; never runs
```

(The `-> &T` return is a scope-anchored borrow — §4 reference-escape rule.)

- Contract text is a proposition in the **spec language** (see `04`); it never
  executes. Zero runtime cost — proofs replace runtime checks.
- **Operator obligations by default** (Rattle): no overflow, nonzero divisors,
  in-range indices, fitting casts (including float→int: not NaN, in target
  range, fraction dropped). The checker emits named obligations; `prove` verb
  answers them one at a time. **Per dialect:** in `quick`, a violation traps
  at runtime; in `contracted`/`proved`, obligations are proof obligations —
  no runtime check — and any **unproven** obligation fails `quasi check` at
  the ship gate. `#[wrap]` opts into wrapping semantics instead.
- **Auto-discharge first:** borrow-checker facts and solver-decidable goals are
  discharged automatically; the agent only sees *open goals with known facts*.
- **Gradual:** a function with no contract still gets tier-1/2 guarantees;
  dialects mix and call each other (`#![dialect(...)]` per file, Rattle-style).
- **Contract changes are review events:** tooling flags any edit that weakens a
  `requires`/`ensures` or adds an axiom (guards the "agent deletes the test
  case" failure mode). Axioms are declared as first-class items —
  `pub axiom Name : <proposition>` — and surface in `quasi check
  --contract-delta` output (→ 10 §2).

## 6. Concurrency (fusion)

- **Structured tasks** (Blood): `race { ... }`, `parallel { ... }`, time-limited
  tasks; a scope waits for all children; cancellation is scoped. **Spawn
  scoping:** `std.tasks.spawn` is valid only inside a structured scope (a
  function body running under a task scope, or `fork`/`race`/`parallel`/
  `timeout`) — the enclosing scope waits for every spawned child; no detached
  tasks. A cancelled sibling runs its in-scope `errdefer` handlers and
  deterministically releases its resources (§4).
- **Verified concurrency** (Rattle): `Mutex<T, level>` with **numeric lock
  levels** — `m.lock()` acquires a scoped guard, released on every exit path
  (§4 cleanup protocol). Lock levels let the checker prove deadlock freedom;
  emitted obligations include non-decreasing acquisition order, no re-entrant
  acquisition, and **no blocking service calls while holding a lock**.
- **Deterministic simulation by default in tests** (Blood): provide
  `std.tasks.Tasks.Deterministic` + `SimClock` and concurrency tests replay
  exactly (seeds, `--replay`). `Tasks.Deterministic` pins the fair-scheduler
  contract that `#[total]`/`#[unconfined]` termination is relative to (§3).
- `async`/awaits available (Rust-familiar); totality attributes apply per
  function (`#[total]` async fns must still terminate relative to the
  fair-scheduler contract — scheduler-driven loops complete under it).

## 7. Metaprogramming: `@derive` (from Blood)

Compile-time codegen attributes: `@derive(std.Json, Eq, Show, Copy)`,
`@derive(cli.Command)`, `@derive(http.Api)` (router + client from one service
definition, testable without sockets via `Http.App` + `Call.Loopback`),
`@derive(sql.Row)`, plus the FFI pair: `@ffi` (inbound — bindings generated
from a foreign C-ABI interface) and `@export` (outbound — a function or
service published under a stable symbol). FFI boundaries carry an axiom: the
foreign contract is taken as given and registered (`quasi axioms`).
`layer Name.Live: Name { ... }` implements a service; layer names follow
`<Service>.<Impl>` (`Store.Memory`, `PageApi.Live`). Derives are themselves
contract-aware: derived code inherits the source type's invariants and laws.

## 8. Syntax rules (smallness as policy, from Blood)

- One statement per line; `//` and `///` comments only (no `/* */`).
- No trailing semicolons inside blocks; `?`/`??`/`catch` for errors.
- **Attributes always precede the keyword**: `#[total] pub fn …` — attributes
  come first, then the declaration keyword, then the name, then clauses
  (full slot pattern in → 10 §2).
- `for i in 0..n`, `1..=n`; guards `x if ...`; **one pattern grammar** shared
  by `match` and `if`: `if x is .Some(v)` (`if let` is abolished).
- **Named binding:** named arguments are REQUIRED for 3+ parameters;
  positional is allowed for ≤ 2; the formatter PRESERVES the named form as
  written (it does not normalize to positional).
- `intend` is the single goal-declaration keyword — an optional block
  `intend { goal / rationale / rejects / anchor }` placed immediately after
  the declaration header (before `requires`/`needs`/`fails`/`provide`); it
  doubles as the cognitive-loop "intend" step (→ 10 §11). `intent` as a
  separate keyword is abolished.
- String interpolation `"hi $name (${expr})"`; raw `r"..."` and `"""..."""`.
- Naming: no stutter (`csv.parse`), `as_`/`to_`/`into_`/`from_*` conventions,
  `Owner.Companion` for builders — codified in `blood guide naming`-style card.
- **Every syntax decision is an eval hypothesis** (`05-agent-workflow.md`):
  the compiler may reject an unwanted form, warn-and-normalize, or accept —
  decided by agent-eval results vs compiler cost.

## 9. Dialects / adoption path (from Rattle)

| Dialect | For | Guarantees |
|---|---|---|
| `quick` | prototypes, scripts, agent throwaways | types + effects + ownership; operator violations **trap at runtime**; panics allowed |
| `contracted` | normal production code | + totality + requires/ensures (auto-discharged); operator violations are **proof obligations** — unproven ones fail `quasi check` at the ship gate |
| `proved` | critical modules | + ghost invariants, laws, full proofs, axioms registered |

Dialects call each other freely; upgrade is per-function. `quasi check` reports
the current grade mix of a package so an agent (or human) can see coverage at
a glance — e.g. `quasi check --grades` → `tier1: 62%, tier3: 31%, tier5: 7%`.

## 10. Consolidation layers (50-lens pass)

The discovery pass added a **named layer** per discipline on top of the fusion
above. Contested stances are locked in → 18 §1 (L1–L7); this section states what
each *fold* lens contributes to the **language** surface. Each block names its
decision range (→ 18 §2a, renumbered) and where the rest of its content lives.
Scope rule throughout: the language **declares & checks**; the harness
**decides & orchestrates** (→ 00 "Scope").

### 10a. Zoned `fn` clause order (canonical — → 18 L4)

New clauses slot into **zones**; the relative order of what is present never
varies. Canonical order (attributes → keyword → name → clauses → body):

```
#[attributes]  pub fn name(params) -> ReturnType
    intend { ... }                 // INTENT   — why this exists
    requires { ... }               // PROMISE  — what it guarantees
    ensures  { ... }
    schedule { ... }               // CONCERN  — when / trigger / how often
    cache    { ... }               //          result reuse: key/fresh/invalidate
    task     { ... }               //          concurrency lifecycle
    needs { ... }                  // EFFECT   — what it touches
    fails { ... }
    on_fail { ... }                // RECOVERY — compensation (recover folds in)
{ body }
```

`recover` vocabulary (retry / fallback / escalate) folds into `on_fail` as
slots, not a separate clause (→ 36-recovery-resilience.md). New attributes:
`#[perf(...)]`, `#[safety(...)]`, `#[quality(...)]`, `#[evolve(...)]`,
`#[since(...)]`, `#[role(...)]`. New base kinds: `macro`, `policy`, `embed`,
`refactor`, `resource`, `schedule`, `env`; new support forms: `plugin`,
`tenant`, `boundary` (→ 10 §2).

### 10b. Context layer — `focus` (context-workspace, D28–D32)

A `focus` working-set declaration names the slice of the store an agent (or a
`quasi` invocation) reasons over; `--context-delta` reports working-set drift.
The compiler declares/checks the scope; the harness chooses what to focus.
(→ 11-new-ideas.md, → 12-glossary.md.)

### 10c. Identity & roles (identity-roles, D33–D36)

Agent identity & roles as language constructs: the `#[role(...)]` attribute plus
the `identity-capability` / `role-scope` obligation families entering 04 §3b.
The language declares *what a role may do*; the harness decides *who plays it*.
(→ 29-governance-audit.md.)

### 10d. Domain vocabulary (domain-modeling, D61–D67)

`domain` / `rel` / term declarations give a typed ubiquitous language:
`pub domain Order : { ... }`, relations with cardinality, and the
`domain-rel-card` / `domain-ubiquitous` obligation families. Carried by a
`domain` clause on a struct or the `policy` kind. (→ 26-data-persistence.md,
→ 12-glossary.md.)

### 10e. Temporal semantics (temporal, D68–D74)

`Duration` (literal grammar `5min`, `1h30min` — already in §2 / 10) and **`Instant`**
(new) as first-class temporal types, plus a `temporal` contract clause and
`SimClock` composition (→ 07 §1). Obligation families `temporal-contract` /
`temporal-determinism`. (→ 10 §3, → 12-glossary.md.)

### 10f. Accessibility & i18n (accessibility, D129–D136)

A11y rungs + locale/i18n as a declared surface: the `std.a11y` service family,
`--a11y-delta` / `--i18n-delta` / `--locale-delta`, and the `a11y-conformance` /
`i18n-completeness` obligations. Text/i18n syntax is already in §2 (str/char,
`std.text.normalize`). (→ 07 §2, → 10 §3.)

### 10g. Memory & state (memory-state, D137–D142)

State scope/persistence as a declared layer over the ownership algebra (§4):
the `state-scope` / `state-persistence` obligations, `--state-drift` /
`--memory-delta`. The language declares *how state is scoped and persisted*; the
harness chooses the retention policy. (→ 11-new-ideas.md, → 12-glossary.md.)

### 10h. API surface (api-interface-design, D151–D156)

API surface, ergonomics, and shape-level evolution: `--api-delta` /
`--api-coverage`, `api-shape-evolution` / `api-discoverability` obligations.
Composes with §3 (effects) and §5 (contracts) — an API item is a service with
contracts. (→ 10-pseudocode.md, → 33-structural-evolution.md.)

### 10i. Goals & constraints (goals-intent D48–D54; constraints-policies D37–D41)

`intend` (already the single goal keyword, §8) is extended by goal kinds +
satisfaction + traceability obligations (`goal-satisfaction`,
`goal-traceability`). Constraints/policies add the `policy` kind (rule/policy
taxonomy + scoping) → 29-governance-audit.md, → 10 §2.
