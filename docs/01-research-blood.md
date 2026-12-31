# Research: Blood — what makes it good, and how it does it

Source: anomalyco/blood (Anomaly, makers of OpenCode). Released Dec 22 2026,
MIT, pre-alpha. General-purpose; compiles to native (Clang/LLVM) and WASM.
Self-hosting compiler. ~22.7k GitHub stars in ~2 weeks.

Kit Langton's framing (from the launch interview): *agents write code quickly
and then wait on compiling, tests and merges — Blood goes after that wait.*
"People don't have to learn a language that agents write. A new language can
then be less familiar." That is the design center: **optimize the agent's
edit–verify loop, not the human's reading experience.**

> **Phase-0 sync.** Each lesson below is stated in the frozen phase-0
> vocabulary (→ 44-glossary.md); §11 maps every lesson to the phase-0
> artifact that carries it — spec v0, the Layer S freeze, and the
> corpus + spike gates.

---

## 1. Incremental checks (the headline feature)

**What's good:** `blood check` reuses earlier results; `blood test` skips tests
whose results can't have changed. In Blood's own 3.6M-line codebase, checking a
one-line change to a compiler function took **~0.2 seconds**.

**How it works:**
- **Store-backed architecture.** The language is "store-backed": verdicts live
  in a store (`--db DIR` / `$BLOOD_DB`), not scattered build artifacts. Verdicts
  auto-sync disk edits on the default branch. Cache lives *outside* projects
  (`~/.cache/blood`) since v0.0.23, with `cache prune --max-gb N`.
- **Reachability-based test selection.** Non-test files run their sibling
  `*_tests.blood` plus 1-hop callers; widens if nothing matches. A bare name
  selecting > 500 tests needs `--all-reaching` (or `BLOOD_TEST_ALL_REACHING=1`),
  so the agent gets a bounded default and an explicit escape hatch.
- **Never edits files during check.** `check`/`test`/`build` don't touch source;
  only `lint --fix` and `rewrite` do. Predictable for agents running in loops.
- **`check`/`test`/`build` flags are orthogonal**: `--dev|--release`,
  `--emit exe|dylib|cdylib|staticlib|ir`, `--target TRIPLE`.

**Lesson for Quasi:** the incremental engine is not an optimization, it's the
architecture. Verdicts are content-addressed facts in a store; every verb is a
query over the store. Phase 0 froze this as the thesis: **incremental
re-verification < 1 s per edit at every tier**, with obligation-level identity
(structural hash of statement + dependency set, → 04 §3b) and first-time deep
proofs on the async proof track; the "< 1 s check+test" gates are measured on
the committed dogfood fixture (`fixtures/monorepo/`, → 08).

## 2. Typed effects: `needs` / `fails` / `provide`

**What's good:** every function declares the services it uses and the errors it
raises. Tests replace services with fakes. The compiler resolves service calls
at compile time — no runtime dependency injection, no mock library.

```
fn page_size() -> u64 needs { std.sys.Fs } {
    let text = std.sys.Fs.read_text("page_size.txt") ?? ""
    std.num.parse_u64(text.trim()) ?? 25
}

test "read the page size from a file" {
    provide { std.sys.MemFs } {
        std.sys.write_text("page_size.txt", "50\n")?
        assert page_size() == 50
    }
}
```

**How it works:**
- Services are named capabilities (`std.sys.Fs`, `std.sys.Clock`, `std.sys.MemFs`,
  `std.sys.Stdio`, `std.tasks.Tasks.Deterministic`, ...).
- `provide { ... }` in a test swaps the service implementation for that scope.
- Error handling composes: `f()?` propagates, `f() ?? v` defaults,
  `f() catch { E { .. } => v }` handles; `fail .BadInput` raises; structured
  errors like `Malformed { at: 0 }`.
- `defer`/`errdefer` for cleanup on structured exits.
- `@budget(max_heap_allocs: 0)` on test wrappers lets agents pin resource
  budgets as part of the test contract.

**Lesson for Quasi:** effects make code *testable by signature*. An agent can
tell what a function touches without reading its body — that's exactly the
property an agent needs when deciding what to swap in a test. Spec v0 keeps
the `needs`/`fails`/`provide` triple verbatim and extends it: services carry
contracts and laws, so every deterministic double (`std.sys.MemFs`,
`std.tasks.Tasks.Deterministic`, …) must satisfy the same `requires`/`ensures`
as the real service — the checker proves double-vs-service conformance at
tier 3+ (→ 03 §3, → 44 §2).

