# Quasi: Glossary (Terminology of the Knowledge Base)

> Every term used across this knowledge base, defined. Terms are grouped
> thematically and alphabetical within each group. Each entry links (`→ NN-name.md`)
> to the note where the term is developed in full. Start at → 00-overview.md
> for the map.

---

## Core concepts

- **Quasi** — The programming language this knowledge base designs: a language
  for AI agents fusing Blood's *speed* (incremental checks, effects-as-services,
  ownership without lifetimes) with Rattle's *proof depth* (`requires`/`ensures`
  contracts, totality, linear types, ghost fields, interface laws). Thesis: the
  edit–check–prove loop stays under one second at every verification depth.
  → 00-overview.md
- **AI-native** — Quasi's design stance: the language is optimized for how AI
  *generates*, *reasons about*, and *acts through* code, not for human reading
  comfort. Concretely: one canonical form per concept, shallow nesting,
  self-labeling structure, explicit at decision points and inferred for
  mechanics. → 13-ai-native-design.md (research grounding in
  → 14-human-vs-ai-coding.md)
- **Verification ladder** — Five graded rungs of verification depth. Every
  function can sit at any rung; mixing grades in one program is legal and the
  dialects call each other. The checker tells the agent what the next rung
  costs and what it buys (`quasi check --next`). → 04-verification-system.md
- **Tier** — One rung of the ladder: **1 typed** (types + effects + ownership,
  always on, zero ceremony), **2 promised** (totality attributes),
  **3 contracted** (`requires`/`ensures` on every public function),
  **4 explored** (+ property tests, model checking), **5 proved** (ghost
  invariants, interface laws, full proofs, axioms registered).
  → 04-verification-system.md
- **Edit–check–prove loop** — The inner loop of agent work, and Quasi's
  headline metric: edit code + contracts → `quasi check` (incremental, < 1 s) →
  `quasi test` (selective) → `quasi prove` (open goals) → fix → loop. The loop
  must stay under one second at every depth of verification. → 00-overview.md,
  → 05-agent-workflow.md §3
- **Ship gate** — The finish command sequence before shipping:
  `quasi check && quasi test && quasi prove && quasi lint`. → 00-overview.md,
  → 05-agent-workflow.md §3
- **Grade mix** — The per-package report of how many functions sit at each
  tier (`quasi check --grades`, e.g. `tier1: 62%, tier3: 31%, tier5: 7%`).
  The visibility tool for verification coverage and a key part of the human
  review surface. → 04-verification-system.md, → 05-agent-workflow.md §6

## Effects & services

- **Effect** — A function's observable interaction with the world (IO, clock,
  process, environment), declared in the signature rather than hidden. No
  hidden I/O, no ambient state, no implicit exceptions (errors ride `fails`);
  an agent can tell what a function touches without reading its body.
  → 03-language-design.md §3, → 01-research-blood.md §2, → 44-glossary.md §2
- **Service** — A named capability (e.g. `std.sys.Fs`, `std.sys.Clock`,
  `std.tasks.Tasks`) that functions `need`. Service calls resolve at compile
  time — no runtime dependency injection, no mock framework. Services carry
  contracts and laws, so a double must satisfy the same `requires`/`ensures`
  as the real service. **Naming:** `std.sys.*` = OS-level services (Fs, Clock,
  Stdio, Env, Process, Net); `std.<domain>.*` = domain services/helpers
  (`std.http.Server`, `std.rand.Tape`, `std.log.Log`, `std.json.decode`,
  `std.num.clamp`, `std.tasks.spawn`). → 03-language-design.md §3,
  → 07-stdlib-ecosystem.md §1
- **`needs`** — Signature keyword declaring the services a function uses:
  `needs { std.sys.Fs }`. → 03-language-design.md §3
- **`fails`** — Signature keyword declaring the error types a function may
  raise: `fails { std.sys.IoError, Malformed }`. Composes with `?` (propagate),
  `?? v` (default), `catch` (handle), `fail .BadInput` (raise). → 03-language-design.md §3
- **`provide`** — Scoping form that swaps services for a test scope
  (`provide { std.sys.MemFs } { ... }`). Resolution is at compile time; the
  checker proves double-vs-service conformance at tier 3+. → 03-language-design.md §3
- **Capability** — What a service grants: one explicitly named facet of the
  world's access. Default is *no* access; access is granted per signature. → 03-language-design.md §3
- **Least privilege** — The rule behind capabilities: agent-written code gets
  no ambient access by default; every effect is granted explicitly in the
  signature. → 03-language-design.md §3, → 14-human-vs-ai-coding.md §4 (row 12)
- **Deterministic double** — A standard, in-repo test implementation of a
  service that behaves reproducibly: `std.sys.MemFs`, `std.testing.TempDir`,
  `std.sys.Clock.{Test,Fixed}`, `std.{tasks,sim}.SimClock`,
  `std.sys.Stdio.Capture`, `std.sys.Env.Fixed`, `std.sys.Process.Scripted`,
  `std.tasks.Tasks.Deterministic`, `std.sys.Net.Loopback`,
  `std.log.Log.{Null,Capture}`, `std.rand.Tape` (seeded tape generators —
  the property-test determinism seam). Every service has
  at least one double; layer names follow `<Service>.<Impl>` (composite
  helpers in `std.testing`). Doubles are standard services, not a framework.
  → 05-agent-workflow.md §3, → 07-stdlib-ecosystem.md §1, → 44-glossary.md §2
