# scripts/ — repo tooling

## check-docs-as-data.sh — docs-as-data CI gate (QUASI7010 family)

Validates the machine-readable halves of the docs against the source of
truth. Pure POSIX sh + awk (no deps beyond coreutils/gawk), offline,
deterministic. Format spec: `guides/16-signature-files.md`.

```sh
scripts/check-docs-as-data.sh                 # human-readable, exit 0/1
scripts/check-docs-as-data.sh -q              # warnings/failures/summary only
scripts/check-docs-as-data.sh --report P --log P.docs-check.log
```

### What it checks

1. **Guide cards** (`guides/NN-<topic>.md`)
   - ≥ 15 cards, unique `NN` prefix, all required topics present
     (language, ownership, effects, bytes, packages, concurrency, testing,
     ui, perf, ffi, style, naming, traps, upgrading, **proofs**).
   - First heading is `# quasi guide <topic>` (a descriptive suffix after the
     slug is allowed).
   - Every backticked `docs/*.md` deep-dive reference resolves; every card
     carries a `> Deep dive:` line; every card is registered in `SKILL.md`
     (§9 registry), and every `guides/` path `SKILL.md` references exists.
   - Kind-vocabulary parity (warning level): the canonical item kinds appear
     backticked in `guides/01-language.md`, `SKILL.md`, and
     `guides/16-signature-files.md`.

2. **Signature files** (`*.sig`, quasi-sig v1) — skipped under `target/` and
   `fixtures/monorepo*` (generated trees):
   - Record grammar: records separated by blank lines, fixed field order
     (`item sig needs fails requires ensures laws tier docs double since`),
     required `item` + `sig` fields, 4-space continuation lines, known kinds,
     `sig` = canonical declaration header (`[pub ]keyword name ...`) matching
     the item kind and last path segment, `tier` 1–5, `since` version-shaped.

3. **Embedded generated blocks** — every markdown file (fence-aware: markers
   inside code fences are illustrative examples and skipped):
   - `<!-- BEGIN GENERATED: tag -->` ... `<!-- END GENERATED -->` must be
     balanced, tags unique per file, and block content must parse with the
     same quasi-sig v1 grammar.

4. **Sig ↔ source cross-check** — when a package ships a `.sig` file:
   - sig → source (error): every simple sig item name must be declared in the
     package's `.quasi` sources.
   - source → sig (warning): every top-level `pub`/bare declaration missing
     from the sig items is surfaced (add it or mark intentional).

### Exit codes & outputs

- `0` pass · `1` drift found · `2` usage error.
- Report (default `target/quasi/docs-check/report.txt`, git-ignored via
  `/target`; ad-hoc scratch may go to `scripts/out/`, also ignored):
  one `[ok]/[warn]/[FAIL]` line per check plus a summary line.
- `--log` appends `UTC-timestamp docs-as-data PASS|FAIL errors=N warnings=N`.

### CI wiring

Run alongside the cargo baseline, e.g.
`cargo build && cargo test && scripts/check-docs-as-data.sh`.
Errors fail the gate; warnings are advisory (vocabulary/coverage nudges).

### Canonical item kinds

Base (16): `fn struct enum trait type const axiom service test macro policy
embed refactor resource schedule env`
Supporting: `impl layer use plugin tenant boundary model`

## check-editors.sh — editor-asset gate (`npm test`)

Validates the `editors/` asset tree against `editors/README.md`: every
promised asset exists, all JSON assets parse (node required — it ships
with the npm toolchain), the VS Code stub references the shared grammar
and language config, no unresolved merge-conflict markers remain under
`editors/`, and the root `package.json` exposes `scripts.test`.

```sh
npm test                       # via the root package.json
sh scripts/check-editors.sh    # same check, directly
```

Exit `0` pass · `1` failure. Pure POSIX sh, offline, deterministic.
