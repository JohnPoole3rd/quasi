;;; quasi-mode.el --- Minimal major mode for Quasi (.quasi) files  -*- lexical-binding: t; -*-

;; Copyright (c) 2026 The Quasi authors

;; SPDX-License-Identifier: GPL-3.0-or-later

;; This file is part of quasi.  Project code is GPL-3.0-or-later
;; (see the repository LICENSE).

;;; Commentary:

;; A minimal Emacs major-mode stub for Quasi source files.  The
;; vocabulary mirrors the spec (docs/03-language-design.md, full syntax
;; reference in docs/10-pseudocode.md) and the shared editor assets in
;; editors/ (quasi.tmLanguage.json, editors/vim/syntax/quasi.vim) so the
;; Emacs, TextMate, and Vim front ends stay consistent.
;;
;; Scope of this phase-0 stub: font-lock highlighting of keywords and
;; comment syntax, plus the basics that make the mode usable:
;;
;; - Comments: "//" line comments; "///" doc comments (docs/03 §8: no
;;   "/* */" in Quasi).  "#" comments are also accepted because
;;   package.quasi manifests use them; like the TextMate grammar, the
;;   "#" rule is permissive about placement by design.
;; - Attributes and meta forms: "#[...]" / "#![...]" (e.g. #[total],
;;   #![dialect(quick)]) and "@name" forms (e.g. @derive, @newtype).
;; - Keywords, in the groups the grammar distinguishes (docs/10 §2):
;;   declaration kinds + supporting forms, zoned clause keywords
;;   (docs/03 §10a), and control/expression keywords.
;; - Primitive types (docs/03 §2) and capitalized identifiers as
;;   types/modules.
;; - Basic string and number highlighting.
;;
;; Usage:
;;
;;   (add-to-list 'load-path "/path/to/quasi/editors/emacs")
;;   (require 'quasi-mode)
;;
;; or byte-compile this file and put the result on your "load-path".
;; Loading the library wires "*.quasi" (sources and package.quasi
;; manifests) into "auto-mode-alist".
;;
;; Known stub limits (phase 0): no indentation engine beyond
;; "prog-mode" defaults, no dedicated rules for triple-quoted or raw
;; strings spanning lines, no imenu, no snippets, no custom syntax
;; table.  Face mapping: declarations/control -> keyword, clauses ->
;; constant (stable zone vocabulary), primitives -> builtin,
;; capitalized types -> type, attributes/meta -> preprocessor.

;;; Code:

(require 'prog-mode)

(defgroup quasi nil
  "Support for the Quasi programming language."
  :group 'languages
  :prefix "quasi-")

(defconst quasi-mode--declaration-keywords
  '("fn" "pub" "struct" "enum" "trait" "type" "const" "axiom" "service"
    "test" "macro" "policy" "embed" "refactor" "resource" "schedule" "env"
    "impl" "layer" "plugin" "tenant" "boundary" "use" "domain" "rel")
  "Declaration kinds and supporting forms (docs/10 §2).
`schedule' doubles as a clause keyword (docs/03 §10a); it is listed
here only, so the declaration face wins at clause positions.")

(defconst quasi-mode--clause-keywords
  '("intend" "requires" "ensures" "cache" "task" "needs" "fails"
    "on_fail" "provide" "laws" "focus" "temporal" "ghost" "where")
  "Zoned clause keywords (docs/03 §10a; `schedule' is in the
declaration list to avoid a duplicate).")

(defconst quasi-mode--expression-keywords
  '("let" "mut" "if" "else" "for" "while" "match" "is" "in" "return"
    "assert" "defer" "catch" "self" "Self" "result")
  "Control/expression keywords and Quasi-special bindings.
`result' is the contract result binding of `ensures' (docs/03 §5);
`mut' is the single mutation marker (docs/10 §2 Bindings).")

(defconst quasi-mode--primitive-types
  '("bool" "u8" "u16" "u32" "u64" "u128"
    "i8" "i16" "i32" "i64" "i128" "f32" "f64" "str" "char" "void")
  "Primitive types (docs/03 §2).")

(defconst quasi-mode-font-lock-keywords
  `(;; Attributes and meta forms: #[total], #![dialect(quick)], @derive.
    ("#[!]?\\[[^]\n]*\\]" font-lock-preprocessor-face)
    ("@[a-zA-Z_][a-zA-Z0-9_]*" font-lock-preprocessor-face)
    ;; Comments: "///" doc comments must be tried before generic "//"
    ;; comments; "#" covers package.quasi manifests (permissive, by
    ;; design — same stance as the TextMate grammar).
    ("///.*" font-lock-doc-face)
    ("//.*" font-lock-comment-face)
    ("#.*" font-lock-comment-face)
    ;; Keyword groups (order among them matters: first match wins).
    ;; `t t' = non-capturing group + whole-word boundaries.
    ,(list (regexp-opt quasi-mode--declaration-keywords t t)
           font-lock-keyword-face)
    ,(list (regexp-opt quasi-mode--clause-keywords t t)
           font-lock-constant-face)
    ,(list (regexp-opt quasi-mode--expression-keywords t t)
           font-lock-keyword-face)
    ,(list (regexp-opt quasi-mode--primitive-types t t)
           font-lock-builtin-face)
    ;; Capitalized identifiers read as types/modules (e.g. "Month",
    ;; "Ordering"); permissive, like the TextMate grammar.
    ("\\_<[A-Z][A-Za-z0-9_]*\\_>" font-lock-type-face)
    ;; Strings: double-quoted with backslash escapes; covers plain,
    ;; interpolated ("$name", "${expr}"), raw (r"..."), and the first
    ;; line of triple-quoted strings (stub scope).
    ("\"\\\\(?:[^\"\\\\\n]\\|\\\\.\\)*\"" font-lock-string-face)
    ;; Numbers: integers with underscores, optional decimal part.
    ;; Duration literals (5min, 1h30min) highlight their leading
    ;; number only (stub scope).
    ("\\_<[0-9][0-9_]*\\(?:\\.[0-9][0-9_]*\\)?\\_>"
     font-lock-constant-face))
  "Font-lock keywords for `quasi-mode'.")

;;;###autoload
(define-derived-mode quasi-mode prog-mode "Quasi"
  "Major mode for editing Quasi source files.

Quasi is a Rust-adjacent language with zoned clauses and contracts
(see docs/03-language-design.md).  This is a phase-0 stub: keyword
and comment highlighting on top of `prog-mode', 4-space indentation
matching the repository .editorconfig."
  :group 'quasi
  ;; Comment syntax: "//" and "///" only (no "/* */", docs/03 §8).
  ;; "comment-start-skip" accepts both forms for comment-indent.
  (setq-local comment-start "//")
  (setq-local comment-end "")
  (setq-local comment-start-skip "//+\\s *")
  ;; 4-space code indentation (repository .editorconfig convention).
  (setq-local tab-width 4)
  (setq-local indent-tabs-mode nil)
  (setq-local font-lock-defaults '(quasi-mode-font-lock-keywords)))

;; Wire "*.quasi" (sources and package.quasi manifests) to `quasi-mode'
;; when this library is loaded (via `require' in your init, or the
;; autoload above once something references the mode).
(add-to-list 'auto-mode-alist '("\\.quasi\\'" . quasi-mode))

(provide 'quasi-mode)
;;; quasi-mode.el ends here
