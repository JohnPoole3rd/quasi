# Quasi — Phase 0 Quick Reference (one page)

> *Correctness as a compile-time fact.* Quasi is strictly a **compiler / language**
> project: syntax, types, effects, contracts, and verification are the compiler's
> job; orchestration, decisions, and approvals belong to the wrapping harness.
> Stage-0 host: Rust cargo workspace (`crates/` → `quasi` binary via `quasi-cli`).
> Tooling policy: Rust + shell only. License: GPL-3.0-or-later (examples license-neutral).

## Verification ladder (tiers)

| Tier | Rung | Add | Guarantees |
|---|---|---|---|
| 1 | types + effects | `needs`/`fails` | shape + service surface |
| 2 | totality | `#[total]` / `#[never_panics]` / `#[unconfined]` | terminates / no panic |
| 3 | contracts | `requires` / `ensures` (Layer S) | every-input correctness, auto-discharged |
| 4 | + tests | `test "…" (seed, …)` property tests, model checking | empirical + finite-model |
| 5 | + proofs | ghost invariants, laws, AnTT-style | everything, proved; axioms registered |

## Syntax at a glance

```quasi
// contracts: propositions in the spec language — never executed, zero runtime cost
pub fn page_count(rows: u64) -> u64
    requires { rows >= 0 }
    ensures  { result * 25 >= rows }
{
    (rows + 24) / 25
}

// effects: services are capabilities, swappable in tests via provide { … }
pub fn load_page(i: u64) -> Vec<Row>
    needs   { std.sys.Fs }
    fails   { std.sys.IoError, Malformed }
{
    let text = std.sys.Fs.read_text("page-$i.txt")?   // ? propagates, ?? v defaults
    std.json.decode<Vec<Row>>(text)?                   // f() catch { E { .. } => v }; fail .BadInput
}

// refinement types: canonical form `type Name : Base where pred`
type Month : u8 where 1..=12          // @newtype(NonEmpty) is sugar for this shape

// traits with laws: impl may require proving the laws
pub trait Ord {
    type Item
    fn cmp(self, other: Self) -> Ordering
    needs { std.sys.Clock }                          // optional
    laws  { reflexive, antisymmetric, transitive }
}
```

- **Types:** `bool`, `u8..u128`, `i8..i128`, `f32`, `f64`, `str` (UTF-8), `char`,
  `void`. NaN ops opt-in (`@nan`); wrapping arithmetic opt-in (`#[wrap]`).
- **Ownership:** linear by default — exactly one owner, no silent leak, no
  lifetimes, no hidden RC. Call-site modes: `f(x)` shared / `f(mut x)` exclusive /
  `f(move x)` transfer; receivers `self` / `mut self` / `move self`. Sharing kit:
  `Shared<T>`, `Channel<T>`/`Sink<T>`, `fork { … }` + `x.share()`.
- **Cleanup:** `defer` / `errdefer` run in reverse registration order on *every*
  exit path (return, `?`/fail propagation, cancellation). Panics abort after
  in-scope handlers run — no unwinding.
- **Concurrency:** structured scopes only — `race { … }`, `parallel { … }`,
  `timeout`, `std.tasks.spawn` inside a scope; no detached tasks. Numeric lock
  levels: `Mutex<T, level>`; scoped guards released on every exit path.
- **Ghosts (tier 5):** `ghost in_range: { 1 <= n && n <= 12 }` — vanishes at
  runtime; survives mutation via re-establishment obligations. `unsafe { … }`
  carries an enumerated obligation set (aliasing, invariant maintenance).
- **Dialects:** per-file `#![dialect(...)]` — `quick` (trap on violation),
  `contracted` (proof obligations), `proved`; they mix and call each other.
- **Operator obligations by default:** no overflow, nonzero divisors, in-range
  indices, fitting casts. Unproven obligations fail `quasi check` at the ship gate.

## Contracts / Layer S

- **Layer S (spec core, frozen):** first-order + equality + user-defined
  predicates, quantifiers (`forall` / `exists`), induction over declared
  datatypes; decidable-ish fragments map straight to SMT (Z3) for auto-discharge.
- **Layer D (optional, tier 5):** path quantification, length-indexed vectors
  (`Vec<T, n>`), type-level predicates; proofs are values, `record { … }` per
  obligation, `λ known.` binds facts at the obligation site.
- Grammar, predicate library, per-fragment decidability, and SMT mapping:
  → 04 §3a. Contract edits that weaken `requires`/`ensures` or add an axiom
  (`pub axiom Name : <proposition>`) are review events — flagged by
  `quasi check --contract-delta`.

## Check commands

```sh
make check       # cargo check --workspace --all-targets
make test        # cargo test --workspace  (needs the gcc linker — see playbook)
make docs        # docs-as-data gate (scripts/check-docs-as-data.sh)
make harness     # syntax-eval harness (harness/run.sh)
make bench       # check+test wall-clock benchmark (bench/run.sh)
make fixtures    # regenerate fixtures/monorepo (idempotent)
make spike       # incremental-reproof spike (spikes/reproof/run.sh)
make all         # check + test + docs + harness + bench
cargo run -p quasi-cli   # run the `quasi` binary
```

Pass-through variables: `BENCH_ARGS`, `HARNESS_ARGS`, `DOCS_ARGS`, `SPIKE_ARGS`
(e.g. `make harness HARNESS_ARGS=--check`). Harness verdicts are recorded as
**reject / warn-normalize / accept** — protocol in `harness/protocol.md`,
canonical 8-task list in `harness/tasks.tsv` (scaffold CLI · service+test ·
paginate · race two requests · prove contract · fix property test · migrate
package · read-under-spec).

## Key links

| Path | What it is |
|---|---|
| `docs/00-overview.md` | knowledge-base entry point (52 notes, 00–51) |
| `docs/03-language-design.md` | spec v0: types, effects, ownership, contracts, dialects |
| `docs/04-verification-system.md` | tiers + frozen Layer S grammar (§3a) + SMT mapping |
| `docs/08-roadmap.md` | phase gates ("Done when" per phase) |
| `docs/18-consolidation-ledger.md` | SSOT for consolidated decisions (obligation registry §5) |
| `docs/12-glossary.md` / `docs/44-glossary.md` | vocabulary (12 = full KB glossary; 44 = phase-0 frozen subset — scopes reconciled) |
| `corpus/layer-s/` + `MANIFEST.md` | 30-contract Layer-S benchmark corpus; per-fragment decidability + discharge verdicts |
| `harness/` | syntax-eval protocol + `run.sh` + `results/` (≥ 3 iterations, decisions recorded) |
| `spikes/reproof/` | incremental-reproof spike: ~20 contracts, Z3; gates ≥ 60% discharge AND < 1 s re-prove |
| `fixtures/` | ~100k-line dogfood monorepo + idempotent `generate.sh` |
| `examples/` | three reference apps: `cli-service` (CLI w/ effects), `paginate` (API w/ contract), `raced-replicas` (concurrency) |
| `guides/` ×16 | onboarding guide cards (language → signature files) |
| `SKILL.md` / `AGENTS.md` | agent onboarding entry points |
| `scripts/` | `new-package.sh`, `check-docs-as-data.sh` (docs CI) |

*Phase-0 exit gates:* corpus auto-discharge ≥ 60% (D6 trigger: below forces a
redesign; D7 fallback if missed) and reproof spike < 1 s — spike **passed at
97.0%, 56 ms**. Full audit trail: `PHASE0-REPORT.md`.