- **Structured concurrency** — `race { ... }`, `parallel { ... }`,
  time-limited `timeout`, scoped `fork { ... }`: a scope waits for all
  children; cancellation is scoped and runs in-scope `errdefer` handlers.
  → 03-language-design.md §6, → 42-concurrency-task-model.md,
  → 44-glossary.md §2
- **Spawn scoping** — `std.tasks.spawn` is valid only inside a structured
  scope (a function body under a task scope, or `fork`/`race`/`parallel`/
  `timeout`); the enclosing scope waits for every spawned child — no detached
  tasks. → 10-pseudocode.md §9
- **Lock levels** — `Mutex<T, level>` carries numeric lock levels; `m.lock()`
  returns a scoped guard released on every exit path. Checker obligations:
  non-decreasing acquisition order, no blocking service calls while holding a
  lock, no re-entrant acquisition — deadlock freedom proved, not hoped.
  → 10-pseudocode.md §9

## Ownership & memory

- **Ownership** — Every value has a single owner that frees it at scope end.
  No GC, no hidden reference counting; ownership facts are checked
  incrementally as part of `quasi check`. → 03-language-design.md §4,
  → 01-research-blood.md §3
- **Linear type / linear by default** — Quasi's memory model, stated precisely:
  every value is owned by exactly one scope at a time; every ownership event
  either transfers the value or borrows it; a value whose owner leaves scope
  without a hand-off is deterministically freed — *used exactly once, no
  silent leak*. A type opts out of consumption by declaring `Drop` (custom
  cleanup) or `@derive(Copy)` (bitwise copy — no ownership event).
  → 03-language-design.md §4, → 02-research-rattle.md §5
- **Borrow** — Call-site mode `f(x)`: use a value without transferring
  ownership. → 03-language-design.md §4
- **`mut`** — Call-site mode `f(mut x)`: exclusive mutable borrow. Automatic
  for method dot-calls. → 03-language-design.md §4
- **`move`** — Call-site mode `f(move x)`: transfer ownership of the value
  into the call. → 03-language-design.md §4
- **Ownership semantics (defaults)** — The algebra at every site:
  `let x = e` **takes ownership** unless the type is `@derive(Copy)`;
  assignment `a = b` moves `b`; `return e` transfers the return value to the
  caller; field access `x.f` borrows; construction `T { ... }` moves each
  field value into the new owner; field assignment `x.f = e` moves `e`.
  Call-site modes: `f(x)` shared borrow, `f(mut x)` exclusive borrow,
  `f(move x)` transfer. Boundary transfer: values crossing package/service
  boundaries transfer by default; borrows must be scope-anchored or explicitly
  shared. Service methods borrow the receiver by default (`move self`
  consumes — part of the service contract). → 10-pseudocode.md §5
- **Scope-anchored borrow** — A returned `&T` / `&mut T`: the owner of the
  referent is pinned to at least the caller's enclosing scope. No lifetime
  syntax anywhere — the checker infers the anchor; diagnostics name the fix.
  → 10-pseudocode.md §5, → 03-language-design.md §4
- **Lifetime ("no lifetime syntax")** — Quasi rule: no lifetime parameters
  appear anywhere in source. The checker infers scopes; diagnostics name the
  fix ("extend `x`'s scope" / "return an owned `T` instead"). Rust's biggest
  syntax tax, removed. → 03-language-design.md §4, → 01-research-blood.md §3
- **`Drop`** — Opt-in cleanup behavior on consume for linear types; without
  it the scope-end owner-free rule applies. → 03-language-design.md §4
- **`Copy`** — Opt-in marker (`@derive(Copy)`) for bitwise-copyable types —
  the alternative to consume-once. → 03-language-design.md §4
- **`Shared`** — `Shared<T>`: atomic reference-counted sharing with a linear
  API; part of the sharing kit. → 03-language-design.md §4
- **`Channel`** — `Channel<T>` / `Sink<T>`: message-passing sharing in the kit,
  alongside scoped `fork { ... }` + `x.share()`. → 03-language-design.md §4
- **Abort-without-unwind** — The panic model: panics abort the process without
  stack unwinding — **after the in-scope defer handlers have run** (the
  cleanup set is statically known to the checker). The simplest possible
  exception model, chosen so totality attributes stay checkable; "abort" and
  "defer on every exit" are the same mechanism. Recoverable errors live in
  `fails { ... }`. → 03-language-design.md §4, → 10-pseudocode.md §5,
  → 09-open-questions.md (D4)
- **`defer` / `errdefer`** — Cleanup hooks that run on **every exit path**
  (normal, `?`/fail, cancellation) in **reverse registration order**;
  `errdefer` only on failure exits. The recovery mechanism under
  abort-without-unwind — the cleanup protocol is statically known to the
  checker. → 10-pseudocode.md §8, → 08-roadmap.md (Phase 1)
- **Cancellation ownership** — A cancelled `race`/`timeout` sibling runs its
  in-scope `errdefer` handlers and deterministically releases its resources —
  no unwind, no leak. → 10-pseudocode.md §8–§9
