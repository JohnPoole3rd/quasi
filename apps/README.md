# apps — phase-0 dogfood apps

The **non-reference** dogfood lane (docs/08-roadmap.md, "Continuous tracks":
Blood's bgrep/bfd/bjq pattern). Each phase ends with one app here —
agent-built, not core-team-built — that exercises the phase's new rung and
feeds the release-channel loop (docs/45-deprecation-policy.md §4: the
per-phase dogfood app is the feedback channel).

This is distinct from `examples/` (docs/08 Phase 0, deliverable 7): the
examples are the *reference* apps written in the spec; the apps here are the
*dogfood* apps — the surface the eval harness and the release loop run
against.

## Current app

| App | Phase | What it exercises |
|---|---|---|
| [`pingboard/`](pingboard/) | 0 — spec & syntax freeze | the full spec-v0 ladder: types (refinement + ghost invariants), effects (`needs`/`fails`/`provide`, service + layer + doubles), ownership (`defer`/`errdefer`), contracts (Layer S fragments F1/F3/F5), dialects (`#![dialect(proved)]`) — [README](pingboard/README.md) |

## Lane conventions

- **Layout** (same as `examples/`): each app is `package.quasi` +
  `README.md` + `src/` with a `main.quasi` (wiring only), a `lib.quasi`
  (package surface), and module files for the pure core and the
  service/layers/tests.
- **License**: app code is license-neutral (CC0-1.0); repo scaffolding and
  toolchain stay GPL-3.0-or-later.
- **Verification ladder** (docs/04-verification-system.md): every rung is
  optional and additive — `#[total]` totality, `requires`/`ensures`
  contracts, ghost invariants, seeded property tests with shrink + replay.
- **Determinism**: tests never touch the network or a real clock — services
  are swapped with `provide` doubles, concurrency uses
  `Tasks.Deterministic` + `SimClock` (docs/42-concurrency-task-model.md).
- **Runtime data**: when an app runs, its data lands in `local/` —
  gitignored (root `.gitignore` + `apps/.gitignore`), never committed.

## How the app feeds the harness

The app is the standing substrate for the syntax-eval harness
(`harness/protocol.md`): every canonical task (T1–T8, `harness/tasks.tsv`)
is exercised against it, and each iteration's syntax-form candidates are
scored mechanically (`harness/run.sh`). Decisions use the protocol
vocabulary — **reject / warn-normalize / accept** — and are recorded in
`harness/results/INDEX.md`, never ad-hoc. The per-app mapping (which part
of the app each task exercises) lives in each app's README.

## Run & check

Every app checks and tests the same way — from the app's directory:

```sh
quasi check   # types, effects, ownership, obligations (< 1 s)
quasi test    # property + example tests, deterministic doubles
```

App-specific entry points (tier mix, next-rung hint) follow the
`examples/README.md` conventions: `quasi check --grades`,
`quasi check --next`.
