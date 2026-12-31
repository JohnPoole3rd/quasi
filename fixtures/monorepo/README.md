# Dogfood monorepo (generated)

Synthetic ~100k-line Quasi monorepo — the standing benchmark corpus for the
Phase 0–2 "< 1 s check+test" gates (docs/08 roadmap, P1-8). Do not edit by
hand: regenerate with `fixtures/generate.sh` (idempotent, deterministic).

## Shape

- 6 groups × 12 packages = 72 packages: `core/`, `services/`, `domain/`,
  `verified/`, `apps/`, `edge/`.
- Mixed verification tiers (docs/03-language-design.md):
  - `core`, `services` — tiers 1–2 (types/effects; totality attributes)
  - `domain` — tiers 2–3 (+ contracts)
  - `verified` — tiers 3–5 (contracts, property tests, ghosts + laws)
  - `apps` — tiers 1–3 (binary entry points with effects)
  - `edge` — tiers 2–3 (constrained-target flavor)
- Every package follows the docs/10 §1 skeleton: `package.quasi` manifest +
  `src/lib.quasi` (+ `src/main.quasi` for apps) + a `src/<pkg>/` module tree
  whose `mod.quasi` surface re-exports the implementation modules.

## Measuring

`quasi check --grades` against this tree should report a tier mix covering
the ladder, and a one-line edit must re-check + test in under 1 s (the
Phase 1–2 gate this fixture exists to measure).
