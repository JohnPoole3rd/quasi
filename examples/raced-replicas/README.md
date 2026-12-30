# raced-replicas — reference example: a raced-replicas concurrency test

One read capability, two replicas, first completion wins. The point is the
**concurrency layer**: every concurrent unit carries a `task` clause
(policy + join), spawns live inside structured scopes, cancellation is
scoped, and the whole race is testable deterministically — no sockets, no
real clock (docs/42-concurrency-task-model.md, docs/10-pseudocode.md §9).

## What it demonstrates

| Feature | Where |
|---|---|
| Pure race-decision rule + refinement (`Revision : u64 where value > 0`) | `src/replica/model.quasi` |
| Tier-2 totality (`#[total]`) + tier-3 contracts (`race_winner`, `latency_of`) | `src/replica/model.quasi` |
| `task { policy: cancel-safe, join: value }` clause on `fn` | `src/replica/fetch.quasi` |
| `race { … }` scope — first completion wins, loser cancelled | `layer ReadApi.Race` in `src/replica/fetch.quasi` |
| `defer` / `errdefer` cleanup on cancellation (no leak) | `fetch_from` in `src/replica/fetch.quasi` |
| `parallel { … }` — all children joined at scope exit, declaration order | `src/replica/fetch.quasi` test |
| Deterministic simulation: `provide` + `Tasks.Deterministic` + `SimClock` | tests in `src/replica/fetch.quasi` |
| Property test with seed + shrink + replay (tier 4) | `src/replica/model.quasi`, `fetch.quasi` |
| `intend` goal blocks | `race_winner` in `src/replica/model.quasi` |

## Layout

```
raced-replicas/
├── package.quasi
├── README.md
└── src/
    ├── main.quasi          // wiring only: serve reads through the race layer
    ├── lib.quasi           // package surface: pub use replica
    └── replica/
        ├── mod.quasi       // module surface
        ├── model.quasi     // pure core: shapes, refinement, decision rule, tests
        └── fetch.quasi     // service ReadApi + layers + concurrency tests
```

## Run

```sh
quasi check            # types, effects, ownership, obligations (< 1 s)
quasi test             # deterministic race tests, seeded property tests
quasi check --tasks    # concurrency coverage: task clauses, joins, cancellations
quasi verify --interleavings 256 --shrink-interleavings --seed 8817263341
                       # explore seeded interleavings; shrink failures + replay
```

With `Tasks.Deterministic` + `SimClock`, scheduling is reproducible: same
seed ⇒ same interleaving ⇒ same result; `--replay TOKEN` reproduces any
failure exactly. Runtime data (when the app runs) lands in `local/` —
gitignored.
