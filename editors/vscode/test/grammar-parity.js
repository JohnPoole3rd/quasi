// SPDX-License-Identifier: GPL-3.0-or-later
// grammar-parity.js — dependency-free parity gate for the editors/ assets.
//
// Run via `npm test` inside editors/vscode (the stub extension manifest).
// Checks, against the canonical TextMate grammar (editors/quasi.tmLanguage.json):
//
//   1. number-literal grammar — duration (ns ms s min h), size (b kb mb gb tb),
//      hex, binary, float, integer samples, plus [section] manifest headers
//      and variant shorthand (docs/10 §3 Literals);
//   2. grammar include order (manifest-section before attributes; comments
//      before operators/attributes — first-match-wins semantics);
//   3. keyword-group parity — the Vim and Emacs front ends highlight the
//      same words in the same groups as the grammar (declaration / control /
//      clause; docs/03 §10a, docs/10 §2);
//   4. duration/size unit parity — every front end's literal regex accepts
//      the full canonical unit vocabulary in combinable form (e.g. 1h30min,
//      64mb), with _ digit separators allowed.
//   5. attribute-form parity — every front end accepts both bracketed
//      attribute forms #[name(...)] and #![dialect(...)] (docs/03 §8).
//
// Pure Node, offline, deterministic; exit 0 = pass, 1 = failure.
'use strict';

const fs = require('fs');
const path = require('path');

// Script lives in editors/vscode/test/; npm test runs with cwd =
// editors/vscode. Resolve from __dirname so either invocation works.
const root = path.resolve(__dirname, '..', '..', '..');
const read = (rel) => fs.readFileSync(path.join(root, rel), 'utf8');

const grammar = JSON.parse(read('editors/quasi.tmLanguage.json'));
const vimSrc = read('editors/vim/syntax/quasi.vim');
const emacsSrc = read('editors/emacs/quasi-mode.el');

let failures = 0;
const ok = (label, cond, detail) => {
    if (cond) {
        console.log('[ok]   ' + label);
    } else {
        failures += 1;
        console.log('[FAIL] ' + label + (detail ? ' — ' + detail : ''));
    }
};

// --- 1. Number-literal grammar -------------------------------------------
const numbers = grammar.repository.numbers.patterns;
const pick = (kind) => numbers.filter((p) => p.name.indexOf(kind) >= 0)[0];
const okLiterals = (label, pattern, samples) => {
    const re = new RegExp(pattern);
    const bad = samples.filter((s) => !re.test(s));
    ok(label + ' literals', !!pattern && bad.length === 0,
        bad.length ? 'no match: ' + bad.join(', ') : 'pattern missing');
};
okLiterals('duration', pick('duration').match,
    ['5min', '2min', '15s', '500ms', '2h', '30s', '10ns',
        '1h30min', '1h30min45s', '1_024ms']);
okLiterals('size', pick('size').match,
    ['64mb', '1kb', '512b', '2gb', '1tb', '1_024kb']);
okLiterals('hex', pick('hex').match, ['0xFF', '0x1A_2b']);
okLiterals('binary', pick('binary').match, ['0b1010', '0b1010_0000']);
okLiterals('float', pick('float').match, ['3.14', '2.5e10', '1_000.5']);
okLiterals('integer', pick('integer').match, ['42', '1_000']);
okLiterals('section', grammar.repository['manifest-section'].match,
    ['[dependencies]', '[package]']);
okLiterals('variant', grammar.repository.variants.match,
    ['.Some(x)', '.Primary', '.Flat']);

// --- 2. Grammar include order ---------------------------------------------
const includes = grammar.patterns.map((p) => p.include);
const ord = (a, b) => {
    const x = includes.indexOf(a);
    const y = includes.indexOf(b);
    ok('grammar order: ' + a + ' precedes ' + b,
        x >= 0 && y >= 0 && x < y);
};
ord('#manifest-section', '#attributes');
ord('#comments', '#operators');
ord('#comments', '#attributes');

