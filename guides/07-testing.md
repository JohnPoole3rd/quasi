# quasi guide testing

> One screen. Offline: works with no network, no project.
> Deep dive: `docs/10-pseudocode.md` §13, `docs/04-verification-system.md`
> tier 4, `docs/20-test-and-lifecycle.md`, `docs/05-agent-workflow.md` §5.3.
> Codes: QUASI2031 (contract-violation), QUASI6003 (agent-shaped fn without
> `verify`).

## The rules

1. **Test signature declares generated inputs** — property tests are ordinary
   language features, not an external tool. Canonical form:

   ```quasi
   test "name" (seed: u64, mut random: std.rand.Tape) { ... }
   ```

   `std.rand.Tape` is the seeded generator: `random.pick(range)`,
   `random.u64()`, `random.vec(gen, len)`, `random.str(len)`. Tests without
   generators may omit the parameter line: `test "read the page size" { ... }`.
2. **Failures shrink to minimal counterexamples** and print the exact replay
   command. Shrinking is specified: length-halving first (bounded by the
   failure), then element simplification, then dropping unused fields — every
   step re-runs to confirm the failure persists.
3. **Determinism:** same seed ⇒ same failure, always. An agent can bisect any
   failure across runs. Replay: `quasi test --replay TOKEN`.
4. **Deterministic doubles are standard services** — `std.sys.MemFs`,
   `std.sys.Clock.{Test,Fixed}`, `std.tasks.Tasks.Deterministic`,
   `std.sys.Stdio.Capture`, `std.sys.Env.Fixed`, `std.sys.Process.Scripted`,
   `std.sys.Net.Loopback`, `std.log.Log.{Null,Capture}`, `std.testing.TempDir`
   — provided via `provide { ... }`, no mock framework.
5. **`assert` records a verdict in the store** (content-addressed,
   incremental). `quasi test` may skip a property test whose *contract*
   already covers it — the skip is a store-recorded, auditable obligation.
6. **Model checks are declared items:** `model "name" (…)` — exhaustive on a
   finite model, cached in the store (tier 4).

## Canonical example

```quasi
test "every row lands on exactly one page" (seed: u64, mut random: std.rand.Tape) {
    let n = random.pick(1..=10_000)
    let per = random.pick(1..=100)
    let rows = random.vec(row_gen, len: n)
    let pages = paginate_all(rows, per_page: per)
    assert pages.len() == (n + per - 1) / per
    let seen = pages.flat_map(|p| p.items)
    assert seen.len() == n                       // every row, exactly once
    assert pages.all(|p| p.items.len() <= per)
}
```

Failure transcript shape: failing assert + QUASI2031 + shrunk counterexample
(with shrink trace) + seed + `replay: quasi test --replay TOKEN` + derivation +
suggested repairs.

## Quality floor (guards reward hacking)

- Assertion density per public fn; mutation score on changed code.
- Anti-triviality: no bare `assert true`, no blanket `_` arms unless the test
  is explicitly a catch-all.
- The suite must pass on **≥ 3 fresh seeds** without regeneration (catches
  seed-tuning).

## Commands

- `quasi test --seed N | --seeds N | --seed START:COUNT | --fuzz N|Ns |
  --replay TOKEN --trials N --shrink-probes N --timeout`
- `quasi test <filter>` — single-test iteration.
- `quasi verify` — tier-4 model checks over finite models.

## Common mistakes

- Seed-tuned suites — they pass once and hide the bug; fresh-seed runs are
  part of the floor.
- Weakening a contract to make a test pass — that is a review event, not a
  fix (see `quasi guide proofs`).
- Unseeded randomness — declare the seed; anything hash-keyed without it is
  non-reproducible.
- Skipping without recording — contract-covers-test skips are auditable
  verdicts, never silent.
