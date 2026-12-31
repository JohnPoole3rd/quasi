# quasi guide upgrading

> One screen. Offline: works with no network, no project.
> Deep dive: `docs/07-stdlib-ecosystem.md` §3, `docs/11-new-ideas.md` §2,
> `docs/06-compiler-architecture.md` §2 (store schema versioning).
> Codes: QUASI7### (toolchain/packages/docs: 7002 publish validation).

## The rules

1. **Version jumps are mechanical, not manual.** `quasi rewrite --to X.Y.Z
   [--apply]` rewrites the package; `api-diff.txt` + `UPGRADE.md` ship with
   every release so the diff is readable before you apply.
2. **Contract-derived versioning.** `pkg publish` derives the version from
   the **contract diff** — a weakened or reshaped contract is a derived MAJOR
   (or minor), not a guess. CI gate: `quasi check --version-impact` must
   agree with the derived version.
3. **Deprecation lifecycle.** deprecate → keep ≥ 2 minor versions → remove in
   a MAJOR release, with migration notes via `quasi rewrite`.
   `pkg deprecate NAME --successor X --note "..."` marks items in catalog +
   guide cards; `quasi lint` warns on use of deprecated items.
   `pkg yank NAME@VERSION` unlists a version — existing locks keep resolving.
4. **Toolchain pinning travels with the package.** `quasi = "1.0"` in
   `package.quasi` pins the language version; `toolchain
   install <ver>|list|default|use` auto-downloads the pinned compiler if
   missing. Lockfile + `--frozen` keep agent runs hermetic.
5. **The store carries migrations.** Schema versioning + migration policy
   (docs/06 §2): a toolchain upgrade re-proves rather than reuses stale
   verdicts — cache keys include solver version/config.
6. **Stability comes from the store + rewrite tooling**, not from freezing
   early APIs. No plugin ABI before 1.0.

## Canonical upgrade flow

```sh
quasi rewrite --to 0.2.0            # preview the mechanical rewrite
# review api-diff.txt + UPGRADE.md
quasi rewrite --to 0.2.0 --apply    # apply it
quasi check --contract-delta        # what the upgrade weakened/changed
quasi check && quasi test && quasi prove && quasi lint   # ship gate
```

## Commands

- `quasi rewrite --to X.Y.Z [--apply]` — mechanical migration.
- `quasi pkg update` / `quasi pkg lock` — dependency movement with the same
  contract-diff discipline.
- `quasi check --grades` — before/after tier mix: did coverage survive the
  upgrade?

## Common mistakes

- Manual find-and-replace across a version jump — use `rewrite`; the
  mechanical path is the supported one.
- Upgrading without reading the contract diff — a derived MAJOR means
  promises changed; review them like a spec change (human review surface,
  docs/05 §6).
- Ignoring the pin — an unpinned toolchain makes the store non-reproducible
  across machines and CI runs.
- Yanking without a successor story — `yank` unlists; users still need a
  path forward (`deprecate --successor`).
