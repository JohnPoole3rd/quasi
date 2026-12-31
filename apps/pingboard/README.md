# pingboard — phase-0 dogfood app

A small **uptime monitor**: record one probe per tracked target
(`api`, `web`, `worker`), classify each probe against a latency ladder,
and summarize each target's window into a board row
(`up · degraded · down — N‰ up (M checks)`).

This is the **non-reference** phase-0 app (docs/08-roadmap.md,
"Continuous tracks": one agent-built app per phase exercising the new
rung). It is distinct from the three reference examples in `examples/`:
those are the spec's reference surface; pingboard is the dogfood surface
the harness and the release loop run against.

## Layout

```
package.quasi            manifest (docs/10 §15)
src/main.quasi           wiring only — record + print
src/lib.quasi            package surface (pub use board)
src/board/mod.quasi      types + pure decision core (no services)
src/board/check.quasi    service + layers + tests
```

## Rungs exercised (spec-v0, docs/03 + docs/04)

| Rung | Where | What |
|---|---|---|
| types | `board/mod.quasi` | refinement type `Target`, `@derive` structs, exhaustive `Status` enum, ghost invariants (`bounded`, `in_range`, `sized`) that vanish at runtime |
| effects | `board/check.quasi` | `needs`/`fails` signatures, `@derive(http.Api)` service, `BoardApi.Live` layer, `provide` doubles (`MemFs`, `Tasks.Deterministic`, `SimClock`) |
| ownership | `board/check.quasi` | `defer`/`errdefer` on the store handle — released on every exit path incl. error returns (docs/03 §5) |
| contracts | `board/mod.quasi` | `requires`/`ensures` + `intend` on every core fn; Layer S fragments F1 (branch/dispatch), F2 (arithmetic guard), F3 (bounded forall), F5 (datatype induction via `Tally`) — docs/04 §3a |
| dialects | all modules | `#![dialect(proved)]`; the quick → contracted → proved escalation is the harness's dialect-escalation hypothesis |

## Harness mapping (harness/protocol.md, tasks.tsv T1–T8)

The app is the standing substrate for the syntax-eval harness; each
canonical task operates on it:

| Task | Where it bites in pingboard |
|---|---|
| T1 scaffold a CLI | `main.quasi` wiring — named bindings, guide/map usage |
| T2 add a service + test | `BoardApi` + the `record then board` Loopback test (provide/doubles, taint boundary) |
| T3 paginate a list | `Window`/`summarize` — `intend` blocks, contracts, anchors |
| T4 race two requests | `record_probe` `task` clause + the `parallel` scope test (Tasks.Deterministic, budgets) |
| T5 prove a contract | `classify`/`worst`/`tally_*` Layer S obligations (F1/F2/F3/F5) |
| T6 fix a failing property test | the seeded `window_gen` tests — shrinking, replay tokens |
| T7 migrate a package version | `package.quasi` manifest pin (`quasi = "1.2"`, deps) |
| T8 read-under-specification | this README + contract-quality review of `summarize`'s ensures |

Decisions from harness iterations use the protocol vocabulary —
**reject / warn-normalize / accept** — and land in
`harness/results/INDEX.md`, never ad-hoc.

## Run & check

From this directory:

```sh
quasi check              # types, effects, ownership, obligations (< 1 s)
quasi test               # property + example tests, deterministic doubles
quasi check --grades     # tier mix per package
quasi check --next       # cheapest rung that closes a named gap
quasi verify --interleavings 256 --shrink-interleavings --seed 8817263341
                         # seeded interleaving exploration of the T4 test
```

Runtime data lands in `local/board/` — gitignored (root `.gitignore` +
`apps/.gitignore`), never committed. Example/app code is license-neutral
(CC0-1.0); the toolchain and repo scaffolding are GPL-3.0-or-later.
