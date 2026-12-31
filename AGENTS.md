# AGENTS.md — repository policy for agents

> Repo policy: an agent landing here is sent to the matching skill before it
> writes code. **Read `SKILL.md` first** — it is the API manual; this file is
> the working policy for the repo itself.

## 1. Division of labor

- **The agent is the primary author; the human is the reviewer of specs.**
  Humans read contracts and specifications; the checker reads proofs.
- **Quasi is strictly a compiler / language.** Syntax, types, effects,
  ownership, contracts, verification, stdlib, pipeline, and build verbs are
  the compiler's job. Orchestration, decisions, approvals, scheduling, and
  autonomy belong to the coding harness that wraps Quasi — do not build
  orchestration into the language.
- Rule of thumb: *"what should the agent/system do or decide?"* → harness.
  *"is this code correct, well-typed, and provable?"* → Quasi. When an idea
  straddles both, keep the language construct and push the orchestration to
  the harness.

## 2. Syntax governance — evals, not opinions

Changes to **syntax, formatting, and diagnostics** must be tested on agent
evals before merge. The compiler may reject an unwanted form, or warn and
normalize it; the project chooses between them by weighing the trouble the
form causes in the evals against the cost to the compiler.

- Harness: `harness/protocol.md` (task schema, scoring rules, thresholds,
  corpus coverage matrix) + `harness/run.sh` (exit 0 = all iterations
  recorded); results in `harness/results/`.
- Decisions are **recorded**, not absorbed: reject / warn-normalize / accept,
  with the eval evidence attached (≥ 3 syntax iterations per freeze cycle).
- Canonical task list (synced with `docs/09` D9 and `docs/05` §5): scaffold
  CLI · add service+test · paginate a list · race two requests · prove a
  contract · fix a failing property test · migrate a package version ·
  read-under-specification.
- Same routing policy applies to `AGENTS.md`/`CLAUDE.md`-style policy files:
  they send an agent to the matching skill before it writes code.

## 3. Docs-as-data

Signature files, guide cards, and embedded signature blocks are **generated
artifacts**, versioned with the compiler, derived from the same source of
truth as the language itself:

- Generated blocks are delimited (`BEGIN GENERATED` / `END GENERATED`) and
  CI-checked — never hand-edit between the markers; edit the source of truth.
- Guide cards (`guides/NN-<topic>.md`) are one-screen, served by
  `quasi guide <topic>`, offline. Every diagnostic code is documented in its
  guide card; codes are assigned once and never reused.
- The docs gate (`quasi docs` / `--doc-delta`, QUASI7010; catalog drift
  QUASI7005) fails the build when a note, signature file, or guide card drifts
  from the registry (`docs/23-cli-tooling-registry.md`).
- Signature-file format: `guides/16-signature-files.md`.

## 4. Source of truth and conflicts

- `docs/18-consolidation-ledger.md` is the **SSOT** for consolidated
  decisions (locked stances L1–L7, decision renumbering, band/flag/obligation/
  verdict/ladder registries). Where a note and the ledger disagree, **the
  ledger wins; fix the note**.
- Start at `docs/00-overview.md` for the map; `docs/09-open-questions.md`
  tracks decisions — log outcomes back there.
- The CLI registry in `docs/23-cli-tooling-registry.md` is cross-checked the
  same way: notes can't drift from the registry.

## 5. Repository layout

| Path | What it is |
|---|---|
| `docs/` | the planning knowledge base (notes `00`–`51`); start at `00-overview.md` |
| `crates/` | stage-0 compiler, Rust cargo workspace (8 crates → one `quasi` binary) |
| `SKILL.md`, `AGENTS.md`, `guides/` | onboarding artifacts (this file set) |
| `corpus/layer-s/` | Layer-S benchmark corpus + `MANIFEST.md` (decidability + discharge verdicts) |
| `harness/` | syntax-eval harness: `protocol.md`, `run.sh`, `results/` |
| `spikes/reproof/` | incremental-reproof spike (Z3, gate numbers via `run.sh`) |
| `fixtures/` | dogfood monorepo generator (`generate.sh`, idempotent) + committed output |
| `examples/` | reference example apps written in the spec (`cli-service`, `paginate`, `raced-replicas`) |
| `scripts/` | repo check suite: `check-format.sh`, `check-links.sh`, `check-corpus.sh`, `check-docs-as-data.sh`, `check-editors.sh` (root `Makefile` wraps them) |
| `package.quasi` | the project's own manifest, in Quasi's package format |

## 6. Toolchain and environment

- Stage-0 host: **Rust** — `cargo build` / `cargo test` at the workspace root
  (baseline checks; do not re-add per task). Self-hosting path: `docs/15`.
- Harness/fixture tooling is **plain shell scripts or Rust — no Python
  tooling**.
- Run packages (`rustc`, `cargo`, `gcc`, `z3`, `gnumake`, `nodejs`) are
  provisioned explicitly via Nix run packages — no repo flake; do not assume
  them from the baseline. `gcc` is load-bearing: without a C linker
  `cargo test` fails ("linker `cc` not found") even when `cargo check`
  passes. `gnumake` backs the root `Makefile`; `nodejs` backs the
  editors/vscode npm-test auto-check.
- License: **GPL-3.0-or-later** for project code (spec, toolchain, stdlib,
  first-party packages). Code *written in* Quasi is unrestricted — its license
  belongs to the project using Quasi. Example code is license-neutral.

## 7. Verification gates

- Inner loop: `quasi check` → `quasi test` → `quasi prove` after each edit
  (< 1 s incremental per edit); ship gate: `check + test + prove + lint`,
  with `verify` and `debt --budget` joining per tier.
- `check`/`test`/`build` **never edit files**; only `lint --fix` and `rewrite`
  do.
- `--json` / `--format=tty|compact|json` on every verb; agents script against
  machine-readable verdict shapes (`docs/05` §4), never prose.
- Phase gates ("done when") live in `docs/08-roadmap.md`; the Phase 0
  dogfood fixture is the standing benchmark corpus for the "< 1 s check+test"
  gates.

## 8. Contract hygiene

- Weakening a `requires`/`ensures` or adding an axiom is a **review event**:
  `quasi check --contract-delta` flags it; a decision-log entry with rationale
  is mandatory (QUASI2100 axiom registration, QUASI2110 rationale lint).
- Strengthening is always safe to apply directly.
- Every axiom is a first-class item (`pub axiom Name : <proposition>`),
  enumerated by `quasi axioms` — trust is written down.

## 9. Sandbox and privacy posture

- No usage data, no telemetry, no auto-update checks — the toolchain runs in a
  sealed sandbox.
- Cache lives outside the project (`~/.cache/quasi`), prunable; no root.
- `--frozen` (locked/offline), `--read-only-store`, `--offline` flags for
  hermetic CI and agent runs.
