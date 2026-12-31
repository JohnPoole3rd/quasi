# quasi guide ownership

> One screen. Offline: works with no network, no project.
> Deep dive: `docs/03-language-design.md` §4, `docs/10-pseudocode.md` §5.
> Codes: QUASI3### (ownership/borrowing/cancellation).

## The 6-line algebra

1. **One owner frees.** Every value has exactly one owner at a time; every
   ownership event either transfers or borrows; a value whose owner leaves
   scope without a hand-off is deterministically freed. No GC, no hidden RC.
2. **Defaults:** `let x = e` **takes ownership** unless the type is
   `@derive(Copy)`; `a = b` moves `b`; `return e` transfers to the caller;
   `x.f` borrows; `T { ... }` moves each field value into the new owner.
3. **Call-site modes:** `f(x)` shared borrow · `f(mut x)` exclusive borrow ·
   `f(move x)` transfer. Receivers mirror: `self` / `mut self` / `move self`.
4. **Linear by default:** opt into `Drop` (custom cleanup) or `@derive(Copy)`
   (bitwise copy — no ownership event at all).
5. **No lifetime syntax:** a returned `&T` is a **scope-anchored borrow** —
   the owner is pinned to at least the caller's enclosing scope; the checker
   infers the anchor.
6. **Cleanup on every exit path:** `defer`/`errdefer` run in reverse
   registration order on completion, `?`/fail propagation, and cancellation.

## Canonical example

```quasi
pub fn index_of(rows: Vec<Row>, needle: str) -> u64
    requires { rows.len() > 0 }
    ensures  { result <= rows.len() }               // first match, or rows.len() if none
    needs    { }                                   // pure
{
    mut i: u64 = 0
    for r in rows {                                // shared borrow — rows still owned here
        if r.title == needle {
            return i
        }
        i = i + 1
    }
    rows.len()                                     // move into the return value
}
```

Boundary rule: values crossing a package/service boundary **transfer by
default**; borrows crossing them must be scope-anchored or explicitly shared
via the kit.

## Sharing kit and escape hatches

- `Shared<T>` (atomic RC, linear API), `Channel<T>`/`Sink<T>`, scoped
  `fork { ... }` + `x.share()`.
- `unsafe { ... }` carries an enumerated obligation set — **aliasing** (no
  shared borrow live while an exclusive borrow exists) and **invariant
  maintenance** — discharged like any other obligation.
- Numeric opt-ins: `#[wrap]` (wrapping arithmetic), `@nan` (NaN-producing
  float ops).

## Commands

- `quasi check` — ownership facts are checked incrementally, every edit.
- `quasi prove --goals` — open ownership obligations with known facts.

## Common mistakes

- Reusing a moved value — QUASI3002 (move required): add `move` at the call
  site or borrow instead.
- Borrow escaping its anchor — QUASI3015 (borrow escape): the fix names
  itself ("extend `x`'s scope" / "return an owned `T` instead").
- Missing cleanup on a new exit path — QUASI3021 (cleanup obligation):
  `defer`/`errdefer` must cover every path, including cancellation.
- Smuggling lifetime-ish parameters — there are none; anchor via scope or
  transfer ownership.
