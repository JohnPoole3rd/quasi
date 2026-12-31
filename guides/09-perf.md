# quasi guide perf

> One screen. Offline: works with no network, no project.
> Deep dive: `docs/00-overview.md` (design principle 8), `docs/03-language-design.md`
> context, `docs/11-new-ideas.md` §4, `docs/01-research-blood.md` §9.
> Codes: QUASI4### (budgets & resource cost).

## The rules

1. **Fast by construction.** Incremental everything: checks, tests, proofs,
   builds. Targets: debug builds ~10x faster than Rust; < 100 ms from edit to
   binary in incremental mode; incremental re-verification < 1 s per edit at
   every tier.
2. **Cost is a declared facet of the signature** — `@budget(...)` puts hard
   limits on a function (`allocs`, time bounds, nesting); violations are named
   obligations (QUASI4002 time bound, QUASI4005 allocs bound, QUASI4010
   nesting violation), checked incrementally.
3. **`#[perf(...)]`** declares performance posture attributes; the checker
   holds you to what you declare.
4. **Measure with the same CLI** — speed claims must be reproducible via the
   verbs an agent already uses: `quasi bench [--compare REF]`,
   `quasi profile ENTRY [--alloc] [--heap-live] [--compare TAG|PATH]`.
   `bench` is a measurement tool, not a gate; optional `--compare` regression
   checks in CI.
5. **Memory posture supports speed:** single owner frees at scope end (no GC
   pauses), small buffers inline (≤ 24 B), `Box<T>` 8 B, `@derive(Copy)` for
   bitwise-copy types.
6. **Perf packages:** `std.perf.*` (performance-posture modeling) and
   `std.cost` (economic modeling) are stdlib domains with deterministic
   doubles — perf work is testable, not vibes.

## Canonical example

```quasi
// declare the cost facet, then prove the code fits it
#[perf(target: 100ms)]
pub fn build_index(docs: Vec<Doc>) -> Index
    @budget(allocs: 1, time: 500ms)        // one allocation, bounded work
    requires { docs.len() <= 100_000 }
    ensures  { index_len(result) <= docs.len() }
    needs    { }
{
    // ... bounded construction; obligation: fits the declared budget
    Index.from(docs)
}
```

## Commands

- `quasi bench` / `quasi bench --compare TAG` — measurable speed claims.
- `quasi profile ENTRY --alloc` — allocation profile from the CLI.
- `quasi check` — budget obligations checked on every edit (< 1 s).

## Common mistakes

- Unmeasured claims — every perf claim ships with a `bench`/`profile`
  reproducible by the same CLI.
- Budget violations as afterthought — `@budget` is checked incrementally;
  answer the obligation or widen it deliberately (a signature change,
  reviewable like a contract change).
- GC-style assumptions — there is no GC; allocation strategy is ownership +
  inline buffers + `Box`/`Drop`/`Copy` choices.
- Optimizing before measuring — `profile --alloc` first; the fast loop makes
  re-measurement cheap.