- **Unsafe obligations** — The enumerated obligation set an `unsafe { ... }`
  block must discharge: **aliasing** (no shared borrow live while an exclusive
  borrow exists), **invariant maintenance** (ghost invariants and refinement
  predicates still hold), **checker parity** (the same guarantees safe code
  would get). → 10-pseudocode.md §5

## Contracts & proofs

- **Contract** — A `requires`/`ensures` pair on a function, written as a
  proposition in the spec language that never executes. The checker proves the
  guarantee *for every input* — nothing is checked at runtime. Zero runtime
  cost: proofs replace runtime checks. → 03-language-design.md §5,
  → 04-verification-system.md §3, → 02-research-rattle.md §1
- **`requires`** — The precondition half of a contract: what the caller must
  establish before the call. → 03-language-design.md §5
- **`ensures`** — The postcondition half of a contract: what the callee
  guarantees after the call (`result` and state). → 03-language-design.md §5
- **Precondition** — The caller-side obligation derived from `requires`: the
  caller must prove it (or have it auto-discharged) before relying on the call.
  → 04-verification-system.md §3b
- **Postcondition** — The callee-side obligation derived from `ensures`: the
  implementation must prove it. → 04-verification-system.md §3b
- **Obligation** — A named proof burden emitted by the checker: pre/post-
  conditions, operator obligations (no overflow, nonzero divisors, in-range
  indices, fitting casts), invariant preservation, law satisfaction.
  Obligations are content-addressed in the store; edits re-prove only the
  invalidated subgraph. → 04-verification-system.md §3b, → 06-compiler-architecture.md §3
- **Operator obligations** — Per-dialect semantics: in `quick`, a violation
  **traps at runtime**; in `contracted`/`proved`, obligations are proof
  obligations (no runtime check) and any **unproven** obligation fails
  `quasi check` at the ship gate. Float→int casts: not NaN, in target range,
  fraction dropped (truncation toward zero). → 10-pseudocode.md §6
- **`#[wrap]`** — Attribute: opt into wrapping arithmetic instead of proof
  obligations (the obligation disappears; the runtime wraps). `@nan` does the
  same for float results. → 10-pseudocode.md §3/§6
- **Proof goal** — An unsolved obligation, printed with the facts known at
  that point in the code and given a stable ID. `quasi prove --goals` lists
  them; the agent answers them one at a time, copying goal names from the
  output instead of guessing. → 04-verification-system.md §3b,
  → 02-research-rattle.md §2
- **Auto-discharge** — The pass that silently resolves routine obligations:
  borrow-checker facts and solver-decidable (SMT) goals are discharged without
  agent involvement; only open goals remain. → 04-verification-system.md §3b,
  → 06-compiler-architecture.md §3
- **Tactic** — A proof maneuver in the one tactic language shared by both spec
  layers: `grind`-style auto plus `elim`/case splits. → 04-verification-system.md §3a
- **Axiom** — An assumption a proof accepts without proof (e.g. a C-FFI
  contract taken as given). Declared as a first-class item —
  `pub axiom Name : <proposition>` — registered per package, review-flagged
  in `quasi check --contract-delta`, enumerated by `quasi axioms`. Proofs
  can't add axioms silently; specs can't depend on proofs. Adding an axiom is
  a flagged review event. → 10-pseudocode.md §2, → 02-research-rattle.md §9
- **Axiom register** — The per-package allow-list of every assumption accepted;
  `quasi axioms [--package P]` enumerates it. The one-command answer to "what
  do I still have to trust?". → 04-verification-system.md (tier 5),
  → 05-agent-workflow.md §2
- **Totality** — The vocabulary of behavioral promises a function can make —
  no panic, termination, IO allowed — expressed as attributes the checker
  holds you to, not runtime checks. The natural tier-2 rung. → 04-verification-system.md,
  → 02-research-rattle.md §4
- **`#[total]`** — Attribute: the function terminates **+** never panics.
  Termination: a measure decreases each iteration and is bounded below —
  auto-suggested by the checker (loop rank / structural descent);
  `#[measure(expr)]` is an optional user override. May not `need` IO services
  unless marked `#[unconfined]`. → 04-verification-system.md (tier 2),
  → 10-pseudocode.md §6
- **`#[never_panics]`** — Attribute: no panic paths — discharges exactly the
  enumerated panic set: {allocation failure, stack exhaustion, unproven
  operator obligations, explicit abort}. Checkable precisely because the
  panic model is abort-without-unwind with a statically known cleanup set.
  → 04-verification-system.md (tier 2), → 10-pseudocode.md §6
- **`#[unconfined]`** — Attribute: waives **only** the no-IO restriction of
  `#[total]` — permits IO services (a syscall can wait forever). Termination
  is still required, relative to a fair-scheduler contract on the needed
  services (`std.tasks.Tasks` / `std.sys.Clock`). → 04-verification-system.md (tier 2),
  → 10-pseudocode.md §6
- **Ghost field** — A proof-time-only struct field
  (`ghost in_range: { 1 <= n && n <= 12 }`) that vanishes at runtime — zero
  bytes. The constructor must supply the proof, and **every mutating path**
  (`f(mut x)` borrows, `@derive`d enum-variant methods, generics) carries a
  ghost-invariant re-establishment obligation. Rattle/Eiffel/Dafny lineage.
  → 04-verification-system.md (tier 5), → 02-research-rattle.md §7,
  → 10-pseudocode.md §3
