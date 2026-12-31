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
| `docs/` | the planning knowledge base — 43 interconnected notes. Start at `00-overview.md`; the SSOT for consolidated decisions is `18-consolidation-ledger.md`. |
| `crates/` | the stage-0 compiler, implemented in **Rust** (8 crates — see `docs/15-rust-bootstrap.md`). |
| `examples/paginate/` | a sample Quasi package — the skeleton `quasi new` writes (see `docs/10-pseudocode.md` §1). |
| `editors/` | editor-support assets — canonical TextMate grammar plus VS Code / Vim / Emacs stubs and install pointers (see `editors/README.md`; repo-wide baseline in `.editorconfig`). |
| `package.quasi` | the project's own manifest, in Quasi's package format. |
| `Cargo.toml` | the cargo workspace for the stage-0 Rust host. |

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
cargo test                 # run tests
```

## License

Licensed under the GNU General Public License, version 3 or later
(Spdx: `GPL-3.0-or-later`) — see [`LICENSE`](LICENSE). Code *written in* Quasi
is unrestricted; its license belongs to the project using Quasi.