// --- 3. Keyword-group parity (grammar ↔ vim ↔ emacs) ----------------------
// Join vim line continuations before parsing: both conventions occur —
// a trailing backslash at end of line, or a leading backslash starting
// the next line (the syntax file uses the latter for keyword lists).
const vimJoined = vimSrc
    .split('\n')
    .reduce((acc, raw) => {
        const line = raw.trim();
        if (acc.length > 0) {
            const prev = acc[acc.length - 1];
            if (prev.endsWith('\\')) {
                acc[acc.length - 1] = prev.slice(0, -1).trimEnd() + ' ' + line;
            } else if (line.startsWith('\\')) {
                acc[acc.length - 1] = prev + ' ' + line.slice(1).trim();
            } else {
                acc.push(line);
            }
        } else {
            acc.push(line);
        }
        return acc;
    }, [])
    .join('\n');

const grammarGroups = {};
for (const kw of grammar.repository.keywords.patterns) {
    const group = {
        'keyword.declaration.quasi': 'declaration',
        'keyword.control.quasi': 'control',
        'keyword.other.clause.quasi': 'clause',
    }[kw.name];
    if (group) {
        grammarGroups[group] = kw.match
            .replace(/^\\b\(/, '')
            .replace(/\)\\b$/, '')
            .split('|');
    }
}

const vimGroups = {};
for (const m of vimJoined.matchAll(/^syntax keyword quasi(Declaration|Control|Clause)\s+(.+)$/gm)) {
    vimGroups[m[1].toLowerCase()] = m[2].trim().split(/\s+/);
}

const emacsGroups = {};
const emacsGroupName = {
    declaration: 'declaration',
    clause: 'clause',
    expression: 'control',
};
for (const m of emacsSrc.matchAll(/quasi-mode--(declaration|clause|expression)-keywords\s*'\(([^)]*)\)/g)) {
    emacsGroups[emacsGroupName[m[1]]] = [...m[2].matchAll(/"([^"]+)"/g)].map((x) => x[1]);
}

const sortedSet = (words) => [...new Set(words)].sort();
const diff = (a, b) => {
    const sa = new Set(a);
    const sb = new Set(b);
    return [...sa].filter((w) => !sb.has(w)).concat([...sb].filter((w) => !sa.has(w))).sort();
};
for (const g of ['declaration', 'control', 'clause']) {
    const base = sortedSet(grammarGroups[g] || []);
    for (const [frontend, groups] of [['vim', vimGroups], ['emacs', emacsGroups]]) {
        const other = sortedSet(groups[g] || []);
        const missing = diff(base, other);
        ok(frontend + ' ' + g + ' keywords mirror grammar (' + base.length + ' words)',
            base.length > 0 && missing.length === 0,
            'drift: ' + missing.join(', '));
    }
}

// --- 4. Duration/size unit parity across all three front ends -------------
const DURATION_UNITS = ['ns', 'ms', 's', 'min', 'h'];
const SIZE_UNITS = ['b', 'kb', 'mb', 'gb', 'tb'];

// Extract the pattern string of a vim `syntax match <name> <pattern>` line.
const vimPattern = (name) => {
    const m = vimJoined.match(new RegExp('^syntax match ' + name + '\\s+(.+)$', 'm'));
    return m ? m[1] : '';
};

// Extract elisp string literals from the font-lock rules that carry a
// numeric rule (digit class + unit vocabulary).
const emacsLiterals = [...emacsSrc.matchAll(/"((?:\\.|[^"\\])*)"/g)]
    .map((m) => m[1])
    .filter((s) => s.includes('[0-9]'));