## 3. Memory safety: ownership without lifetime syntax

**What's good:** memory-safe, no GC, no hidden refcounting, and *no lifetime
parameters* (Rust's biggest syntax tax is gone).

**How it works:**
- Every value has a single owner that frees it at scope end.
- Call site says what happens: `f(x)` = read-only borrow, `f(mut x)` = exclusive
  mutable, `f(move x)` = ownership transfer. Dot-`mut` is automatic for methods.
- `linear struct` / `@derive(Copy)` mark types that must be consumed exactly
  once or may be copied.
- Zero-RC small-buffer optimization: `buf<T>`/`Vec<T>` and `str` inline ≤ 23 B;
  `Box<T>` is 8 B; recursive enum cells uniquely owned.
- Sharing when needed: `Shared<T>` (atomic RC, linear: `release*`,
  `try_unwrap_mutex`), `Channel<T>`/`Sink<T>`, `std.sys.Waker`; `x.share()`
  inside `fork { ... }`.
- Known gap (documented): pre-alpha checker still accepts some unsafe programs.
  Blood is honest about this in `.github/SECURITY.md`.

**Lesson for Quasi:** the borrow/move *at the call site* is the key ergonomic
win — the reader of a call line knows the ownership story without seeing
signatures. Spec v0 fuses it with Rattle's linearity as **linear by default,
precisely** — used exactly once, no silent leak — with scope-anchored borrows
and *no lifetime syntax anywhere* (→ 03 §4, frozen spellings in → 44 §6).

## 4. Verification built into the test story

**What's good:** property-based testing, model checking, and refinement types
are ordinary language features, not external tools.

- **Property tests:** `test "..." (seed: u64, mut random: std.Tape)` — the test
  signature itself declares generated inputs. Failures **shrink** to minimal
  examples (535 rows → 1 row) and print a `--replay TOKEN` command.
- **Model checking:** the `verify` package tests a condition in *every reachable
  state* of a finite model.
- **Refinement types:** a type can carry a value range the compiler enforces
  (e.g. a month restricted to 1..12). Validate unknown input before treating it
  as a refined type.

**Lesson for Quasi:** seeds + replay + shrinking make verification
*deterministic and debuggable* — an agent can reproduce any failure exactly.
In Quasi's frozen ladder this is **tier 4 (explored)**: property tests
(`test "..." (seed: u64, mut random: std.rand.Tape)`) plus model checking
(`model "name" (…)` items checked by `quasi verify`) sit above
`requires`/`ensures` contracts (tier 3) and below ghost invariants + laws
(tier 5) (→ 04).

## 5. Structured concurrency with deterministic simulation

**What's good:** tasks race, run in parallel, or get time limits; a scope waits
for all its children. And concurrency is *testable deterministically*.

```
test "the faster replica responds first" {
    provide { std.tasks.Tasks.Deterministic } {
        let source = race {
            { std.tasks.sleep(std.time.millis(40))?; "primary" },
            { std.tasks.sleep(std.time.millis(10))?; "replica" },
        }
        assert source == "replica"
    }
}
```

**How it works:** `std.tasks.Tasks.Deterministic`, `std.{tasks,sim}.SimClock`,
`std.sys.Clock.{Test,Fixed}` — the simulation services are first-party and
swappable via `provide`. WASM caveat: tasks run sequentially there.

**Lesson for Quasi:** deterministic sim doubles as *standard library services*,
not a testing framework. Agents get reproducible concurrency tests for free.
Spec v0 keeps this shape: `race`/`parallel`/`timeout`/`fork` with spawn
scoping (no detached tasks), and the simulation services are first-party
deterministic doubles (`std.tasks.Tasks.Deterministic`, `std.sim.SimClock`)
swapped via `provide` (→ 03 §6, → 44 §2).

## 6. Compile-time code generation

**What's good:** `@derive` generates JSON, CLI, and HTTP code from one struct/
service definition. `layer` implements a service interface.

```
@derive(std.Json, Eq, Show)
struct User { id: i64, name: str }

@derive(http.Api)
service Users {
    @http.get(path: "/users/{id}")
    fn get(id: i64) -> User
}
layer Users.Live: Users { ... }
```

One definition → router + client; the test calls the API *without opening a
socket* (`Users.Http.App`, `http.Call.Loopback`).

**Lesson for Quasi:** codegen attributes are how the language stays small while
the ecosystem stays rich. Agents write the struct; the router, client, and
serializer are derived and therefore consistent by construction. Spec v0 ships
the `@derive` family (`std.Json`, `Eq`, `Show`, `Copy`, `cli.Command`,
`http.Api`, `sql.Row`) with `layer Name.Live: Name` service impls and the FFI
pair `@ffi` (inbound) / `@export` (outbound); derived code inherits the
source type's invariants and laws (→ 03 §7).

## 7. Batteries included, same repository

**What's good:** native GPU UI (`ui`: windows, controls, layout, text,
animation — a full checklist app in 59 lines), TUI, terminal/VT, SQL
(`sql`, `bsqlite` — SQLite written in Blood — `pg`, `redis`, `kv`), networking
(`http`, `grpc`, `jsonrpc`, `quic`, `tls`, `jwt`, `mcp`), data formats (toml,
yaml, csv, cbor, msgpack, proto, md, ...), compression, text (regex, diff,
fuzzy, syntax, tree_sitter), image/audio/math/crypto — all first-party, all in
the compiler repo, all versioned together.

