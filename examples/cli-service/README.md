# cli-service — reference example: a CLI with effects

A small command-line notes manager. The point is the **effect boundary**:
every function declares `needs`/`fails`, the pure core touches no services,
and tests swap the whole world with `provide` doubles — no mock framework,
no runtime dependency injection (docs/10-pseudocode.md §4).

## What it demonstrates

| Feature | Where |
|---|---|
| Effects in signatures (`needs` / `fails`) | every effectful fn (pure core omits `needs`, docs/10 §4) |
| `service` + `layer` (real vs. deterministic double) | `src/notes/store.quasi` |
| Refinement type (`Title : str where len > 0`) | `src/notes/model.quasi` |
| Tier-2 totality (`#[total]`) + tier-3 contracts | `src/notes/model.quasi` |
| `intend` goal blocks | `src/notes/cli.quasi` |
| `@derive(cli.Command)` command surface | `src/notes/cli.quasi` |
| `defer` / `errdefer` cleanup protocol | `src/notes/cli.quasi` |
| `provide` doubles in tests (`MemFs`) | `src/notes/cli.quasi` |
| Deterministic double used directly (`Notes.Memory` — zero services, no `provide`) | `src/notes/cli.quasi` |
| Property test with seed + shrink + replay | `src/notes/model.quasi` |

## Layout

```
cli-service/
├── package.quasi
├── README.md
└── src/
    ├── main.quasi        // wiring only: pick the store layer, run the CLI
    ├── lib.quasi         // package surface: pub use notes
    └── notes/
        ├── mod.quasi     // module surface
        ├── model.quasi   // pure core: shapes, refinement, contracts, tests
        ├── store.quasi   // service Notes + layers File / Memory
        └── cli.quasi     // command functions + provide-based tests
```

## Run

```sh
quasi check          # types, effects, ownership, obligations (< 1 s)
quasi test           # property + example tests, deterministic doubles
```

Runtime data (when the app runs) lands in `local/` — gitignored.
