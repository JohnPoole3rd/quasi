# quasi guide effects

> One screen. Offline: works with no network, no project.
> Deep dive: `docs/03-language-design.md` §3, `docs/07-stdlib-ecosystem.md` §1,
> `docs/10-pseudocode.md` §4.
> Codes: QUASI22xx (effects/services; 2203 undeclared service).

## The rules

1. **Every function declares `needs { services }` and `fails { errors }`.**
   No hidden I/O, no ambient state, no implicit exceptions. Default is *no*
   access; access is granted per signature.
2. **Effects are services** — capabilities, not frameworks: `std.sys.Fs`,
   `std.sys.Clock`, `std.sys.Stdio`, `std.sys.Env`, `std.sys.Process`,
   `std.tasks.Tasks`, … Service calls **resolve at compile time**.
3. **`provide { ... }` swaps services for a test scope.** Every double is a
   service with a tier-3 conformance contract — it must satisfy its service's
   `requires`/`ensures`, so swapping a service can't silently change
   semantics. The checker proves double-vs-service conformance at tier 3+.
4. **Error composition:** `f()?` propagates · `f() ?? v` defaults ·
   `f() catch { E { .. } => v }` handles · `fail .BadInput` raises. The `fails`
   set is visible in the signature, handled at the call site.
5. **Totality interacts:** a `#[total]` function may not need IO services
   unless marked `#[unconfined]` — which waives **only** the no-IO restriction;
   termination is still required, relative to the fair-scheduler contract on
   the services it needs.
6. **A pure function says so:** empty `needs { }` is legal and meaningful.

## Canonical example

```quasi
pub service Store {
    fn put(key: str, value: Vec<u8>) -> void fails { StoreError }
    fn get(key: str) -> Option<Vec<u8>>
}

layer Store.Memory: Store { ... }      // implementation — <Service>.<Impl>

pub fn load_page(i: u64) -> Vec<Row>
    needs   { std.sys.Fs }
    fails   { std.sys.IoError, Malformed }
{
    let text = std.sys.Fs.read_text("page-$i.txt")?
    std.json.decode<Vec<Row>>(text)?
}

test "load_page decodes" {
    provide { std.sys.MemFs } {
        // deterministic, no real disk — same contract either way
        assert load_page(i: 1).len() > 0
    }
}
```

## Standard doubles (no service goes effect-only without one)

`std.sys.MemFs` · `std.sys.Clock.{Test,Fixed}` · `std.{tasks,sim}.SimClock` ·
`std.tasks.Tasks.Deterministic` · `std.sys.Stdio.Capture` · `std.sys.Env.Fixed` ·
`std.sys.Process.Scripted` · `std.sys.Net.Loopback` · `std.log.Log.{Null,Capture}` ·
`std.rand.Tape` · `std.testing.TempDir` — each a named, tier-3 conformance double.

## Commands

- `quasi map --sig 'std.sys.*'` — service surface across std + packages.
- `quasi check` — undeclared service calls are QUASI2203.
- `quasi guide std` — everyday signatures, exact.

## Common mistakes

- Calling a service without declaring it — QUASI2203: add it to `needs` (or
  `fails` for error paths).
- Mock framework instead of `provide` — doubles are standard services, not a
  framework; name the double, keep the contract.
- `#[total]` + IO without `#[unconfined]` — the waiver is explicit; add the
  attribute or make the function pure.
- Hiding a failure mode — if the function can raise it, it is in `fails { ... }`.
