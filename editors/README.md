# editors/ — editor support assets

Offline-first, static support for `.quasi` files (sources and
`package.quasi` manifests). Everything here is data: no build step, no
network, no new dependencies. Phase-0 scope is **stub-level syntax
highlighting only** — see [Status](#status-phase-0).

The highlighting vocabulary is shared across front ends: one canonical
TextMate grammar (`quasi.tmLanguage.json`) defines the scope names and
keyword sets that the VS Code, Vim, Sublime, and Emacs assets mirror.
Vocabulary provenance: `docs/03-language-design.md` (§2 primitives, §8
comments, §9 dialects, §10a clause zones) and `docs/10-pseudocode.md` §2.

## Asset index

| Path | Role |
|---|---|
| `quasi.tmLanguage.json` | Canonical TextMate grammar, scope `source.quasi`. Comments, strings, numbers, attributes/meta, keywords, types, operators, `[section]` manifest headers. The single source the other front ends mirror. |
| `quasi.language-configuration.json` | Brackets, auto-closing pairs, line comment `//`, indent rules (consumed by VS Code). |
| `vscode/package.json` | Stub language-extension manifest; wires the two shared assets above. `npm test` inside the stub runs `vscode/test/grammar-parity.js`. |
| `vscode/test/grammar-parity.js` | Dependency-free parity gate: number-literal samples, grammar include order, and cross-front-end keyword/unit parity (grammar ↔ Vim ↔ Emacs). |
| `vim/ftdetect/quasi.vim` | Filetype detection: `*.quasi` → `setfiletype quasi`. |
| `vim/syntax/quasi.vim` | Vim highlighting mirroring the tmLanguage vocabulary, with `highlight default link` mappings. |
| `emacs/quasi-mode.el` | Minimal Emacs major mode derived from `prog-mode`: font-lock + `auto-mode-alist` wiring for `*.quasi` (sources and `package.quasi` manifests). |
| `examples/demo.quasi` | One-file tour exercising every highlighted construct — use it to eyeball any front end. |

The repo root `package.json` is the npm-facing entry point for these
assets: `npm test` runs `scripts/check-editors.sh`, which verifies that
every path in the index above exists, that the JSON assets parse, and
that the VS Code stub wires the shared grammar/config correctly. The
deeper parity gate lives in the stub: `cd editors/vscode && npm test`
runs `test/grammar-parity.js`, which also checks that the Vim and Emacs
front ends mirror the grammar's keyword groups and duration/size unit
vocabularies.

Repo-wide formatting baseline (indent width, encodings) lives in the root
`.editorconfig`; style guidance in `guides/11-style.md`.

## Install

### VS Code

From the repository root:

```sh
code --install-extension editors/vscode
```

The stub extension references the shared assets one level up
(`../quasi.tmLanguage.json`, `../quasi.language-configuration.json`), so
keep `vscode/` inside `editors/`. While iterating you can instead launch
with `--extensionDevelopmentPath=editors/vscode`. No marketplace publish
at phase 0; when packaging with `vsce` later, copy the two shared assets
into the extension folder (e.g. `syntaxes/`) and update the paths.

### Vim / Neovim

The two `vim/` subdirectories are standard runtime-path layouts. Symlink
(or copy) the whole `editors/vim/` directory into your runtime path:

```sh
# Vim
ln -s "$PWD/editors/vim" ~/.vim

# Neovim (XDG)
ln -s "$PWD/editors/vim" ~/.config/nvim
```

`ftdetect/quasi.vim` and `syntax/quasi.vim` are then picked up
automatically; `*.quasi` files (and `package.quasi`) open with Quasi
highlighting. Plugin managers (vim-plug, pathogen, lazy.nvim) work the
same way — point them at this repo and let the two subdirs load.

### Emacs

```elisp
(add-to-list 'load-path "/path/to/quasi/editors/emacs")
(require 'quasi-mode)
```

or byte-compile `quasi-mode.el` and put the result on your `load-path`.
Loading the library wires `*.quasi` into `auto-mode-alist`. Known stub
limits (documented in the file header): no indentation engine beyond
`prog-mode` defaults, no multi-line string rules, no imenu/snippets.

### Sublime Text (TextMate-compatible editors)

Any TextMate-compatible editor can consume the shared grammar directly.
For Sublime, copy `quasi.tmLanguage.json` into `Packages/User/` (or map
the `.quasi` extension to the grammar from a package file) and associate
the extension with the `source.quasi` scope. No Sublime-specific asset is
shipped; the grammar is the contract.

## Coverage

What every front end highlights (stub scope, per the shared grammar):

- **Comments** — `//` line comments, `///` doc comments (no `/* */` in
  quasi), `#` for `package.quasi` manifests (permissive about placement,
  by design).
- **Strings** — plain `"..."`, interpolation (`$name`, `${expr}`), raw
  `r"..."` (never escapes), triple-quoted `"""..."""`, char literals.
- **Numbers** — integers (with `_` separators), hex, binary, floats,
  duration literals (`5min`, `1h30min` — units `ns ms s min h`,
  combinable), size literals (`64mb`, `1kb` — units `b kb mb gb tb`,
  binary).
- **Attributes / meta** — `#[total]`, `#![dialect(quick)]`, `@derive`,
  `@ffi`, `@export`, `@nan`, `@newtype(...)`; dialect names
  (`quick`/`contracted`/`proved`) get their own scope.
- **Keywords** — declaration kinds and supporting forms (`fn`, `pub`,
  `struct`, `enum`, `trait`, `type`, `const`, `let`, `axiom`, `service`,
  `test`, `macro`, `policy`, `embed`, `refactor`, `resource`, `schedule`,
  `env`, `impl`, `layer`, `plugin`, `tenant`, `boundary`, `use`, `domain`,
  `rel`, `focus`), zoned clause keywords (`intend`, `requires`, `ensures`,
  `cache`, `task`, `needs`, `fails`, `on_fail`, `provide`, `laws`, `where`,
  `temporal`), and control/expression keywords (`if`, `else`, `for`,
  `while`, `in`, `match`, `is`, `return`, `fail`, `defer`, `errdefer`,
  `fork`, `race`, `parallel`, `timeout`, `catch`, `self`, `ghost`,
  `linear`, `dyn`, `as`, `unsafe`, `mut`, `move`, `assert`).
- **Types** — primitives (`bool`, `u8`..`u128`, `i8`..`i128`, `f32`,
  `f64`, `str`, `char`, `void`) plus capitalized identifiers as
  types/modules, and variant shorthand (`.Some(x)` / `.Primary`).
- **Operators** — `->`, `=>`, `..` / `..=`, `?` / `??` (error
  propagation), comparison/math/logical operators, member dots; function
  calls and parameters get their own scopes.
- **Manifests** — `[section]` headers in `package.quasi`.

Face/scope mapping differs per front end by convention (e.g. Emacs maps
declarations/control → keyword face, clauses → constant face, primitives
→ builtin face, capitalized types → type face, attributes/meta →
preprocessor face); the *vocabulary* is the shared part.

## Status (phase 0)

- **Scope**: keyword/scope-level highlighting only — no snippets, themes,
  or semantic intelligence.
- **Permissive by design**: e.g. `#` comments highlight anywhere, not only
  in manifests; acceptable at stub level.
- **Follow-ups** (not phase 0): LSP wiring in `crates/quasi-lsp/` for
  completion/hover (see `docs/06-compiler-architecture.md`), a
  tree-sitter grammar for editor-agnostic tooling, `vsce`
  packaging/publishing of the VS Code stub, snippet sets for the clause
  zones and the canonical 8-task patterns.
- **License**: project code is GPL-3.0-or-later (see root `LICENSE`);
  these assets carry the same header convention as the rest of the repo.
