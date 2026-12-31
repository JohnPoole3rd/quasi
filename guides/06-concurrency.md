# quasi guide concurrency

> One screen. Offline: works with no network, no project.
> Deep dive: `docs/03-language-design.md` §6, `docs/10-pseudocode.md` §9,
> `docs/42-concurrency-task-model.md`.
> Codes: QUASI3### (cancellation/cleanup), QUASI34xx (344x–349x concurrency/task-model).

## The rules

1. **Structured tasks.** `race { ... }`, `parallel { ... }`, time-limited
   tasks; a scope waits for all children; cancellation is scoped.
2. **Spawn scoping — no detached tasks.** `std.tasks.spawn` is valid only
   inside a structured scope (a function body under a task scope, or
   `fork`/`race`/`parallel`/`timeout`); the enclosing scope waits for every
   spawned child.
3. **Cancellation ownership.** A cancelled `race`/`timeout` sibling runs its
   in-scope `errdefer` handlers and deterministically releases its resources —
   no unwind, no leak.
4. **Verified concurrency via numeric lock levels.** `Mutex<T, level>`;
   `m.lock()` acquires a scoped guard, released on every exit path. Emitted
   obligations: non-decreasing acquisition order, no re-entrant acquisition,
   and **no blocking service call while holding a lock** (incl. re-entrant
   acquisition, async/channel hand-off).
5. **Deterministic simulation by default in tests.** Provide
   `std.tasks.Tasks.Deterministic` + `std.{tasks,sim}.SimClock` and
   concurrency tests replay exactly (seeds, `--replay`).
   `Tasks.Deterministic` pins the fair-scheduler contract that `#[total]`/
   `#[unconfined]` termination is relative to.
6. **`async`/awaits available** (Rust-familiar); totality attributes apply per
   function — a `#[total]` async fn must still terminate relative to the
   fair-scheduler contract.

## Canonical example — race two requests

```quasi
pub fn fetch_first(url: str) -> Response
    requires { url.len() > 0 }
    ensures  { result.status == .Ok || result.status == .Err }
    needs    { std.sys.Net }
    fails    { NetError, Timeout }
{
    timeout(millis: 200) {                                // .Timeout on expiry — in fails
        race {
            { std.sys.Net.get(url)? },                    // branch A — first to complete wins
            { std.sys.Net.get(url + "?mirror")? },        // branch B — loser is cancelled,
        }                                                 // its errdefer runs, resources released
    }?
}
```

## Commands

- `quasi test` — with `Tasks.Deterministic` + `SimClock` provided, races
  replay exactly from the seed.
- `quasi prove --goals` — lock-order and scheduler-termination obligations
  print with known facts.
- `quasi check --grades` — tier mix; concurrency obligations ride tier 3+.

## Common mistakes

- Detached tasks — they don't exist; spawn inside a structured scope.
- Blocking service call inside a `Mutex` guard — a named obligation (QUASI346x
  race & blocking family), not a style preference; do the IO before `lock()` or
  after release.
- Re-entrant acquisition of the same lock — prohibited; restructure or split
  the lock.
- Non-deterministic concurrency tests — always provide the deterministic
  doubles; an unseeded race is a heisenbug you cannot replay.
