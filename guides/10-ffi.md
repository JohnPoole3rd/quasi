# quasi guide ffi

> One screen. Offline: works with no network, no project.
> Deep dive: `docs/25-ffi-interop.md`, `docs/03-language-design.md` §7,
> `docs/04-verification-system.md` tier 5.
> Codes: QUASI5### (taint & provenance: 5002 leak path, 5005 missing
> validation boundary), QUASI2100 (axiom registration).

## The rules

1. **Two directions, two attributes:** `@ffi` — inbound, bindings generated
   from a foreign C-ABI interface; `@export` — outbound, a function or service
   published under a stable symbol.
2. **FFI boundaries carry an axiom:** the foreign contract is taken as given
   and registered (`pub axiom ...`), enumerated by `quasi axioms`. Trust is
   written down — every "we assume" is listable.
3. **Crossing a boundary is a contract.** Values crossing a package/service
   boundary transfer by default; foreign values arrive **tainted** until
   validated. Taint & provenance obligations (QUASI5###) track the crossing:
   a leak path (5002) or a missing validation boundary (5005) fails the check.
4. **Parse-don't-validate:** validate unknown input **once** at the boundary,
   then the refined type carries the guarantee
   (`type NonEmpty : str where len > 0`). Downstream code never re-checks.
5. **Boundary kinds are items:** `boundary Payments { ... }` — a
   contract-carrying seam; `tenant Acme { ... }` — persistent named isolation
   scope. The language declares the seam; the harness decides who crosses it.
6. **Verified unsafe at the edge:** `unsafe { ... }` blocks carry obligations
   (aliasing, invariant maintenance) discharged like any other obligation —
   a fully proved package with no foreign code has no UB.

## Canonical example

```quasi
// inbound: generate bindings from a C header, wrap the raw call once
@ffi
pub fn raw_parse(input: str) -> Parsed            // foreign contract — axiom

pub axiom raw_parse_is_total : <proposition>       // registered: quasi axioms

pub fn parse_title(input: str) -> Title
    requires { input.len() > 0 }
    ensures  { result.is_valid() }                  // validation happened once, here
{
    let raw = raw_parse(input)?                     // tainted at the boundary
    Title.validate(raw)?                            // crossing: taint -> validated
}

// outbound: publish under a stable symbol
@export
pub service PageApi { ... }
```

## Commands

- `quasi axioms [--package P]` — every assumption accepted (the FFI audit
  surface).
- `quasi check --contract-delta` — axiom additions are flagged for review.
- `quasi map --sig '*ffi*'` — find existing foreign bindings before writing
  one.

## Common mistakes

- Trusting foreign input past the boundary — QUASI5005 (missing validation
  boundary): validate once, carry the refined type.
- Unregistered assumptions — every FFI contract is an axiom; unregistered
  trust fails the audit (QUASI2100).
- Leaking taint inward — QUASI5002 (leak path): tainted values must cross a
  declared boundary before pure code consumes them.
- Hand-writing bindings — `@ffi` generates them from the interface; keep the
  generation reproducible.
