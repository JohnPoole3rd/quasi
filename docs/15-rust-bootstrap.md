# Quasi: Rust Bootstrap (the Stage-0 Host)

> How Quasi is bootstrapped: the initial compiler and toolchain are implemented
> in **Rust**, borrowing Rust's proven concepts, with a path to eventually
> self-hosting a Quasi-written compiler. Grounds → 06 (compiler architecture)
> and → 08 (roadmap phases); design stance from → 13 (AI-native) and
> → 14 (human vs AI). Mapped in → 00-overview.md.

**Thesis:** Quasi starts life as a Rust program so the fast loop exists before
the language has proven itself: **incremental re-verification < 1 s per edit
at every tier; first-time deep-proof cost is amortized via the obligation
cache and runs on an async proof track** (background proving workers, →
06 §3). Rust is the **host, not the language**: every Rust concept Quasi
borrows is borrowed with an AI-native change, and the store and proof engine
stay language-neutral so self-hosting is never blocked by the host.

---

## 1. Why Rust as the bootstrap host

- **Mature ecosystem — everything a compiler needs already exists as a crate.**
  LLVM bindings (`inkwell`/`llvm-sys`) for the Clang/LLVM native backend
  (→ 06 §1, §7); SMT bindings (Z3) for auto-discharge (→ 04 §3b); parser and
  generator crates; `tower-lsp` for the LSP server; `serde`/TOML for manifests
  and store schemas. The bootstrap team spends its effort on Quasi's design,
  not on re-inventing plumbing.
- **Battle-tested ownership model.** A compiler is a long-lived process full
  of owned trees — AST, HIR, MIR, obligations, verdicts. Rust's ownership
  model gives memory safety and predictable performance with no GC pauses on
  the hot incremental path. The whole product is "stay under one second"; a
  garbage-collected host would put that budget at risk from day one.
- **Strong typing maps cleanly onto compiler design.** Quasi's pipeline is
  enum-heavy (verdict kinds, obligation kinds, MIR nodes). Rust ADTs plus
  exhaustive matching are the natural vocabulary, and the same exhaustiveness
  discipline Quasi demands of user code (→ 03) is enforced in the host for
  free — the compiler dogfoods the language's core idea about itself.
- **Performance posture matches the product.** Quasi's stated targets (debug
  builds ~10x faster than Rust; < 100 ms edit→binary; → 06 §2) require a fast
  host. Rust's zero-cost abstractions let the incremental store and proof
  engine meet their budgets immediately, so the < 1 s loop is demonstrated
  before any Quasi code exists.
- **Hiring and tooling.** Rust has the largest systems-language contributor
  pool among the 2026 candidates, and `cargo`, `rust-analyzer`, and mature CI
  mean the stage-0 team ships in weeks, not months. The bootstrap must not be
  the bottleneck — it is scaffolding for the language, not a research project.

**What Quasi gains by starting here:** a working `quasi` CLI with tiers 1–3
live in a single release cycle; direct LLVM access without writing a backend
first; and a proven crate supply chain for the boring parts (parsing,
serialization, content hashing for the store). Rust is chosen for the bootstrap
only — nothing about it is normative for the language (§6 guards this).

## 2. Rust concepts Quasi carries over

The borrowing rule: a Rust concept that exists to serve a **human reader**
(syntactic sugar, convention-based defaults) gets inverted or dropped; one that
exists to make a **machine-checkable fact** (ownership, exhaustiveness, bounds)
is kept and usually strengthened.

