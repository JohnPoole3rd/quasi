// quasi-sig.rs — stage-0 signature-file generator for the quasi-sig v1 format.
//
// Implements the file grammar in `guides/16-signature-files.md`: one line
// record per item, fixed field order, omit-empty, grep-friendly. Records are
// derived from Quasi *source declarations* (the stage-0 precursor of deriving
// from the store/HIR — see docs/05-agent-workflow.md and docs/06).
//
// Single file, std-only. Build with:
//     rustc -O -o quasi-sig quasi-sig.rs
//
// Usage:
//     quasi-sig [--package DIR] [--out FILE | --stdout]
//               [--embed TAG --doc FILE] [--help]
//
//   --package DIR   package root (contains package.quasi + src/). Default "."
//   --out FILE      write the .sig here. Default "<package>/<pkg>.sig"
//   --stdout        print to stdout instead of writing a file
//   --embed TAG     also embed the records into a markdown doc (needs --doc)
//   --doc FILE      markdown file to embed into (used with --embed)
//
// Deterministic: files are walked in sorted order, records keep declaration
// order, so re-running on unchanged input is byte-identical.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------------------
// Vocabulary (guides/16-signature-files.md "File grammar")
// ---------------------------------------------------------------------------

// The 16 base kinds + supporting forms named by the format spec
// (guides/16-signature-files.md "File grammar"): 16 base (fn, struct, enum,
// trait, type, const, axiom, service, test, macro, policy, embed, refactor,
// resource, schedule, env) + supporting (impl, layer, use, plugin, tenant,
// boundary, model).
const KINDS: [&str; 23] = [
    "fn", "struct", "enum", "trait", "type", "const", "axiom", "service", "test",
    "macro", "policy", "embed", "refactor", "resource", "schedule", "env",
    "impl", "layer", "use", "plugin", "tenant", "boundary", "model",
];

// Clause keywords from the zoned `fn` clause order (docs/03-language-design.md
// §10a). `laws` is a clause for trait/service items.
const CLAUSE_KEYWORDS: [&str; 10] = [
    "intend", "requires", "ensures", "schedule", "cache", "task", "needs",
    "fails", "on_fail", "laws",
];

// ---------------------------------------------------------------------------
// Record model
// ---------------------------------------------------------------------------

#[derive(Default, Clone)]
struct Record {
    kind: String,
    name: String,
    module: String,
    is_test: bool,
    sig: String,
    needs: Vec<String>,
    fails: Vec<String>,
    requires: Option<String>,
    ensures: Option<String>,
    laws: Vec<String>,
    tier: Option<String>,
    docs: Option<String>,
    doubles: Vec<String>,
    since: Option<String>,
}

impl Record {
    /// Dotted item path. `test` items use their string name and `use` items
    /// the imported dotted path exactly as written — an import references
    /// its target, not the importing module (format spec).
    fn item_path(&self) -> String {
        if self.is_test || self.kind == "use" {
            self.name.clone()
        } else if self.module.is_empty() {
            self.name.clone()
        } else {
            format!("{}.{}", self.module, self.name)
        }
    }

    /// Field lines in the spec's fixed order; empty fields are omitted.
    fn field_lines(&self) -> Vec<String> {
        let mut out = Vec::new();
        out.push(format!("item {} {}", self.kind, self.item_path()));
        out.push(format!("sig  {}", self.sig));
        if !self.needs.is_empty() {
            out.push(format!("needs {}", self.needs.join(", ")));
        }
        if !self.fails.is_empty() {
            out.push(format!("fails {}", self.fails.join(", ")));
        }
        if let Some(r) = &self.requires {
            out.extend(wrap_field("requires", r, 80));
        }
        if let Some(e) = &self.ensures {
            out.extend(wrap_field("ensures", e, 80));
        }
        if !self.laws.is_empty() {
            out.push(format!("laws {}", self.laws.join(", ")));
        }
        if let Some(t) = &self.tier {
            out.push(format!("tier {}", t));
        }
        if let Some(d) = &self.docs {
            out.push(format!("docs {}", d));
        }
        // `double` is repeatable and, per the spec, service items only.
        if self.kind == "service" {
            for d in &self.doubles {
                out.push(format!("double {}", d));
            }
        }
        if let Some(s) = &self.since {
            out.push(format!("since {}", s));
        }
        out
    }
}

// ---------------------------------------------------------------------------
// Tokenizer
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
enum TokKind {
    Word,
    Punct,
    Str,
    Comment,
    Attr,
    Eol,
}

#[derive(Clone, Debug)]
struct Tok {
    kind: TokKind,
    /// Semantic text: identifier/operator for Word/Punct, inner content for
    /// Str/Attr, full literal (with `//` slashes) for Comment.
    text: String,
    /// Byte offset of the token's original span in the source.
    off: usize,
    end: usize,
}

