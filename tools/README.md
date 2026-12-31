# tools/ — repo tooling

## quasi-sig — signature-file generator

Stage-0 standalone generator for quasi-sig v1 signature files, implementing
the format spec in `guides/16-signature-files.md` (the machine-readable half
of docs-as-data). Single-file Rust, std-only — no cargo needed. The future
`quasi sig` CLI (quasi-cli) wraps the same grammar.

**Build:**

```sh
rustc -O -o tools/quasi-sig tools/quasi-sig.rs
```

**Use:**

```sh
tools/quasi-sig [--package DIR] [--out FILE | --stdout]
                [--embed TAG --doc FILE] [--help]
```

- `--package DIR` — package root (contains `package.quasi` + `src/`);
  default `.`.
- `--out FILE` — write the `.sig` here; default `<package>/<pkg>.sig` at the
  package root (published sig files are committed artifacts).
- `--stdout` — print instead of writing (broken-pipe safe: `| head` is OK).
- `--embed TAG --doc FILE` — also embed the records between
  `<!-- BEGIN GENERATED: TAG -->` / `<!-- END GENERATED -->` markers in a
  markdown doc (SKILL.md everyday block, guide cards, READMEs); re-running
  replaces the block in place.
- Local scratch output belongs under `target/quasi/sig/` (git-ignored via
  `/target`), per the format spec.

**Conventions:**

- Records follow the spec's fixed field order, omit-empty, grep-friendly
  (`grep '^item fn ' paginate.sig`); long `requires`/`ensures` wrap on
  4-space-indented continuation lines.
- `use` imports emit `item use <path>` records — the imported dotted path
  verbatim (no module prefix), deduplicated per package — and `tier` is
  validated against the spec's 1–5 range (`// tier 3` comments and
  `#[tier(3)]` attributes alike).
- Nested packages in a workspace tree get clean dotted modules
  (`admin.core`, not `apps.admin.src.admin.core`); a package-less tree still
  gets a deterministic header-only sig file.
- Deterministic: files are walked in sorted order and records keep
  declaration order, so re-running on unchanged input is byte-identical —
  safe for the CI docs gate (QUASI7010) and `pkg publish` validation
  (QUASI7002).