- **Invariant** — A rule a type holds for all valid values and states,
  expressed as ghost constraints and refinement predicates. Preservation is
  emitted as a proof obligation like any other. Enables parse-don't-validate:
  validate once at the boundary, then the type carries the guarantee. → 02-research-rattle.md §7
- **Interface law** — A property a trait implementation must prove (Ord:
  reflexive/antisymmetric/transitive; Monoid: associative/identity).
  Law-carrying traits make any conforming implementation usable without
  reading it — composition safety for agent-written code. `quasi laws --trait`.
  → 03-language-design.md §2, → 04-verification-system.md (tier 5)
- **Refinement type** — A type carrying a predicate the compiler enforces, in
  the canonical form `type Name : Base where pred` (`Month : u8 where 1..=12`,
  `NonEmptyStr : str where len > 0`). From Blood. → 03-language-design.md §2
- **Newtype** — The nominal declaration form `type Name : Base [where pred]`
  that gives a wrapper its own name and identity: a base type plus predicate
  plus contract surface, distinguishable by the checker at every use-site.
  `@newtype(NonEmpty)` is sugar that synthesizes the declaration — invariant
  + constructor contract + law membership, with a private raw constructor.
  The everyday spelling of a refinement type. → 03-language-design.md §2,
  → 10-pseudocode.md §3
- **MIR** — The compiler's intermediate representation with formal semantics —
  the *trust hinge*: contracts become proof obligations over MIR, so the
  spec→code guarantee is stated at a stable, documented layer. The front end
  (source→MIR) is trusted and tested; the backend must prove meaning
  preservation. → 06-compiler-architecture.md §1, → 02-research-rattle.md §9
- **Formal semantics** — The precise mathematical meaning assigned to MIR,
  which makes proof obligations well-defined and the backend refinement
  theorem checkable. → 06-compiler-architecture.md §1
- **Backend refinement theorem** — The obligation that a codegen backend
  preserves a program's meaning from MIR to machine code; only once proved can
  verification be claimed to reach the executable bytes. → 06-compiler-architecture.md §1
- **Spec language (Layer S / Layer D)** — The two-layer language of contracts:
  **Layer S** (spec core: first-order + equality + user-defined predicates +
  quantifiers + datatype induction; SMT-mappable for auto-discharge — what 90%
  of agent contracts need) and optional **Layer D** (dependent extensions:
  path quantification, length-indexed vectors, type-level predicates — for
  tier 5). One surface, one tactic language. → 04-verification-system.md §3a
- **AnTT** — The dependently typed proof-assistant family (Lean/Agda-like)
  that holds Rattle's contracts and inspires Quasi: proofs are values,
  composable and machine-checkable. Quasi's decision (D2): start SMT-first
  with a proof-object IR a dependent kernel can check later. → 02-research-rattle.md §2,
  → 09-open-questions.md (D2)
- **Contract-derived versioning** — Package semver computed from contract
  diffs, not hand-edited: weakening a `requires`/`ensures` or adding an axiom
  is automatically MAJOR, because downstream proofs inherit the change.
  `quasi pkg version` + `--version-impact` CI gate. → 11-new-ideas.md §2
- **Speculative proof generation** — The compiler proposes candidate proofs
  for simple contracts (`quasi prove --suggest`): auto-discharge results,
  candidate tactic scripts, lemma candidates. Approval is a store write;
  unapproved proposals stay `suggested` in the axiom register.
  → 11-new-ideas.md §10

## Types & syntax

- **Canonical form** — The one way to write each concept: one form for a
  function, a struct, a test, a contract. No trailing-semicolon choice, no
  brace-style choice, no `let mut` vs inferred choice. Removes choice-entropy
  so generated code is consistent, not stylistically variable. → 13-ai-native-design.md §2
- **Declaration grammar** — Every top-level item follows the slot pattern
  `[attributes] keyword name [signature] [clauses] { body }` — `fn`, `struct`,
  `enum`, `trait`, `type`, `const`, `axiom`, `service`, `test`. Supporting
  forms keep the same skeleton with kind-specific name slots (`impl Type`,
  `impl Trait for Type`, `layer Name.Live: Name`, `use path`, string-named
  `test`): the invariant is **attributes → keyword → name → structure**. Once
  the model learns the pattern, every new item is predictable.
  → 13-ai-native-design.md §2, → 10-pseudocode.md §2
- **Named binding** — Named arguments are REQUIRED for 3+ parameters;
  positional is allowed for ≤ 2 (named also works); the formatter PRESERVES
  the named form as written (never normalizes to positional). Kills the
  off-by-one / positional-swap failure mode that dominates LLM-generated call
  errors. → 14-human-vs-ai-coding.md §3, → 13-ai-native-design.md,
  → 10-pseudocode.md §7
- **Pattern binding** — `if x is .Some(v)` is canonical: one pattern grammar
  shared with `match` (variant shorthand, destructuring, guards). `if let` is
  abolished. → 10-pseudocode.md §7
- **Attribute placement** — Attributes always precede the keyword
  (`#[total] pub fn …`): attributes → keyword → name → clauses → body.
  → 10-pseudocode.md §2