fn tokenize(src: &str) -> Vec<Tok> {
    let chars: Vec<char> = src.chars().collect();
    // byte offset per char index
    let mut offs: Vec<usize> = Vec::with_capacity(chars.len());
    let mut b = 0usize;
    for &c in &chars {
        offs.push(b);
        b += c.len_utf8();
    }

    let mut toks: Vec<Tok> = Vec::new();
    let mut i = 0usize;
    let word_chars = |c: char| c.is_alphanumeric() || c == '_';

    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            let start = offs[i];
            toks.push(Tok { kind: TokKind::Eol, text: "\n".to_string(), off: start, end: start + 1 });
            i += 1;
            continue;
        }
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        let start = offs[i];

        // line comment (// or ///)
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            let mut j = i + 2;
            let mut text = String::from("//");
            // capture leading extra slashes (/// => doc comment)
            while j < chars.len() && chars[j] == '/' {
                text.push('/');
                j += 1;
            }
            // rest of the line
            while j < chars.len() && chars[j] != '\n' {
                text.push(chars[j]);
                j += 1;
            }
            toks.push(Tok { kind: TokKind::Comment, text, off: start, end: offs[j.min(chars.len() - 1)] + chars[j.min(chars.len() - 1)].len_utf8() });
            i = j;
            continue;
        }

        // attribute #[...]
        if c == '#' && i + 1 < chars.len() && chars[i + 1] == '[' {
            let mut j = i + 2;
            let mut depth = 1usize;
            let text_start = j;
            while j < chars.len() && depth > 0 {
                if chars[j] == '[' {
                    depth += 1;
                } else if chars[j] == ']' {
                    depth -= 1;
                }
                j += 1;
            }
            let text: String = chars[text_start..j.saturating_sub(1)].iter().collect();
            toks.push(Tok { kind: TokKind::Attr, text: text.trim().to_string(), off: start, end: offs[(j - 1).min(chars.len() - 1)] + chars[(j - 1).min(chars.len() - 1)].len_utf8() });
            i = j;
            continue;
        }

        // string literal "..."
        if c == '"' {
            let mut j = i + 1;
            let mut s = String::new();
            let mut esc = false;
            while j < chars.len() && chars[j] != '"' {
                if esc {
                    s.push(chars[j]);
                    esc = false;
                } else if chars[j] == '\\' {
                    esc = true;
                } else {
                    s.push(chars[j]);
                }
                j += 1;
            }
            if j < chars.len() {
                j += 1; // closing quote
            }
            let end_idx = j.saturating_sub(1).min(chars.len() - 1);
            toks.push(Tok { kind: TokKind::Str, text: s, off: start, end: offs[end_idx] + chars[end_idx].len_utf8() });
            i = j;
            continue;
        }

        // word
        if word_chars(c) {
            let mut j = i;
            while j < chars.len() && word_chars(chars[j]) {
                j += 1;
            }
            let text: String = chars[i..j].iter().collect();
            let end_idx = (j - 1).min(chars.len() - 1);
            toks.push(Tok { kind: TokKind::Word, text, off: start, end: offs[end_idx] + chars[end_idx].len_utf8() });
            i = j;
            continue;
        }

        // single punctuation
        let end_idx = i.min(chars.len() - 1);
        toks.push(Tok { kind: TokKind::Punct, text: c.to_string(), off: start, end: offs[end_idx] + chars[end_idx].len_utf8() });
        i += 1;
    }
    toks
}

// ---------------------------------------------------------------------------
// Parser (token stream -> records)
// ---------------------------------------------------------------------------

fn parse_tier_comment(text: &str) -> Option<String> {
    // Accept `// tier 3` / `// tier 3: ...` leading-comment convention.
    // Format spec: `tier <1-5>` — other values are not tier declarations.
    let body = text.trim_start_matches('/').trim();
    let mut it = body.split_whitespace();
    if it.next()? == "tier" {
        if let Some(n) = it.next() {
            let n = n.trim_end_matches(':');
            if matches!(n, "1" | "2" | "3" | "4" | "5") {
                return Some(n.to_string());
            }
        }
    }
    None
}

fn attr_inner(text: &str) -> Option<String> {
    // "tier(3)" -> Some("3"); inner = between first '(' and last ')'.
    // One layer of surrounding double quotes is stripped, so
    // `#[since("0.1.0")]` yields the bare version `0.1.0`.
    let open = text.find('(')?;
    let close = text.rfind(')')?;
    let inner = if close > open {
        text[open + 1..close].trim()
    } else {
        text[open + 1..].trim()
    };
    let unquoted = if inner.len() >= 2 && inner.starts_with('"') && inner.ends_with('"') {
        &inner[1..inner.len() - 1]
    } else {
        inner
    };
    Some(unquoted.to_string())
}

fn apply_attr(attr: &str, rec: &mut Record) {
    let head = attr.split('(').next().unwrap_or(attr).trim();
    match head {
        "tier" => {
            // Format spec: `tier <1-5>` — ignore out-of-range values so the
            // emitted file always matches the grammar.
            if let Some(v) = attr_inner(attr) {
                if matches!(v.as_str(), "1" | "2" | "3" | "4" | "5") {
                    rec.tier = Some(v);
                }
            }
        }
        "since" => {
            if let Some(v) = attr_inner(attr) {
                rec.since = Some(v);
            }
        }
        "double" => {
            // `#[double(name)]` takes the written name; bare `#[double]`
            // defaults to the item's own path (the marked item *is* the
            // deterministic double).
            let v = attr_inner(attr).unwrap_or_else(|| rec.item_path());
            rec.doubles.push(v);
        }
        _ => {} // role/perf/safety/quality/evolve: not sig fields
    }
}

/// Strip one layer of surrounding braces and collapse internal whitespace.
fn strip_braces_collapse(s: &str) -> String {
    let t = s.trim();
    let inner = if t.starts_with('{') && t.ends_with('}') && t.len() >= 2 {
        t[1..t.len() - 1].trim()
    } else {
        t
    };
    collapse_ws(inner)
}

fn collapse_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut last_space = false;
    for c in s.chars() {
        if c.is_whitespace() {
            if !last_space {
                out.push(' ');
                last_space = true;
            }
        } else {
            out.push(c);
            last_space = false;
        }
    }
    out.trim().to_string()
}

