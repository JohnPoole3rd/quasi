# quasi guide bytes

> One screen. Offline: works with no network, no project.
> Deep dive: `docs/03-language-design.md` §4, `docs/11-new-ideas.md` §4,
> `docs/04-verification-system.md` tier 2.
> Codes: QUASI4### (budgets & resource cost).

## The rules

1. **Single owner frees at scope end** — deterministic, no GC pauses, no
   hidden reference counting. Small buffers are inline (≤ 24 B); `Box<T>` is
   8 B.
2. **Linear by default:** every value is used exactly once — no silent leak.
   Opt into `Drop` for custom cleanup or `@derive(Copy)` for bitwise copy (no
   ownership event at all).
3. **No hidden float semantics:** NaN-producing ops are opt-in (`@nan`);
   wrapping arithmetic is opt-in (`#[wrap]`).
4. **Operators are proof obligations by default** (contracted/proved
   dialects): no overflow, nonzero divisors, in-range indices, fitting casts —
   including float→int (not NaN, in target range, fraction dropped).
5. **Cost is a declared facet:** `@budget(...)` puts hard resource limits on a
   function — verifiable, not vibes. `@budget(allocs: 0)` is the standard
   test-wrapper limit.
6. **Totality is the byte story's top rung:** `#[total]` proves terminates +
   never panics; termination measures are auto-suggested (loop measure = a
   decreasing, bounded-below expression), never a required annotation tax.

## Canonical example

```quasi
// a hot inner loop: zero allocations, bounded work, no overflow surprises
#[never_panics]
pub fn sum_pages(pages: Vec<Vec<Row>>) -> u64
    ensures { result >= 0 }
    needs   { }
{
    let total: u64 = 0
    for page in pages {
        for row in page {
            total = total + row.id                 // obligation: no overflow — discharged
        }
    }
    total
}

@budget(allocs: 0)
test "sum_pages allocates nothing" (seed: u64, mut random: std.rand.Tape) {
    let pages = random.vec(row_gen, len: 64)
    assert sum_pages(pages) > 0
}
```

## Commands

- `quasi check` — budget and operator obligations are checked incrementally.
- `quasi bench` / `quasi profile ENTRY [--alloc]` — measure with the same CLI.
- `quasi check --grades` — tier mix; byte-level guarantees ride the ladder.

## Common mistakes

- Assuming allocation — prefer `@derive(Copy)` types and inline buffers for
  hot paths; measure with `profile --alloc`, don't guess.
- Overflow surprises — in `quick` dialect a violation traps at runtime; in
  `contracted`/`proved` it is a proof obligation. Opt into `#[wrap]` only
  deliberately.
- Unbounded recursion without a measure — `#[total]` functions need a
  decreasing measure; `@budget`-bounded recursion gets one for free.
- Forgetting the float→int cast contract — the fit obligation (range,
  fraction) is emitted automatically; answer it, don't suppress it.