- **Trait forms** — `impl Ord for Month { ... }` (impl-for-trait); bound lists
  `fn f<T: Eq + Show>(...)`; associated types via `type Item;` inside the
  trait; trait-as-value via `impl Trait` parameters (+ `dyn Trait` opt-in);
  traits may declare `needs { ... }`; generic `fails { E }` type-parameter
  error sets. → 03-language-design.md §2, → 10-pseudocode.md §2–§3
- **Generic calls** — Two instantiation ways, no turbofish spaghetti: infer
  from context (`let rows: Vec<Row> = std.json.decode(text)`) or explicit type
  argument on the callee path (`std.json.decode<Vec<Row>>(text)`, at most one
  per call). → 10-pseudocode.md §3
- **Brace paths** — `{a, b, c}` inside a dotted path expands to one mention
  per alternative, crossed with the surrounding segments:
  `use std.{text,rand}` ≡ `use std.text` + `use std.rand`;
  `std.{tasks,sim}.SimClock` ≡ `std.tasks.SimClock` | `std.sim.SimClock`.
  → 10-pseudocode.md §2
- **Literals (duration / size)** — Duration `<n><unit>` with units
  `ns ms s min h` (combinable: `1h30min`); size `<n><unit>` with `b kb mb gb
  tb` (binary, 1 kb = 1024 b): `5ms`, `1s`, `2min`, `64mb`. Units of
  `@budget`, `timeout`, `--timeout`. Integers: decimal/hex/binary with `_`
  separators. → 10-pseudocode.md §3
- **Text semantics** — `str` is UTF-8: `str.len()` counts **bytes**,
  `str.chars()` counts/iterates code points; concatenation `+`; escapes
  `\n \t \r \\ \" \' \$ \u{...}`; raw strings never escape; comparison is raw
  UTF-8; `std.text.normalize` for NFC/NFD; identifiers: Unicode letters,
  digits, `_`, not starting with a digit. → 10-pseudocode.md §3
- **Concept-selection tree** — The decision tree for modeling a domain
  concept: interacts with the world → `service`; fixed cases → `enum`; named
  fields without invariants → `struct`; invariants that must hold → `struct`
  with `ghost` fields or refinement `type`; behavior shared across types →
  `trait` with `laws`. → 10-pseudocode.md §2
- **`@ffi` / `@export`** — FFI attribute pair: `@ffi` = inbound (bindings
  generated from a foreign C-ABI interface); `@export` = outbound (a function
  or service published under a stable symbol). FFI boundaries carry a
  registered axiom; the `unsafe` obligation set applies.
  → 10-pseudocode.md §10
- **Self-labeling block** — Any block may carry a label (`act fetch_data { ... }`).
  Labels anchor reasoning ("the `fetch_data` step"), give tooling stable
  handles, and turn documentation into structure. Optional but encouraged.
  → 13-ai-native-design.md §3
- **Dialect** — A graded per-file verification setting (`#![dialect(...)]`):
  `quick` (types + effects + ownership; panics allowed — prototypes, scripts,
  agent throwaways), `contracted` (+ totality + `requires`/`ensures` — normal
  production code), `proved` (+ ghost invariants, laws, full proofs, axioms
  registered — critical modules). Dialects call each other freely; upgrade is
  per-function. → 03-language-design.md §9, → 02-research-rattle.md §10
- **`@derive`** — Compile-time codegen attribute: `@derive(std.Json, Eq, Show,
  Copy)`, `@derive(cli.Command)`, `@derive(http.Api)` (router + client from one
  service definition, testable without sockets), `@derive(sql.Row)`. Derives
  expand into MIR and are contract-aware: derived code inherits the source
  type's invariants and laws. → 03-language-design.md §7, → 06-compiler-architecture.md §4
- **`layer`** — `layer Name.Live: Name { ... }` implements a service; layer
  names follow `<Service>.<Impl>` (`Store.Memory`, `Store.Sqlite`,
  `PageApi.Live`). Service calls resolve at compile time. The implementation
  side of the effects model. → 03-language-design.md §7,
  → 10-pseudocode.md §4, → 06-compiler-architecture.md §4
- **Taint / provenance type** — Security-by-construction typing for agent code
  that touches untrusted input: values are born `Tainted<T>` at untrusted
  sources (user input, network, files) and reach `Pure<T>` sinks only through
  a contract-carrying validator that proves the upgrade. Graded: runtime
  wrappers in `quick`, ghost labels in `contracted`+. → 11-new-ideas.md §3
- **Named operator** — An infix operator replaced by a named form where meaning
  depends on the type: infix for fixed-meaning operators (`+`, `==`), named
  for type-dependent ones (`x.plus(y)`). Machine-readable output always uses
  named forms. → 11-new-ideas.md §11

## Cognitive loop (AI-native)

The six first-class scaffolds — optional, a function may use all, some, or
none — so agent-written code has the same shape as the agent's own reasoning.
Full syntax in → 10-pseudocode.md §11.

- **`observe`** — Pure perception: read state/services with no side effects.
  → 13-ai-native-design.md §4
- **`intend`** — The single goal-declaration keyword: optional block
  `intend { goal / rationale / rejects / anchor }`, placed immediately after
  the declaration header (before `requires`/`needs`/`fails`/`provide`);
  doubles as the cognitive-loop "intend" step. Intent is stored in the code,
  not implied by behavior. `intent` as a separate keyword is abolished.
  → 10-pseudocode.md §11, → 13-ai-native-design.md §3–4