/// Canonical spacing for a collapsed sig line: drop a trailing comma before
/// a closing brace (`{ a, b, }` → `{ a, b }`), the way the formatter would
/// write it. Double-quoted regions are passed through untouched.
fn normalize_sig_spacing(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut in_str = false;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if in_str {
            out.push(c);
            if c == '\\' && i + 1 < chars.len() {
                out.push(chars[i + 1]);
                i += 2;
                continue;
            }
            if c == '"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if c == '"' {
            in_str = true;
            out.push(c);
            i += 1;
            continue;
        }
        if c == ',' {
            let mut j = i + 1;
            while j < chars.len() && chars[j] == ' ' {
                j += 1;
            }
            if j < chars.len() && chars[j] == '}' {
                i += 1; // drop the trailing comma
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    out
}

fn split_list(s: &str) -> Vec<String> {
    s.split(',')
        .map(|x| collapse_ws(x))
        .filter(|x| !x.is_empty())
        .collect()
}

fn apply_clause(name: &str, raw_value: &str, rec: &mut Record) {
    // Strip `//` comments first (same rule as sig headers), then unwrap the
    // brace form and collapse whitespace.
    let val = strip_braces_collapse(&strip_line_comments(raw_value));
    match name {
        "needs" => rec.needs = split_list(&val),
        "fails" => rec.fails = split_list(&val),
        "requires" => {
            if !val.is_empty() {
                rec.requires = Some(val);
            }
        }
        "ensures" => {
            if !val.is_empty() {
                rec.ensures = Some(val);
            }
        }
        "laws" => rec.laws = split_list(&val),
        // intend/schedule/cache/task/on_fail: not sig fields (format spec)
        _ => {}
    }
}

/// Strip `//` line comments outside double-quoted strings. Each removed
/// comment becomes a single space so adjacent tokens stay separated.
fn strip_line_comments(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_str = false;
    let mut esc = false;
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if in_str {
            out.push(c);
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                in_str = false;
            }
            i += 1;
        } else if c == '"' {
            in_str = true;
            out.push(c);
            i += 1;
        } else if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            out.push(' ');
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// Column (in chars) of the first non-blank character on the line containing
/// byte offset `off` — the indentation heuristic for clause zones.
fn line_indent(src: &str, off: usize) -> usize {
    let line_start = src[..off.min(src.len())].rfind('\n').map(|p| p + 1).unwrap_or(0);
    src[line_start..off.min(src.len())].chars().take_while(|c| *c == ' ' || *c == '\t').count()
}

/// Does a clause keyword at `t_off` belong to the declaration starting at
/// `decl_start_off` (rather than to its enclosing container body)? Yes when
/// the declaration is top-level, the keyword sits on the header's own line
/// (the one-line method form `fn put(...) -> void fails { E }`), or it is
/// indented deeper than the declaration start.
fn clause_belongs_to_decl(
    src: &str,
    decl_start_off: usize,
    decl_indent: usize,
    t_off: usize,
    in_container_body: bool,
) -> bool {
    !in_container_body
        || !src[decl_start_off..t_off.min(src.len())].contains('\n')
        || line_indent(src, t_off) > decl_indent
}

/// Accumulates one clause at a time: keyword, optional bare value, or a
/// `{ ... }` brace value. `commit` pushes the finished clause (raw source
/// slice) onto the output list and resets for the next one.
#[derive(Default)]
struct ClauseAcc {
    cur: Option<(String, String)>,
    value_start: Option<usize>,
    value_end: usize,
    in_brace: bool,
    brace_depth: i32,
    clause_done: bool,
    bare_value_seen: bool,
}

impl ClauseAcc {
    /// Commit the in-progress clause (if any) and reset for a new one.
    fn commit(&mut self, src: &str, out: &mut Vec<(String, String)>) {
        if let Some((n, v)) = self.cur.take() {
            let raw = match self.value_start {
                Some(vs) => src[vs..self.value_end].to_string(),
                None => v,
            };
            out.push((n, raw));
        }
        self.value_start = None;
        self.value_end = 0;
        self.in_brace = false;
        self.brace_depth = 0;
        self.clause_done = false;
        self.bare_value_seen = false;
    }

    /// Commit any in-progress clause, then start a new one named `name`.
    fn start(&mut self, src: &str, out: &mut Vec<(String, String)>, name: &str) {
        self.commit(src, out);
        self.cur = Some((name.to_string(), String::new()));
    }
}

/// A body-level clause (e.g., a trait's `needs`/`laws` written directly in
/// the body rather than attached to a nested declaration). Tracks the same
/// bare-value vs `{ ... }` value shapes as ClauseAcc, but applies straight
/// onto the container record.
#[derive(Default)]
struct BodyClause {
    name: String,
    /// Byte offset where the clause value starts (None = not started).
    value_start: Option<usize>,
    in_brace: bool,
    brace_depth: i32,
    value_end: usize,
}

/// Does a declaration start at token `i`? `[pub] <KIND> <name>` — the same
/// shape check the body scan (phase 2) uses. Used to stop a bare clause
/// value before the next declaration begins.
fn decl_start_at(toks: &[Tok], i: usize) -> bool {
    let mut j = i;
    if j < toks.len() && toks[j].kind == TokKind::Word && toks[j].text == "pub" {
        j += 1;
    }
    j < toks.len()
        && toks[j].kind == TokKind::Word
        && KINDS.contains(&toks[j].text.as_str())
        && j + 1 < toks.len()
        && (toks[j + 1].kind == TokKind::Word || toks[j + 1].kind == TokKind::Str)
}

/// Parse one declaration beginning at `start` (the `pub`/keyword token).
///
/// Returns the record, its nested child records (declared inside a container
/// body — `trait`/`service`/`impl`/`layer`/...), and the index of the first
/// token after the declaration.
///
/// Grammar handled (docs/10-pseudocode.md §1–2, §10a clause zones):
/// `[attributes] keyword name [signature] [clauses] { body }`
/// - The sig header ends at the first clause keyword or body `{` (depth 0),
///   or — for line-oriented forms (`const`/`type`/`axiom`, braceless decls) —
///   at end of line; clauses/body may still follow on later lines.
/// - Inside a body: nested `keyword name` declarations become child records
///   (dotted paths under the parent's item path); bare clause keywords
///   written directly in the body (a trait's `needs`/`laws`) become the
///   container record's clauses.
/// - `//` comments are stripped from sig headers and clause values.
fn parse_decl(
    src: &str,
    toks: &[Tok],
    start: usize,
    module: &str,
    docs: &[String],
    attrs: &[String],
    tier_comment: Option<&str>,
    in_container_body: bool,
) -> (Record, Vec<Record>, usize) {
    // kind + name (optional `pub` before the keyword)
    let mut idx = start;
    if toks[idx].kind == TokKind::Word && toks[idx].text == "pub" {
        idx += 1;
    }
    let kind = toks[idx].text.clone();
    idx += 1;
    let mut name = if toks[idx].kind == TokKind::Str {
        format!("\"{}\"", toks[idx].text)
    } else {
        toks[idx].text.clone()
    };
    // Dotted-name continuation (`layer Name.Live: Name { ... }`, §2): the
    // loop inspects the tokens *after* the current name segment.
    while idx + 2 < toks.len()
        && toks[idx + 1].kind == TokKind::Punct
        && toks[idx + 1].text == "."
        && toks[idx + 2].kind == TokKind::Word
    {
        name.push('.');
        name.push_str(&toks[idx + 2].text);
        idx += 2;
    }
    idx += 1; // past the name (and any dotted continuations)

    let mut rec = Record::default();
    rec.kind = kind.clone();
    rec.name = name;
    rec.module = module.to_string();
    rec.is_test = kind == "test";
    if !docs.is_empty() {
        rec.docs = Some(docs.join(" "));
    }
    for a in attrs {
        apply_attr(a, &mut rec);
    }
    if rec.tier.is_none() {
        if let Some(t) = tier_comment {
            rec.tier = Some(t.to_string());
        }
    }

    let decl_start_off = toks[start].off;
    let decl_indent = line_indent(src, decl_start_off);
    let mut header_end_off: Option<usize> = None;
    let mut body_end_off: Option<usize> = None;
    let mut children: Vec<Record> = Vec::new();
    let mut i = idx;
    let mut depth = 0i32; // ()/[] nesting within the header signature
    let mut phase = 0u8; // 0 header, 1 clause, 2 body, 3 pending (post-header)
    let mut body_depth = 0i32;
    let mut clauses: Vec<(String, String)> = Vec::new();
    let mut acc = ClauseAcc::default();
    // body-level doc/attr accumulation (for nested decls inside a body)
    let mut body_docs: Vec<String> = Vec::new();
    let mut body_attrs: Vec<String> = Vec::new();
    let mut body_tier: Option<String> = None;
    // body-level clause accumulation (trait `needs`/`laws` written directly
    // in the body, not attached to a nested decl)
    let mut body_clause: Option<BodyClause> = None;

    while i < toks.len() {
        let t = &toks[i];
        match phase {
            0 => {
                // Header: attributes were consumed by the caller; collect
                // signature tokens until a clause keyword, a body `{`, or a
                // line-oriented end.
                match t.kind {
                    TokKind::Word
                        if depth == 0 && CLAUSE_KEYWORDS.contains(&t.text.as_str()) =>
                    {
                        header_end_off = Some(t.off);
                        if clause_belongs_to_decl(
                            src,
                            decl_start_off,
                            decl_indent,
                            t.off,
                            in_container_body,
                        ) {
                            acc.start(src, &mut clauses, &t.text);
                            phase = 1;
                        } else {
                            // Clause at container indent: belongs to the
                            // container, not this decl — do not consume.
                            break;
                        }
                    }
                    TokKind::Punct if t.text == "{" && depth == 0 => {
                        header_end_off = Some(t.off);
                        phase = 2;
                        body_depth = 1;
                    }
                    TokKind::Punct if t.text == "(" || t.text == "[" => {
                        depth += 1;
                    }
                    TokKind::Punct if t.text == ")" || t.text == "]" => {
                        depth -= 1;
                    }
                    TokKind::Eol if depth == 0 => {
                        // Line-oriented header end (e.g. `pub const X: u64 = 1`,
                        // `pub type T : u64 where ...`): clauses/body may still
                        // follow on later lines.
                        header_end_off = Some(t.off);
                        phase = 3;
                    }
                    _ => {}
                }
                i += 1;
            }
            1 => {
                // Clause: keyword, then a bare value or a `{ ... }` value.
                if !acc.in_brace && !acc.clause_done {
                    match t.kind {
                        TokKind::Punct if t.text == "}" => {
                            // The enclosing body's closing brace ends this
                            // declaration; a bare clause value stops before
                            // it.
                            break;
                        }
                        TokKind::Punct if t.text == "{" => {
                            if acc.bare_value_seen {
                                // `clause bare-value { body }` — the `{` opens
                                // the body, not a clause value.
                                acc.commit(src, &mut clauses);
                                phase = 2;
                                body_depth = 1;
                            } else {
                                acc.value_start = Some(t.off);
                                acc.value_end = t.end;
                                acc.in_brace = true;
                                acc.brace_depth = 1;
                            }
                        }
                        TokKind::Word if CLAUSE_KEYWORDS.contains(&t.text.as_str()) => {
                            if clause_belongs_to_decl(
                                src,
                                decl_start_off,
                                decl_indent,
                                t.off,
                                in_container_body,
                            ) {
                                acc.start(src, &mut clauses, &t.text);
                            } else {
                                // Container-level clause: do not consume.
                                break;
                            }
                        }
                        TokKind::Word if decl_start_at(toks, i) => {
                            // The next declaration begins; the bare clause
                            // value ends before it.
                            break;
                        }
                        TokKind::Eol => {
                            // bare clause values may span lines
                            if acc.value_start.is_some() {
                                acc.value_end = t.end;
                            }
                        }
                        _ => {
                            if acc.value_start.is_none() {
                                acc.value_start = Some(t.off);
                            }
                            acc.value_end = t.end;
                            acc.bare_value_seen = true;
                        }
                    }
                } else if acc.in_brace {
                    match t.kind {
                        TokKind::Punct if t.text == "{" => {
                            acc.brace_depth += 1;
                            acc.value_end = t.end;
                        }
                        TokKind::Punct if t.text == "}" => {
                            acc.brace_depth -= 1;
                            acc.value_end = t.end;
                            if acc.brace_depth == 0 {
                                acc.in_brace = false;
                                acc.clause_done = true;
                            }
                        }
                        _ => {
                            acc.value_end = t.end;
                        }
                    }
                } else {
                    // clause_done: next clause, a body `{`, or end of decl.
                    match t.kind {
                        TokKind::Word if CLAUSE_KEYWORDS.contains(&t.text.as_str()) => {
                            if clause_belongs_to_decl(
                                src,
                                decl_start_off,
                                decl_indent,
                                t.off,
                                in_container_body,
                            ) {
                                acc.start(src, &mut clauses, &t.text);
                            } else {
                                // Container-level clause: do not consume.
                                break;
                            }
                        }
                        TokKind::Punct if t.text == "{" => {
                            acc.commit(src, &mut clauses);
                            phase = 2;
                            body_depth = 1;
                        }
                        TokKind::Eol => {} // stay
                        _ => break, // next declaration content — do not consume
                    }
                }
                i += 1;
            }
            2 => {
                // Body: skip content until balanced, picking out nested
                // declarations and body-level clauses (a trait's `needs`/
                // `laws` written directly in the body).
                let mut skip_generic = false;
                if let Some(bc) = body_clause.as_mut() {
                    match t.kind {
                        TokKind::Punct if t.text == "{" => {
                            // `{` opens a brace clause value (or nests one).
                            if bc.value_start.is_none() {
                                bc.value_start = Some(t.off);
                            }
                            bc.in_brace = true;
                            bc.brace_depth += 1;
                            bc.value_end = t.end;
                            skip_generic = true;
                        }
                        TokKind::Punct if t.text == "}" => {
                            if bc.in_brace {
                                // Closing a brace inside the clause value; at
                                // depth 1 this closes the value itself and
                                // flushes the clause. (Only `{`/`}` affect
                                // depth — commas and other punct do not.)
                                bc.brace_depth -= 1;
                                bc.value_end = t.end;
                                if bc.brace_depth == 0 {
                                    let raw = src[bc.value_start.unwrap_or(bc.value_end)..bc.value_end].to_string();
                                    let name = bc.name.clone();
                                    apply_clause(&name, &raw, &mut rec);
                                    body_clause = None;
                                }
                                skip_generic = true;
                            } else {
                                // A bare clause ended by the body's closing
                                // brace: flush it, then let the generic arm
                                // close the body (skip_generic stays false on
                                // purpose).
                                if bc.value_start.is_some() {
                                    let raw = src[bc.value_start.unwrap_or(bc.value_end)..bc.value_end].to_string();
                                    let name = bc.name.clone();
                                    apply_clause(&name, &raw, &mut rec);
                                }
                                body_clause = None;
                            }
                        }
                        TokKind::Punct if bc.in_brace => {
                            // Other punctuation inside a brace clause value
                            // (commas, etc.): extend the value span, depth
                            // unchanged.
                            bc.value_end = t.end;
                            skip_generic = true;
                        }
                        TokKind::Punct => {
                            // Bare clause value: accumulate the span, depth
                            // unchanged.
                            if bc.value_start.is_none() {
                                bc.value_start = Some(t.off);
                            }
                            bc.value_end = t.end;
                            skip_generic = true;
                        }
                        TokKind::Eol if !bc.in_brace && bc.value_start.is_some() => {
                            // bare body-level clause ends at end of line
                            let raw = src[bc.value_start.unwrap_or(bc.value_end)..bc.value_end].to_string();
                            let name = bc.name.clone();
                            apply_clause(&name, &raw, &mut rec);
                            body_clause = None;
                            skip_generic = true;
                        }
                        TokKind::Word
                            if !bc.in_brace && CLAUSE_KEYWORDS.contains(&t.text.as_str()) =>
                        {
                            // a new body-level clause starts; flush this one
                            if bc.value_start.is_some() {
                                let raw = src[bc.value_start.unwrap_or(bc.value_end)..bc.value_end].to_string();
                                let name = bc.name.clone();
                                apply_clause(&name, &raw, &mut rec);
                            }
                            *bc = BodyClause { name: t.text.clone(), ..Default::default() };
                            skip_generic = true;
                        }
                        _ => {
                            if bc.value_start.is_none() {
                                bc.value_start = Some(t.off);
                            }
                            bc.value_end = t.end;
                            skip_generic = true;
                        }
                    }
                }
                if !skip_generic {
                    match t.kind {
                        TokKind::Comment => {
                            if t.text.starts_with("///") {
                                body_docs.push(t.text.trim_start_matches('/').trim().to_string());
                            } else if let Some(tier) = parse_tier_comment(&t.text) {
                                body_tier = Some(tier);
                            }
                        }
                        TokKind::Attr => {
                            body_attrs.push(t.text.clone());
                        }
                        TokKind::Word => {
                            let is_pub = t.text == "pub";
                            let kw_idx = if is_pub { i + 1 } else { i };
                            let is_decl = kw_idx < toks.len()
                                && toks[kw_idx].kind == TokKind::Word
                                && KINDS.contains(&toks[kw_idx].text.as_str())
                                && kw_idx + 1 < toks.len()
                                && (toks[kw_idx + 1].kind == TokKind::Word
                                    || toks[kw_idx + 1].kind == TokKind::Str);
                            let is_field = i + 1 < toks.len()
                                && toks[i + 1].kind == TokKind::Punct
                                && toks[i + 1].text == ":";
                            if is_decl {
                                let child_module = rec.item_path();
                                let (child, grandchildren, next_i) = parse_decl(
                                    src,
                                    toks,
                                    i,
                                    &child_module,
                                    &body_docs,
                                    &body_attrs,
                                    body_tier.as_deref(),
                                    true,
                                );
                                children.push(child);
                                children.extend(grandchildren);
                                body_docs.clear();
                                body_attrs.clear();
                                body_tier = None;
                                i = next_i.saturating_sub(1); // +1 below
                            } else if CLAUSE_KEYWORDS.contains(&t.text.as_str()) && !is_field {
                                // body-level clause (trait `needs`/`laws`)
                                body_clause = Some(BodyClause {
                                    name: t.text.clone(),
                                    ..Default::default()
                                });
                            }
                            // otherwise: expression/statement token — skip
                        }
                        TokKind::Punct => {
                            if t.text == "{" {
                                body_depth += 1;
                            } else if t.text == "}" {
                                body_depth -= 1;
                                if body_depth == 0 {
                                    body_end_off = Some(t.end);
                                    // flush a trailing body-level clause
                                    if let Some(bc) = body_clause.take() {
                                        if let Some(vs) = bc.value_start {
                                            apply_clause(&bc.name, &src[vs..bc.value_end], &mut rec);
                                        }
                                    }
                                    i += 1;
                                    break;
                                }
                            }
                        }
                        _ => {}
                    }
                }
                i += 1;
            }
            _ => {
                // 3 — Pending: the header ended at EOL; clauses or a body may
                // still follow on later lines.
                match t.kind {
                    TokKind::Eol => {} // stay pending
                    TokKind::Word if CLAUSE_KEYWORDS.contains(&t.text.as_str()) => {
                        if clause_belongs_to_decl(
                            src,
                            decl_start_off,
                            decl_indent,
                            t.off,
                            in_container_body,
                        ) {
                            acc.start(src, &mut clauses, &t.text);
                            phase = 1;
                        } else {
                            // same-or-shallower indent inside a container body:
                            // belongs to the container, not this decl.
                            break; // do not consume
                        }
                    }
                    TokKind::Punct if t.text == "{" => {
                        phase = 2;
                        body_depth = 1;
                    }
                    TokKind::Comment if line_indent(src, t.off) > decl_indent => {
                        // An indented doc/tier comment extends this
                        // declaration; stay pending.
                        if t.text.starts_with("///") {
                            let d = t.text.trim_start_matches('/').trim().to_string();
                            rec.docs = Some(match rec.docs.take() {
                                Some(prev) => format!("{} {}", prev, d),
                                None => d,
                            });
                        } else if rec.tier.is_none() {
                            if let Some(tier) = parse_tier_comment(&t.text) {
                                rec.tier = Some(tier);
                            }
                        }
                    }
                    TokKind::Comment => {
                        // At the declaration's own indent: belongs to the
                        // next declaration slot — do not consume.
                        break;
                    }
                    TokKind::Attr if line_indent(src, t.off) > decl_indent => {
                        // An indented attribute extends this declaration.
                        apply_attr(&t.text, &mut rec);
                    }
                    TokKind::Attr => {
                        // At the declaration's own indent: belongs to the
                        // next declaration slot — do not consume.
                        break;
                    }
                    TokKind::Str => {} // stay pending
                    _ => break, // decl complete: no clauses, no body
                }
                i += 1;
            }
        }
    }

    // flush a trailing clause if the stream ended mid-clause
    acc.commit(src, &mut clauses);
    if let Some(bc) = body_clause {
        if let Some(vs) = bc.value_start {
            apply_clause(&bc.name, &src[vs..bc.value_end], &mut rec);
        }
    }

    // Build the canonical sig line from the raw source span: comments
    // stripped, whitespace collapsed. For `struct`/`enum` the kind-specific
    // structure (fields / variants) is part of the type's signature, so the
    // sig span runs through the balanced body — one collapsed line, as the
    // formatter would write the declaration header. Other kinds keep the
    // header-only form; their structure lives in child records / clauses.
    let header_end = header_end_off.unwrap_or_else(|| {
        toks.last().map(|t| t.end).unwrap_or(decl_start_off)
    });
    let sig_end = match rec.kind.as_str() {
        "struct" | "enum" => body_end_off.unwrap_or(header_end),
        _ => header_end,
    };
    let sig_end = sig_end.min(src.len());
    let sig_raw = if sig_end > decl_start_off {
        &src[decl_start_off..sig_end]
    } else {
        ""
    };
    rec.sig = normalize_sig_spacing(&collapse_ws(&strip_line_comments(sig_raw)));

    for (n, raw) in clauses {
        apply_clause(&n, &raw, &mut rec);
    }

    // `double` is a service-only field (format spec): hoist doubles declared
    // on nested members onto the enclosing service record.
    if rec.kind == "service" {
        for child in &children {
            for d in &child.doubles {
                if !rec.doubles.contains(d) {
                    rec.doubles.push(d.clone());
                }
            }
        }
    }

    (rec, children, i)
}

fn parse_file(src: &str, module: &str) -> Vec<Record> {
    let toks = tokenize(src);
    let mut records: Vec<Record> = Vec::new();
    let mut docs: Vec<String> = Vec::new();
    let mut attrs: Vec<String> = Vec::new();
    let mut tier_comment: Option<String> = None;
    let mut i = 0;

    while i < toks.len() {
        let t = &toks[i];
        match t.kind {
            TokKind::Comment => {
                if t.text.starts_with("///") {
                    docs.push(t.text.trim_start_matches('/').trim().to_string());
                } else if let Some(tier) = parse_tier_comment(&t.text) {
                    tier_comment = Some(tier);
                }
                i += 1;
            }
            TokKind::Attr => {
                attrs.push(t.text.clone());
                i += 1;
            }
            TokKind::Word => {
                let mut j = i;
                let has_pub = toks[j].text == "pub";
                if has_pub {
                    j += 1;
                }
                if j < toks.len()
                    && toks[j].kind == TokKind::Word
                    && KINDS.contains(&toks[j].text.as_str())
                {
                    let name_idx = j + 1;
                    let valid_name = name_idx < toks.len()
                        && (toks[name_idx].kind == TokKind::Word
                            || (toks[name_idx].kind == TokKind::Str));
                    if valid_name {
                        let (rec, children, next_i) = parse_decl(
                            src,
                            &toks,
                            i,
                            module,
                            &docs,
                            &attrs,
                            tier_comment.as_deref(),
                            false,
                        );
                        records.push(rec);
                        records.extend(children);
                        // Resume after the whole declaration (body included)
                        // so nested decls are not re-scanned as top-level.
                        i = next_i.max(name_idx + 1);
                        docs.clear();
                        attrs.clear();
                        tier_comment = None;
                        continue;
                    }
                }
                // not a declaration (e.g. `use`, statements): skip the word
                i += 1;
            }
            _ => i += 1,
        }
    }
    records
}

/// Second pass for the `<Service>.<Impl>` layer naming convention
/// (docs/10 §4): attach each marked `layer`'s doubles onto the `service`
/// record in the same module whose name is the layer name's first segment.
/// The format spec restricts the `double` field to service items, so a
/// layer's doubles must land on its service rather than being lost.
fn hoist_layer_doubles(records: &mut [Record]) {
    // Collect the hoist plan first (module, service name, doubles) so the
    // mutation pass below borrows `records` mutably only once.
    let plan: Vec<(String, String, Vec<String>)> = records
        .iter()
        .filter(|rec| rec.kind == "layer")
        .filter_map(|rec| {
            let segs: Vec<&str> = rec.name.split('.').collect();
            if segs.len() < 2 {
                return None; // no `<Service>.<Impl>` shape — nothing to attach to
            }
            Some((rec.module.clone(), segs[0].to_string(), rec.doubles.clone()))
        })
        .collect();
    for (module, service_name, doubles) in plan {
        if let Some(si) = records.iter().position(|s| {
            s.kind == "service" && s.module == module && s.name == service_name
        }) {
            for d in doubles {
                if !records[si].doubles.contains(&d) {
                    records[si].doubles.push(d);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Package walking
// ---------------------------------------------------------------------------

/// Read a top-level `key = value` field from a package.quasi manifest.
/// Comment fragments (`# ...`) are stripped before quote trimming, so
/// `quasi = "1.0"  # pin` yields `1.0` (not `1.0"`).
fn manifest_value(content: &str, key: &str) -> Option<String> {
    for line in content.lines() {
        let l = line.trim();
        if l.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = l.split_once('=') {
            if k.trim() == key {
                let val = v.split('#').next().unwrap_or("").trim();
                let val = val.trim_matches('"');
                if !val.is_empty() {
                    return Some(val.to_string());
                }
            }
        }
    }
    None
}

fn package_name(pkg_dir: &Path) -> String {
    let manifest = pkg_dir.join("package.quasi");
    if let Ok(content) = fs::read_to_string(&manifest) {
        if let Some(name) = manifest_value(&content, "name") {
            return name;
        }
    }
    pkg_dir
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "package".to_string())
}

fn quasi_version(pkg_dir: &Path) -> Option<String> {
    let manifest = pkg_dir.join("package.quasi");
    let content = fs::read_to_string(&manifest).ok()?;
    manifest_value(&content, "quasi")
}

fn collect_quasi_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            Err(_) => continue,
        };
        let mut children: Vec<PathBuf> = Vec::new();
        for entry in entries.flatten() {
            children.push(entry.path());
        }
        children.sort();
        for path in children {
            // Skip dot-prefixed entries (VCS, caches, editor scratch).
            let is_hidden = path
                .file_name()
                .map(|n| n.to_string_lossy().starts_with('.'))
                .unwrap_or(false);
            if is_hidden {
                continue;
            }
            let ft = fs::metadata(&path).ok();
            let is_dir = ft.as_ref().map(|m| m.is_dir()).unwrap_or(false);
            if is_dir {
                stack.push(path);
            } else if path.extension().map(|e| e == "quasi").unwrap_or(false) {
                // package.quasi is the manifest, not a source file.
                if path.file_name().map(|n| n != "package.quasi").unwrap_or(true) {
                    out.push(path);
                }
            }
        }
    }
    out.sort();
    out
}

/// Nearest enclosing package root for a file: the first ancestor (walking up
/// from the file's directory) that holds a `package.quasi`, bounded by
/// `walk_root`. Falls back to `walk_root` when no manifest is found (a
/// package-less tree still gets a deterministic, header-only sig file).
fn package_root_for(file_dir: &Path, walk_root: &Path) -> PathBuf {
    let mut cur = file_dir.to_path_buf();
    loop {
        if cur.join("package.quasi").is_file() {
            return cur;
        }
        if cur == walk_root {
            return walk_root.to_path_buf();
        }
        match cur.parent() {
            Some(p) if p != cur => cur = p.to_path_buf(),
            _ => return walk_root.to_path_buf(),
        }
    }
}

/// Module path for a file relative to its package root (forward-slash `rel`).
/// `src/` is the module root per the docs/10 convention ("`src/page/api.quasi`
/// is `page.api`") — it is not itself a path segment. `lib.quasi`/`mod.quasi`
/// are the package/module surface, so they contribute no stem either.
fn module_path(rel: &str) -> String {
    let no_ext = rel.strip_suffix(".quasi").unwrap_or(rel);
    let mut parts: Vec<&str> = no_ext.split('/').collect();
    if parts.first().map(|s| *s == "src").unwrap_or(false) {
        parts.remove(0);
    }
    let n = parts.len();
    let stem = parts[n - 1];
    let dirs = &parts[..n - 1];
    if stem == "lib" || stem == "mod" {
        dirs.join(".")
    } else if dirs.is_empty() {
        stem.to_string()
    } else {
        format!("{}.{}", dirs.join("."), stem)
    }
}

// ---------------------------------------------------------------------------
// Rendering
// ---------------------------------------------------------------------------

/// Wrap a long field value onto 4-space-indented continuation lines so each
/// line stays within `width` columns (format spec: contracts wrap this way).
/// The first line carries `<key> `; continuation lines carry a 4-space indent.
fn wrap_field(key: &str, value: &str, width: usize) -> Vec<String> {
    let limit = width.max(20);
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    let mut first = true;
    for word in value.split_whitespace() {
        let indent = if first { key.len() + 1 } else { 4 };
        if line.is_empty() {
            line.push_str(word);
        } else if indent + line.chars().count() + 1 + word.chars().count() <= limit {
            line.push(' ');
            line.push_str(word);
        } else {
            let p = if first {
                format!("{} ", key)
            } else {
                String::from("    ")
            };
            out.push(format!("{}{}", p, line));
            line.clear();
            line.push_str(word);
            first = false;
        }
    }
    if !line.is_empty() {
        let p = if out.is_empty() {
            format!("{} ", key)
        } else {
            String::from("    ")
        };
        out.push(format!("{}{}", p, line));
    }
    if out.is_empty() {
        out.push(format!("{} {}", key, value));
    }
    out
}

fn render(pkg: &str, quasi: Option<&str>, records: &[Record]) -> String {
    let mut out = String::new();
    out.push_str("# quasi-sig v1\n");
    out.push_str(&format!(
        "# package: {} — generated by tools/quasi-sig; do not hand-edit (QUASI7010)\n",
        pkg
    ));
    if let Some(q) = quasi {
        out.push_str(&format!("# quasi toolchain: {}\n", q));
    }
    for (n, rec) in records.iter().enumerate() {
        if n > 0 {
            out.push('\n');
        }
        for line in rec.field_lines() {
            out.push_str(&line);
            out.push('\n');
        }
    }
    out
}

fn embed_block(records_block: &str, tag: &str) -> String {
    format!(
        "<!-- BEGIN GENERATED: {} -->\n{}\n<!-- END GENERATED -->\n",
        tag, records_block
    )
}

fn embed_into(doc_path: &Path, tag: &str, records_block: &str) -> std::io::Result<()> {
    let existing = fs::read_to_string(doc_path).unwrap_or_default();
    let begin = format!("<!-- BEGIN GENERATED: {} -->", tag);
    let end = "<!-- END GENERATED -->";
    let block = embed_block(records_block.trim_end(), tag);
    let mut result = String::new();
    if let Some(bi) = existing.find(&begin) {
        if let Some(rel_ei) = existing[bi..].find(end) {
            let ei = bi + rel_ei;
            let after = ei + end.len();
            result.push_str(&existing[..bi]);
            result.push_str(block.trim_end());
            result.push_str(&existing[after..]);
        } else {
            // BEGIN marker present but no END: append the full block.
            result.push_str(&existing);
            if !result.is_empty() && !result.ends_with('\n') {
                result.push('\n');
            }
            result.push_str(&block);
        }
    } else {
        result.push_str(&existing);
        if !result.is_empty() && !result.ends_with('\n') {
            result.push('\n');
        }
        result.push_str(&block);
    }
    if let Some(parent) = doc_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    fs::write(doc_path, result)
}

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------

fn usage() -> String {
    String::from(
        "quasi-sig — signature-file generator (quasi-sig v1)\n\n\
         usage: quasi-sig [options]\n\n\
         options:\n\
         \x20 --package DIR   package root (default: current directory)\n\
         \x20 --out FILE      output .sig path (default: <package>/<pkg>.sig)\n\
         \x20 --stdout        print to stdout instead of writing\n\
         \x20 --embed TAG     embed records into a markdown doc (needs --doc)\n\
         \x20 --doc FILE      markdown file to embed into\n\
         \x20 --help          show this help\n",
    )
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut package = PathBuf::from(".");
    let mut out: Option<PathBuf> = None;
    let mut to_stdout = false;
    let mut embed_tag: Option<String> = None;
    let mut doc: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--package" | "-p" => {
                i += 1;
                if i < args.len() {
                    package = PathBuf::from(&args[i]);
                }
            }
            "--out" | "-o" => {
                i += 1;
                if i < args.len() {
                    out = Some(PathBuf::from(&args[i]));
                }
            }
            "--stdout" => to_stdout = true,
            "--embed" => {
                i += 1;
                if i < args.len() {
                    embed_tag = Some(args[i].clone());
                }
            }
            "--doc" => {
                i += 1;
                if i < args.len() {
                    doc = Some(PathBuf::from(&args[i]));
                }
            }
            "--help" | "-h" => {
                println!("{}", usage());
                return;
            }
            other => {
                eprintln!("quasi-sig: unknown argument '{}'", other);
                eprintln!("{}", usage());
                std::process::exit(2);
            }
        }
        i += 1;
    }

    // Resolve the source root: prefer <package>/src when present.
    let src_root = package.join("src");
    let walk_root = if src_root.is_dir() { src_root } else { package.clone() };
    let files = collect_quasi_files(&walk_root);
    if files.is_empty() {
        // Not fatal: a header-only signature file is valid quasi-sig v1, so
        // batch runs over mixed trees stay deterministic.
        eprintln!(
            "quasi-sig: warning: no .quasi source files under {}; emitting header-only signature file",
            walk_root.display()
        );
    }

    let pkg = package_name(&package);
    let quasi = quasi_version(&package);

    let mut records: Vec<Record> = Vec::new();
    for f in &files {
        // Module paths are relative to the file's nearest enclosing package
        // root (a dir with package.quasi), so nested packages in a workspace
        // tree get clean dotted modules (`admin.core`, not
        // `apps.admin.src.admin.core`).
        let file_dir = f
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| walk_root.clone());
        let pkg_root = package_root_for(&file_dir, &walk_root);
        let rel = f
            .strip_prefix(&pkg_root)
            .unwrap_or(f)
            .to_string_lossy()
            .replace('\\', "/");
        let module = module_path(&rel);
        let src = match fs::read_to_string(f) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("quasi-sig: cannot read {}: {}", f.display(), e);
                continue;
            }
        };
        records.extend(parse_file(&src, &module));
    }

    // `use` imports are references, not new items: keep the first record per
    // distinct imported path (sorted-file walk, declaration order) so a
    // package that imports/re-exports the same module from several files
    // still emits one record.
    let mut seen_use: Vec<String> = Vec::new();
    records.retain(|rec| {
        if rec.kind != "use" {
            return true;
        }
        let p = rec.item_path();
        if seen_use.contains(&p) {
            false
        } else {
            seen_use.push(p);
            true
        }
    });

    hoist_layer_doubles(&mut records);
    let sig = render(&pkg, quasi.as_deref(), &records);

    if let Some(tag) = embed_tag {
        let doc_path = doc.unwrap_or_else(|| package.join("README.md"));
        if let Err(e) = embed_into(&doc_path, &tag, sig.trim_end()) {
            eprintln!("quasi-sig: embed failed: {}", e);
            std::process::exit(1);
        }
        eprintln!("quasi-sig: embedded '{}' records into {}", tag, doc_path.display());
    }

    if to_stdout {
        // Write via the locked handle so a closed pipe (`| head`) is not a
        // panic: only unexpected I/O errors fail the run.
        use std::io::Write;
        let stdout = std::io::stdout();
        let mut h = stdout.lock();
        if let Err(e) = h.write_all(sig.as_bytes()) {
            if e.kind() != std::io::ErrorKind::BrokenPipe {
                eprintln!("quasi-sig: cannot write to stdout: {}", e);
                std::process::exit(1);
            }
        }
        let _ = h.flush();
    } else {
        let out_path = out.unwrap_or_else(|| package.join(format!("{}.sig", pkg)));
        if let Some(parent) = out_path.parent() {
            if !parent.as_os_str().is_empty() {
                if let Err(e) = fs::create_dir_all(parent) {
                    eprintln!("quasi-sig: cannot create {}: {}", parent.display(), e);
                    std::process::exit(1);
                }
            }
        }
        if let Err(e) = fs::write(&out_path, sig) {
            eprintln!("quasi-sig: cannot write {}: {}", out_path.display(), e);
            std::process::exit(1);
        }
        eprintln!(
            "quasi-sig: wrote {} records to {}",
            records.len(),
            out_path.display()
        );
    }
}