**Lesson for Quasi:** an agent's #1 failure mode is hand-rolling something that
already exists. Blood fights this with an *offline* catalog: `blood pkg search`
and `blood map --sig 'std.*<kw>*'` before writing any helper. Spec v0 ships
the same discovery surface inside the binary: `quasi guide` / `map` / `show` /
`pkg search` are registry verbs, and every std service has at least one
deterministic double (→ 06 §6, → 07 §1, → 44 §5).

## 8. Agent-first surface (the tooling is the product)

**What's good:** the language assumes an agent writes most code and ships the
instruments for it:

- **`skills/blood/SKILL.md`** — a ~218-line skill file *in the repo*: write/
  not-write table, everyday `std` signatures (generated block kept in sync with
  `blood guide std`), "Already Exists" catalog, ownership rules, naming,
  pitfalls, CLI reference, install script.
- **`blood guide <topic>`** — offline one-screen reference cards (language,
  ownership, effects, bytes, packages, concurrency, testing, ui, perf, ffi,
  style, naming, traps, upgrading). Works with no network, no project.
- **`blood map --sig` / `blood show --docs`** — machine-readable signatures
  (~26,900 lines of std/package signature files shipped) and per-symbol docs
  with callers.
- **`AGENTS.md` + `CLAUDE.md`** — repo policy: changes to syntax, formatting,
  and diagnostics must be **tested on agent evals**; the compiler may reject an
  unwanted form or warn-and-normalize it, chosen by weighing eval trouble vs
  compiler cost.
- **Diagnostics that name the exact fix**; `--all-errors` to see the cascade;
  `blood rewrite --to X.Y.Z` for mechanical migration across releases.
- **Install path #2 in the README is a prompt to paste into your coding
  agent**: "Set up Blood from https://github.com/anomalyco/blood and read its
  skill."

**Lesson for Quasi:** the skill file, guide cards, and signature files are
*shipped artifacts*, versioned with the compiler, generated from the same
source of truth as the language itself. Phase 0 delivered exactly this set:
`SKILL.md`, `AGENTS.md`, 15 guide cards (`guides/01-language.md` …
`guides/15-proofs.md`) plus the signature-file format spec
(`guides/16-signature-files.md`), and the eval-harness policy — every syntax
change decided **reject / warn-normalize / accept** on agent evals
(→ 05 §5, → 44 §5).

## 9. Performance posture

- Native via Clang/LLVM; WASM benchmark module **25–27% smaller than the Rust
  version** after gzip.
- `apps/bgrep` beat ripgrep 14.1 on every timed search (4-core VM, third-party
  report); `bgrep`/`bfd`/`bjq` ship as proof-of-what's-possible apps.
- Profiling built in: `blood profile ENTRY [--alloc] [--heap-live]
  [--compare TAG|PATH]`, `blood bench [--compare REF]`, `@budget` for hard
  allocation limits in tests.

**Lesson for Quasi:** speed claims must be *measurable by the same CLI the
agent uses* — bench and profile are verbs, not a separate ecosystem. Quasi's
posture is the phase-0 thesis made measurable: incremental re-verification
< 1 s per edit at every tier, first-time deep-proof cost amortized via the
obligation cache on the async proof track — measured on the committed
~100k-line dogfood fixture (`fixtures/generate.sh` → `fixtures/monorepo/`,
→ 00, → 08).

## 10. What Blood deliberately does NOT do (worth copying)

- No `/* */` block comments (one comment style only); one statement per line —
  syntax kept small and regular *on purpose* so agents don't wander.