| Rust concept | Borrowed | What Quasi changes (AI-native tweak) |
|---|---|---|
| Ownership / borrowing | Single-owner default, move semantics, ownership as a compile-time fact | **No lifetime parameters anywhere.** Call-site modes: `f(x)` borrow, `f(mut x)` exclusive, `f(move x)` transfer. Linear by default (Rattle-style) with opt-in `Drop` / `@derive(Copy)`. Diagnostics name the fix ("extend `x`'s scope", "return an owned `T`") instead of making the author invent `'a` names (→ 03 §4). |
| Traits | Trait as the abstraction mechanism; `Self`; trait bounds on generics | Traits **carry laws**: `laws { reflexive, antisymmetric, transitive }`, proved or auto-discharged (→ 03 §2, → 04 tier 5). A conforming implementation is usable without reading it — composition safety for agent-written code. No `impl`/`dyn` vocabulary split; one canonical trait form. |
| enum / struct | ADTs as the canonical data model; `.Some(x)` variant shorthand | Optional `ghost` fields that vanish at runtime (→ 04 tier 5); `@derive` family instead of a derive-attribute zoo; no lifetime params on generic types; one canonical struct form per concept (→ 13 §2). |
| `Result` (error model) | Success/failure shape with `?` propagation | Errors are **declared at the signature**: `needs { ... }` / `fails { ... }`, plus `??` default and `catch` handling. `Result<T, E>` stays the internal fact; the surface is effects (→ 03 §3). Panics abort without unwinding (Rattle rule); cleanup via `defer`/`errdefer`. |
| Pattern matching | Exhaustiveness as a compiler-checked fact | Guards `x if ...`; `is`-patterns `if x is .Some(v)`; one canonical match-shaped form. An exhaustiveness failure prints the missing variant plus 1–3 repair options (→ 04 cross-cutting 4). |
| Generics | `<T>` with trait bounds; monomorphization | Monomorphize vs trait-object chosen by `@derive`/perf guide, not author ceremony; inference covers the mechanics so the model spends tokens on decisions (→ 13 §2). No turbofish spaghetti. |
| Cargo-style tooling | Manifest + lockfile + workspace + hermetic flag | `package.quasi` / `workspace.quasi`; the **offline catalog is a first-class agent affordance** (`pkg search` works with no network); store-backed incremental cache outside the project; toolchain pinning + `--frozen` (→ 07 §3). |

Each row above is an eval hypothesis, not a decree: every one of these
borrowed forms goes through the agent-eval harness before it is frozen
(→ 05, → 03 §8) — reject, warn-and-normalize, or accept.

## 3. The bootstrap / migration path

**The canonical stage×tier×phase matrix lives here** (P1-7 — single source of
truth; → 06 §5 and → 08 reference it, they do not restate it). Each stage ends
with exit criteria in the roadmap's "how you know it's done" style (→ 08):

| Stage | Binary (function-named) | Tiers live | Roadmap phase | Headline exit artifact |
|---|---|---|---|---|
| 0 — Rust stage-0 host | `qtc0` (Rust) | 1–3 | Phase 0 (start) → Phase 2 | spec-frozen compiler; store schema v1 frozen + versioned |
| 1 — language surface exercised in Quasi | `qtc0` + Quasi-written std | 1–4 | Phase 2 → Phase 3 | std core in Quasi, tier-3 contracts on every public fn |
| 2 — self-hosting subset | `qtc-quasi` (Quasi-written subset) | 1–5 | Phase 3 → Phase 4 | golden MIR equivalence vs `qtc0`; reproducible-build infra |
| 3 — full self-hosting | `qtc-quasi` | 1–5 | Phase 4 | byte-identical rebuild; `qtc0` retired to bootstrap seed |

Tier resolution (the old clash between "tiers 1–2" and "tiers 1–3"): the v1
cut line is **tiers 1–3, SMT-only** (→ 08 Resourcing); Phase 1 delivers that
MVP on `qtc0`, Phase 2 deepens tier 3 (obligation pipeline, incremental
reproof) and adds tier 4.

**Stage rules (P2-5 anti-accretion).** From **Stage 2 onward, new compiler
features land Quasi-first** — Rust parity only as a fallback — and **Stage 2
ends with a go/no-go gate**: continue to full self-hosting only if the
`qtc-quasi` subset meets its exit criteria (below) and the incremental
budgets hold; a "no" freezes scope at the subset rather than accreting Rust
features alongside a quiet Quasi subset.

