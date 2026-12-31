# scripts/ — repo tooling

Suite conventions: every gate is offline, deterministic, and dependency-free
beyond coreutils/awk (node only where noted). Gates exit `0` on pass
(warnings allowed), `1` on errors, `2` on usage errors unless a section says
otherwise. The four doc gates (`check-format`, `check-links`,
`check-corpus`, `check-docs-as-data`) share one flag contract:

| flag | meaning | default report (git-ignored via `/target`) |
| ---- | ------- | ------------------------------------------ |
| `--report PATH` | machine-readable report | `target/quasi/<gate>/report.txt` |
| `--log PATH` | append a one-line UTC-timestamped run record | — |
| `-q`, `--quiet` | stdout shows warnings/failures/summary only | — |
| `-h`, `--help` | show usage | — |

Run logs by convention land in `scripts/out/` (git-ignored), e.g.
`--log scripts/out/link-check.log`. CI wiring: run alongside the cargo
baseline, e.g. `cargo build && cargo test && sh scripts/check-format.sh &&
sh scripts/check-links.sh && sh scripts/check-corpus.sh &&
sh scripts/check-docs-as-data.sh` (or the `make` targets in the root
Makefile).

## check-format.sh — source-formatting gate

Checks every text file (build output, spike scratch, git internals, the
generated `fixtures/monorepo` tree, generated logs/traces — `.gen-*`,
`*.log`, `*.trace`, `*.xtrace` — and files larger than 1 MiB excluded)
against `.editorconfig` when present, or
built-in quasi defaults when absent: line endings, final newline, indent
style/size, trailing whitespace (markdown allows up to 2 trailing spaces),
max line length, and valid UTF-8. Rule resolution: built-in base defaults →
per-family defaults → `.editorconfig` sections in file order (later wins).

Errors fail the gate (`end_of_line`, `indent_style`, `insert_final_newline`,
`trim_trailing_whitespace`, charset); `indent_size` and `max_line_length` are
advisory warnings. Pure POSIX sh + awk (gawk) + iconv + coreutils.

```sh
sh scripts/check-format.sh            # human-readable, exit 0/1/2
sh scripts/check-format.sh -q         # warnings/failures/summary only
make fmt-check                        # same gate via the Makefile
```

## check-links.sh — markdown cross-link gate

Validates every markdown cross-link in `docs/`, `guides/`, and repo-root
`*.md`: inline/image targets must exist on disk (external schemes skipped,
`%20` fallback tried), reference-style usages must have `[ref]:`
definitions in the same file (undefined shortcut refs are warnings), unused
definitions are warned, and `#fragments` are checked against the target
file's headings (GitHub-style slugs + explicit HTML anchors). Fence-aware:
link syntax inside code fences and inline `code` spans is illustrative and
skipped.

```sh
sh scripts/check-links.sh             # human-readable, exit 0/1/2
sh scripts/check-links.sh -q          # warnings/failures/summary only
```

## check-corpus.sh — Layer-S benchmark corpus gate

Validates `corpus/layer-s/` against the frozen phase-0 conventions
(docs/08 deliverable 2): `NNN-<slug>.quasi` naming, unique numbering with
gap warnings (including a numbering start that is not 001), contract
headers (first non-empty line a `//` comment carrying the NNN, at least one
`requires`/`ensures` clause), MANIFEST.md consistency (every file referenced,
every reference resolving, spelled-out slugs matching the filename exactly,
decidability + discharge verdict keywords on referencing lines — the last
two warning-level), and the ≥ 30-contract size floor (warning). Shares the
suite flag contract (`--report`, `--log`, `-q`); default report
`target/quasi/corpus-check/report.txt` (git-ignored via `/target`).
Exit 0/1/2 as per suite convention.

```sh
sh scripts/check-corpus.sh                    # default: corpus/layer-s
sh scripts/check-corpus.sh path/to/corpus     # explicit dir (abs or cwd-relative)
sh scripts/check-corpus.sh -q --log scripts/out/corpus-check.log
sh scripts/check-corpus.sh --help
```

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

## new-package.sh — idempotent package scaffold (generator, not a gate)

Writes the canonical phase-0 package skeleton (`package.quasi` manifest +
`src/{main,lib,contracts}.quasi` + `src/core/mod.quasi`), per
`guides/05-packages.md` and docs/10 §15. Deterministic content; existing
files are kept by default, so re-running is idempotent (`--force`
overwrites the scaffold-owned stubs). Options: `-C/--root DIR`,
`-k/--kind lib|bin|workspace`, `-d/--dialect quick|contracted|proved`,
`-V/--version X.Y.Z`, `-P/--pin VER`, `-L/--license SPDX`, `-f/--force`,
`-n/--dry-run`, `-h/--help`. Unlike the read-only gates this script writes
files, so point `--root` at scratch space when experimenting. Bash (not
POSIX sh) — the only script here that uses bash extensions. Exit `0`
success · `2` usage/validation error.

```sh
scripts/new-package.sh my-service                 # scaffold ./my-service
scripts/new-package.sh -k bin -n demo             # dry run, binary kind
```

## check-editors.sh — editor-asset gate (`npm test`)

Validates the `editors/` asset tree against `editors/README.md`: every
promised asset exists, all JSON assets parse (node required — it ships
with the npm toolchain), the VS Code stub references the shared grammar
and language config, no unresolved merge-conflict markers remain under
`editors/`, the root `package.json` exposes `scripts.test`, and the
23-check grammar-parity suite (`editors/vscode/test/grammar-parity.js`)
actually runs and passes — CI gates syntax-coverage parity, not just
asset existence/JSON-parse/wiring.

```sh
npm test                       # via the root package.json
sh scripts/check-editors.sh    # same check, directly
```

Exit `0` pass · `1` failure. Pure POSIX sh, offline, deterministic.