- **`plan`** — Decompose the goal into subgoals/steps and choose sequence,
  dependencies, and approach. → 13-ai-native-design.md §4
- **`act`** — Produce effects: call services, mutate, emit. → 13-ai-native-design.md §4
- **`verify`** — Check: assertions, contracts, budgets, tests. `verify` owns
  two slots: the cognitive body block and the `quasi verify` CLI verb; the
  model-check item form is `model "name" (…)` — no keyword carries two
  productions. → 13-ai-native-design.md §4, → 10-pseudocode.md §11/§13,
  → 04-verification-system.md (tier 4)
- **`reflect`** — Evaluate the result and choose the next action (adapt/retry).
  → 13-ai-native-design.md §4
- **Cognitive loop** — The sequence `observe → intend → plan → act → verify →
  reflect → (loop)`, made first-class in the language so reading agent code
  back reinforces rather than interrupts the model's reasoning. → 13-ai-native-design.md §4
- **Intent layer** — The storage of goals next to the code (`intend { ... }`,
  → 10 §11) so the model never has to reconstruct *why* from behavior alone;
  guards the "agents document with generic verbs" failure mode.
  → 13-ai-native-design.md §3, → 10-pseudocode.md §11, → 11-new-ideas.md
- **Decomposition** — Breaking a problem into subproblems; one of the two
  distinct reasoning operations (with planning) that Quasi externalizes into
  `plan`. → 14-human-vs-ai-coding.md §2
- **Planning** — Choosing sequence, dependencies, and approach across
  subproblems; the second reasoning operation externalized by `plan`. Best
  practice (plan-and-execute, ReAct) is to make it explicit. → 14-human-vs-ai-coding.md §2
- **Chain-of-thought** — The model's intermediate reasoning trace. Quasi's
  keywords name reasoning operations the model already uses in its own chain
  of thought, so code reads like the model's own plan. → 13-ai-native-design.md §3,
  → 14-human-vs-ai-coding.md §5

## Acting & recovery

- **`@idempotent`** — Attribute: the action may be repeated safely;
  retry-friendly. Acting-safety primitive for agents that loop. → 13-ai-native-design.md §5
- **`@reversible`** — Attribute: the action can be undone; the
  checker/compiler can demand a compensation path. → 13-ai-native-design.md §5
- **`on_fail`** — Explicit compensation/rollback block when an `act` block
  fails — recovery is first-class, not an afterthought. → 13-ai-native-design.md §5
- **`@budget`** — Attribute pinning checkable resource limits, form
  `@budget(key: value, …)`; canonical keys `time`, `memory`, `allocs`, `io`,
  `tasks`, `wall_clock`, `cost` — all upper bounds (≤), values may use
  duration/size literals (e.g. `@budget(time: 5s, allocs: 0)` in test
  wrappers). The agent knows the cost envelope before it acts.
  → 13-ai-native-design.md §5, → 10-pseudocode.md §12,
  → 05-agent-workflow.md §3
- **Resource budget** — The thing `@budget` limits: `time` / `memory` /
  `allocs` / `io` / `tasks` / `wall_clock` / `cost`, all upper bounds (≤), as
  checkable or measured limits. Also a review surface: cost envelope
  inspectable before ship. → 13-ai-native-design.md §5,
  → 10-pseudocode.md §12, → 06-compiler-architecture.md §7

## Testing & verification

- **Property test** — A test with generated inputs
  (`test "..." (seed: u64, mut random: std.rand.Tape)`), a tier-4 rung. Tests
  sample; contracts enumerate — both live in the store as verdicts, and
  `quasi test` may skip a property test whose contract already covers it (and
  says so). → 04-verification-system.md (tier 4), → 01-research-blood.md
- **Seed** — The numeric input to a property test. Same seed ⇒ same failure,
  always — an agent can bisect and reproduce any failure across runs. CLI:
  `--seed N | --seeds N | --seed START:COUNT`, `--fuzz N|Ns`, `--trials N`.
  → 04-verification-system.md (tier 4)
- **Shrinking** — Automatic reduction of a failure to a minimal counterexample
  (e.g. 1000 rows → 1 row), printed with a `--replay` token. Tunable via
  `--shrink-probes N`, `--timeout`. → 04-verification-system.md (tier 4)
- **`--replay`** — The token/flag that deterministically re-runs a shrunk
  failure; printed on every property-test failure so humans and agents get the
  exact same reproduction. → 04-verification-system.md (tier 4),
  → 05-agent-workflow.md §6
- **Model checking** — A condition is tested in *every reachable state of a
  finite model*. Item form `model "name" (…)`; CLI verb `quasi verify`;
  results cached in the store. Sweet spot for agent-written state machines:
  protocols, caches, schedulers. From Blood's `verify`.
  → 04-verification-system.md (tier 4), → 10-pseudocode.md §13
- **Verification debt** — The unverified portion of a codebase: behavior
  sitting at a lower tier than its criticality warrants. Surfaced by the grade
  mix and `quasi check --next`; the ladder exists to pay it down one function
  and one rung at a time. → 04-verification-system.md, → 08-roadmap.md
