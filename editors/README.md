# editors/ — phase-0 editor support for quasi

Minimal, offline-first editor assets for `.quasi` files (both source modules
and `package.quasi` manifests). Everything here is plain data — no build
step, no network. The root `.editorconfig` sets the repo-wide formatting
baseline (4-space indent for quasi clause zones, per docs/03 §10a).

## What's here

| Path | What | Use |
|---|---|---|
| `quasi.tmLanguage.json` | Canonical TextMate grammar, scope `source.quasi` | VS Code, Sublime Text, and any TextMate-compatible editor |
| `quasi.language-configuration.json` | Brackets, auto-closing pairs, comment + indent rules | VS Code (via the extension below) |
| `vscode/package.json` | Stub language extension manifest | `code --install-extension editors/vscode` |
| `vim/ftdetect/quasi.vim` | Attach `filetype=quasi` to `*.quasi` | Vim/Neovim |
| `vim/syntax/quasi.vim` | Minimal syntax highlighting (same vocabulary) | Vim/Neovim |
| `examples/demo.quasi` | One-file tour of the highlighted syntax | open to eyeball the highlighting |

## Install

- **VS Code** — from the repo root:
  `code --install-extension editors/vscode`
  (or launch with `--extensionDevelopmentPath=editors/vscode` while
  iterating). The manifest references the shared assets one level up
  (`../quasi.tmLanguage.json`, `../quasi.language-configuration.json`);
  when packaging with `vsce` for publication, copy those two files into
  the extension folder (e.g. `syntaxes/`) and update the paths.
- **Vim/Neovim** — copy or symlink `editors/vim` into `~/.vim`
  (`syntax/` and `ftdetect/` subtrees), or let your plugin manager do it.
- **Sublime / other TextMate-family editors** — point the editor at
  `quasi.tmLanguage.json` (Sublime loads `.tmLanguage.json` natively);
  associate the `quasi` file extension with the `source.quasi` scope.

## What the highlighting covers

Vocabulary is grounded in docs/03-language-design.md §8/§10a,
docs/10-pseudocode.md, and guides/11-style.md:

- **Comments** — `//` code, `///` docs (no `/* */` in quasi), `#` for
  package-manifest comments.
- **Strings** — double-quoted with `$name` / `${expr}` interpolation,
  raw `r"..."` (never escapes), triple-quoted `"""..."""`, char literals
  `'a'` / `'💡'`.
- **Numbers** — decimal/hex/float and duration literals (`5min`, `1h30min`).
- **Attributes** — `#[total]`, `#![dialect(contracted)]`, `@derive(...)`,
  `@ffi`, `@export`, `@nan`, `@newtype(...)`; dialect names
  (`quick`/`contracted`/`proved`) get their own scope.
- **Keywords** — declaration (`pub fn struct enum trait impl service layer
  test const let type use ...`), control (`if for match race parallel
  defer errdefer fail catch ...`), and clause zones (`intend requires
  ensures needs fails provide laws task cache on_fail ...`).
- **Types & variants** — primitives (`u64 str bool ...`), capitalized
  type/service names, and variant shorthand `.Some(x)` / `.Primary`.
- **Operators** — `->`, `=>`, `..` / `..=`, `?` / `??` (error propagation),
  comparison/math/logical operators, member dots.
- **Manifests** — `[deps]`-style section headers in `package.quasi`.

## Status & next steps

These are **phase-0 stubs**: keyword/scope-level highlighting only — no
snippets, no themes, no semantic intelligence. Natural follow-ups (not
blocking phase 0):

- wire the grammar into `crates/quasi-lsp/` for completion/hover via LSP;
- a tree-sitter grammar for editor-agnostic tooling;
- publish the VS Code stub via `vsce` (see packaging note above);
- snippet sets for the clause zones and the canonical 8-task patterns.