const checkUnits = (frontend, pattern, units, label) => {
    const missing = units.filter((u) =>
        !new RegExp('(?:^|[^A-Za-z])' + u + '(?:[^A-Za-z]|$)').test(pattern));
    // Combinable: the unit group carries a `+` quantifier (escape-style
    // agnostic: )+ , )\+ , \)+ , \\)+ all match).
    const combinable = /\\?\)\\?\+/.test(pattern);
    ok(frontend + ' ' + label + ' units (' + units.join(' ') + '), combinable',
        !!pattern && missing.length === 0 && combinable,
        missing.length ? 'missing units: ' + missing.join(', ')
            : 'no `+` after unit group (not combinable)');
};

checkUnits('grammar', pick('duration').match, DURATION_UNITS, 'duration');
checkUnits('grammar', pick('size').match, SIZE_UNITS, 'size');
checkUnits('vim', vimPattern('quasiDuration'), DURATION_UNITS, 'duration');
checkUnits('vim', vimPattern('quasiNumberSize'), SIZE_UNITS, 'size');
checkUnits('emacs', emacsLiterals.find((s) => s.includes('ns')), DURATION_UNITS, 'duration');
checkUnits('emacs', emacsLiterals.find((s) => s.includes('kb')), SIZE_UNITS, 'size');

// --- 5. Attribute-form parity (#[...] and #![...]) -------------------------
// Both bracketed attribute forms must be accepted by every front end:
// `#[total]` / `#[perf(...)]` and the bang form `#![dialect(proved)]`
// (docs/03 §8; editors/examples/demo.quasi). Each front end's rule is
// translated to a JS regex and tested against both samples.
const attrSamples = ['#[total]', '#![dialect(proved)]'];
const checkAttrForm = (label, jsPattern) => {
    let re = null;
    try {
        re = new RegExp(jsPattern);
    } catch (e) {
        re = null;
    }
    const bad = re ? attrSamples.filter((s) => !re.test(s)) : attrSamples;
    ok(label + ' accepts #[...] and #![...]',
        !!re && bad.length === 0,
        re ? (bad.length ? 'no match: ' + bad.join(', ') : undefined)
            : 'pattern did not translate to a valid regex');
};

// Grammar: the attributes rule's begin pattern is already JS-regex syntax.
checkAttrForm('grammar', grammar.repository.attributes.patterns[0].begin);

// Vim: strip the /.../ delimiters (and the `contains=` tail), then translate
// the vim-regex escapes these simple rules use into JS regex syntax.
const vimToJs = (s) => s
    .replace(/\[\^\]/g, '[^\\]')   // [^]] → [^\]] — JS lacks vim's
                                   // first-position-] rule, so a leading
                                   // ] member must be escaped
    .replace(/\\%\(/g, '(?:')      // \%(  → (?:
    .replace(/\\\(/g, '(?:')       // \(   → (?:
    .replace(/\\\)/g, ')')         // \)   → )
    .replace(/\\\|/g, '|')         // \|   → |
    .replace(/\\([+*?])/g, '$1')   // \+ \* \? → + * ?
    .replace(/\\<|\\>/g, '\\b');   // \< \> → \b
const vimAttr = (vimPattern('quasiAttribute').match(/^\/(.*?)\//) || [])[1] || '';
checkAttrForm('vim', vimToJs(vimAttr));

// Emacs: the font-lock rule for bracketed attributes is an elisp string
// literal with `\\[`-style escapes; collapse double backslashes, then
// escape a leading ] in negated classes (JS parses [^]] as [^] plus a
// literal ], unlike elisp) so the result is a valid JS regex.
const emacsAttr = [...emacsSrc.matchAll(/"([^"]*)"/g)]
    .map((m) => m[1])
    .find((s) => s.includes('#[') && s.includes('\\\\['));
checkAttrForm('emacs',
    emacsAttr.replace(/\\\\/g, '\\').replace(/\[\^\]/g, '[^\\]'));

// --- summary ---------------------------------------------------------------
if (failures > 0) {
    console.log('grammar-parity: FAIL (' + failures + ' check' + (failures === 1 ? '' : 's') + ')');
    process.exit(1);
}
console.log('grammar-parity: PASS');