- **Living example** — An example/spec that is executable and first-class,
  generated from the repo and kept in sync (examples catalog with line counts,
  files, commands, expected output). Spec quality beats syntax cleverness: the
  example *is* the documentation the model reads. → 11-new-ideas.md,
  → 05-agent-workflow.md §7
- **Form-consistency** — The fraction of generated items that match the
  canonical form. The eval-harness metric that tells you whether a syntax
  choice actually helps agents (alongside turns-to-done and failed-verify rate).
  → 13-ai-native-design.md §2, → 05-agent-workflow.md §5
- **Refinement workflow** — Write a readable reference implementation with its
  contract, then replace it with N optimized implementations (algorithm change,
  SIMD, even assembly) — all must satisfy the *same* contract, including the
  error-outcome contract. `quasi refine --against REF`. The differential
  guarantee is a proof, not a fuzz. → 04-verification-system.md (tier 4),
  → 02-research-rattle.md §11

## Store & compiler

- **Store** — The content-addressed verdict store (`--db DIR` / `$QUASI_DB`):
  every check, test, proof, and build verdict is a fact keyed by its input
  hash. Edits invalidate only the affected subgraph. Cache lives outside
  projects (`~/.cache/quasi`), prunable, branch-aware. → 06-compiler-architecture.md §2,
  → 01-research-blood.md §1
- **Incremental check** — Re-checking only the invalidated subgraph after an
  edit — the architecture, not an optimization. Includes reachability-based
  selective test execution (sibling tests + 1-hop callers, bounded default,
  `--all-reaching` escape). Budgets: tier-1 recheck < 100 ms per changed
  function; < 100 ms edit→binary incremental builds. → 06-compiler-architecture.md §2
- **Decision log** — The externalized record of decisions and verdicts kept in
  the store, so an agent can consult what was decided instead of remembering
  it. AI has no persistent memory across calls; memory must be externalized.
  → 11-new-ideas.md, → 06-compiler-architecture.md §2,
  → 14-human-vs-ai-coding.md §4 (row 7)
- **Store-as-memory** — The pattern of using the store as the agent's
  persistent memory: verdicts + decision log + externalized context. Guards
  the "AI forgets and reintroduces previously resolved errors" failure mode.
  → 11-new-ideas.md, → 06-compiler-architecture.md §2
- **Fleet verification** — Bolder idea: verification verdicts are
  content-addressed and shared, so a check computed once by one agent or
  machine is reusable by the whole fleet — every consumer of the code receives
  the verdicts with it, not just the source. → 11-new-ideas.md,
  → 13-ai-native-design.md §7
- **Stage-0** — The first bootstrap phase of the compiler, before any
  self-hosting: establish the language with a reference implementation
  (written in Rust), after which the Quasi-in-Quasi subset becomes the stage-1
  compiler and stage-2 rebuilds itself. → 15-rust-bootstrap.md,
  → 06-compiler-architecture.md §5
- **Self-hosting** — The compiler written in Quasi; std lib and first-party
  packages in the same repo, versioned together. Bootstrap path: small
  Quasi-in-Quasi subset → stage-1 compiler → stage-2 rebuilds itself. → 06-compiler-architecture.md §5
- **Rust bootstrap** — The plan to start the compiler implementation in Rust
  (fast to build, model knowledge transfers) and migrate to Quasi
  self-hosting as the language matures. → 15-rust-bootstrap.md,
  → 06-compiler-architecture.md §5