**Stage 0 — the Rust stage-0 compiler (`qtc0`), tiers 1–3.**
A cargo workspace implementing parser → HIR → MIR, the store-backed
incremental engine, the ownership and effects checkers, totality attributes,
contracts + SMT auto-discharge, the `quasi` CLI (full verb registry → 06 §6:
`new`/`check`/`test`/`prove`/`verify`/`build`/`run`/`lint`/`bench`/`debt`/
`log`/`docs` + `guide`/`show`/`map` + `pkg` + `lsp`, with open-goal printing),
LLVM codegen + WASM, and the LSP. Written in Rust using the crates of §4.
*Done when:* the three reference apps (→ 08 phase 0) build, check, test, and
run; a one-line change yields < 1 s check+test on the committed synthetic
dogfood fixture (→ 08 Phase 0); the MIR formal-semantics doc is published;
store schema v1 is frozen, JSON-documented, and **versioned with a migration
policy** (`schema_version` on every record — → 06 §2).

**Stage 1 — the language surface exercised in Quasi.**
Std core services, doubles, and first-party packages begin to be written *in
Quasi* against the stage-0 compiler; contracts and auto-discharge are
exercised on real packages; the axiom register goes live.
*Done when:* std core (→ 07 §1) is implemented in Quasi with tier-3 contracts
on every public function; a fresh agent (skill file only) ships a tested
CLI+HTTP service; builds of the Quasi toolchain are deterministic and
reproducible.

**Stage 2 — self-hosting subset (`qtc-quasi`).**
A Quasi-written compiler subset — parser plus HIR lowering for a defined
subset — compiles Quasi source and emits the *same* MIR the stage-0 compiler
emits. Equivalence is golden-tested: same source in, same MIR/verdicts out of
`qtc0` and `qtc-quasi`. Deliverable includes **reproducible-build infra:
pinned toolchain manifest, hermetic CI**.
*Done when:* the Quasi-written front end compiles itself from Quasi source
and still meets the incremental budgets (< 100 ms per changed function); no
Rust-only construct is required inside the self-hosting subset; the
**go/no-go gate** above is passed or scope is frozen at the subset.

