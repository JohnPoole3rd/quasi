# Quasi: The Complete Pseudocode Reference

> Every construct of the language, written out. This is the concrete realization of
> → 03-language-design.md (the fused design) and → 13-ai-native-design.md (the AI-native
> stance); the verification tiers it serves are in → 04-verification-system.md, and the
> bolder ideas it leaves room for live in → 11-new-ideas.md. Terms are defined in
> → 12-glossary.md.
>
> **Thesis check:** every construct below must keep the edit–check–prove loop **under one
> second at every depth of verification**. Where a feature costs loop time, the cheaper
> form is shown first.

**Reading the examples.** All examples are one coherent language: a pagination domain
(`Row`, `Page`, `PageQuery`, `page_count`, `paginate`) runs from §1 to §16. Syntax forms
are hypotheses tested on agent evals (→ 05-agent-workflow.md §5); the canonical choices
below are what the eval harness should defend.

---

## 0. Reading conventions

| Convention | Meaning |
|---|---|
| `keyword name : type ...` | The regular declaration slot pattern — every item kind follows it (§2) |
| `#[...]` | **Promise** attributes — totality/behavior the checker holds you to (§6) |
| `@...` | **Codegen / semantics** attributes — derives, budgets, numeric opt-ins (§3, §10, §12) |
| `→ NN-name.md` | Cross-link into the knowledge base |
| `quasi ...` | Toolchain verb; every verb accepts `--json` and `--format=tty\|compact\|json` (→ 05-agent-workflow.md) |

Three grammar rules hold everywhere and are the whole "style policy" of the language:

1. **One statement per line. No trailing semicolons inside blocks.** The block is the
   statement boundary; the last expression is the block's value.
2. **Shallow nesting, flat labeled sequences.** Prefer a flat sequence of labeled steps
   over a deep tree. Any block may carry a label: `act fetch_data { ... }` — labels anchor
   reasoning and give tooling stable handles (→ 13-ai-native-design.md §3).
3. **Explicit at decision points, inferred for mechanics.** Types, effects, ownership,
   and contracts are written because they are decisions; loop counters, intermediates,
   and obvious returns are inferred.

Only `//` and `///` comments exist (no `/* */` — one comment style only). Strings:
interpolation `"hi $name (${expr})"`, raw `r"..."`, multiline `"""..."""`.

---

## 1. A first program

Hello world, and the module/package skeleton it lives in.

```quasi
// src/main.quasi — the binary entry point
pub fn main() -> void
    needs { std.sys.Stdio }
{
    std.sys.Stdio.println("hello, quasi")
}
```

That is the whole program: no framework ceremony, no `main` boilerplate beyond the
entry signature. Effects appear in the signature the moment you need them — a function
that touches the file system says so:

```quasi
pub fn load_page(i: u64) -> Vec<Row>
    needs { std.sys.Fs }
    fails { std.sys.IoError, Malformed }
{
    let text = std.sys.Fs.read_text("page-$i.txt")?
    std.json.decode<Vec<Row>>(text)?
}
```

### The skeleton

```
paginate/
├── package.quasi          // manifest — name, version, toolchain pin (§15)
└── src/
    ├── main.quasi         // binary entry: pub fn main() -> ...
    ├── lib.quasi          // library entry: the package's public surface (re-exports)
    └── page/
        ├── mod.quasi      // module surface for `page` (what `use page` exposes)
        └── api.quasi      // implementation module, reachable as `page.api`
```

Rules of the module system, kept minimal on purpose:

- **Files and directories are modules.** `src/page/api.quasi` is `page.api`; dotted
  paths map to directories. A directory's `mod.quasi` is its surface.
- `use` imports by dotted path: `use page.api`, `use std.text`. Imports name **what
  crosses the boundary**, never implementation details.
- `pub` exports an item; `priv` keeps it inside the package. Top-level items default to
  `pub`; mark `priv` for internal helpers.
- Scaffolding is one command: `quasi new paginate` writes the skeleton above plus a
  passing `test "it runs"`.

The full ladder already shows in this one file (§13 has the details):

```quasi
#[total]                                       // tier 2: terminates, never panics
pub fn page_count(rows: u64) -> u64
    requires { rows >= 0 }                      // trivially true for u64; shown for style
    ensures  { result * 25 >= rows }            // "all rows fit on the pages"
{
    (rows + 24) / 25                            // ceil division; obligation: no overflow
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
    assert page_count(rows) * 25 >= rows        // also discharged by the contract
    assert page_count(rows) > 0 || rows == 0
}

// tier 5: ghost invariant + proved law — the top rung, optional per type
pub struct Month {
    n: u8,
    ghost in_range: { 1 <= n && n <= 12 },      // vanishes at runtime
}
```

---

## 2. Declaration forms

**The slot pattern.** Every top-level item is:

```
[attributes]  keyword  name  [signature]  [clauses]  { body }
```

Once the model learns the slots, every new item is predictable — that regularity *is*
the low-choice-entropy policy (→ 13-ai-native-design.md §2).

**Slot-pattern exceptions.** Supporting forms keep the same skeleton — attributes
first, then keyword, then a name (identifier or string), then kind-specific
structure — but their name slots differ from `name : type`:

- `impl Type { ... }` / `impl Trait for Type { ... }` — methods on a type /
  trait implementations; the name slot is the type (or trait × type).
- `layer Name.Live: Name { ... }` — a service implementation; the name slot is
  `<Service>.<Impl>` (§4).
- `use path` — an import; no body, no signature.
- `test "name" (generator signature) { ... }` — the name slot is a string.

The invariant that never varies: **attributes → keyword → name → structure**.
All 16 base kinds (9 foundational + 7 added by the consolidation pass, → 18 L3):

```quasi
// fn — signature carries intent, types, effects, and contracts
pub fn page_count(rows: u64) -> u64
    intend { goal: "how many pages 25-rows-per-page covers" }
    requires { rows >= 0 }
    ensures  { result * 25 >= rows }
    needs { }
    fails { }
{
    (rows + 24) / 25
}

// struct — fields, each typed; optional ghost fields (§3)
pub struct User {
    id: u64,
    name: str,
}

// enum — variants, each with optional named fields
pub enum Status {
    Active,
    Paused { reason: str },
    Closed,
}

// trait — methods, associated types, optional needs + laws implementers must
// prove (§3; → 02-research-rattle.md §8)
pub trait Ord {
    type Item                                     // associated type
    fn cmp(self, other: Self) -> Ordering
    needs { std.sys.Clock }                       // optional: traits may declare needs
    laws { reflexive, antisymmetric, transitive } // proved or auto-discharged
}

// type — alias, newtype, or refinement (`: base where predicate`)
pub type Month : u8 where 1..=12
pub type UserId : u64
pub type NonEmptyStr : str where len > 0

// const — typed, frozen
pub const PAGE_SIZE : u64 = 25

// axiom — a declared assumption the proofs accept without proof (e.g. an FFI
// contract or an unmodelled service taken as given). Registered per package,
// review-flagged in `quasi check --contract-delta`, enumerated by `quasi axioms`
// (→ 04-verification-system.md tier 5)
pub axiom net_transport_is_lossless : <proposition>

// service — effectful capability: signatures only, no bodies (§4)
pub service Store {
    fn put(key: str, value: Vec<u8>) -> void fails { StoreError }
    fn get(key: str) -> Option<Vec<u8>>
}

// test — name + optional generator signature (§13)
test "pagination covers every row" (seed: u64, mut random: std.rand.Tape) {
    let rows = random.pick(1..=1000)
    assert page_count(rows) * 25 >= rows
}

// ── Consolidation kinds (50-lens pass, → 18 L3) — same slot pattern ──

// macro — compile-time metaprogramming: a named expansion rule (§10, → 22)
pub macro JsonDerive { ... }

// policy — a declared rule / constraint with scoping (→ 29-governance-audit.md)
pub policy RetainLogs { ... }

// embed — an embedding / SDK surface artifact (→ 32-embedding-sdk.md)
pub embed PageSdk { ... }

// refactor — a structural-evolution operation as a store artifact (→ 33)
pub refactor SplitSession { ... }

// resource — a shaped value with a lifecycle: acquire / use / release (→ 35)
pub resource DbConnection { ... }

// schedule — a time-driven automation: trigger + delay vocabulary (→ 41)
pub schedule NightlyReport { ... }

// env — a constrained-environment target family: edge|embedded|wasm|serverless (→ 39)
pub env Edge { ... }
```

Supporting forms, same slot pattern (with the exceptions above):

```quasi
impl Month {                        // methods on a type
    pub fn next(self) -> Month {
        Month(std.num.clamp(value: self.n + 1, min: 1, max: 12))  // obligation: fits 1..=12 — discharged
    }
}

impl Ord for Month { ... }          // impl-for-trait form — implementing a trait (§3)
pub fn order<T: Ord + Eq>(a: T, b: T) -> Ordering   // bound list
fn render(w: impl Show)             // trait-as-value parameter (+ `dyn Show` opt-in)

layer Store.Memory: Store { ... }   // implements a service interface (§4, §10)

plugin PagePlugin { ... }           // extension seam — conforming plugin (→ 37, → 18 L3)
tenant Acme { ... }                 // persistent named isolation scope (→ 40)
boundary Payments { ... }           // contract-carrying seam — taint "crossing is a contract" (→ 40)

use page.api                        // import
use std.text                        // std is always available, batteries included (§15)
use std.{text,rand}                 // brace path — expands per alternative (§2 paths)
```

**Choosing the concept form.** The same decision tree for every domain concept
(here: a *notes store*), so agents do not invent a new architecture each time:

1. **Interacts with the world** — persists, waits, fails? → `service` (+ `layer`
   impls + doubles). *A notes store: `service Notes { ... }` with
   `Notes.Memory` / `Notes.Sqlite` layers.*
