# quasi guide traps

> One screen. Offline: works with no network, no project.
> Deep dive: `docs/05-agent-workflow.md` §1/§4, `docs/03-language-design.md`,
> `docs/16-critique-fixes.md`. Codes: spans every family — the full sub-band
> allocation registry is `docs/18-consolidation-ledger.md` §3 (SSOT).

## The traps list

What the checker accepts that shouldn't pass, and the ordering rules that keep
you from chasing ghosts:

1. **Auto-discharge is not your proof.** The solver silently discharges
   borrow-checker facts and decidable goals. An all-green `quasi check` does
   not mean your contracts were exercised — read `quasi prove --goals` for
   what is actually open.
2. **Cascade ordering — fix the first fault.** Later diagnostics are often
   consequences of the first. `--all-errors` shows the full cascade; fix in
   fix-first-fault order or you will thrash.
3. **Unseeded-hash caveats.** Anything hash-keyed without an explicit seed is
   non-reproducible — use `std.rand.Tape` with a declared seed, or your
   "deterministic" test isn't.
4. **Closure-capture limits.** Closures follow ownership: a capturing-by-move
   closure consumes what it captures. Reusing the captured value afterwards
   fails (QUASI3002 — move required); borrow or transfer deliberately.
5. **Weakening to pass.** Deleting an assert or loosening a `requires`/
   `ensures` to make a test green is the "agent deletes the test case"
   failure mode — it is a review event (QUASI2100/2110), not a fix.
6. **Seed tuning.** A suite that only passes on tuned seeds hides the bug;
   the quality floor requires passing on ≥ 3 *fresh* seeds.
7. **Undeclared services.** Every service call must appear in `needs { ... }`
   (or `fails { ... }`) — QUASI2203. There is no ambient I/O to lean on.
8. **Detached tasks.** `std.tasks.spawn` only inside a structured scope; a
   "fire and forget" task silently breaks the scope-waits-for-children model.
9. **Blocking while holding a lock.** No blocking service call inside a
   `Mutex` guard — it is a named obligation (QUASI346x race & blocking family),
   not style.
10. **`#[total]` + IO.** A total function may not need IO services unless
    marked `#[unconfined]` — the waiver is explicit; termination is still
    required.
11. **Hand-editing generated blocks.** Signature blocks and guide cards are
    docs-as-data; edit the source of truth or the docs gate (QUASI7010) will
    flag the drift.
12. **Assuming the trap list is complete.** It isn't — every syntax decision
    is an eval hypothesis; traps get added as evals find them. When a trap
    bites, it belongs here (one line, with the fix).

## Diagnostic anatomy (every trap prints the same way)

Every verdict kind shares one anatomy — expected vs actual + derivation +
fixes — so an agent learns one format:

```
QUASI1004  error  type mismatch                          src/pages.quasi:14:9
  expected: Vec<Vec<Row>>     (return type)
  actual:   Vec<Row>          (call site: let pages = paginate(rows, per_page: 2))
  derivation: ...
  fixes:
    1. keep page structure:  let pages: Vec<Vec<Row>> = paginate(rows, per_page: 2)
    2. flatten deliberately (if boundaries are unneeded): paginate(...).flatten()
```

Diagnostics are stable identifiers (`QUASI####`) so you can grep/branch on
them; codes are assigned once and never reused (a retired code stays
retired). Every code is documented in its guide card.

## Commands

- `quasi check --all-errors` — full cascade instead of one-at-a-time.
- `quasi check --contract-delta` — what your edit weakened/added.
- `quasi log --since SESSION` — decision + attempt log from the store.

## Common mistakes (meta)

- Fixing symptoms down the cascade instead of the first fault.
- Treating a warn-normalize as an accept — the formatter normalizing a form
  is not an endorsement of the input form.
- Reporting "tests pass" without seeds/replay tokens — evidence is part of
  the verdict.