- **Byte-identical rebuild** — Two independent O3 builds of the whole system
  match byte for byte — the strongest available signal that the compiler is
  deterministic and the self-hosting is real (Rattle's aspiration, adopted).
  → 06-compiler-architecture.md §5, → 04-verification-system.md (tier 5)
- **Threat model** — The published trust-chain document: what is trusted
  (source→MIR, tested), proved (MIR→machine code, backend refinement theorem),
  tested (model→hardware, formal ISA/OS models), and axiomatized (FFI/C
  calls). Updated with every phase; `quasi axioms` is the audit surface.
  → 06-compiler-architecture.md §1, → 02-research-rattle.md §9
- **HIR** — The compiler stage between parser and MIR: resolved names,
  effects, and ownership facts. → 06-compiler-architecture.md §1

## Diagnostics & tooling

- **Causal diagnostic** — An error that explains the derivation chain and the
  expected-vs-actual mismatch, not just the location or call stack. AI reasons
  about derivation, not call hierarchies; diagnostics must show *why*, plus
  1–3 concrete repair options. → 14-human-vs-ai-coding.md §3,
  → 05-agent-workflow.md §4
- **Diagnostic code** — The stable identifier (`QUASI####`) attached to every
  diagnostic so agents can grep, branch, and file on it; codes are documented
  in the guide cards. → 05-agent-workflow.md §4
- **Skill file** — `skills/quasi/SKILL.md`: the agent's API manual, shipped
  in-repo and versioned with the compiler. Contents: write/not-write table,
  everyday signatures, Already-Exists catalog, 6-line ownership rules, the
  proof loop, pitfalls list, paste-able install prompt. → 05-agent-workflow.md §1
- **Guide card** — One-screen offline topic card served by the binary
  (`quasi guide <topic>`: language, ownership, effects, bytes, packages,
  concurrency, testing, ui, perf, ffi, style, naming, traps, upgrading,
  proofs). No network, no project, no guessing. → 05-agent-workflow.md §2
- **Signature file** — Machine-readable generated listing of std/package
  signatures (Blood ships ~26,900 lines), kept in sync with `quasi guide std`
  and CI-checked (`--check`) so docs can't drift from the language. → 05-agent-workflow.md §2/§7
- **Eval harness** — The agent-eval harness that gates every syntax,
  formatting, and diagnostics change: representative agent tasks (scaffold a
  CLI, add service + test, paginate, race requests, prove a contract, fix a
  failing property test) run against candidate syntax versions. Metrics:
  turns-to-done, failed-verify rate, form-consistency,
  diagnostic-comprehension. Decision rule per form: reject / warn-and-normalize
  / accept, by eval trouble vs compiler cost. Harness + summaries published.
  → 05-agent-workflow.md §5, → 09-open-questions.md (D9)
- **Human review surface** — What a human reads when an agent opens a PR:
  contracts and specs (diff-annotated), grade mix before/after, test evidence
  (seeds + replay tokens), proof *status* (goals closed — not proof text; the
  checker reads that), axiom delta. Produced by `quasi review --pr` as markdown
  + JSON. → 05-agent-workflow.md §6
- **Review event** — An edit flagged for separate human review: weakening a
  `requires`/`ensures` or adding an axiom. Guards the "fix the test by
  deleting the test case" agent failure mode (`quasi check --contract-delta`).
  → 03-language-design.md §5, → 04-verification-system.md §3c
- **Docs-as-data** — Signature files, guide cards, and the examples catalog
  generated from the same source of truth as the compiler and CI-checked
  (`--check`), so documentation cannot drift from the language. → 05-agent-workflow.md §7,
  → 07-stdlib-ecosystem.md §5

---

## Consolidation terms (50-lens pass — → 18)

- **delta_verdict / drift_verdict** — the two generic envelope verdict kinds:
  `delta_verdict` = what changed (intra-area diff), `drift_verdict` = what
  diverged (declared-vs-actual / cross-artifact). Payload `{ area, artifact,
  entries }`; JSON `kind` snake_case, prose kebab-case (→ 18 L1/L6).
- **obligation family** — a named family of proof obligations entering the 04
  §3b pipeline with structural-hash identity (e.g. `cache-correctness`,
  `tenant-segregation`, `sched-trigger-complete`); registry → 18 §5.
- **tier × dimension** — the completeness reporting model: each area's
  completeness is a cross-cutting column on `quasi check --grades` / `quasi
  debt`, alongside the 5-tier ladder (→ 18 L5).
- **band registry** — the SSOT for `QUASI####` sub-band allocation (→ 18 §3);
  codes assigned once, never reused; dormant fallbacks recorded.
- **macro / policy / embed / refactor / resource / schedule / env** — the 7
  consolidation base kinds (with fn/struct/enum/trait/type/const/axiom/service/
  test = 16 total); slot pattern, → 10 §2 / 18 L3.
- **plugin / tenant / boundary** — the 3 consolidation support forms (with
  impl/layer/use): `plugin` = extension seam, `tenant` = persistent named
  isolation scope, `boundary` = contract-carrying seam (→ 10 §2 / 18 L3).
- **zoned clause order** — the canonical `fn` clause zones: INTENT (intend) →
  PROMISE (requires/ensures) → CONCERN (schedule/cache/task) → EFFECT
  (needs/fails) → RECOVERY (on_fail); → 18 L4 / 10 §2.
- **Duration / Instant** — first-class temporal types (`5min`, `1h30min`;
  absolute point in time) + `temporal` contract clause (→ 10 §3).
- **focus** — the context working-set declaration; names the slice of the store
  an agent reasons over (→ 03 §10b).
- **quasi.lock** — the reproducible-build pin file (dependency + toolchain +
  schema versions; → 24-build-graph.md / 10 §15).

## See also

- → 00-overview.md — vision, design principles, knowledge-base map
- → 01-research-blood.md — the *speed* source (incremental checks, effects, ownership)
- → 02-research-rattle.md — the *proof* source (contracts, totality, linear types, ghost fields)
- → 03-language-design.md — the fused language: syntax, types, effects, ownership, contracts, dialects
- → 04-verification-system.md — the five-tier ladder in detail
- → 05-agent-workflow.md — agent tooling: skills, CLI, diagnostics, evals, review surface
- → 06-compiler-architecture.md — pipeline, incremental store, MIR, backends, self-hosting
- → 07-stdlib-ecosystem.md — std lib, services, packages, batteries-included policy
- → 08-roadmap.md — phases with "how you know it's done" exit criteria
- → 09-open-questions.md — tracked decisions (D1–D10) with recommendations
- → 10-pseudocode.md — the entire language in pseudocode
- → 11-new-ideas.md — ideas beyond Blood & Rattle (intent layer, store-as-memory, fleet verification)
- → 13-ai-native-design.md — the AI-native stance behind the cognitive-loop terms
- → 14-human-vs-ai-coding.md — research grounding for the AI-native stance
- → 15-rust-bootstrap.md — the Rust-to-Quasi bootstrap path
- → 44-glossary.md — the phase-0 freeze vocabulary (the frozen subset of this glossary)
