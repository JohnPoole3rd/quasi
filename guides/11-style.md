# quasi guide style

> One screen. Offline: works with no network, no project.
> Deep dive: `docs/03-language-design.md` §8, `docs/10-pseudocode.md` §2,
> `docs/13-ai-native-design.md`.
> Codes: QUASI0### (syntax/formatting: 0010 named-binding rule, 0020
> formatter drift), QUASI6### (lint/style).

## The rules

1. **One statement per line.** No trailing semicolons inside blocks; the last
   expression in a block is its value.
2. **Two comment forms only:** `//` (code) and `///` (docs). No `/* */`.
3. **Attributes always precede the keyword:** `#[total] pub fn …` —
   attributes → keyword → name → clauses → body.
4. **Named binding:** named arguments are REQUIRED for 3+ parameters;
   positional is allowed for ≤ 2. The formatter PRESERVES the named form as
   written (it does not normalize to positional) — QUASI0010.
5. **Bindings:** immutable by default; `mut` is the single mutation marker
   (binding, call site, method receiver). Type where it anchors reasoning:
   `let rows: u64 = 25`; inference when obvious: `let page = page_count(rows)`.
6. **Strings:** interpolation `"hi $name (${expr})"`; raw `r"..."` never
   escapes; triple `"""..."""` for multi-line. Char literals `'a'` / `'\n'` /
   `'💡'`.
7. **Shallow nesting:** blocks are siblings; nest at most one level for a
   retry loop. Labels (`observe today { ... }`) are optional but encouraged —
   they anchor reasoning and tooling (`quasi map --outline`).
8. **Control flow:** `for i in 0..n`, `1..=n`; guards `x if ...`; one pattern
   grammar shared by `match` and `if` (`if x is .Some(v)` — `if let` is
   abolished).

## Canonical example

```quasi
/// Load page `i` and report how many rows it holds.
#[total]
pub fn page_summary(i: u64, per_page: u8, strict: bool) -> Summary
    intend { goal: "one-line summary of a page" }
    requires { per_page > 0 }
    ensures  { result.rows <= per_page }
    needs    { std.sys.Fs }
    fails    { IoError, Malformed }
{
    let rows = load_page(i: i)?
    if rows.len() > per_page && strict {
        fail .Malformed.MissingField
    }
    Summary { rows: rows.len(), page: i }
}
```

## Commands

- `quasi lint` — style/naming/dead code; `--fix` for mechanical repairs
  (the only verbs that edit files besides `rewrite`).
- `quasi map --outline` — structure + loop shape of a file.
- `quasi check` — formatter drift is QUASI0020.

## Common mistakes

- `let mut x` — use `mut x = ...`; `mut` is the single marker everywhere.
- Trailing `;` inside blocks — omitted by canon; the formatter flags drift.
- 3+ positional args — name them (QUASI0010).
- `/* */` or doc-comment variants — only `//` and `///` exist.
- Deep nesting — flatten to sibling blocks; labels make the shape readable
  back to the agent that wrote it.
