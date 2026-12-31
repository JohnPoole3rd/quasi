# Quasi

> An AI-agent-optimized programming language.
> Tagline: *correctness as a compile-time fact*.

Quasi fuses **Blood** (speed — incremental re-verification under one second)
and **Rattle** (proofs — a five-tier verification ladder) into one language
designed for AI agents to *generate, reason about, and act on* — not primarily
for human readability. One canonical form per concept; full pseudocode for the
entire language.

Quasi is strictly a **compiler / language**: syntax, types, effects, contracts,
verification, stdlib, pipeline, and build verbs are the compiler's job.
Orchestration, decisions, approvals, and autonomy belong to the **coding
harness** that wraps it.

## Layout

| Path | What it is |
|---|---|
| `docs/` | the planning knowledge base — interconnected notes. Start at `00-overview.md`; the SSOT for consolidated decisions is `18-consolidation-ledger.md`. |
| `crates/` | the stage-0 compiler, implemented in **Rust** (8 crates — see `docs/15-rust-bootstrap.md`). |
| `examples/` | three reference Quasi packages written in the spec — `paginate/` (paginated API with contracts; the skeleton `quasi new` writes), `cli-service/` (CLI with effects), `raced-replicas/` (concurrency test); index in `examples/README.md`. |
| `corpus/` | Layer-S contract benchmark corpus — `corpus/layer-s/NNN-*.quasi` (30 contracts incl. quantifier/induction cases) plus `MANIFEST.md` and `check.sh`. |
| `harness/` | agent syntax-eval harness — canonical task list (`tasks.tsv`), protocol (`protocol.md`), mechanical runner (`run.sh`), decisions recorded under `results/`. |
| `spikes/` | throwaway verification experiments — `spikes/reproof/` is the Z3 incremental-reproof spike (gates: ≥ 60% auto-discharge, < 1 s re-prove; see its `RESULTS.md`). |
| `fixtures/` | synthetic dogfood monorepo (~100k lines) — `fixtures/generate.sh` regenerates `fixtures/monorepo/` idempotently. |
| `guides/` | 16 onboarding guide cards (language, ownership, effects, …, signature files); agent entry points are `SKILL.md` and `AGENTS.md`. |
| `bench/` | check+test wall-clock benchmark harness over the dogfood fixture — `bench/run.sh`, results under `bench/results/`. |
| `scripts/` | repo check suite — format, links, corpus, docs-as-data, and editor gates, plus the `new-package.sh` scaffolder. |
| `editors/` | editor-support assets — canonical TextMate grammar plus VS Code / Vim / Emacs stubs and install pointers (see `editors/README.md`; repo-wide baseline in `.editorconfig`). |
| `package.quasi` | the project's own manifest, in Quasi's package format. |
| `Cargo.toml` | the cargo workspace for the stage-0 Rust host. |
| `Makefile` | thin wrappers over the repo's entry points — `make` for help, `make all` for the full gate suite. |

## Stage-0 bootstrap

The initial compiler and toolchain are written in **Rust** — a cargo workspace
of eight crates: `quasi-parse`, `quasi-hir`, `quasi-mir`, `quasi-store`,
`quasi-prove`, `quasi-codegen`, `quasi-cli`, `quasi-lsp` — producing one binary,
`quasi`. There is a staged path to self-hosting a Quasi-written compiler; the
store and proof engine stay language-neutral so self-hosting is never blocked
by the host.

## Build

```sh
cargo build                # build the workspace (stubs at stage 0)
cargo run -p quasi-cli     # run the `quasi` binary
cargo test                 # run tests (needs a C linker, e.g. gcc)
```

The `Makefile` wraps the same entry points (`make` lists them all). The
phase-0 gates and tools run straight from the repo root:

```sh
make all                   # check + test + docs + fmt + links + corpus + editors + examples + harness + bench
sh fixtures/generate.sh    # regenerate fixtures/monorepo (idempotent)
sh harness/run.sh          # syntax-eval harness (decisions under harness/results/)
sh bench/run.sh            # check+test wall-clock benchmark over the fixture
sh spikes/reproof/run.sh   # incremental-reproof spike gate (Z3)
```

## License

Licensed under the GNU General Public License, version 3 or later
(Spdx: `GPL-3.0-or-later`) — see [`LICENSE`](LICENSE). Code *written in* Quasi
is unrestricted; its license belongs to the project using Quasi.