2. **Pure data shape** —
   - fixed set of cases → `enum` (*a note's status: `Draft | Published | Archived`*);
   - named fields, no invariants → `struct`;
   - named fields **with invariants that must always hold** → `struct` with
     `ghost` fields (tier 5), or a refinement `type` (tier 2–3).
3. **One refined value** — one base type + predicate → refinement `type`:
   `type Tag : str where len > 0`.
4. **Behavior shared across types** → `trait` with `laws` (*anything sortable:
   `trait Ord`*), implemented with `impl Trait for Type`.

Rule of thumb: model **capabilities** as services, **variants** as enums,
**shaped values** as structs/types, **shared behavior** as traits — then prove
the laws.

**Brace paths.** `{a, b, c}` inside a dotted path expands to one mention per
alternative, crossed with the surrounding segments: `use std.{text,rand}` ≡
`use std.text` + `use std.rand`; `std.{tasks,sim}.SimClock` ≡
`std.tasks.SimClock` | `std.sim.SimClock` (used in `provide` lists, §4).

**Fixed clause order on functions** (order is part of the canonical form — no
choice; clauses slot into **zones**, → 18 L4 — the relative order of what is
present never varies):

```
#[attributes]  pub fn name(params) -> ReturnType
    # ── INTENT ── why this exists
    intend { ... }         // goal / rationale / rejects / anchor (optional, §11)
    # ── PROMISE ── what it guarantees
    requires { ... }        // caller must prove        (optional)
    ensures  { ... }        // callee must prove        (optional)
    temporal { ... }        // temporal contract clause (optional, §3)
    # ── CONCERN ── operational how (all optional; consolidation additions)
    schedule { ... }        // when / trigger / how often          (→ 41)
    cache    { ... }        // result reuse: key/fresh/invalidate   (→ 38)
    task     { ... }        // concurrency lifecycle               (→ 42)
    # ── EFFECT ── what it touches
    needs { ... }           // services used            (optional, empty = pure)
    fails { ... }           // errors raised            (optional)
    # ── RECOVERY ── how failure is handled
    on_fail { ... }         // compensation; recover folds in here (optional, §12, → 36)
{ body }
```

**Bindings.** Immutable by default and typed where it anchors reasoning:
`let rows: u64 = 25`; type may be inferred when obvious: `let page = page_count(rows)`.
Mutable bindings replace `let` with `mut` — the single mutation marker used everywhere
(binding, call site, method receiver):

```quasi
mut page: u64 = 1          // canonical mutable binding
let title = "rows"         // immutable; type inferred from use
```

Banned by the skill file's write/not-write table (→ 05-agent-workflow.md §1):
`let mut x = ...`, `Option.Some { value: x }` (use `.Some(x)`), `if let` (use
`if x is .Some(v)`, §7), trailing `;` inside blocks, `/* */` comments.

**Naming.** No stutter (`csv.parse`, not `csv.parse_csv`); conventions
`as_`/`to_`/`into_`/`from_*`; builders on `Owner.Companion`. Naming is codified in
`quasi guide naming` (→ 07-stdlib-ecosystem.md §5).

---

## 3. Types

### Primitives

| Kind | Types |
|---|---|
| Boolean | `bool` |
| Unsigned | `u8` `u16` `u32` `u64` `u128` |
| Signed | `i8` `i16` `i32` `i64` `i128` |
| Float | `f32` `f64` — NaN-producing ops are opt-in: `@nan` |
| Text | `str` (UTF-8), `char` (Unicode scalar, refined) |
| Unit | `void` |

No hidden semantics: `#[wrap]` opts into wrapping arithmetic, `@nan` into NaN
results — everything else defaults to the proof-obligation semantics of §6.

### Literals

| Kind | Forms | Examples |
|---|---|---|
| Integer | decimal, hex, binary; `_` digit separators | `25` · `0xFF` · `0b1010` · `1_000_000` |
| Float | decimal point, exponent | `1.5` · `1e-3` |
| Char | quoted; escapes allowed | `'a'` · `'\n'` · `'💡'` |
| String | interpolated, raw, multiline | `"hi $name"` · `r"C:\tmp"` · `"""..."""` |
| Duration | `<n><unit>` — units `ns ms s min h`; may combine | `5ms` · `1s` · `2min` · `1h30min` |
| Size | `<n><unit>` — units `b kb mb gb tb`, binary (1 kb = 1024 b) | `64mb` · `1kb` |

Duration and size literals are the units of `@budget` (§12), `timeout` (§9),
and the `--timeout` CLI flag (§13).

### Text & i18n

- `str` is a UTF-8 byte string: `str.len()` counts **bytes** (`u64`);
  `str.chars()` counts/iterates code points (`u32`).
- Concatenation is `a + b` — produces a new `str`; no in-place append.
- Escapes in regular strings: `\n \t \r \\ \" \' \$` (`\$` escapes
  interpolation) and `\u{...}`; raw `r"..."` and `"""..."""` never escape.
- Comparison is raw UTF-8 byte equality; for i18n work, `std.text.normalize`
  offers NFC/NFD normalization and case folding as pure domain helpers.
- Identifiers: Unicode letters, digits, and `_`; may not start with a digit.

### Composite

```quasi
Vec<T>                 // growable sequence; small buffers inline (≤ 24 B), no hidden RC
Map<K, V>              // ordered by default; OrderedMap / SecureMap in std (§15)
Option<T>              // .Some(v) / .None — explicit absence, no hidden nil
Result<T, E>           // .Ok(v) / .Err(e) — the main path for recoverable failure (§8)
& T, &mut T            // borrows — created at the call site (§5), never declared as types
Box<T>                 // 8 B heap pointer for large/recursive values
[T]                    // slices: rows[0..10]
```

Variants use the shorthand `.Some(x)`, `.Ok(v)`, `.Err(e)` — never
`Option.Some { value: x }`.

### Newtypes and refinements

`type Name : Base [where predicate]` — the colon slot of the declaration grammar.
`@newtype(NonEmpty)` is **sugar** that synthesizes exactly this form: the
refinement, the invariant, a constructor contract, and law membership — with a
private raw constructor so the predicate cannot be bypassed:

```quasi
pub type UserId : u64                    // nominal newtype, zero runtime cost
pub type Month : u8 where 1..=12         // refinement: compiler-enforced predicate
pub type NonEmptyStr : str where len > 0
```

- **Newtypes** are nominal: `UserId` is not `u64`; the checker refuses silent mixes.
  Add behavior with `@derive`:

```quasi
@derive(Eq, Show)
pub type UserId : u64
```

- **Refinements** carry a predicate the compiler enforces. Boundary rule
  (*parse-don't-validate*): validate unknown input **once** at the boundary, then the
  refined type carries the guarantee everywhere downstream:

```quasi
pub fn month_of(n: u8) -> Option<Month>
    ensures { result.is_some() == (1 <= n && n <= 12) }
{
    if 1 <= n && n <= 12 { .Some(n) } else { .None }
}
```

Gradual by dialect: in `quick`, the predicate is a runtime check at construction; in
`contracted`/`proved` it becomes a proof obligation, auto-discharged where possible
(§14 below; → 04-verification-system.md).

### Temporal types (consolidation — temporal lens D68–D74, → 18 §10e)

`Duration` (literal grammar already in §Literals: `5min`, `1h30min`) and **`Instant`**
(an absolute point in time) are first-class temporal types, plus a `temporal`
contract clause and `SimClock` composition (→ 07 §1):

```quasi
pub fn deadline(now: Instant, within: Duration) -> Instant
    requires { within > 0s }
    ensures  { result > now }
    temporal { monotonic: now < result }        // temporal contract clause
{
    now + within
}
```

The obligation families `temporal-contract` / `temporal-determinism` enter 04 §3b
(→ 18 §5). `Instant` pairs with `std.sys.Clock` / `SimClock` for deterministic
tests (→ 07 §1).

### Generics

`<T>` with trait bounds; monomorphized (or trait-object per the perf guide — a
compiler decision, not a syntax decision):

```quasi
pub fn first<T>(xs: Vec<T>) -> Option<T>
    requires { xs.len() > 0 }
    ensures  { match result { .Some(_) => true, .None => false } }
{
    .Some(xs[0])                          // obligation: index in bounds — discharged
}                                          // by the requires clause

pub fn index_of<T: Eq>(xs: Vec<T>, wanted: T) -> Option<u64> { ... }
```

No type parameters on ownership — sharing is a call-site decision (§5), never a type
parameter. No lifetime parameters anywhere (→ 03-language-design.md §4).

**Trait forms on generics:** bound lists (`<T: Eq + Show>`), associated types
declared inside the trait (`type Item;`), trait-as-value parameters
(`impl Trait`, with `dyn Trait` as opt-in dynamic dispatch), and traits that
declare `needs { ... }` — implementations inherit the envelope. A generic
function's `fails` set may carry type parameters:
`pub fn first<T, E>(xs: Vec<T>) -> Result<T, E> fails { E }` — the caller
instantiates.

**Generic calls** — two ways to instantiate, and only two (no turbofish
spaghetti):

1. **Infer from context** — the expected type pins `T`:
   `let rows: Vec<Row> = std.json.decode(text)`
2. **Explicit type argument** — written on the callee path, at most one
   explicit type-argument list per call: `std.json.decode<Vec<Row>>(text)`,
   `resp.json<Page>()`

If `T` cannot be inferred from context, write the explicit argument; partial
inference chains are not offered.

### Ghost fields

Struct fields that exist only at proof time — zero runtime bytes; the constructor must
supply the proof (→ 02-research-rattle.md §7):

```quasi
pub struct PageQuery {
    page: u64,          // 1-based
    per_page: u64,      // 1..=100
    ghost in_range: { 1 <= per_page && per_page <= 100 && page >= 1 },
}
```

At runtime `PageQuery` stores two `u64`s. A function accepting `PageQuery` never
re-checks the range — the invariant is a type-level fact. Ghost fields are the tier-5
rung of the ladder (§13); optional per type.

**Ghost invariants survive mutation.** "Never re-checks the range" holds only if
every mutating path re-establishes the invariant: `f(mut x)` exclusive-borrow
mutation, `@derive`d methods on enum variants, and generic instantiation each
carry a **ghost-invariant re-establishment obligation** — discharged like any
other proof obligation (§6), auto-discharged where possible.

### Taint / provenance types (hypothesis — → 11-new-ideas.md §3)

Values carry **provenance labels**: untrusted sources (user input, network,
files, process stdout) are born `Tainted<T>`; sinks (SQL, shell, HTML,
redirects, eval-like APIs) require `Pure<T>`; **crossing is a contract** — a
validator upgrades `Tainted<T>` → `Pure<T>` by supplying `requires`/`ensures`
(the upgrade is a proof, not a cast). Labels compose elementwise
(`Tainted<Vec<Row>>` flows per element; a container of pure items is pure).
Enforcement is graded by dialect (§14): `quick` uses runtime newtype wrappers
(one tag byte); `contracted`+ uses proof-time flow (ghost labels — zero
runtime bytes, the ghost-field machinery above). A leak diagnostic is a
causal trace ("tainted `input` reached sink `sql.query` via …"). Std already
ships the pieces (`std.Redacted`, `std.SecureMap`, → 07-stdlib-ecosystem.md §1).

```quasi
// sources are born `Tainted`; sinks require `Pure`; crossing is a contract
fn sanitize(input: Tainted<str>) -> Pure<str>
    requires { input.len() <= 4096 }
    ensures  { result.is_printable_ascii && !result.contains('<') }
```

### Contracts inside types

A type's invariants (ghost fields + refinement predicates) are inherited by every
`@derive`d implementation — derived code is contract-aware by construction (§10).

---

## 4. Effects & services

Effects are services. Every function declares what it **needs** (capabilities it uses)
and what it **fails** (recoverable errors it raises). Tests swap real services for
doubles with `provide`. Service calls resolve at compile time — no hidden I/O, no mock
framework, no runtime dependency injection (→ 03-language-design.md §3).

### Service definitions

A `service` is a capability: signatures only, no bodies. Implementations are `layer`s.

```quasi
pub service Store {
    fn put(key: str, value: Vec<u8>) -> void fails { StoreError }
    fn get(key: str) -> Option<Vec<u8>>
    fn count() -> u64
}

// The real implementation:
layer Store.Sqlite: Store {
    fn put(key: str, value: Vec<u8>) -> void fails { StoreError } { ... }
    fn get(key: str) -> Option<Vec<u8>> { ... }
    fn count() -> u64 { ... }
}

// A deterministic double, shipped in-repo (→ 07-stdlib-ecosystem.md §1):
layer Store.Memory: Store { ... }
```

**Layer naming convention:** `<Service>.<Impl>` — `Store.Memory`,
`Store.Sqlite`, `PageApi.Live`. Doubles follow the same convention under the
service's own module (`std.sys.Clock.Fixed`, `std.sys.Env.Fixed`); composite
test helpers live in `std.testing` (`std.testing.TempDir`). Every layer ships
at least one deterministic double with a service-conformance contract (the
`provide` rule below; → 07 §1).

### Using services

```quasi
pub fn page_size() -> u64
    needs { std.sys.Fs }
{
    let text = std.sys.Fs.read_text("page_size.txt") ?? ""
    std.num.parse_u64(text.trim()) ?? 25
}
```

The signature is the testability story: an agent can tell what a function touches
without reading its body — that is exactly the property needed to decide what to swap
in a test.

### Swapping in tests: `provide`

```quasi
test "read the page size from a file" {
    provide { std.sys.MemFs } {
        std.sys.Fs.write_text("page_size.txt", "50\n")?
        assert page_size() == 50
    }
}
```

`provide { doubles }` binds each listed double (a `layer`) to the service it implements
**for that scope only**. The compiler wires the substitution at compile time; there is
no registry, no mock object, no runtime lookup. At tier 3+ the checker also proves
double-vs-service conformance — a fake must satisfy the same `requires`/`ensures` as
the real service, so swapping can't silently change semantics (→ 07 §1: every service
ships at least one deterministic double).

### Std services and their doubles

| Service | Doubles shipped |
|---|---|
| `std.sys.Fs` | `std.sys.MemFs`, `std.testing.TempDir` |
| `std.sys.Clock` | `std.sys.Clock.{Test,Fixed}`, `std.{tasks,sim}.SimClock` |
| `std.sys.Stdio` | `std.sys.Stdio.Capture` (capture/replay streams) |
| `std.sys.Env` | `std.sys.Env.Fixed` (fixed-env) |
| `std.sys.Process` | `std.sys.Process.Scripted` (scripted-process) |
| `std.tasks.Tasks` | `Tasks.Deterministic` (reproducible concurrency, §9) |
| `std.log.Log` | `std.log.Log.{Null,Capture}` (drop / buffered-sink assertion) |
| `std.rand` | `std.rand.Tape` (seeded generators, §13) |
| `std.sys.Net` (transport) | `std.sys.Net.Loopback`; HTTP domain helpers in `std.http.*` |

### Compile-time resolution & least privilege

- **No access by default.** A function sees exactly the services in its `needs`; there
  is no ambient capability to grab. Omit `needs` entirely for pure functions.
- **Capabilities compose.** `Store` may need `std.sys.Clock` internally, but callers
  only see `Store` — each layer declares its own envelope, and the checker verifies
  every call site's `needs` covers what it actually uses.
- **Resolution is static.** `provide` swaps are resolved when the file is checked, so
  `quasi check` catches a missing double at check time (< 1 s), not at test time.
- **Totality interacts:** a `#[total]` function may not `need` IO services
  unless it is also marked `#[unconfined]` — which waives **only** the no-IO
  restriction; termination is still required (§6).

---

## 5. Ownership & memory

The fusion of Blood's call-site ergonomics and Rattle's linearity: **ownership without
lifetime syntax** (→ 03-language-design.md §4).

### Linear by default — used exactly once, no silent leak

The guarantee, stated precisely rather than as a slogan: every value is owned
by **exactly one scope at a time**; every ownership event either **transfers**
the value or **borrows** it; a value whose owner leaves scope without a
hand-off is deterministically freed. No GC, no hidden reference counting. A
value is *consumed exactly once* unless its type opts out:

```quasi
@derive(Copy)                        // bitwise copy — no ownership event at all
pub struct Point { x: u32, y: u32 }

@derive(Drop)                         // custom cleanup when the owner goes away
pub struct Connection { handle: Box<Handle> }
```

- `@derive(Copy)` — cheap value types copy instead of move; nothing to free.
- `Drop` — opt into custom cleanup (close, flush, release). Without it, the default
  is structural free.
- Small buffers live inline (≤ 24 B); `Box<T>` is 8 B; recursive enum cells are
  uniquely owned. Zero-RC fast path: the common case allocates nothing.

### Ownership semantics — defaults at every site

The algebra, site by site (→ 03 §4):

| Site | Default |
|---|---|
| `let x = e` | **takes ownership** of `e`'s value — unless the type is `@derive(Copy)` |
| `a = b` (assignment) | moves `b` into `a` (unless `Copy`); `a`'s old value is freed |
| call `f(x)` | shared borrow — `x` stays with the caller |
| call `f(mut x)` | exclusive borrow — callee may mutate; `x` usable after |
| call `f(move x)` | transfer — `x` is gone after the call |
| `return e` | the return value **transfers ownership** to the caller |
| field access `x.f` | borrows `x.f` — shared or exclusive, per the surrounding mode |
| construction `T { ... }` | moves each field value into the new owner |
| field assignment `x.f = e` | moves `e` into the field |
| `-> &T` (returned borrow) | **scope-anchored borrow**: the owner of the referent is pinned to at least the caller's enclosing scope — no lifetime syntax; the checker infers the anchor |

**Boundary transfer:** values crossing a package or service boundary transfer
by default; borrows crossing them must be scope-anchored or explicitly shared
via the kit below. **Service methods borrow the receiver by default** — a
method that consumes says so (`move self`), and the receiver mode is part of
the service contract the double-conformance proof checks (§4).

### Call-site modes

The ownership story is written **at the call site**, so a reader of one line knows what
happens to the value:

```quasi
fn title(doc: Document) -> &str { doc.head }        // read-only; scope-anchored borrow
fn rewrite(mut doc: Document) -> void { ... }       // exclusive (mutable) access
fn consume(doc: Document) -> Receipt { ... }        // takes ownership

// Calls:
title(doc)              // f(x)      — borrow; doc stays with the caller
rewrite(mut doc)        // f(mut x)  — exclusive borrow; doc usable after
consume(move doc)       // f(move x) — transfer; doc is gone after this call
```

- `f(x)` — shared/read-only borrow.
- `f(mut x)` — exclusive borrow; the callee may mutate.
- `f(move x)` — ownership transfer; the caller gives up the value.
- **Method dot-`mut` is automatic:** `doc.rewrite()` where `rewrite` takes `mut self`
  is an exclusive borrow with no marker needed at the call.

### No lifetimes

There are **no lifetime parameters anywhere** — `'a` does not exist in Quasi. The
checker infers all borrow relationships; diagnostics name the fix instead of making you
write annotations ("extend `x`'s scope" / "return an owned `T` instead" —
→ 05-agent-workflow.md §4).

### Sharing kit

When more than one owner is genuinely needed, opt in explicitly:

```quasi
fork {
    let shared = handle.share()      // Shared<T>: atomic refcount, linear API
    std.tasks.spawn(shared.send())   // Channel<T> / Sink<T> for hand-off
}
```

- `Shared<T>` — atomic reference counting with a linear API (`release*`,
  `try_unwrap_mutex`).
- `Channel<T>` / `Sink<T>` — hand-off between tasks (§9).
- `x.share()` inside `fork { ... }` — scoped sharing; the fork waits for children and
  cancellation is scoped.

### Panic model: abort without unwinding — reconciled with defer

The simplest exception model there is (→ 09-open-questions.md D4), stated so
that "abort" and "cleanup on every exit" cannot contradict:

- **Recoverable failure** → an error in the function's `fails` set, handled with
  `?` / `??` / `catch` (§8). This is the main path.
- **Unrecoverable bug** → panic: the process **aborts without unwinding** — no
  stack unwinding, no resume semantics — **after the in-scope defer handlers
  have run**. The cleanup set is statically known to the checker, so the panic
  path runs exactly the registered `defer`/`errdefer` handlers (reverse
  registration order) and then aborts. Nothing else runs: no hidden
  destructors, no frame-by-frame unwinding.
- **Cancellation** (race loser, timeout) → the task runs its in-scope
  `errdefer` handlers and deterministically releases its resources (§8, §9) —
  no unwind, no leak.

### Escape hatches, all explicit

```quasi
unsafe { ... }                        // an enumerated obligation set — discharged like the rest (§13 tier 5)
#[wrap]                               // wrapping arithmetic instead of proof obligations (§6)
@nan                                  // NaN-producing float ops instead of total semantics (§3)
```

An `unsafe` block is "verified like the rest" because its obligations are
**enumerated and discharged** — the set is:

| Unsafe obligation | What the block must establish |
|---|---|
| **Aliasing** | no shared borrow is live while an exclusive borrow exists; raw handles never double-own |
| **Invariant maintenance** | every ghost invariant and refinement predicate of the types touched still holds after the block |
| **Checker parity** | the block establishes the same guarantees the checker would have inferred in safe code |

Each obligation is discharged like any other (tier 5); an `unsafe` block that
cannot discharge one fails `quasi check`.

---

## 6. Contracts & totality

### requires / ensures

A function states what it needs and what it guarantees, in a **propositional** language.
The compiler proves the guarantee **for every input the function accepts** — contracts
never run, so there is zero runtime cost; proofs replace runtime checks.

```quasi
impl Vec<T> {
    pub fn at(self, index: u64) -> &T
        requires { index < self.len() }        // caller proves
        ensures  { result == self[index] }      // callee proves; never runs
    { ... }
}

#[total]
pub fn max_u8(x: u8, y: u8) -> u8
    ensures { result == (if x < y { y } else { x }) }
{
    if x < y { y } else { x }
}
```

- **Caller proves `requires`; callee proves `ensures`.** `result` is the return value;
  `self` is the receiver. Spec equality may be written `==` or `≡` (formatter
  normalizes to `==`).
- Contract text is a proposition in the **spec language** — two layers, one
  surface (→ 04-verification-system.md §3a). **Layer S** (spec core; what 90%
  of agent contracts need): first-order + equality + user-defined predicates +
  quantifiers + datatype induction, with decidable-ish fragments mapping
  straight to SMT (Z3-style) for auto-discharge. **Layer D** (dependent
  extensions, optional, tier 5): path quantification, length-indexed vectors
  (`Vec<T, n>`), type-level predicates — AnTT-family, proofs are values,
  `record { ... }` per obligation, `λ known.` binds facts at the obligation
  site. One tactic language (`grind`-style auto + `elim`/case splits) serves
  both. Contract text never executes.
- **Spec arithmetic is unbounded integer arithmetic** — no overflow obligations inside
  contracts (they would be noise, not signal).
- **Auto-discharge first:** borrow-checker facts and solver-decidable goals are
  discharged silently; the agent only sees *open goals with the facts known at that
  point in the code* (→ 05-agent-workflow.md §2: `quasi prove --goals`).
- **Speculative proof generation:** for simple contracts the compiler proposes
  candidate proofs — `quasi prove --suggest` (also runs inside `quasi check`):
  auto-discharge results, tactic scripts, lemma candidates; approval is a
  store write, unapproved proposals stay `suggested` in the axiom register
  (→ 11-new-ideas.md §10).
- **Contract changes are review events:** tooling flags any edit that weakens a
  `requires`/`ensures` or adds an axiom (`quasi check --contract-delta`), guarding the
  "fix the test by deleting the test case" failure mode (→ 02 §11).

### Totality attributes

One attribute buys a whole rung of promise — the cheapest tier-2 upgrade
(→ 04-verification-system.md tier 2):

| Attribute | Guarantee the checker holds you to |
|---|---|
| `#[never_panics]` | no panic paths — discharges exactly the enumerated panic set (below) |
| `#[total]` | terminates **+** never panics: a measure decreases each iteration and is bounded below (auto-suggested; `#[measure(expr)]` overrides) |
| `#[unconfined]` | may perform IO — waives **only** the no-IO restriction; termination is still required, relative to a fair-scheduler contract on the needed services (`std.tasks.Tasks` / `std.sys.Clock`) |

```quasi
#[total]
pub fn countdown(n: u64) -> u64 {
    mut i: u64 = n
    while i > 0 {
        i -= 1                        // measure: i — decreasing, ≥ 0, proven
    }
    i
}

// #[unconfined] waives ONLY the no-IO restriction — serve_one must still
// terminate (accept one request, serve it, return), relative to a
// fair-scheduler contract on std.sys.Net.
#[total]
#[unconfined]
pub fn serve_one(port: u16) -> Response
    needs   { std.sys.Net }
    fails   { std.sys.IoError }
{
    let req = std.sys.Net.accept(port: port)?   // IO allowed because of #[unconfined]
    route(req)                                   // bounded: one accept, O(1) work, return
}
```

### The panic set #[never_panics] discharges

The panic-source enumeration is closed — four sources, each with a disposition:

| Source | Disposition under `#[never_panics]` |
|---|---|
| Allocation failure | bounded allocation: every allocation is capacity-checked or size-bounded |
| Stack exhaustion | recursion depth bounded by a structural measure (below) or an iterative form |
| Unproven operator obligations | all operator obligations (below) discharged, or opted into `#[wrap]` / `@nan` |
| Explicit abort | no panic-class raise outside the handled `fails` set |

A function marked `#[never_panics]` must discharge **all four**; the checker
reports any source it cannot, as a named obligation.

### Recursion, loops & measures

`#[total]` applies to recursive functions too. The checker **auto-suggests**
the measure — structural descent for recursion, loop rank for loops — and a
user override `#[measure(expr)]` is optional (attributes precede the keyword,
§2):

```quasi
// structural measure auto-suggested: `n` — every recursive call decreases it
#[total]
pub fn fact(n: u64) -> u64
    requires { n <= 20 }                    // keeps the product in u64 range
    ensures  { result > 0 }
{
    if n <= 1 { 1 } else { n * fact(n - 1) }
}

// mutual recursion: the measures form a well-founded cycle over `n`
#[total]
pub fn is_even(n: u64) -> bool { if n == 0 { true } else { is_odd(n - 1) } }
#[total]
pub fn is_odd(n: u64) -> bool  { if n == 0 { false } else { is_even(n - 1) } }

// optional user override — supply your own well-founded expression when the
// auto-suggested one is wrong or too coarse:
#[total]
#[measure(pending.len())]
pub fn drain(mut pending: Vec<Row>) -> u64 {
    mut done: u64 = 0
    while pending.len() > 0 {
        pending.pop()
        done += 1                          // measure: pending.len() — decreases, ≥ 0
    }
    done
}
```

When no measure can be found and none is supplied, the diagnostic names the
gap and offers the suggestion — it does not silently drop the promise:

```
QUASI####  #[total] on `drain` has no termination measure
           loop `while pending.len() > 0`: nothing in the body decreases pending.len()
           suggest: shrink `pending` each iteration, or supply #[measure(...)]
```

### Operator obligations by default

The default semantics kill the classic bug classes **at build time**, with a named
obligation for each (→ 02-research-rattle.md §3):

| Operator | Obligation the checker emits |
|---|---|
| `a + b`, `a * b`, … | arithmetic must not overflow |
| `a - b` | subtraction must not underflow |
| `a / b`, `a % b` | divisor must be nonzero |
| `xs[i]`, `xs[a..b]` | index / range must be in bounds |
| `x as T` (numeric → numeric) | cast must fit the target type |
| `x as T` (float → int) | `x` is not NaN and fits the target range; the fraction is dropped (truncation toward zero) |

**Per-dialect runtime semantics** (→ 03 §5/§9):

- `quick` — a violation **traps at runtime** (the classic semantics): the named
  obligation is enforced by a trap on the offending operation.
- `contracted` / `proved` — obligations are **proof obligations**: no runtime
  check; any **unproven** obligation fails `quasi check` at the ship gate.
- `#[wrap]` — opts into wrapping semantics instead: the obligation disappears
  and the runtime wraps (`@nan` does the same for float results).

```quasi
let scaled = price * count     // obligation: no overflow — prove it or #[wrap] it
let half = n / 2               // obligation: 2 ≠ 0 — auto-discharged instantly
let byte = 200 as u8           // obligation: fits u8 — auto-discharged
let bad = 300 as u8            // QUASI#### : cast does not fit u8 (300 > 255)
                               // fix: widen to u16, or clamp, or #[wrap]
let ratio = 2.5 as u64         // float→int: not NaN, in range → 2 (fraction dropped)
let cast = score as u64        // QUASI#### : score may be NaN — prove not-NaN, or @nan
```

Wrapping or NaN behavior is available **when you ask for it explicitly**
(`#[wrap]`, `@nan`) — then the obligation disappears and the runtime semantics
are the requested ones.

---

## 7. Patterns & control flow

### match — exhaustive by construction

Pattern matching over enums is the canonical way to branch on data; the checker
**refuses non-exhaustive matches** (exhaustiveness is structural, not vibes):

```quasi
match order.status() {
    .Pending          => "wait",
    .Shipped { track } => "track $track",
    .Failed { reason } if reason.code == 404 => "requeue",
    .Failed { .. }    => "alert",
}
```

- Variant shorthand `.Some(x)`, `.Ok(v)`, `.Err(e)` — never `Option.Some { value: x }`.
- Destructure in the arm: `.Shipped { track }` binds `track`.
- **Guards**: `pattern if guard => expr` — tested in order, first match wins.
- `_` is the catch-all; a match is exhaustive when every variant is covered by an arm,
  a guard, or `_`.

### if with pattern binding — one grammar with match

`if x is .Some(v)` — the **same pattern grammar** as `match` (above);
`if let` is abolished:

```quasi
if maybe_row is .Some(row) {
    render(row)
}

if rows.len() > PAGE_SIZE {
    paginate(rows, query: PageQuery { page: 1, per_page: PAGE_SIZE })
} else {
    rows
}
```

Guards compose the same way as match arms (`pattern if guard`). No
dangling-else: `else` is always explicit; blocks are brace-delimited, one
statement per line.

### for / while

```quasi
for i in 0..n { ... }              // half-open
for i in 1..=10 { ... }            // inclusive
for row in rows { ... }            // over a collection; row is immutable by default
while i > 0 { ... }                // while-loops need a measure for #[total] fns
```

Loop counters are inferred mechanics — no type annotations required (§0 rule 3).

### Named binding

Off-by-one and positional-swap are dominant LLM failure modes (→ 14-human-vs-ai-coding.md
§3), so **call sites bind by name**:

```quasi
pub fn fetch(url: str, timeout_ms: u64, retries: u32) -> Response

// 3+ parameters → named arguments are REQUIRED:
let r = http.fetch(url: url, timeout_ms: 200, retries: 3)?

// ≤ 2 parameters → positional is allowed (named also works):
let n = page_count(rows)
let p = paginate(rows, query)
```

The formatter **preserves the named form as written** — it never normalizes a
named call to positional, so the binding stays visible at the call site and
generated code diffs cleanly.

### Closures

Short callbacks use `|params| expr`; anything longer gets a named function (named is
canonical — closures are for glue, not structure):

```quasi
let sizes = rows.map(|r| r.title.len())
```

### Self-labeling blocks

Any block may carry a label — the same mechanism the cognitive-loop primitives use
(§11). Labels anchor reasoning and give tooling stable handles:

```quasi
fetch_batch {                       // a plain labeled block
    let rows = load_all()?
    rows
}

loop batches {                      // labeled loop
    for batch in chunks(rows, size: 25) {
        process(batch)
    }
}
```

`quasi map --outline` lists every label, so an agent can navigate a file by its
structure instead of re-reading it (→ 13-ai-native-design.md §3).

---

## 8. Errors

**Result types over exceptions.** Recoverable failure travels through the function's
`fails` set — visible in the signature, handled at the call site. There is no invisible
unwinding: panics are bugs (abort, §5), `fails` is the business path.

### Declaring and raising

```quasi
pub enum StoreError {
    NotFound { key: str },
    Corrupt { at: u64 },
}

pub fn load_user(id: u64) -> User
    needs   { Store }
    fails   { StoreError, std.sys.IoError }
{
    let bytes = Store.get(key: "user-$id")?
    match bytes {
        .Some(b) => std.json.decode<User>(b)?,
        .None    => fail .NotFound { key: "user-$id" },     // raise a variant
    }
}
```

`fail .BadInput` raises a variant of the declared `fails` set; structured errors carry
named fields: `fail .Malformed { at: 0 }`.

### Handling: `?`, `??`, `catch`

Three forms, one per intent — no fourth option, on purpose:

```quasi
// 1. propagate — the common case; the error joins THIS function's fails set
let user = load_user(id: id)?

// 2. default — failure is acceptable, substitute a value
let name = std.sys.Env.get("USER") ?? "anonymous"
let text = std.sys.Fs.read_text("page_size.txt") ?? ""

// 3. catch — handle selectively, by variant
let row = decode(text) catch {
    .Corrupt { at }   => std.json.decode<Row>(fallback_text)?,
    .NotFound { .. }  => Row.empty(),
}
```

- `f()?` — propagate (the caller must declare or handle the error).
- `f() ?? v` — default on any error; the result type is the success type.
- `f() catch { pattern => v }` — pattern-match on the error variants; arms must cover
  the declared `fails` set (exhaustiveness again — the checker enforces it).

### Cleanup: defer / errdefer — the cleanup protocol

Cleanup attaches to the **block** and composes with the panic model
(abort-without-unwind, §5). The protocol, stated completely:

- **Every exit path** runs the registered handlers: normal completion,
  `?`/fail propagation, **and cancellation** (race loser, timeout — §9).
- `defer` runs on every exit; `errdefer` runs only on failure exits
  (rollback-style, including cancellation).
- Multiple handlers run in **reverse registration order** (LIFO), so each
  unwinds what the ones before it set up.
- **Panic** = abort **after** the in-scope handlers have run: the cleanup set
  is statically known to the checker (§5), so "abort without unwinding" and
  "defer on every exit" are the same mechanism — no stack unwinding, no hidden
  destructors.
- **Cancellation ownership:** a cancelled task's in-scope `errdefer` handlers
  run and its resources are deterministically released — no leak (§5).

```quasi
pub fn write_report(path: str, body: str) -> void
    needs   { std.sys.Fs }
    fails   { std.sys.IoError }
{
    let f = std.sys.Fs.open(path)?
    defer std.sys.Fs.close(mut f)          // runs on EVERY exit path
    errdefer std.sys.Fs.discard(mut f)     // runs only on failure exits
    std.sys.Fs.write(mut f, body)?
}
```

### The rules that keep it simple

1. **No exceptions as a control-flow style.** If a failure is expected, it is in
   `fails`; if it is not, it is a panic (abort).
2. **Errors are data.** Variants are enum cases with named fields; handlers pattern
   match like anywhere else (§7).
3. **Every handler is local.** `catch` arms live at the call site — no unwinding
   through frames, no hidden handlers, so causal traces stay short
   (→ 14-human-vs-ai-coding.md §3: expected-vs-actual, derivation chains).

---

## 9. Concurrency

Structured tasks first (Blood), verified concurrency second (Rattle), deterministic
simulation always available (→ 03-language-design.md §6).

### Structured tasks: race / parallel / timeout

A scope waits for all its children; cancellation is scoped — no detached tasks, no
orphan threads to reason about:

```quasi
// race — first completion wins; siblings are cancelled
let fastest = race {
    {
        std.tasks.sleep(std.time.millis(40))?
        "primary"
    },
    {
        std.tasks.sleep(std.time.millis(10))?
        "replica"
    },
}
assert fastest == "replica"

// parallel — all run to completion; results come back in declaration order
let pages = parallel {
    load_page(i: 1),
    load_page(i: 2),
    load_page(i: 3),
}

// timeout — the task is cancelled (scoped) when the budget expires
let page = timeout(millis: 200) { slow_fetch(id: id) }?
```

- `race { a, b, ... }` → the first completed task's value; losers cancelled.
- `parallel { a, b, ... }` → `Vec<T>` of all results (same type per task) — or a
  heterogeneous block whose last expression is the aggregate.
- `timeout(d) { task }` → on expiry raises `.Timeout` (join the `fails` set or default
  with `??`).
- **Spawn scoping:** `std.tasks.spawn` is valid only inside a structured scope —
  a function body running under a task scope, or `fork`/`race`/`parallel`/
  `timeout`. The enclosing scope waits for every spawned child; there are
  **no detached tasks**:

```quasi
fork {
    std.tasks.spawn(worker())      // child of the fork scope — waited for
    std.tasks.spawn(monitor())     // cancelled with the scope
}
```

- **Cancellation ownership:** a cancelled sibling (race loser, timed-out task)
  runs its in-scope `errdefer` handlers and deterministically releases its
  resources (§5/§8) — no unwind, no leak.

### Verified concurrency: Mutex with lock levels

`Mutex<T, Level>` — mutexes carry **numeric lock levels**; the level ordering
lets the checker **prove deadlock freedom**, emitting obligations like any
other proof (→ 02-research-rattle.md §6):

```quasi
pub struct Ledger {
    balance: std.sync.Mutex<u64, 1>,          // lock level 1
    entries: std.sync.Mutex<Vec<Entry>, 2>,   // lock level 2
}

// Acquire: `m.lock()` returns a scoped guard — released (unlocked) when the
// binding leaves scope, on EVERY exit path (§5/§8 cleanup protocol).
pub fn deposit(mut ledger: Ledger, amount: u64) -> void {
    let g = ledger.balance.lock()             // level-1 guard
    g.value = g.value + amount                // mutate through the guard
}                                             // guard released here — deterministic unlock
```

Obligations the checker emits (each a named proof, like any other):

- **Level order:** locks acquired in non-decreasing level order — holding
  level 2 and asking for level 1 → QUASI#### deadlock-freedom obligation.
- **No blocking service calls while holding a lock:** a `needs`-service call
  inside a guard's scope must be non-blocking (or its level accounted for).
- **No re-entrant acquisition:** locking a mutex the same task already holds →
  QUASI#### re-entrancy obligation.

Concurrency bugs — the hardest class for agents — become proof obligations, not
heisenbugs.

### async / await

Rust-familiar surface; totality attributes apply per function (`#[total]` async
fns must still terminate relative to the fair-scheduler contract — §6):

```quasi
pub async fn fetch_many(urls: Vec<str>) -> Vec<Response>
    needs   { std.sys.Net }          // transport; HTTP domain helpers live in std.http.*
    fails   { HttpError }
{
    mut out: Vec<Response> = Vec.new()
    for url in urls {
        let r = fetch(url: url).await?
        out.push(r)
    }
    out
}
```

### Deterministic simulation by default in tests

Concurrency is testable deterministically because the sim doubles are **standard
library services**, not a framework (→ 01-research-blood.md §5):

```quasi
test "the faster replica responds first" {
    provide { std.tasks.Tasks.Deterministic, std.{tasks,sim}.SimClock } {
        let source = race {
            {
                std.tasks.sleep(std.time.millis(40))?
                "primary"
            },
            {
                std.tasks.sleep(std.time.millis(10))?
                "replica"
            },
        }
        assert source == "replica"
    }
}
```

With `Tasks.Deterministic` + `SimClock`, scheduling is reproducible: same seed ⇒ same
interleaving ⇒ same result, and `--replay TOKEN` reproduces any failure exactly (§13).
The `Tasks.Deterministic` double also **pins the fair-scheduler contract** that
`#[total]`/`#[unconfined]` termination is relative to (§6): scheduler-driven loops
complete because the contract guarantees fair interleaving and no starvation — the
same measure machinery applies to awaits. WASM caveat: tasks run sequentially there —
the same code, a slower schedule.

---

## 10. Metaprogramming

Compile-time codegen keeps the language small while the ecosystem stays rich: the
agent writes the definition; the router, client, and serializer are **derived** and
therefore consistent by construction (→ 01-research-blood.md §6).

### The @derive family

Derives are contract-aware: derived code **inherits the source type's invariants and
laws** (ghost fields, refinement predicates, trait laws) — no re-proving.

| Derive | Generates |
|---|---|
| `@derive(std.Json)` | encode/decode for the type |
| `@derive(Eq)` `@derive(Show)` `@derive(Hash)` | equality / display / hashing (law-consistent: `Eq` ⟺ `Hash` agrees) |
| `@derive(Copy)` `@derive(Drop)` | ownership opt-outs (§5) |
| `@derive(cli.Command)` | CLI parser + help from the signature |
| `@derive(http.Api)` | router + client from one service definition |
| `@derive(sql.Row)` | row ↔ struct mapping for `sql` |
| `@ffi` | inbound FFI: bindings generated from a foreign C-ABI interface |
| `@export` | outbound FFI: a function or service published under a stable symbol |

FFI boundaries carry an **axiom**: the foreign contract is taken as given and
registered (`quasi axioms`, §2 axiom form; → 04 tier 5). The `unsafe`
obligation set (§5) applies at the boundary. Attribute names are
language-level — host-language naming (`blood_core`-style) belongs to the
implementation, not the spec (→ 15-rust-bootstrap.md).

### layer — implementing a service

```quasi
@derive(std.Json, Eq, Show)
pub struct Row {
    id: u64,
    title: str,
}

@derive(http.Api)
pub service PageApi {
    @http.get(path: "/pages/{index}?per_page={per_page}")
    fn page(index: u64, per_page: u64) -> Page fails { NotFound, std.sys.IoError }
}

layer PageApi.Live: PageApi {
    fn page(index: u64, per_page: u64) -> Page
        needs { std.sys.Fs }
        fails { NotFound, std.sys.IoError }
    {
        let rows = std.sys.Fs.read_json<Vec<Row>>("rows.json")?
        paginate(rows, PageQuery { page: index, per_page: per_page })
    }
}
```

One definition → router + client + serializer. The test calls the API **without opening
a socket** (`PageApi.Http.App` + `http.Call.Loopback`, §16).

### Compile-time codegen rules

1. **Derives are pure codegen.** They emit code that must itself pass `quasi check` —
   generated code is first-class Quasi, inspectable with `quasi show` / `quasi map`.
2. **Invariants transfer.** A `@derive(std.Json)` on a struct with ghost fields
   generates a decoder that *establishes* the ghost invariants (or fails), so JSON
   round-trips can't silently drop guarantees.
3. **No runtime reflection.** Everything derived is static; resolution happens at
   compile time like service wiring (§4).
4. **Custom codegen** follows the same slot pattern: an attribute plus a `layer` or
   `impl` it expands to. The eval harness decides whether a new derive form earns its
   place (→ 05-agent-workflow.md §5).

---

## 11. Cognitive-loop primitives

The language mirrors how an agent actually works — **observe → intend → plan → act →
verify → reflect** — so agent-written code has the same shape as the agent's own
reasoning (→ 13-ai-native-design.md §4, grounded in → 14-human-vs-ai-coding.md §4).

These are **optional scaffolds**, not mandatory: a function may use all six, a few, or
none (a plain function is still valid). Five are **labeled sections of the
function body** — grammar `<keyword> [label] { ... }`, labels optional but
encouraged; they do not introduce a scope, so bindings persist to the next
block and to the return value. The sixth — **`intend`** — is a **signature
clause**: `intend { goal / rationale / rejects / anchor }`, placed immediately
after the declaration header, before `requires`/`needs`/`fails`/`provide`
(§2 fixed clause order). One keyword, one placement, one slot set — `intent`
as a separate keyword is abolished.

| Block | Job | What the checker holds you to | When to use |
|---|---|---|---|
| `observe` | pure perception | read-only: no mutation, no services outside `needs` | entry of any agent-shaped fn — gather state first |
| `intend` | declare the goal — **signature clause** (§2), not a body block | goal text stored in the store; `anchor` becomes a proof obligation at tier 3+ | when the "why" isn't in the code |
| `plan` | structure the work | pure: no effects; every step's effects ⊆ `needs` | decomposing big fns (§12) |
| `act` | produce effects | services from `needs`; `@idempotent`/`@reversible`/`on_fail`/`@budget` apply | the doing part |
| `verify` | check the result | assertions/budgets; verdicts recorded in the store | before returning |
| `reflect` | evaluate & adapt | may loop; `#[total]` fns still need a measure | retry/fallback paths |

### The grammar

```quasi
// signature clause — immediately after the declaration header (§2):
intend {
    goal: "natural-language intent"                  // what the function is for
    rationale: "why this shape"                      // optional
    rejects: "alternatives considered and ruled out" // optional
    anchor { proposition }                           // optional formal anchor — a
                                                      // proof obligation at tier 3+
}

// body scaffolds — labeled sections of the function body:
observe [label] { ... }                          // read-only code
plan [label] { ... }                             // decompose / choose live here (§12)
act [label] { ... } [on_fail { ... }]            // effects; compensation optional
verify [label] { ... }                           // asserts, contract checks, budgets
reflect [label] { ... }                          // adapt: retry, fallback, done
```

Nesting stays shallow: blocks are siblings inside a function; nest at most one level
for a retry loop. Every block may carry a label (§7), and `quasi map --outline` shows
the loop structure of any file.

### A full function using the loop

```quasi
#[never_panics]
pub fn nightly_summary(log: std.log.Log, window_hours: u64) -> Summary
    intend {
        goal: "summarize the last window of events without loading full history"
        rationale: "event history grows; a full reload stops scaling"
        rejects: "recompute from zero each run — O(history) per call"
        anchor { result.events <= window_hours * 60 }   // proof obligation at tier 3+
    }
    needs   { std.sys.Clock, std.log.Log }
    fails   { LogError }
{
    observe today {
        let now = std.sys.Clock.now_ms()
        let rows = log.fetch_since(since: now - std.time.millis(hours: window_hours))?
    }

    plan pick_strategy {
        let strategy = choose {
            .Bulk   if rows.len() <= 100  => Summary.bulk(rows),
            .Streamed                     => Summary.streamed(rows),
            _                             => Summary.streamed(rows),
        }
    }

    act build {
        let report = strategy.apply()?
    } on_fail {
        log.mark_dirty()?                        // compensation: safe to retry
    }

    verify {
        assert report.events <= window_hours * 60
        assert report.events >= 0
    }

    reflect {
        if report.events < window_hours * 60 {
            log.schedule_retry(minutes: 5)?      // adapt: try again later
        }
    }

    report
}
```

Reading it back is reading the agent's own plan: what it looked at, what it was for,
how it broke the work down, what it did, how it checked, what it does about failure.
That is the point — code written in the loop *is* the loop (→ 13 §4).

---

## 12. Planning & action natives

The primitives an agent needs to *plan* work and *act* on the world safely — externalized
as language constructs, not prose (→ 13-ai-native-design.md §5, → 14 §4: decomposition
and planning are distinct operations; both belong in the artifact).

### decompose — goal → ordered steps

```quasi
plan {
    let steps = decompose "fetch → count → render" {
        fetch:  fetch_rows(),
        count:  count_events(rows),
        render: render_report(count),
    }
}
```

- Steps are `name: expr` pairs in a **flat sequence**; later steps may reference earlier
  step names (a dependency order, not a tree — shallow nesting by policy).
- `decompose` is **pure description**: it produces plan *data* (ordered, named, typed
  steps), storable and inspectable (`quasi map --outline`, `quasi show`). Execution
  happens explicitly in `act` — or by a runtime/agent reading the plan.
- The checker verifies every step's effects fit the enclosing function's `needs`, and
  that the dependency order is valid (no step uses a later step's name).

### choose — alternatives with guards

```quasi
plan {
    let loader = choose {
        .InMemory if rows.len() <= 1_000 => VecLoader.in_mem(rows),
        .Paged                           => VecLoader.paged(rows),
        _                                => VecLoader.streamed(rows),
    }
}
```

- `choose` evaluates guards in order, first match wins; the checker **requires
  exhaustiveness** — a covering set of guards or a `_` default arm (same exhaustiveness
  discipline as `match`, §7).
- Semantically it is the *decision* form: `match` destructures data, `choose` picks
  among alternatives. Both are canonical, so generated code stays predictable.
- Optional metadata per alternative (`cost:`, `label:`) may carry planning hints for
  runtime/agent executors; it never changes semantics.

### @idempotent — retry-safe actions

```quasi
@idempotent
pub fn put_row(row: Row) -> void
    needs   { Store }
    fails   { StoreError }
{
    Store.put(key: row.id.to_str(), value: row.encode())?
}
```

The checker adds a **convergence obligation**: applying the action twice is
indistinguishable from applying it once (state/idempotence law), auto-discharged where
possible (pure functions, PUT-style writes). An agent can retry an `@idempotent` action
without reasoning about partial effects.

### @reversible + on_fail — compensation

```quasi
@reversible
pub fn import_csv(path: str) -> ImportResult
    needs   { std.sys.Fs }
    fails   { CsvError }
    on_fail { rollback_import(path: path)? }    // compensation clause
{
    let rows = std.csv.parse(path)?
    store_bulk(rows)?
    ImportResult { count: rows.len() }
}
```

- `@reversible` marks an action that **can be undone**; the checker demands a
  compensation path — the `on_fail` clause (or a named inverse) — and verifies it:
  effects ⊆ `needs`, terminates (measure).
- `on_fail { ... }` runs when the function (or an `act` block, §11) exits via failure;
  it does not run on success. It is the language-level rollback: explicit, local,
  typed.
- Combined with `@idempotent`, compensation is retry-friendly: fail → compensate →
  retry is a safe cycle.

### @budget — the cost envelope

Attribute form: `@budget(key: value, …)` — every key is an **upper bound (≤)**;
values use the literal grammar of §3 (duration `5s`, size `64mb`, plain integers):

```quasi
@budget(time: 5s, memory: 64mb, allocs: 0, io: 1mb, tasks: 4)
pub fn summarize(rows: Vec<Row>) -> Summary
    needs { }
{
    ...
}
```

Budgets are **checkable or measured** limits (→ 13 §5):

| Key | Limits (all upper bounds, ≤) |
|---|---|
| `time` | CPU / simulated time — e.g. `time: 5s` (with `SimClock`, §9) |
| `memory` | peak memory — size literals allowed: `memory: 64mb` |
| `allocs` | heap allocations — `allocs: 0` pins a pure, allocation-free function |
| `io` | bytes read/written through services |
| `tasks` | concurrent tasks spawned |
| `wall_clock` | wall-clock including waits — duration literals |
| `cost` | monetary / credit cost |

Semantics: **enforced in tests** (a violation fails the test with a named obligation),
**measured in production** (`quasi bench --budgets` reports actual vs budget). An agent
knows the cost envelope of an action *before it acts* — the budget is part of the
signature, reviewable like a contract (→ 11-new-ideas.md "resource budgets").

### Putting them together

```quasi
@idempotent
@reversible
@budget(time: 5s, io: 1mb)
pub fn sync_inbox(mailbox: Mailbox) -> InboxSummary
    intend  { goal: "summarize today's mail without loading full history" }
    needs   { std.sys.Clock, Mailbox }
    fails   { MailError }
    on_fail { mailbox.retry_later(minutes: 5)? }
{
    observe { let unread = mailbox.count_unread(since: std.sys.Clock.today_ms())? }
    plan    { let steps = decompose "read → count → render" { ... } }
    act     { ... }                       // retries are safe: @idempotent
    verify  { assert unread <= 1000 }     // and bounded: @budget
    reflect { ... }
}
```

---

## 13. Tests & verification

The five-tier ladder, one ladder, all incremental (→ 04-verification-system.md):

```
tier 5  proved        ghost invariants, interface laws, full proofs, axioms registered
tier 4  explored      + property tests (shrinking, seeds, replay) + model checking
tier 3  contracted    requires/ensures on every public function
tier 2  promised      totality attributes (#[total], #[never_panics], #[unconfined])
tier 1  typed         types + effects + ownership (always on, zero ceremony)
```

### Test blocks: seeds + std.rand.Tape

The test signature itself declares generated inputs — property tests are ordinary
language features, not an external tool (→ 01-research-blood.md §4):

```quasi
test "every row lands on exactly one page" (seed: u64, mut random: std.rand.Tape) {
    let n = random.pick(1..=10_000)
    let per = random.pick(1..=100)
    let rows = random.vec(row_gen, len: n)
    let pages = paginate_all(rows, per_page: per)
    assert pages.len() == (n + per - 1) / per
    let seen = pages.flat_map(|p| p.items)
    assert seen.len() == n                       // every row, exactly once
    assert pages.all(|p| p.items.len() <= per)
}
```

- `(seed: u64, mut random: std.rand.Tape)` — the canonical property-test signature. `std.rand.Tape`
  is the seeded generator: `random.pick(range)`, `random.u64()`, `random.vec(gen, len)`,
  `random.str(len)`. The seed makes every run **reproducible**.
- Tests without generators may omit the parameter line: `test "read the page size" { ... }`.
- `assert` records a verdict in the store (content-addressed, incremental — §13 of
  → 04).

### Shrinking + --replay

Failures **shrink to minimal counterexamples** and print the exact replay command:

```
FAIL "every row lands on exactly one page"
  seed 8123, trials 200
  shrunk: n = 3, per = 2          (535 rows → 3 rows)
  replay: quasi test --replay TOKEN-a1b2c3
```

Same seed ⇒ same failure, always — an agent can bisect any failure across runs. CLI
surface (→ 04 §3c):

```
quasi test --seed N | --seeds N | --seed START:COUNT | --fuzz N|Ns | --replay TOKEN
           --trials N --shrink-probes N --timeout DUR
```

### Model checking

A condition is tested in **every reachable state of a finite model** — exhaustive on
the model, not sampled (→ 04 tier 4). The **item form** is `model "name" (…)` —
`verify` is kept for the cognitive body block (§11) and the `quasi verify` CLI
verb, so no keyword carries two productions. Disambiguation is position-based:
a top-level item headed by a string with a `(model: …)` clause is a model
check. Results are cached in the store:

```quasi
model "cache never exceeds capacity" (model: { capacity: 3 }, depth: 12) {
    let cache = LruCache.new(capacity: 3)
    // the checker explores every reachable state within depth 12 operations
    assert cache.len() <= 3
}
```

Sweet spot for agent-written state machines: protocols, caches, schedulers.

### The ladder in practice

| Tier | Rung | Cost to author | What's guaranteed |
|---|---|---|---|
| 1 | types + effects | free | shape + service surface + memory safety |
| 2 | totality attributes | one attribute | terminates / never panics |
| 3 | contracts | `requires`/`ensures` | every-input correctness (auto-discharged where possible) |
| 4 | + property tests & model checking | test + model blocks | empirical + exhaustive-on-finite-model |
| 5 | + ghost invariants, laws, proofs | proof effort | everything above, proved, axioms registered |

Mixing grades in one program is legal; dialects call each other (§14). The ladder is
**visible**: `quasi check --grades` prints the tier mix per package; `quasi check
--next` suggests the cheapest rung that would close a named gap. Tests and proofs are
the same currency: `quasi test` may skip a property test whose *contract* already
covers it — and says so (→ 04 cross-cutting §5).

The refinement workflow lives on this ladder too: write a readable **reference
implementation** with its contract, then replace it with N optimized implementations —
all must satisfy the *same* contract (`quasi refine --against REF`, → 04 tier 4).

---

## 14. Dialects

Adoption is graded: you don't prove everything on day one. Each **file** opts into a
dialect with a file-level attribute; dialects call each other freely, and upgrading is
per-function (→ 03-language-design.md §9, from Rattle's gradual on-ramp).

```quasi
#![dialect(quick)]          // or contracted (default) / proved
```

| Dialect | For | Guarantees |
|---|---|---|
| `quick` | prototypes, scripts, agent throwaways | types + effects + ownership; operator violations **trap at runtime**; panics allowed |
| `contracted` | normal production code (**default**) | + totality + `requires`/`ensures` (auto-discharged); operator violations are **proof obligations** — unproven ones fail `quasi check` at the ship gate |
| `proved` | critical modules | + ghost invariants, laws, full proofs, axioms registered |

Operator semantics follow the dialect (§6): in `quick`, a violation traps at
runtime; in `contracted`/`proved`, it is a proof obligation, and any
**unproven** obligation fails `quasi check` at the ship gate.

### What each dialect demands

```quasi
// #![dialect(quick)] — the floor: shapes and effects, nothing else
pub fn page_count(rows: u64) -> u64 {
    (rows + 24) / 25
}

// #![dialect(contracted)] — add promises and contracts
#[total]
pub fn page_count(rows: u64) -> u64
    requires { rows >= 0 }
    ensures  { result * 25 >= rows }
{
    (rows + 24) / 25
}

// #![dialect(proved)] — add invariants, laws, and registered axioms
pub struct PageQuery {
    page: u64,
    per_page: u64,
    ghost in_range: { 1 <= per_page && per_page <= 100 && page >= 1 },
}
```

### Interop rules

1. **Dialects call each other freely.** A `proved` function may call a `quick` one;
   the caller's contract must account for the callee's grade (a `quick` callee may
   panic — the caller's `ensures` either tolerates it or the callee gets upgraded).
2. **Upgrade is per-function.** Add a contract to one function without rewriting the
   program; the checker re-proves only the invalidated subgraph (< 1 s, → 06).
3. **The grade mix is visible.** `quasi check --grades` → e.g.
   `tier1: 62%, tier3: 31%, tier5: 7%`; `quasi check --next` suggests the cheapest
   rung that closes a named gap.
4. **Escalation is additive.** Moving a file from `quick` to `contracted` never
   invalidates its tests; moving to `proved` adds obligations, it does not remove
   guarantees already given.

---

## 15. Packages

Batteries included, same repo, versioned together (→ 07-stdlib-ecosystem.md).

### package.quasi — the manifest

```toml
# package.quasi
name    = "paginate"
version = "0.1.0"
quasi   = "1.2"              # toolchain pin — the tool auto-downloads it if missing

[deps]
http    = "1.4"
std     = "1.2"              # std ships with the toolchain; pinned like any dep
```

### Consolidation manifest sections (50-lens pass — → 18 §10c)

Optional sections, all slotting into `package.quasi` / `workspace.quasi`:

```toml
[ffi]          # foreign-type mapping + boundary contracts (→ 25-ffi-interop.md)
[targets]      # constrained env targets: edge|embedded|wasm|serverless (→ 39)
[extensions]   # plugin seams (→ 37-plugin-architecture.md)
[project]      # scaffolding / lifecycle metadata (→ 20-test-and-lifecycle.md)
[registries]   # package registries (v1 same-repo-only, → 07 §3)
[template]     # project template for `quasi new` (→ 20)
[storage]      # storage services + schema/persistence (→ 26-data-persistence.md)
[access]       # query / data-access surfaces (→ 30-query-access.md)
[embed]        # embedding / SDK config + profiles (→ 32-embedding-sdk.md)
[profiles]     # named config / run profiles (→ 18 §10c; `--profile`)
```

**`quasi.lock`** (reproducible builds, → 24-build-graph.md): pins dependency +
toolchain + schema versions so a build is reproducible byte-for-byte; written by
`quasi pkg lock`, checked by the build graph.

### workspace.quasi — multi-package repos

```toml
# workspace.quasi
members = ["core", "api", "tools"]
```

### The pkg commands

```
quasi pkg add <name>            # add a dependency (pinned to the store)
quasi pkg remove <name>
quasi pkg update [<name>]       # bump within semver bounds
quasi pkg version               # contract-derived semver: weakening a contract
                                # or adding an axiom ⇒ MAJOR (`--version-impact`
                                # CI gate, → 11-new-ideas.md §2)
quasi pkg lock                  # write/refresh the lockfile
quasi pkg fetch                 # populate the store (offline-capable with --frozen)
quasi pkg why <name>            # who depends on this, and why
quasi pkg info <name>           # manifest + contract summary
quasi pkg search <kw>           # OFFLINE catalog — check before you hand-roll
```

Design rules (→ 07 §3):

- **Offline catalog**: `pkg search` works with no network — the agent's #1 failure
  mode is hand-rolling what already exists; discovery is a verb, not a website.
- **Lockfile + toolchain pinning**: `quasi toolchain install <ver> | list | default |
  use`; reproducible builds without a frozen API surface.
- **`--frozen`** for hermetic/offline CI and agent runs (with `--offline`,
  `--read-only-store`).
- **Migration is mechanical**: `quasi rewrite --to X.Y.Z --apply` + `api-diff.txt` +
  `UPGRADE.md` — version jumps are tooling events, not manual rewrites
  (→ 09-open-questions.md D10: no back-compat before 1.0; the store + rewrite carry
  migrations).

Scaffolding: `quasi new paginate` (§1) writes `package.quasi`, the `src/` skeleton, and
a passing `test "it runs"`.

---

## 16. A fully worked example — a paginated HTTP API

One small service, climbed from `quick` to `proved`. Every rung below is optional and
additive; the file shows the top rung in full.

### The package

```
paginate/
├── package.quasi
└── src/
    ├── main.quasi              // server entry
    └── page/
        ├── mod.quasi           // surface: Row, Page, PageQuery, page_count, paginate
        └── api.quasi           // the service + layers + tests
```

### Types with a ghost invariant (tier 5)

```quasi
// src/page/mod.quasi
#![dialect(proved)]

@derive(std.Json, Eq, Show)
pub struct Row {
    id: u64,
    title: str,
}

pub struct PageQuery {
    page: u64,          // 1-based
    per_page: u64,      // 1..=100
    ghost in_range: { 1 <= per_page && per_page <= 100 && page >= 1 },
}

pub struct Page {
    index: u64,         // 1-based page number
    per_page: u64,      // 1..=100
    total: u64,         // rows in the source
    items: Vec<Row>,
    ghost sized: {      // vanishes at runtime — proof-time only
        per_page >= 1 && per_page <= 100 &&
        items.len() <= per_page &&
        index >= 1 &&
        index <= (total + per_page - 1) / per_page
    },
}
```

The ghost invariants cost zero runtime bytes; constructors must supply the proof
(auto-discharged for literal-friendly values), and every function accepting `Page` or
`PageQuery` inherits them — no re-checking downstream.

### The core function, whole ladder (tiers 1→5)

```quasi
// tier 1: types + effects.  tier 2: #[total].  tier 3: contracts.
#[total]
pub fn page_count(rows: u64) -> u64
    requires { rows >= 0 }
    ensures  { result * 25 >= rows && (rows == 0 || result > 0) }
{
    (rows + 24) / 25                     // obligation: no overflow — discharged
}

pub fn paginate(rows: Vec<Row>, query: PageQuery) -> Page
    requires {
        rows.len() > 0 &&
        query.page <= (rows.len() + query.per_page - 1) / query.per_page
    }
    ensures  {
        result.items.len() <= query.per_page &&
        result.items.len() > 0 &&
        result.total == rows.len() &&
        result.index == query.page
    }
{
    let start = (query.page - 1) * query.per_page       // obligations: no overflow,
    let end = std.num.min(start + query.per_page, rows.len())   // nonzero divisor
    Page {
        index: query.page,
        per_page: query.per_page,
        total: rows.len(),
        items: rows.slice(start..end),                  // obligation: range in bounds
    }
}

pub fn paginate_all(rows: Vec<Row>, per_page: u64) -> Vec<Page>
    requires { rows.len() > 0 && per_page >= 1 && per_page <= 100 }
    ensures  { result.len() == (rows.len() + per_page - 1) / per_page }
{
    let n = (rows.len() + per_page - 1) / per_page
    (1..=n).map(|i| paginate(rows, PageQuery { page: i, per_page: per_page }))
}
```

### The service (tiers 3–5): one definition, router + client derived

```quasi
// src/page/api.quasi
#![dialect(proved)]

@derive(http.Api)
pub service PageApi {
    @http.get(path: "/pages/{index}?per_page={per_page}")
    fn page(index: u64, per_page: u64) -> Page
        fails { NotFound, std.sys.IoError }
}

layer PageApi.Live: PageApi {
    fn page(index: u64, per_page: u64) -> Page
        needs { std.sys.Fs }
        fails { NotFound, std.sys.IoError }
    {
        let rows = std.sys.Fs.read_json<Vec<Row>>("rows.json")?
        paginate(rows, PageQuery { page: index, per_page: per_page })
    }
}

// src/main.quasi
pub fn main() -> void
    needs { std.sys.Net }
    fails { std.sys.IoError }
{
    std.sys.Net.serve(layer: PageApi.Live, port: 8080)?
}
```

### Property test with shrinking + replay (tier 4)

```quasi
test "every row lands on exactly one page" (seed: u64, mut random: std.rand.Tape) {
    let n = random.pick(1..=10_000)
    let per = random.pick(1..=100)
    let rows = random.vec(row_gen, len: n)
    let pages = paginate_all(rows, per_page: per)
    assert pages.len() == (n + per - 1) / per
    let seen = pages.flat_map(|p| p.items)
    assert seen.len() == n
    assert pages.all(|p| p.items.len() <= per)
}
// failure output shrinks to a minimal (n, per) pair and prints:
//   replay: quasi test --replay TOKEN-x9y8z7
```

### Socket-free API test (tiers 1+4, via provide + derive)

```quasi
test "GET /pages/2 serves the right window" {
    provide { std.sys.MemFs } {
        std.sys.Fs.write_json("rows.json", sample_rows())?
        let app = PageApi.Http.App                    // router + client, no socket
        let resp = http.Call.Loopback(app, PageApi.page(index: 2, per_page: 25))?
        let page = resp.json<Page>()?
        assert page.items.len() <= 25
        assert page.index == 2
    }
}
```

### The loop for this package

```
quasi check                 # < 1 s: types, effects, ownership, obligations
quasi test                  # only tests whose results can't have changed
quasi prove --goals         # open goals with known facts, one at a time
quasi check --grades        # → tier1: 100%, tier3: 80%, tier5: 60%
quasi check --next          # → "PageApi.page has no ensures; adding one costs
                            #    1 obligation, auto-dischargeable"
```

That is the whole thesis in one package: an agent writes the types, climbs the ladder
one rung at a time, and the edit–check–prove loop never leaves a second.

---

## 17. Hot-reload / live replacement

> How code and state enter a *running* program without a restart. Full design in
> → 17-hot-reload.md; this section is the concrete syntax.

### `@hot` — opt into the reload table

```quasi
@hot
pub fn paginate(query: PageQuery) -> Page
    requires query.page >= 1
    ensures  result.items.len() <= query.per_page
{
    ...
}
```

`@hot` marks a surface as **reloadable**: its body compiles behind a slot in a
per-module *reload table*, so a verified replacement swaps in with one CAS — no
restart. Unmarked code stays static dispatch, preserving the zero-cost default
(→ 06 §8). `@hot` composes with `@budget` (§12) so the indirection cost is
*measured, not assumed*. It works on functions, service `layer`s (§10), and types:

```quasi
@hot
layer Store.SqliteV2: Store { ... }   // swap the binding via provide (§4)

@hot
pub struct Session { ... }            // reloadable type; state migrates in place
```

### `migrate` — in-place state evolution

When a type's shape changes, live instances migrate **in place** — identity and
references survive. Each live object carries a versioned header (schema version
+ migration-plan pointer); the `migrate` block declares the old → new mapping.

```quasi
@hot
pub struct Session {
    user: str,
    theme: Theme = Theme.Auto,         // added field → declared default (auto)

    migrate {
        rename user => username,       // mechanical rename (auto, logged)
    }
}
```

| Change | Rule | Auto or logged |
|---|---|---|
| **Add field** | declared/derived default; object grows via header sidecar; address preserved | auto |
| **Remove field** | old code's `drop`/`errdefer` runs on the removed value | auto |
| **Rename** | `rename old => new` mapping | auto (logged) |
| **Type change / split / merge** | `migrate V1 => V2 { ... }` with `requires`/`ensures` | logged decision |

During the drain window, old and new code **dual-read/dual-write** the same
migrated state — no object recreation, so `Shared<T>` handles stay valid
(→ 17 §3).

### The swap — `quasi hot`

The swap itself is a toolchain action (→ 06 §6), not a language keyword:

```
quasi hot --check                              # pre-swap gate (→ 04)
quasi hot --service Store --to Store.SqliteV2  # swap a layer binding
quasi run --profile hot                        # hot-reload runtime profile
```

`quasi hot --check` must pass before a swap lands — incremental re-verification
+ contract-delta detection + selective testing (→ 04 "Hot-reload: the pre-swap
gate"). The new code object earns a **`swap-ready` verdict** keyed by content hash.

### Testing a swap

```quasi
test "session migration preserves identity" {
    provide { Store.Memory } {                 // deterministic double (§4, → 07)
        // seed a live Session, swap the type, assert the address survived
        assert same_address(before, after)
    }
}
```

Under `Tasks.Deterministic` + `SimClock` (§9), a swap is a **replayable test
event** — seeded injection at a controlled point. Production swaps add a declared
drain/cancel policy and rollback via `@reversible`/`on_fail` (§12) + inverse
migration (→ 17 §8).

---

## See also

- → 00-overview.md — vision, principles, knowledge-base map.
- → 03-language-design.md — the fused design this document realizes concretely.
- → 04-verification-system.md — the 5-tier ladder, spec language, obligation pipeline.
- → 13-ai-native-design.md — the AI-native stance (generation / reasoning / acting).
- → 14-human-vs-ai-coding.md — the research grounding for named-only binding,
  result types, causal diagnostics.
- → 11-new-ideas.md — bolder options this syntax leaves room for (intent layer,
  labels-as-structure, resource budgets, store-as-memory).
- → 12-glossary.md — every term used here, defined.
- → 05-agent-workflow.md — the eval harness that decides whether these forms earn
  their place; the CLI contract.
- → 07-stdlib-ecosystem.md — services, doubles, packages cited above.
- → 06-compiler-architecture.md — where the < 1 s loop budget comes from.
- → 17-hot-reload.md — the hot-reload / live-replacement design §17 realizes concretely.
