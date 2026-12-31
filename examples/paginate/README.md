# paginate — reference example: a paginated API with contracts

The spec's fully worked example (docs/10-pseudocode.md §16) made concrete:
one small service, climbed from `quick` to `proved`. Every rung of the
five-tier ladder (docs/04-verification-system.md) is optional and additive.

## What it demonstrates

| Feature | Where |
|---|---|
| Ghost invariants (`PageQuery`, `Page`) — tier 5 | `src/page/mod.quasi` |
| Refinement-free shapes + `@derive(std.Json, Eq, Show)` | `src/page/mod.quasi` |
| Tier-2 `#[total]` + tier-3 `requires`/`ensures` | `src/page/mod.quasi` |
| `@derive(http.Api)` — router + client from one service | `src/page/api.quasi` |
| `layer PageApi.Live` — service envelope (`std.sys.Fs`) | `src/page/api.quasi` |
| Property test with seed + shrink + replay (tier 4) | `src/page/api.quasi` |
| Socket-free API test via `provide` + `Call.Loopback` | `src/page/api.quasi` |

## Layout

```
paginate/
├── package.quasi
├── README.md
└── src/
    ├── main.quasi        // server entry: serve PageApi.Live
    ├── lib.quasi         // package surface: pub use page
    └── page/
        ├── mod.quasi     // surface: Row, Page, PageQuery, page_count, paginate
        └── api.quasi     // the service + layers + tests
```

## Run

```sh
quasi check          # types, effects, ownership, obligations (< 1 s)
quasi test           # property + socket-free API tests, deterministic doubles
quasi check --grades # tier mix per package
quasi check --next   # cheapest rung that closes a named gap
```

The live server reads `local/rows.json` from the file system; the tests run
socket-free on the `MemFs` double.
