# quasi guide naming

> One screen. Offline: works with no network, no project.
> Deep dive: `docs/03-language-design.md` §8, `docs/10-pseudocode.md` §2,
> `docs/07-stdlib-ecosystem.md` §5.
> Codes: QUASI6010 (naming vocabulary), QUASI6### (lint/naming/style).

## The rules

1. **No stutter.** `csv.parse`, not `csv.parse_csv`; `http.get`, not
   `http.http_get`. The module path already carries the context.
2. **Conversion conventions:** `as_` / `to_` / `into_` / `from_*` —
   `as_u64`, `to_string`, `into_vec`, `from_json`. Pick the one that matches
   the ownership event (borrow → `as_`, produce owned → `into_`).
3. **Builders live on the companion:** `Owner.Companion` —
   `User.Companion.new(...)`, not a free function per type.
4. **Vocabulary is checked, not suggested.** The naming vocabulary
   (QUASI6010) flags off-canon names: the lint names the fix, same as every
   other diagnostic.
5. **Identifier grammar:** Unicode letters, digits, and `_`; may not start
   with a digit.
6. **Item paths are dotted and module-shaped:** `page.api.load_page` — files
   and directories are modules; the path names what crosses the boundary.

## Canonical example

```quasi
// good: no stutter, convention-matched conversions, companion builder
pub struct User {
    id: u64,
    name: str,
}

impl User {
    pub fn as_summary(self) -> Summary {          // borrow-shaped view
        Summary.from(self)
    }
    pub fn into_record(self) -> Record {          // ownership transfer
        Record { id: self.id, name: self.name }
    }
}

pub trait FromJson {
    fn from_json(text: str) -> Self fails { JsonError }
}

// companion builder — used at a call site:
//   let user = User.Companion.new(id: 1, name: "ada")
```

## Commands

- `quasi lint` — naming vocabulary violations (QUASI6010) with named fixes.
- `quasi map --outline --kind fn|type|trait` — see the naming shape of a
  package at a glance.
- `quasi guide style` — the broader formatting canon.

## Common mistakes

- Stuttering module context — `csv.parse_csv`, `user.user_name`: drop the
  repeated segment.
- Wrong conversion verb — `as_` for views/borrows, `into_` for transfers,
  `from_*` for constructors from a foreign shape.
- Free-function builders — put them on `Owner.Companion` so discovery is
  uniform.
- Inconsistent vocabulary across a package — QUASI6010 flags drift; the
  first fault names the fix, fix the first fault.