- No trailing `;`; consistent idioms (`s.len()` not `s.len`; `.Some(x)` not
  `Option.Some { value: x }`).
- Honest pre-alpha posture: known checker gaps and unaudited crypto are
  published up front (`SECURITY.md`, guide warnings), not buried.
- No usage data, no auto-update checks — agents can run it in sandboxes safely.

**Lesson for Quasi:** smallness is policy, not accident. Spec v0 freezes these
rules as surface law: one statement per line, `//`/`///`-only comments, no
trailing `;`, no lifetime syntax, zoned clause order
(`intend` → `requires`/`ensures` → `schedule`/`cache`/`task` → `needs`/`fails`
→ `on_fail`), and exactly three dialects — `quick` / `contracted` / `proved`
(→ 03 §8–9, frozen spellings in → 44 §6).

---

## 11. Phase-0 sync — where these lessons landed

Phase 0 (→ 08-roadmap.md) froze the answers to the lessons above. The frozen
vocabulary is one spelling per concept (→ 44-glossary.md); this table maps
each Blood lesson to the phase-0 artifact that carries it.

| Lesson (§) | Phase-0 artifact | Frozen form |
|---|---|---|
| Incremental engine is the architecture (§1) | store-backed pipeline + obligation identity | < 1 s re-verification per edit at every tier; structural-hash obligation IDs (→ 04 §3b, → 06) |
| Effects testable by signature (§2) | spec v0 effects surface | `needs`/`fails`/`provide`; services carry contracts; deterministic doubles (→ 03 §3, → 44 §2) |
| Ownership without lifetime syntax (§3) | spec v0 ownership algebra | linear by default, scope-anchored borrows, call-site modes `f(x)` / `f(mut x)` / `f(move x)` (→ 03 §4) |
| Verification in the test story (§4) | 5-tier ladder | 1 typed / 2 promised / 3 contracted / 4 explored / 5 proved; property tests + `model` items at tier 4 (→ 04) |
| Deterministic sim concurrency (§5) | structured concurrency + doubles | `race`/`parallel`/`timeout`/`fork`, spawn scoping, `Tasks.Deterministic` + `SimClock` (→ 03 §6) |
| Codegen attributes (§6) | `@derive` family + FFI pair | `@derive(std.Json, …)`, `layer Name.Live: Name`, `@ffi` / `@export` (→ 03 §7) |
| Offline discovery (§7) | CLI registry verbs | `guide` / `map` / `show` / `pkg search`, offline (→ 06 §6) |
| Tooling is the product (§8) | onboarding set | `SKILL.md`, `AGENTS.md`, `guides/` ×15 + signature-file spec; eval decisions reject / warn-normalize / accept (→ 05, → 44 §5) |
| Measurable speed (§9) | dogfood fixture + gates | `fixtures/monorepo/` (~100k lines) is the standing benchmark corpus (→ 08) |
| Smallness as policy (§10) | frozen surface rules | one statement per line, `//`-only comments, no trailing `;`, no lifetimes, zoned clause order, dialects exactly `quick` / `contracted` / `proved` (→ 44 §6) |

**Layer S freeze + gates (the quantitative half).** The contract spec language
is frozen in two layers (→ 04 §3a): **Layer S** (spec core — first-order +
equality + user-defined predicates, quantifiers, induction over declared
datatypes, decidable-ish fragments mapping to SMT/Z3 for auto-discharge) and
optional **Layer D** (dependent extensions, tier 5). The freeze is measured,
not asserted:

- **Corpus:** ≥ 30 contracts at `corpus/layer-s/NNN-<slug>.quasi` +
  `corpus/layer-s/MANIFEST.md`, incl. quantifier and induction cases, with
  per-contract **decidability** and **discharge verdicts** — the standing
  input to the **D6 trigger** (< 60% auto-discharge forces a Layer-S
  redesign, → 09 D6).
- **Spike gates:** the incremental-reproof spike (`spikes/reproof/`, 20
  Layer-S contracts through Z3) passed both phase-0 gates — **97.0%
  auto-discharge** (≥ 60%) and **56 ms re-prove** (< 1 s) after a single
  contract edit — so the **D7 fallback** (solver-only tier 3) did not fire
  (→ 08, → 09 D7).
- **Harness:** the syntax-eval harness ran the canonical 8-task list
  (T1–T8, `harness/tasks.tsv`) for 4 recorded iterations with
  reject / warn-normalize / accept decisions (`harness/results/INDEX.md`,
  ≥ 3 required).
