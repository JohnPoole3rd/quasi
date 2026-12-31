# quasi guide packages

> One screen. Offline: works with no network, no project.
> Deep dive: `docs/07-stdlib-ecosystem.md` §3, `docs/10-pseudocode.md` §15.
> Codes: QUASI7### (toolchain/packages/docs; 7002 publish validation).

## The rules

1. **Files and directories are modules.** `src/page/api.quasi` is `page.api`;
   dotted paths map to directories. A directory's `mod.quasi` is its surface.
2. **`use` imports by dotted path** — `use page.api`, `use std.text`. Imports
   name **what crosses the boundary**, never implementation details. Brace
   paths expand: `use std.{text,rand}` ≡ `use std.text` + `use std.rand`.
3. **`pub` exports, `priv` keeps internal.** Top-level items default to `pub`;
   mark `priv` for internal helpers.
4. **Manifest is `package.quasi`** — name, version, toolchain pin, license,
   `[deps]`. `std` ships with the toolchain; pinned like any dep.
5. **Check before you hand-roll:** `quasi pkg search <kw>` works with no
   network (offline catalog is a first-class affordance).
6. **Lockfile + toolchain pinning:** `quasi = "1.0"` pins the language
   version; `toolchain install <ver>|list|default|use` auto-downloads the
   pinned compiler if missing. `--frozen` for hermetic/offline CI.

## Canonical skeleton (what `quasi new paginate` writes)

```
paginate/
├── package.quasi          // manifest — name, version, toolchain pin
└── src/
    ├── main.quasi         // binary entry: pub fn main() -> ...
    ├── lib.quasi          // library entry: the package's public surface
    └── page/
        ├── mod.quasi      // module surface for `page` (what `use page` exposes)
        └── api.quasi      // implementation module, reachable as `page.api`
```

```quasi
// package.quasi
name    = "paginate"
version = "0.1.0"
quasi   = "1.0"            // toolchain pin

[deps]
std = "1.0"                // std ships with the toolchain; pinned like any dep
```

## Package lifecycle

- `pkg add|remove|update|lock|fetch|why|info|search|publish|refresh|yank|deprecate`.
- **`pkg publish`:** validates (tier-3 contracts present, signature files
  regenerated, docs gate passes), derives the version from the **contract
  diff**, signs the artifact, uploads to the catalog. CI gate:
  `quasi check --version-impact` must agree with the derived version.
- **Yank & deprecate:** `pkg yank NAME@VERSION` unlists (existing locks keep
  resolving); `pkg deprecate NAME --successor X --note "..."` marks items in
  catalog + guide cards; `quasi lint` warns on use of deprecated items.
  Post-1.0: deprecate → keep ≥ 2 minor versions → remove in a MAJOR release
  with migration notes via `quasi rewrite`.
- v1 registry policy is **same-repo-only**; the manifest supports an external
  `registry = <url>` field from day one.

## Commands

- `quasi new <name>` — scaffold + a passing `test "it runs"`.
- `quasi pkg search <kw>` — offline catalog check.
- `quasi map --outline` — structure of the package.

## Common mistakes

- Hand-rolling a helper that exists — search the catalog first (QUASI7###
  family catches catalog drift at publish).
- Importing implementation details — `use` names what crosses the boundary.
- Forgetting the toolchain pin — an unpinned `quasi` version makes the store
  non-reproducible across machines.
- Publishing without contracts — `pkg publish` validates tier-3 contracts
  (7002); add `requires`/`ensures` before publishing.