**Stage 3 — full self-hosting + byte-identical rebuild (→ 08 phase 4).**
Compiler, stdlib, and first-party packages are all Quasi (`qtc-quasi` covers
the whole compiler). The stage-0 Rust compiler is retired to **bootstrap
seed** status: it must still compile the Quasi compiler unchanged (rebuild
check — run `qtc0` and verify it matches the released `qtc-quasi` build).
*Done when:* two clean O3 builds of the whole system match byte for byte
(Rattle's strongest self-hosting signal, → 04 tier 5); the threat model is
updated — the Rust stage-0 is listed as trusted-tested, not proved.

Migration tooling (`quasi rewrite`, `api-diff.txt`, `UPGRADE.md`) ships from
stage 1 so version jumps stay mechanical throughout (→ 06 §5).

## 4. Toolchain in Rust

- **Build system:** one cargo workspace, one binary `quasi`. Crates:
  `quasi-parse`, `quasi-hir`, `quasi-mir`, `quasi-store`, `quasi-prove`,
  `quasi-codegen` (LLVM via `inkwell`), `quasi-cli`, `quasi-lsp` — the eight
  members of the root `Cargo.toml` workspace (resolver 2, edition 2021,
  version 0.1.0, GPL-3.0-or-later), all present under `crates/` as of Phase 0.
  The store schema and proof IR are plain serde/JSON data — host-independent
  by construction (§6 guardrail).
- **Toolchain pin (Phase 0, landed):** `rust-toolchain.toml` at the repo root
  pins the stage-0 build toolchain (channel `1.99.1`, components `rustfmt` +
  `clippy`) so local builds, CI, and agent sandboxes agree on the compiler
  version; rustup honors the file automatically. Bump deliberately: change
  `channel`, re-run the baseline checks, and record the decision in
  `docs/18-consolidation-ledger.md`. The same discipline the doc demands of
  Quasi packages (`--frozen`, → 07 §3) applies to the host itself.
- **Baseline checks (Phase 0):** the root workspace gates on
  `cargo build && cargo test` (auto-run whenever `Cargo.toml` is present),
  with `make build` / `make test` / `make fmt-check` as the canonical
  shortcuts. `cargo test` needs a C linker (`gcc`) in the environment — a
  known sandbox pitfall, not a repo defect.
- **Porting order (P2-8).** Which crates port to Quasi first (Stage 2 → 3),
  data-first then behavior; `qtc0` stays the golden oracle until Stage 3
  retires it. Each crate is "ported" only when its done-when passes:
  1. `quasi-store` — schemas are already JSON data. *Done when:* a
     Quasi-written store round-trips every verdict kind and golden-matches
     `qtc0`'s store output (schema-versioned, → 06 §2).
  2. `quasi-parse` — *Done when:* parser golden-tests the three reference
     apps' token/AST shape against `qtc0`.
  3. `quasi-hir` + `quasi-mir` — *Done when:* both compilers emit the *same*
     MIR (incl. ownership facts and obligation inputs) for the reference
     apps — the Stage-2 equivalence criterion.
  4. `quasi-prove` — *Done when:* Z3 auto-discharge parity on the 30-contract
     Layer S corpus (→ 04 §3a) and proof-object re-check (`quasi prove
     --check`) passes on Quasi-written proof objects.
  5. `quasi-codegen` — *Done when:* LLVM codegen for the benchmark apps is
     functionally equivalent (run/bench differential vs `qtc0` output) and
     build determinism holds.
  6. `quasi-cli` + `quasi-lsp` — *Done when:* full verb-registry parity
     (`--json` on every verb, → 06 §6) and LSP protocol parity across the
     editor matrix.
- **Package manager:** crates-like in ergonomics, Quasi-shaped in substance:
  `package.quasi` manifest, lockfile, workspaces, the full pkg verb set from
  the registry (→ 06 §6: `pkg add|remove|update|lock|fetch|why|info|search|
  publish|refresh|yank`), offline catalog, toolchain pinning, `--frozen`
  (→ 07 §3). The Rust host *implements* the verbs; the semantics are defined
  in → 07, not in cargo.
- **Test harness:** cargo-test ergonomics with store-backed execution:
  reachability-based selective test execution, seeds/shrinking/`--replay`
  provided by a harness library the generated test code links against (the
  `proptest` pattern, generalized to property tests and model checks, → 04
  tier 4). Every verdict lands in the store as a queryable fact.
- **LSP:** a `tower-lsp`-based stage-0 server speaking the same JSON protocol
  the Quasi-written LSP will speak later; editor matrix from day one (VS Code,
  Zed, Neovim, Sublime — → 06 §6).
- **CLI verb mapping** (→ 06 §6; `--json` and `--format` on every verb from
  stage 0):

| `quasi` verb | Stage-0 Rust responsibility | Self-hosting note |
|---|---|---|
| `check` | `quasi-mir` type/effect/ownership checkers | verdict schema is data, portable |
| `test` / `verify` | `quasi-store` + harness library | harness becomes a std module at stage 1 |
| `prove` | `quasi-prove` (Z3 auto-discharge, open-goal printer) | proof-object IR portable (→ 06 §3) |
| `build` / `run` | `quasi-codegen` (LLVM, wasm) | backends re-implementable in Quasi |
| `lint` / `bench` | `quasi-cli` passes over the store | same schemas, any host |
| `pkg` | `quasi-cli` pkg subcommands | manifest format is JSON-documented |
| `lsp` | `quasi-lsp` | protocol is editor-standard |

Install: verified archive (SHA-256, home dir, no root) + installer script,
shipped by the Rust host from stage 0 (→ 06 §6).

## 5. FFI / interop

Two directions, one trust rule:

- **Quasi → Rust (calling Rust crates from Quasi).** Foreign functions are
  declared with a contract shell (`requires`/`ensures`). Whatever the checker
  cannot discharge becomes an **axiom** listed in the package's axiom register
  — `quasi axioms` is the audit surface (→ 04 tier 5, → 06 §1 trust chain
  "FFI / C calls | axiom"). Bindings are *generated*, not hand-written: a
  `@ffi`-style attribute or `pkg` FFI generator produces the binding from the
  crate's signature file — the "check before hand-rolling" discipline of
  → 07.
- **Rust → Quasi (exporting Quasi to Rust).** `@export` to a C ABI, with
  small WASM modules as the sandboxed export path. No plugin ABI before 1.0
  (→ 00 non-goals): stability comes from the store + `quasi rewrite`
  migration tooling, not from freezing an early ABI.
- **Contracts become axioms, mechanically.** Every foreign signature gets an
  obligation; anything unproved is registered as an axiom, and weakening a
  boundary contract is a flagged review event (→ 03 §5). A fully proved
  package that uses FFI still states its guarantees honestly — "modulo
  registered assumptions" — which is exactly what the threat model is for
  (→ 00 principle 10).
- **Host-boundary rule.** Dependencies the *compiler itself* uses (Z3, LLVM,
  TOML) are implementation details and never appear in user-facing axiom
  registers; dependencies a *Quasi program* uses through FFI must appear. Keep
  the two lists separate from day one so self-hosting never silently inherits
  Rust trust assumptions.

## 6. Risks & guardrails

### Language vs implementation split (P2-6)

Rust-ism guardrails below are process assertions; the largest leak vector is
language semantics *implicitly* defined by Rust implementation choices (crate
layout, HIR/MIR content, cargo-like verbs). The mechanism that makes the
split explicit is a **decision ledger**, maintained from Stage 0, classifying
every compiler decision as normative (spec-gated) or host-only:

| Decision class | Normative (spec-gated) | Host-only (`qtc0` may differ) |
|---|---|---|
| Keyword/grammar surface (`intend`, `verify`, `model`, attributes, `@budget` keys) | yes — frozen in spec v0, eval-gated (→ 03/10) | — |
| Service naming (`std.sys.*` / `std.<domain>.*`) | yes — registry → 06 §6 | — |
| Verdict kinds + store schema semantics | yes — JSON-documented, versioned (→ 06 §2) | storage layout, indexing, file format |
| Proof-object IR node set | yes — portable data format (→ 06 §3) | solver choice (Z3 vs other) |
| MIR node set / formal semantics | yes — trust hinge, published doc | Rust-internal HIR/MIR representation |
| CLI verbs/flags | yes — → 06 §6 registry | cargo-style workspace layout |
| Panic/cleanup model, ownership algebra | yes — → 03/10/12 | Rust `Result`/enum encodings |

**Stage-gate check:** at every stage transition, every host decision in the
ledger maps to a spec entry (normative) or is explicitly marked host-only;
an unmapped decision blocks the gate. The plan itself must pass the same
check — e.g. attribute spelling (`#[total]`-style vs `@`-forms) is a
normative decision owned by → 03/10; the host must not silently pick one.

### Guardrails

- **Rust-isms leaking in ("Rust but shorter").** Lifetimes sneaking back,
  `impl`/`dyn`/macro vocabulary, convention-over-explicit defaults.
  *Guardrail:* every syntax decision passes the agent-eval harness (→ 05,
  → 03 §8) with reject/warn-normalize/accept decisions recorded; the → 13
  checklist (canonical forms, low choice-entropy, meaning per token) is
  reviewed at each stage gate.
- **Accretion: the Quasi-written compiler quietly staying a subset.** The
  Rust host can gain every Phase 3/4 feature (LSP, codegen, pkg) while
  `qtc-quasi` stagnates. *Guardrail:* the stage rules in §3 — from Stage 2
  onward new compiler features land **Quasi-first** (Rust parity only as
  fallback), and Stage 2 ends with a go/no-go gate; the porting order in §4
  gives each crate a done-when so "ported" is testable, not aspirational.
- **Human-first defaults creeping back.** Rust's defaults optimize the human
  reader: implicit convenience, narrative style, elegance-for-its-own-sake.
  Quasi inverts these (→ 13 §6, → 14): explicit at decision points, inferred
  for mechanics. *Guardrail:* the form-consistency metric is measured on
  agent-generated code, not human-written code.
- **Host coupling blocking self-hosting.** If the store or proof engine exists
  only as Rust types, the Quasi-written compiler cannot re-implement them.
  *Guardrail:* the store schema and proof-object IR are published,
  language-neutral, versioned data formats (JSON-serializable); the Rust host
  is one implementation of those schemas, never the definition (→ 06 §2–3).
- **Performance regressions as the language grows.** The stage-0 host is
  fast; a Quasi-written compiler may not be. *Guardrail:* benchmark apps ship
  in-repo (→ 06 §7); `bench --compare` runs at every stage transition; the
  < 100 ms and < 1 s budgets are release gates, not aspirations.
- **Ecosystem capture.** Cargo conventions (semver-only versioning, naming
  customs) can ossify into Quasi semantics by accident. *Guardrail:* package
  semantics are defined in → 07; `rewrite`/`api-diff`/`UPGRADE.md` keep
  version jumps mechanical regardless of host.
- **Identity drift.** The largest risk is Quasi becoming "Rust with fewer
  brackets." *Guardrail:* the three jobs — generate, reason, act (→ 13 §1) —
  are the acceptance test for every borrowed concept; anything that serves
  none of them gets cut.

## 7. How this affects the roadmap (→ 08-roadmap.md)

| Roadmap phase | Rust bootstrap work | Stage |
|---|---|---|
| Phase 0 — spec & syntax freeze | Cargo workspace skeleton + store-schema draft in parallel with spec work; the syntax eval harness runs against the stage-0 compiler as soon as it parses | Stage 0 (start) |
| Phase 1 — MVP compiler | Stage-0 Rust compiler delivers tiers 1–3 (the v1 cut line), CLI, LSP, LLVM + WASM backends; the "done when" numbers are measured on the Rust host | Stage 0 → 1 |
| Phase 2 — verification depth | Obligation generation, Z3 auto-discharge, and incremental reproof land as Rust crates (`quasi-prove`, `quasi-store`) | Stage 1 |
| Phase 3 — ecosystem | Stdlib and first-party packages move to Quasi source on the Rust toolchain; package system completes | Stage 1 → 2 |
| Phase 4 — frontier | Self-hosting complete; byte-identical rebuild; stage-0 retired to bootstrap seed | Stage 2 → 3 |

Continuous tracks apply unchanged: agent evals gate every syntax/diagnostic
change even in the Rust host; benchmarks ship per phase; the threat model is
updated every phase — including the new "Rust host" row (trusted-tested).
Stage exit criteria deliberately mirror the roadmap's "Done when" lines, so a
stage is not done until the phase it serves is done.

## See also

- → 00-overview.md — vision, design principles, knowledge-base map
- → 03-language-design.md — the fused language the Rust concepts feed into
- → 04-verification-system.md — tiers, obligations, axiom register
- → 05-agent-workflow.md — the eval harness gating syntax decisions
- → 06-compiler-architecture.md — pipeline, store, self-hosting aspiration
- → 07-stdlib-ecosystem.md — the package system the toolchain implements
- → 08-roadmap.md — phases this bootstrap touches
- → 09-open-questions.md — log bootstrap decisions here
- → 13-ai-native-design.md — the stance every borrowed concept must pass
- → 14-human-vs-ai-coding.md — why human-first defaults are inverted
