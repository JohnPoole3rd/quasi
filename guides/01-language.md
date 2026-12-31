# quasi guide language

> One screen. Offline: works with no network, no project.
> Deep dive: `docs/03-language-design.md`, `docs/10-pseudocode.md` §1–3.
> Codes: QUASI0### (syntax/formatting/parser), QUASI1### (types/generics/refinements).

## The rules

1. **One slot pattern for every item:**

   ```
   [attributes]  keyword  name  [signature]  [clauses]  { body }
   ```

   Invariant that never varies: **attributes → keyword → name → structure**.
2. **Clause order is fixed** (zones; relative order of what is present never
   varies): `intend` → `requires`/`ensures` → `schedule`/`cache`/`task` →
   `needs`/`fails` → `on_fail`.
3. **16 base kinds:** `fn`, `struct`, `enum`, `trait`, `type`, `const`,
   `axiom`, `service`, `test`, `macro`, `policy`, `embed`, `refactor`,
   `resource`, `schedule`, `env`. Supporting forms: `impl`, `layer`, `use`,
   `plugin`, `tenant`, `boundary`, `model`.
4. **Types:** `bool`, `u8..u128`, `i8..i128`, `f32`, `f64`, `str` (UTF-8),
   `char` (refined), `void`. Refinements in canonical form
   `type Name : Base where pred` — `type Month : u8 where 1..=12`.
5. **Dialects per file** (`quick` → `contracted` → `proved`); they call each
   other freely; upgrading is per-function.
6. Text: `str.len()` counts **bytes**, `str.chars()` counts code points;
   interpolation `"hi $name (${expr})"`; raw `r"..."`, triple `"""..."""`.

## Canonical example

```quasi
// refinement + struct + enum + trait in one glance
pub type Month : u8 where 1..=12

pub struct User {
    id: u64,
    name: str,
}

pub enum Status {
    Active,
    Paused { reason: str },
    Closed,
}

pub trait Ord {
    type Item
    fn cmp(self, other: Self) -> Ordering
    laws { reflexive, antisymmetric, transitive }   // proved or auto-discharged
}
```

## Commands

- `quasi map --outline --kind fn|type|trait|impl|test` — structure of a file.
- `quasi check --grades` — tier mix of the package.
- `quasi guide <topic>` — the other 14 cards.

## Common mistakes

- Attributes after the name (`pub fn … #[total]`) — attributes always precede
  the keyword (QUASI0### syntax family).
- `if let` — abolished; use `if x is .Some(v)` (one pattern grammar).
- Uninferred generics — add a bound or annotate (QUASI1012).
- Refinement violation — the predicate is checked, not suggested (QUASI1030).
