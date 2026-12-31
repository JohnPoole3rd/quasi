# examples — reference Quasi packages

Three reference apps written *in the spec* (phase 0, docs/08-roadmap.md).
Each is a self-contained package — `package.quasi` manifest, `src/main.quasi`
entry, `src/lib.quasi` surface — that reads end-to-end and runs with the
`quasi` toolchain. Example code is license-neutral; the toolchain and repo
scaffolding are GPL-3.0-or-later.

| App | What it demonstrates | Details |
|---|---|---|
| [`cli-service/`](cli-service/) | A CLI with **effects**: `needs`/`fails` signatures, `service` + `layer`, refinement types, `provide` test doubles | [README](cli-service/README.md) |
| [`paginate/`](paginate/) | A **paginated API with contracts**: ghost invariants, `@derive(http.Api)` router + client, tier-2/3 verification | [README](paginate/README.md) |
| [`raced-replicas/`](raced-replicas/) | A **raced-replicas concurrency test**: `task` clauses, `race`/`parallel` scopes, deterministic simulation | [README](raced-replicas/README.md) |

## Run & check

Every app checks and tests the same way — from the app's directory:

```sh
quasi check   # types, effects, ownership, obligations (< 1 s)
quasi test    # property + example tests, deterministic doubles
```

App-specific entry points on top of the two above:

| App | Extra commands |
|---|---|
| `cli-service` | — (the two above cover it; `MemFs` / `Notes.Memory` doubles keep tests service-free) |
| `paginate` | `quasi check --grades` (tier mix per package) · `quasi check --next` (cheapest rung that closes a named gap) |
| `raced-replicas` | `quasi check --tasks` (concurrency coverage) · `quasi verify --interleavings 256 --shrink-interleavings --seed 8817263341` (seeded interleaving exploration; `--replay TOKEN` reproduces a failure) |

## Shared conventions

- **Repo gate**: `sh examples/check-examples.sh` verifies this tree on three
  axes — every Layer S proposition (`requires`/`ensures`/`ghost`/refinement)
  parses per the frozen grammar (docs/04 §3a-i), app names match the
  canonical `examples/<name>/` tokens docs/08-roadmap.md spells, and the
  READMEs agree with the sources (layout trees, quoted fragments, quickstart
  commands). Machine-readable report:
  `target/quasi/examples-check/report.txt` (gitignored via `/target`).
- **Layout**: each app is `package.quasi` + `README.md` + `src/` with a
  `main.quasi` (wiring only), a `lib.quasi` (package surface), and module
  files for the pure core, the service/layer, and the tests.
- **Verification ladder** (docs/04-verification-system.md): every rung is
  optional and additive — `#[total]` totality, `requires`/`ensures`
  contracts, ghost invariants, seeded property tests with shrink + replay.
- **Determinism**: tests never touch the network or a real clock — services
  are swapped with `provide` doubles, and concurrency uses
  `Tasks.Deterministic` + `SimClock` (docs/42-concurrency-task-model.md).
- **Runtime data**: when an app runs, its data lands in `local/` —
  gitignored, never committed.
- **Spec conformance**: audited against the frozen spec-v0 vocabulary
  (docs/03, docs/04, docs/10, docs/42, docs/49) and the §15 package layout —
  every module that references items across a module boundary imports the
  package surface (`use <top>`, docs/10 §1); signature clauses follow the
  fixed zone order (docs/10 §2); `fails` sets propagate along the call chain
  (docs/10 §8).
