# Research: Blood — what makes it good, and how it does it

Source: anomalyco/blood (Anomaly, makers of OpenCode). Released Dec 22 2026,
MIT, pre-alpha. General-purpose; compiles to native (Clang/LLVM) and WASM.
Self-hosting compiler. ~22.7k GitHub stars in ~2 weeks.

Kit Langton's framing (from the launch interview): *agents write code quickly
and then wait on compiling, tests and merges — Blood goes after that wait.*
"People don't have to learn a language that agents write. A new language can
then be less familiar." That is the design center: **optimize the agent's
edit–verify loop, not the human's reading experience.**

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
query over the store.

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
property an agent needs when deciding what to swap in a test.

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
signatures. Combine with Rattle's linear-by-default (see `02`).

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

**Lesson for Quasi:** seeds + replay + shrinking make verification *deterministic
and debuggable* — an agent can reproduce any failure exactly. This is the
tier-3 rung of Quasi's ladder (`04`).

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
serializer are derived and therefore consistent by construction.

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
and `blood map --sig 'std.*<kw>*'` before writing any helper. Quasi must ship
the same discovery surface inside the binary.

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
source of truth as the language itself.

## 9. Performance posture

- Native via Clang/LLVM; WASM benchmark module **25–27% smaller than the Rust
  version** after gzip.
- `apps/bgrep` beat ripgrep 14.1 on every timed search (4-core VM, third-party
  report); `bgrep`/`bfd`/`bjq` ship as proof-of-what's-possible apps.
- Profiling built in: `blood profile ENTRY [--alloc] [--heap-live]
  [--compare TAG|PATH]`, `blood bench [--compare REF]`, `@budget` for hard
  allocation limits in tests.

**Lesson for Quasi:** speed claims must be *measurable by the same CLI the agent
uses* — bench and profile are verbs, not a separate ecosystem.

## 10. What Blood deliberately does NOT do (worth copying)

- No `/* */` block comments (one comment style only); one statement per line —
  syntax kept small and regular *on purpose* so agents don't wander.
- No trailing `;`; consistent idioms (`s.len()` not `s.len`; `.Some(x)` not
  `Option.Some { value: x }`).
- Honest pre-alpha posture: known checker gaps and unaudited crypto are
  published up front (`SECURITY.md`, guide warnings), not buried.
- No usage data, no auto-update checks — agents can run it in sandboxes safely.
