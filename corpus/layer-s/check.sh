#!/bin/sh
# Layer-S contract checker for corpus/layer-s.
#
# Translates each NNN-<slug>.quasi contract (frozen Layer S grammar,
# docs/04-verification-system.md §3a-i) to SMT-LIB2 with an embedded awk
# program, drives the provisioned `z3` binary, and checks
#   requires => ensures
# validity per contract (assert R, assert (not E), expect unsat).
#
# Lowerings (frozen, §3a-ii/§3a-iii):
#   - `enum`  → SMT-LIB `declare-datatype`: constructors as written (variant
#     names must be unique across the file), auto-generated `is-C` tests and
#     explicit `Ctor_field` selectors.
#   - `match` → an `ite` chain over `is-C` tests with `let`-bound pattern
#     variables; the `_` arm (or the last arm, when no `_` is given) is the
#     unconditional else.
#   - `fn ... -> T;` (no body) → uninterpreted `declare-fun` symbol;
#     `fn ... -> T { body }` → `define-fun-rec`. declare-fun domains wrap
#     each sort in its own parens (this z3 build rejects a bare
#     parameterized sort such as (Seq Int) in the domain list).
#   - quantifier guard "." disambiguation (frozen reading, docs/04 §3a-i):
#     inside a guard, "." is the guard/body separator unless it extends a
#     term as a member suffix — ".name (" (method call), ".name ." /
#     ".name [" (field with chained suffix) are member; any other
#     continuation reads the "." as the separator (parser rewinds without
#     consuming; the quantifier branch eats it).
#   - bare field access `.name` (no parens) → uninterpreted projection
#     `qf_<name>`, declared `(declare-fun qf_<name> (Int) Int)`; the Int
#     base follows the quasi_rev convention — extend per base sort if a
#     corpus file needs another.
#   - library predicates Empty/NonEmpty/Sorted/NoDup → definitional
#     desugarings (seq.len / bounded ∀ over seq.nth), not axioms.
#   - collection methods → verified SMT-LIB seq-theory symbols only:
#       .len()      → seq.len
#       xs[i]       → seq.nth
#       .set(i, v)  → seq.++ (seq.extract xs 0 i)
#                       (seq.++ (seq.unit v)
#                               (seq.extract xs (+ i 1) (seq.len xs)))
#       .cat(ys)    → seq.++ xs ys
#       .reverse()  → an axiomatized fresh fn `quasi_rev` (length-preserving,
#                     element law nth(rev s, i) == nth(s, len-1-i)); the seq
#                     theory in the provisioned z3 build has no rev symbol.
#                     Declarations assume Int elements — extend for other
#                     element sorts if a corpus file needs them.
#
# Verdicts:
#   auto    z3 decided the contract valid (unsat)
#   manual  z3 returned unknown/timeout — open goal for the manual track
#           (expected for F6 shapes and deep-induction goals, §3a-iv)
#   FAIL    z3 found a counterexample (sat) — the contract is not valid
#   TRANSLATE-FAIL / PARSE-FAIL  awk translation or z3 parse error — the
#           contract file or a lowering needs a fix (never silently dropped)
#
# Usage:  sh corpus/layer-s/check.sh [corpus-dir]
# Exit:   0 when no contract fails and the auto-discharge rate >= 60%
#         (the D6 trigger, docs/04 §3a-v); 1 otherwise.
# No files are written: results go to stdout only.

set -u
dir="${1:-$(dirname "$0")}"
z3="${Z3:-z3}"
timeout_secs="${Z3_TIMEOUT:-30}"

awk_prog='
function die(msg) { printf "ERROR: %s\n", msg > "/dev/stderr"; exit 1 }
function trim(s) { sub(/^[ \t]+/, "", s); sub(/[ \t]+$/, "", s); return s }

BEGIN {
  OPS2["=>"]=1; OPS2["&&"]=1; OPS2["||"]=1; OPS2["=="]=1; OPS2["!="]=1
  OPS2["<="]=1; OPS2[">="]=1; OPS2["->"]=1; OPS2[".."]=1
  OPS1["!"]=1; OPS1["("]=1; OPS1[")"]=1; OPS1["["]=1; OPS1["]"]=1
  OPS1["{"]=1; OPS1["}"]=1; OPS1[","]=1; OPS1[":"]=1; OPS1["|"]=1
  OPS1["."]=1; OPS1["+"]=1; OPS1["-"]=1; OPS1["*"]=1; OPS1["/"]=1
  OPS1["%"]=1; OPS1["<"]=1; OPS1[">"]=1; OPS1["="]=1
}

function map_sort(s,   m, t) {
  s = trim(s)
  if (s == "") die("empty sort")
  t = s
  gsub(/[ \t]/, "", t)                # "Vec < int >" == "Vec<int>"
  if (match(t, /^(.*)->(.*)$/, m))
    return "(" map_sort(m[1]) " -> " map_sort(m[2]) ")"
  if (match(t, /^(Seq|Vec)<(.+)>$/, m))
    return "(Seq " map_sort(m[2]) ")"
  if (t == "int")  return "Int"
  if (t == "bool") return "Bool"
  if (t == "real") return "Real"
  if (t == "str")  return "String"
  if (t ~ /^[A-Z][A-Za-z0-9_]*$/) return "Q" t
  die("unknown sort: " s)
}

function tokenize(s,   i, c, buf) {
  NT = 0; delete TOK; i = 1
  while (i <= length(s)) {
    c = substr(s, i, 1)
    if (c ~ /[ \t]/) { i++; continue }
    if (c ~ /[A-Za-z_]/) {
      buf = ""
      while (i <= length(s) && substr(s, i, 1) ~ /[A-Za-z0-9_]/) { buf = buf substr(s, i, 1); i++ }
      TOK[++NT] = buf; continue
    }
    if (c ~ /[0-9]/) {
      buf = ""
      while (i <= length(s) && substr(s, i, 1) ~ /[0-9]/) { buf = buf substr(s, i, 1); i++ }
      if (i < length(s) && substr(s, i, 1) == "." && substr(s, i+1, 1) ~ /[0-9]/) {
        buf = buf "."; i++
        while (i <= length(s) && substr(s, i, 1) ~ /[0-9]/) { buf = buf substr(s, i, 1); i++ }
      }
      TOK[++NT] = buf; continue
    }
    if (substr(s, i, 3) == "<=>") { TOK[++NT] = "<=>"; i += 3; continue }
    if (substr(s, i, 3) == "..=") { TOK[++NT] = "..="; i += 3; continue }
    if (substr(s, i, 2) in OPS2)  { TOK[++NT] = substr(s, i, 2); i += 2; continue }
    if (c in OPS1)                { TOK[++NT] = c; i++; continue }
    die("bad character in proposition: " c)
  }
}

function peek(t) { return TP <= NT && TOK[TP] == t }
function accept(t) { if (peek(t)) { TP++; return 1 } return 0 }
function eat(t) { if (!accept(t)) die("expected \x27" t "\x27 at token " TP " of " NT) }

function p_prop() { return p_imp() }

function p_imp(   l, r) {
  l = p_or()
  if (accept("=>"))  { r = p_imp(); return "(=> " l " " r ")" }
  if (accept("<=>")) { r = p_imp(); return "(= " l " " r ")" }
  return l
}
function p_or(   l, r) {
  l = p_and()
  while (accept("||")) { r = p_and(); l = "(or " l " " r ")" }
  return l
}
function p_and(   l, r) {
  l = p_rel()
  while (accept("&&")) { r = p_rel(); l = "(and " l " " r ")" }
  return l
}
function p_rel(   l, r, op, w) {
  l = t_arith()
  if (TP <= NT && TOK[TP] == "in") {
    TP++
    r = t_arith()                       # lower bound, or collection (membership)
    if (TP <= NT && (TOK[TP] == ".." || TOK[TP] == "..=")) {
      op = TOK[TP]; TP++
      w = t_arith()                     # upper bound
      if (op == "..") return "(and (>= " l " " r ") (< " l " " w "))"
      return "(and (>= " l " " r ") (<= " l " " w "))"
    }
    w = fresh("m")                      # membership: x in xs
    return "(exists ((" w " Int)) (and (>= " w " 0) (< " w " (seq.len " r ")) (= (seq.nth " r " " w ") " l ")))"
  }
  if (TP <= NT && TOK[TP] in CMPOPS) {
    op = TOK[TP]; TP++
    r = t_arith()
    if (op == "==") return "(= " l " " r ")"
    if (op == "!=") return "(distinct " l " " r ")"
    return "(" op " " l " " r ")"
  }
  return l
}
function t_arith(   l, r, op) {
  l = t_mul()
  while (TP <= NT && (TOK[TP] == "+" || TOK[TP] == "-")) {
    op = TOK[TP]; TP++; r = t_mul()
    l = (op == "+" ? "(+ " l " " r ")" : "(- " l " " r ")")
  }
  return l
}
function t_mul(   l, r, op) {
  l = t_unary()
  while (TP <= NT && (TOK[TP] == "*" || TOK[TP] == "/" || TOK[TP] == "%")) {
    op = TOK[TP]; TP++; r = t_unary()
    if (op == "*") l = "(* " l " " r ")"
    else if (op == "/") l = "(div " l " " r ")"
    else l = "(mod " l " " r ")"
  }
  return l
}
function t_unary(   p, a) {
  if (TP <= NT && TOK[TP] == "!") { TP++; p = p_prop(); return "(not " p ")" }
  if (TP <= NT && TOK[TP] == "-") { TP++; a = t_unary(); return "(- 0 " a ")" }
  return t_postfix()
}
function t_postfix(   p, name, args, i, na, av, msave) {
  p = t_primary()
  while (TP <= NT && (TOK[TP] == "." || TOK[TP] == "[")) {
    if (TOK[TP] == ".") {
      # Frozen reading (docs/04 §3a-i): inside a quantifier guard, "." is
      # the guard/body separator unless it extends a term as a member
      # suffix. Disambiguate with one-token lookahead past the member
      # name: ".name (" method call, ".name ." / ".name [" field with a
      # chained suffix — both member; any other continuation reads the
      # "." as the separator: rewind without consuming, and the
      # quantifier branch eats it. After a complex primary (application,
      # parenthesized prop, ite/match/quant) or after one suffix, "." is
      # always the separator (terminate the guard, do not consume).
      # Outside a guard, "." is always a member suffix.
      if (QUANTG && ATOMKIND != "var") break
      msave = TP
      TP++
      if (TP > NT) die("expected member name after \x27.\x27")
      name = TOK[TP]
      if (name !~ /^[A-Za-z_][A-Za-z0-9_]*$/) { TP = msave; break }
      TP++
      if (QUANTG && TP <= NT && TOK[TP] != "(" && TOK[TP] != "." && TOK[TP] != "[") {
        TP = msave                  # "." was the separator: rewind, do not consume
        break
      }
      args = ""
      if (peek("(")) args = parse_args()
      if (name == "len")          { if (args != "") die(".len() takes no arguments"); p = "(seq.len " p ")"; ATOMKIND = "cmp" }
      else if (name == "reverse") { if (args != "") die(".reverse() takes no arguments"); REVUSED = 1; p = "(quasi_rev " p ")"; ATOMKIND = "cmp" }
      else if (name == "set") {
        na = split_top(args, av)     # depth-aware: nested commas stay in one arg
        if (na != 2) die(".set takes exactly (index, value)")
        p = "(seq.++ (seq.extract " p " 0 " av[1] ") (seq.++ (seq.unit " av[2] ") (seq.extract " p " (+ " av[1] " 1) (seq.len " p "))))"
        ATOMKIND = "cmp"
      }
      else if (name == "cat")     { p = "(seq.++ " p " " spaced(args) ")"; ATOMKIND = "cmp" }
      else {
        # bare field access .name (no parentheses): uninterpreted
        # projection qf_<name> (Int-element base; extend per base sort).
        FIELDS[name] = 1
        p = "(qf_" name " " p ")"
        ATOMKIND = "cmp"
      }
    } else {
      TP++; i = t_arith(); eat("]")
      p = "(seq.nth " p " " i ")"
      ATOMKIND = "cmp"
    }
  }
  return p
}
function parse_args(   a, first) {
  a = ""
  eat("(")
  first = 1
  while (TP <= NT && TOK[TP] != ")") {
    if (!first && !accept(",")) break
    if (!first) a = a ", "          # comma-joined; consumers re-space or split
    a = a p_prop()
    first = 0
  }
  eat(")")
  return a
}
# depth-aware split on a top-level delimiter (parens counted); trims parts
function split_top(s, out,   d, i, c, cur, n) {
  n = 0; d = 0; cur = ""
  for (i = 1; i <= length(s); i++) {
    c = substr(s, i, 1)
    if (c == "(") d++
    if (c == ")") d--
    if (c == "," && d == 0) { out[++n] = trim(cur); cur = "" }
    else cur = cur c
  }
  out[++n] = trim(cur)
  return n
}
function spaced(s,   t) { t = s; gsub(/,/, " ", t); return t }
function lib_pred(name, a,   q) {
  q = "(let ((" name "0 " a ")) "
  if (name == "Empty")    return q "(= (seq.len " name "0) 0))"
  if (name == "NonEmpty") return q "(> (seq.len " name "0) 0))"
  if (name == "Sorted")   return q "(forall ((" name "1 Int) (" name "2 Int)) (=> (and (and (>= " name "1 0) (< " name "1 (seq.len " name "0))) (and (< " name "1 " name "2) (< " name "2 (seq.len " name "0)))) (<= (seq.nth " name "0 " name "1) (seq.nth " name "0 " name "2)))))"
  if (name == "NoDup")    return q "(forall ((" name "1 Int) (" name "2 Int)) (=> (and (and (>= " name "1 0) (< " name "1 (seq.len " name "0))) (and (< " name "1 " name "2) (< " name "2 (seq.len " name "0)))) (distinct (seq.nth " name "0 " name "1) (seq.nth " name "0 " name "2)))))"
  die("unknown library predicate: " name)
}
function fresh(name) { WILD++; return "_" name WILD }

function t_primary(   t, nm, p, c, a, b, smt, srt, q, binder, g, body, arms, pn, pat,
                      fnm, nf, fs, pos, fi, got, npair, parts, pi,
                      narms, vars, delim, flds, vs, vj, out, ai, letb, fn2, else_term) {
  if (TP > NT) die("unexpected end of term")
  t = TOK[TP]
  if (t == "(") { TP++; p = p_prop(); eat(")"); ATOMKIND = "cmp"; return p }
  if (t == "forall" || t == "exists") {
    TP++
    nm = TOK[TP]; TP++
    if (nm !~ /^[A-Za-z_][A-Za-z0-9_]*$/) die("bad quantifier binder: " nm)
    eat(":")
    srt = ""
    while (TP <= NT && TOK[TP] != "|" && TOK[TP] != ".") { srt = srt " " TOK[TP]; TP++ }
    srt = trim(srt)
    if (srt == "") die("quantifier binder missing sort: " nm)
    smt = map_sort(srt)
    BOUND[nm]++
    g = ""
    if (accept("|")) { QUANTG = 1; g = p_prop(); QUANTG = 0 }
    eat(".")
    body = p_prop()
    BOUND[nm]--
    q = (t == "forall") ? "forall" : "exists"
    binder = "(" nm " " smt ")"         # quantifier template wraps: (binder)
    ATOMKIND = "cmp"
    if (g != "") return "(" q " (" binder ") (=> " g " " body "))"
    return "(" q " (" binder ") " body ")"
  }
  if (t == "if") {
    TP++; c = p_prop(); eat("then"); a = p_prop()
    if (!accept("else")) die("\x27if\x27 branch missing \x27else\x27")
    b = p_prop()
    ATOMKIND = "cmp"
    return "(ite " c " " a " " b ")"
  }
  if (t == "match") {
    TP++; p = t_postfix(); eat("{")       # scrutinee may carry postfix suffixes
    narms = 0
    while (TP <= NT && TOK[TP] != "}") {
      narms++
      ARMW[narms] = 0
      if (TOK[TP] == "_") { ARMW[narms] = 1; TP++ }   # wildcard: unconditional else
      else {
        if (accept(".")) { }              # optional dot: .Ctor ≡ Ctor
        pn = TOK[TP]; TP++
        if (pn !~ /^[A-Z][A-Za-z0-9_]*$/) die("match pattern must be a constructor or \x27_\x27: " pn)
        if (!(pn in IS_CTOR)) die("unknown variant in match: " pn)
        ARMC[narms] = pn
        vars = ""
        delim = ""
        if (accept("(")) delim = ")"
        else if (peek("{")) { TP++; delim = "}" }   # named-field pattern: .Ctor { a, b }
        if (delim != "") {
          while (TP <= NT && TOK[TP] != delim) {
            if (TOK[TP] !~ /^[A-Za-z_][A-Za-z0-9_]*$/) die("bad pattern variable")
            BOUND[TOK[TP]]++
            vars = vars " " TOK[TP]
            TP++
            if (!accept(",")) break
          }
          eat(delim)
        }
        # bind pattern variables positionally to the constructor fields
        # (selectors are named Ctor_field; let-binding terms must be
        # parenthesized applications in this z3 build SMT-LIB dialect)
        if (pn in CTOR_FIELDS) {
          nf = split(CTOR_FIELDS[pn], flds, /,/)
          nv = split(trim(vars), vs, / /)
          if (nv != nf) die("match pattern for ." pn " binds " nv " variables, datatype declares " nf)
          ARMPAT[narms] = ""
          for (vj = 1; vj <= nv; vj++) {
            fk = trim(flds[vj])
            fn2 = trim(substr(fk, 1, index(fk, ":") - 1))
            ARMPAT[narms] = ARMPAT[narms] " (" vs[vj] " (" pn "_" fn2 " " p "))"
          }
        } else {
          if (vars != "") die("nullary variant ." pn " cannot bind pattern variables")
          ARMPAT[narms] = ""
        }
      }
      eat("=>")
      ARMB[narms] = p_prop()
      if (!accept(",")) break
    }
    eat("}")
    # Lower to an ite chain over is-C tests with let-bound pattern variables;
    # the wildcard arm (or the last arm, when no wildcard is given) is the
    # unconditional else — datatypes are exhaustive, so that branch is total.
    # The else arm body carries its own let-wrap, so pattern variables stay
    # scoped inside the branch they were bound in.
    else_term = ""
    ea = narms
    for (ai = 1; ai <= narms; ai++)
      if (ARMW[ai]) { ea = ai; break }
    if (ARMPAT[ea] == "") else_term = ARMB[ea]
    else                  else_term = "(let (" ARMPAT[ea] ") " ARMB[ea] ")"
    out = ""
    for (ai = 1; ai <= narms; ai++) {
      if (ARMW[ai]) continue
      if (ARMPAT[ai] == "") letb = ARMB[ai]
      else                  letb = "(let (" ARMPAT[ai] ") " ARMB[ai] ")"
      if (out == "") out = "(ite (is-" ARMC[ai] " " p ") " letb " " else_term ")"
      else           out = "(ite (is-" ARMC[ai] " " p ") " letb " " out ")"
    }
    if (out == "") out = else_term
    ATOMKIND = "cmp"
    return out
  }
  if (t == ".") {
    # variant literal: .Ctor | .Ctor(args) | .Ctor { field: term, ... }
    TP++
    if (TP > NT) die("expected variant name after \x27.\x27")
    pn = TOK[TP]
    if (pn !~ /^[A-Z][A-Za-z0-9_]*$/) die("variant name must be a constructor: " pn)
    TP++
    if (!(pn in IS_CTOR)) die("unknown variant: ." pn)
    ATOMKIND = "cmp"
    if (peek("(")) {
      a = parse_args()
      return "(" pn " " spaced(a) ")"
    }
    if (peek("{")) {
      TP++
      named = ""
      while (TP <= NT && TOK[TP] != "}") {
        if (TOK[TP] !~ /^[A-Za-z_][A-Za-z0-9_]*$/) die("bad field name in variant: " TOK[TP])
        fnm = TOK[TP]; TP++
        eat(":")
        if (named != "") named = named "::"
        named = named fnm "::" p_prop()
        if (!accept(",")) break
      }
      eat("}")
      nf = split(CTOR_FIELDS[pn], fs, /,/)
      pos = ""
      for (fi = 1; fi <= nf; fi++) {
        fk = trim(fs[fi]); fkname = trim(substr(fk, 1, index(fk, ":") - 1))
        got = ""
        npair = split(named, parts, /::/)
        for (pi = 1; pi + 1 <= npair; pi += 2)
          if (parts[pi] == fkname) { got = parts[pi + 1]; break }
        if (got == "") die("variant ." pn " missing field: " fkname)
        pos = pos " " got
      }
      return "(" pn pos ")"
    }
    return pn
  }
  return t_atom()
}

function t_atom(   t, args, nm, i, lo, hi) {
  if (TP > NT) die("unexpected end of atom")
  t = TOK[TP]
  if (t ~ /^[0-9]+(\.[0-9]+)?$/) { TP++; ATOMKIND = "num"; return t }
  if (t == "True" || t == "true")  { TP++; ATOMKIND = "num"; return "true" }
  if (t == "False" || t == "false") { TP++; ATOMKIND = "num"; return "false" }
  if (t !~ /^[A-Za-z_][A-Za-z0-9_]*$/) die("unexpected token: " t)
  TP++
  if (t == "result") {
    if (RESULT_CALL != "") { ATOMKIND = "cmp"; return RESULT_CALL }
    die("\x27result\x27 used without a contract function")
  }
  if (t in LIBPREDS && peek("(")) { args = parse_args(); ATOMKIND = "cmp"; return lib_pred(t, args) }
  if (t in FNARITY) {
    if (!peek("(")) die("function " t " needs arguments")
    args = parse_args()
    ATOMKIND = "cmp"
    return "(" t " " spaced(args) ")"
  }
  if (t in IS_CTOR) {
    if (peek("(")) { args = parse_args(); ATOMKIND = "cmp"; return "(" t " " spaced(args) ")" }
    ATOMKIND = "cmp"
    return t
  }
  if ((t in SORT) || (t in BOUND) || (t in PARAMONLY)) { ATOMKIND = "var"; return t }
  die("undeclared symbol: " t)
}

{
  line = $0
  sub(/\r$/, "", line)
  line = trim(line)
  if (line == "" || line ~ /^\/\//) next
  if (BLOCK_KIND != "") {
    BLOCK_DEPTH += gsub(/\{/, "{", line) - gsub(/\}/, "}", line)
    BLOCK = BLOCK " " line
    if (BLOCK_DEPTH <= 0) { flush_block(); next }
    next
  }
  if (FN_ACC != "") {
    FN_DEPTH += gsub(/\{/, "{", line) - gsub(/\}/, "}", line)
    FN_ACC_BODY = FN_ACC_BODY " " line
    if (FN_DEPTH <= 0) {
      FNBODY[FN_ACC] = close_strip(FN_ACC_BODY)
      ORDER[++NORDER] = "fn " FN_ACC
      FN_ACC = ""; FN_ACC_BODY = ""; FN_DEPTH = 0
      next
    }
    next
  }
  sub(/^pub[ \t]+/, "", line)
  if (line ~ /^contract[ \t]+/) {
    cname = trim(substr(line, 9))
    if (cname !~ /^[A-Za-z_][A-Za-z0-9_]*$/) die("bad contract name: " cname)
    CONTRACT = cname
  } else if (line ~ /^decl[ \t]+/) {
    rest = trim(substr(line, 5))
    ci = index(rest, ":")
    if (ci < 2) die("bad decl: " line)
    nm = trim(substr(rest, 1, ci - 1))
    srt = trim(substr(rest, ci + 1))
    if (nm !~ /^[A-Za-z_][A-Za-z0-9_]*$/) die("bad decl name: " nm)
    SORT[nm] = map_sort(srt)
    ORDER[++NORDER] = "const " nm
  } else if (line ~ /^enum[ \t]+/) {
    rest = trim(substr(line, 5))
    ci = index(rest, ":")
    if (ci < 2) die("bad enum: " line)
    enm = trim(substr(rest, 1, ci - 1))
    if (enm !~ /^[A-Z][A-Za-z0-9_]*$/) die("bad enum name: " enm)
    ENUMS[enm] = 1
    ORDER[++NORDER] = "sort " enm
    vrest = trim(substr(rest, ci + 1))
    nv = split(vrest, variants, /\|/)
    for (vi = 1; vi <= nv; vi++) {
      v = trim(variants[vi])
      if (v == "") continue
      if (match(v, /^([A-Z][A-Za-z0-9_]*)[ \t]*\(([^)]*)\)$/, m)) {
        ctor = m[1]
        if (ctor in IS_CTOR) die("duplicate variant name across enums: " ctor)
        nf = split(m[2], fields, /,/)
        fs = ""; sn = ""; ms = ""
        for (fi = 1; fi <= nf; fi++) {
          fk = trim(fields[fi])
          fc = index(fk, ":")
          if (fc < 2) die("bad enum field: " fk)
          fn2 = trim(substr(fk, 1, fc - 1))
          fs = fs " " map_sort(trim(substr(fk, fc + 1)))
          sn = sn " " ctor "_" fn2            # explicit selector: Ctor_field
          ms = ms " " map_sort(trim(substr(fk, fc + 1)))
        }
        IS_CTOR[ctor] = 1
        CTOR_FIELDS[ctor] = m[2]
        SELNAMES[ctor] = trim(sn)
        CTORMAPS[ctor] = trim(ms)
        if (enm in ECTORS) ECTORS[enm] = ECTORS[enm] " " ctor
        else               ECTORS[enm] = ctor
      } else if (v ~ /^[A-Z][A-Za-z0-9_]*$/) {
        if (v in IS_CTOR) die("duplicate variant name across enums: " v)
        IS_CTOR[v] = 1
        if (enm in ECTORS) ECTORS[enm] = ECTORS[enm] " " v
        else               ECTORS[enm] = v
      } else die("bad enum variant: " v)
    }
  } else if (line ~ /^pred[ \t]+/) {
    rest = trim(substr(line, 5))
    if (!match(rest, /^([A-Za-z_][A-Za-z0-9_]*)[ \t]*\(([^)]*)\)$/, m)) die("bad pred: " line)
    pname = m[1]
    FNARITY[pname] = 0
    ps = ""
    if (trim(m[2]) != "") {
      np = split(m[2], pkv, /,/)
      for (pi = 1; pi <= np; pi++) {
        kv = trim(pkv[pi]); pc = index(kv, ":")
        if (pc < 2) die("bad pred param: " kv)
        ps = ps " " map_sort(trim(substr(kv, pc + 1)))
      }
    }
    ORDER[++NORDER] = "pred " pname
    PDSIG[pname] = "(" trim(ps) ")"
  } else if (line ~ /^fn[ \t]+/) {
    rest = trim(substr(line, 3))
    if (!match(rest, /^([A-Za-z_][A-Za-z0-9_]*)/, m)) die("bad fn: " line)
    fname = m[1]
    rest = trim(substr(rest, RLENGTH + 1))
    p1 = index(rest, "("); p2 = index(rest, ")")
    if (p1 != 1 || p2 < p1) die("bad fn params: " line)
    params = trim(substr(rest, 2, p2 - 2))
    after = trim(substr(rest, p2 + 1))
    sub(/;[ \t]*$/, "", after)           # bodyless form may end with ";"
    if (!match(after, /^->[ \t]*([^ \t{]+)[ \t]*(\{(.*)|)$/, m)) die("bad fn signature: " line)
    ret = m[1]; body = trim(m[3])
    ps = ""; pb = ""; pf = ""; np = split(params, pkv, /,/)
    for (pi = 1; pi <= np; pi++) {
      kv = trim(pkv[pi]); pc = index(kv, ":")
      if (pc < 2) die("bad fn param: " kv)
      pn = trim(substr(kv, 1, pc - 1))
      ps = ps " (" pn " " map_sort(trim(substr(kv, pc + 1))) ")"
      pb = pb " " pn
      pf = pf pn "=" map_sort(trim(substr(kv, pc + 1))) ";"
      PARAMONLY[pn] = 1
    }
    FNPARTS[fname] = pf
    FNARITY[fname] = np
    FNSIG[fname] = ps
    FNBARE[fname] = pb
    FNRET[fname] = map_sort(ret)
    if (body == "" && after !~ /\{[ \t]*$/) {
      ORDER[++NORDER] = "fnu " fname       # bodyless: uninterpreted spec function (§3a-ii)
    } else {
      FN_ACC = fname
      FN_ACC_BODY = body
      FN_DEPTH = 1 + gsub(/\{/, "{", FN_ACC_BODY) - gsub(/\}/, "}", FN_ACC_BODY)
      if (FN_DEPTH <= 0) {
        FNBODY[fname] = close_strip(FN_ACC_BODY)
        ORDER[++NORDER] = "fn " fname
        FN_ACC = ""; FN_ACC_BODY = ""; FN_DEPTH = 0
      }
      # else: multi-line body — following lines accumulate until braces balance
    }
  } else if (line ~ /^axiom[ \t]+/) {
    rest = trim(substr(line, 6))
    ci = index(rest, ":")
    if (ci < 2) die("bad axiom: " line)
    axname = trim(substr(rest, 1, ci - 1))
    prop = trim(substr(rest, ci + 1))
    tokenize(prop)
    TP = 1
    AXIOMS[++NAX] = axname " " p_prop()
  } else if (line ~ /^(requires|ensures)[ \t]*\{/) {
    if (line ~ /^requires/) { last_kind = "requires"; BLOCK_KIND = "requires" }
    else                   { last_kind = "ensures";   BLOCK_KIND = "ensures" }
    BLOCK = trim(substr(line, index(line, "{") + 1))
    BLOCK_DEPTH = 1 + gsub(/\{/, "{", BLOCK) - gsub(/\}/, "}", BLOCK)
    if (BLOCK_DEPTH <= 0) flush_block()
    # else: multi-line block — following lines accumulate until braces balance
  } else die("unrecognized line: " line)
}

function close_strip(s) { sub(/[ \t]*\}[ \t]*$/, "", s); return trim(s) }

function flush_block() {
  BLOCK = close_strip(BLOCK)
  if (BLOCK == "") die("empty " last_kind " block")
  BLOCKTEXT[last_kind] = BLOCK
  BLOCK = ""; BLOCK_KIND = ""; last_kind = ""; BLOCK_DEPTH = 0
}

END {
  if (BLOCK != "") die("unterminated requires/ensures block")
  if (CONTRACT == "") die("no contract declaration")
  if (!(CONTRACT in FNARITY)) die("contract function not declared: " CONTRACT)
  RESULT_CALL = "(" CONTRACT FNBARE[CONTRACT] ")"
  if (!("requires" in BLOCKTEXT)) die("no requires block")
  if (!("ensures" in BLOCKTEXT)) die("no ensures block")
  tokenize(BLOCKTEXT["requires"]); TP = 1; REQS = p_prop()
  tokenize(BLOCKTEXT["ensures"]); TP = 1; ENSURES = p_prop()
  printf ";; contract %s\n", CONTRACT
  # Pre-translate every fn body first: body lowering can declare helper
  # symbols (e.g. .reverse() -> quasi_rev), and their declarations must be
  # emitted before the define-fun-rec lines that use them.
  for (oi = 1; oi <= NORDER; oi++) {
    p = ORDER[oi]; split(p, w, / /)
    if (w[1] == "fn") TRANS[w[2]] = translate_body(FNBODY[w[2]])
  }
  # .reverse() lowering: axiomatized fresh fn (no rev symbol in the seq
  # theory of the provisioned z3 build). Declared before first use;
  # Int-element sequences only — extend for other element sorts if needed.
  # declare-fun domains wrap each sort in its own parens (z3 5.4.x parser).
  if (REVUSED) {
    printf "(declare-fun quasi_rev ((Seq Int)) (Seq Int))\n"
    printf "(assert (forall ((s (Seq Int))) (= (seq.len (quasi_rev s)) (seq.len s)))) ;; reverse: length preserved\n"
    printf "(assert (forall ((s (Seq Int)) (i Int)) (=> (and (>= i 0) (< i (seq.len s))) (= (seq.nth (quasi_rev s) i) (seq.nth s (- (- (seq.len s) 1) i)))))) ;; reverse: element law\n"
  }
  # bare field access .name -> uninterpreted projection qf_<name>
  # (Int base per the header convention; extend per base sort as needed).
  for (fld in FIELDS)
    printf "(declare-fun qf_%s (Int) Int) ;; field projection %s\n", fld, fld
  for (oi = 1; oi <= NORDER; oi++) {
    p = ORDER[oi]; split(p, w, / /)
    if (w[1] == "sort") {
      dd = ""
      ne = split(ECTORS[w[2]], ecs, / /)
      for (ei = 1; ei <= ne; ei++) {
        c = ecs[ei]
        if (c in CTOR_FIELDS) {
          nf = split(SELNAMES[c], sns, / /)
          nm = split(CTORMAPS[c], sms, / /)
          if (nf != nm) die("internal: selector/sort count mismatch for " c)
          fd = ""
          for (fj = 1; fj <= nf; fj++) fd = fd " (" sns[fj] " " sms[fj] ")"
          dd = dd " (" c fd ")"
        } else dd = dd " (" c ")"
      }
      printf "(declare-datatype Q%s (%s))\n", w[2], dd
    }
    else if (w[1] == "const") printf "(declare-const %s %s)\n", w[2], SORT[w[2]]
    else if (w[1] == "pred")  printf "(declare-fun %s %s Bool)\n", w[2], PDSIG[w[2]]
    else if (w[1] == "fn")    printf "(define-fun-rec %s (%s) %s %s)\n", w[2], trim(FNSIG[w[2]]), FNRET[w[2]], TRANS[w[2]]
    else if (w[1] == "fnu") {
      # declare-fun takes a positional sort list in this z3 build
      # (named params are a define-fun convenience only).
      ns = split(FNPARTS[w[2]], pap2, /;/)
      plist = ""
      for (pi2 = 1; pi2 <= ns; pi2++) {
        if (pap2[pi2] == "") continue
        split(pap2[pi2], pvv2, /=/)
        ds = pvv2[2]                   # wrap each domain sort in its own parens
        if (substr(ds, 1, 1) != "(") ds = "(" ds ")"
        plist = plist " " ds
      }
      printf "(declare-fun %s (%s) %s)\n", w[2], trim(plist), FNRET[w[2]]
    }
  }
  # contract-fn parameters are free variables in requires/ensures:
  # declare them as SMT constants AFTER the sort/fn declarations above
  # (skip any shadowed by a decl; skip the trailing empty split field)
  npa = split(FNPARTS[CONTRACT], pap, /;/)
  for (pai = 1; pai <= npa; pai++) {
    if (pap[pai] == "") continue
    split(pap[pai], pvv, /=/)
    if (!(pvv[1] in SORT)) printf "(declare-const %s %s)\n", pvv[1], pvv[2]
  }
  for (ai = 1; ai <= NAX; ai++) {
    split(AXIOMS[ai], w, / /)
    printf "(assert %s) ;; axiom %s\n", trim(substr(AXIOMS[ai], length(w[1]) + 2)), w[1]
  }
  printf "(assert %s) ;; requires\n", REQS
  printf "(assert (not %s)) ;; ensures\n", ENSURES
  printf "(check-sat)\n"
}

function translate_body(b,   saved_tp, saved_nt, out) {
  saved_tp = TP; saved_nt = NT
  tokenize(b)
  TP = 1
  out = p_prop()
  TP = saved_tp; NT = saved_nt
  return out
}
BEGIN { CMPOPS["=="]=1; CMPOPS["!="]=1; CMPOPS["<"]=1; CMPOPS["<="]=1; CMPOPS[">"]=1; CMPOPS[">="]=1
        LIBPREDS["Empty"]=1; LIBPREDS["NonEmpty"]=1; LIBPREDS["Sorted"]=1; LIBPREDS["NoDup"]=1 }
'

total=0; auto=0; manual=0; failed=0
tmp=$(mktemp) || exit 1
aerr=$(mktemp) || exit 1
zerr=$(mktemp) || exit 1
trap 'rm -f "$tmp" "$aerr" "$zerr"' EXIT

for f in "$dir"/[0-9][0-9][0-9]-*.quasi; do
  [ -e "$f" ] || continue
  base=$(basename "$f" .quasi)
  total=$((total + 1))
  if ! awk "$awk_prog" "$f" > "$tmp" 2>"$aerr"; then
    echo "$base: TRANSLATE-FAIL $(cat "$aerr")"
    failed=$((failed + 1))
    continue
  fi
  verdict=$(timeout "$timeout_secs" "$z3" -in < "$tmp" 2>"$zerr" | tail -n 1)
  # Surface solver parse errors: z3 error-recovery would otherwise drop bad
  # terms silently and yield bogus verdicts.
  if grep -q "^(error" "$zerr"; then
    echo "$base: PARSE-FAIL $(grep "^(error" "$zerr" | head -n 1)"
    failed=$((failed + 1))
    continue
  fi
  case "$verdict" in
    unsat)   echo "$base: auto";      auto=$((auto + 1)) ;;
    sat)     echo "$base: FAIL (counterexample found)"; failed=$((failed + 1)) ;;
    unknown|"") echo "$base: manual (open goal)"; manual=$((manual + 1)) ;;
    *)       echo "$base: manual ($verdict)"; manual=$((manual + 1)) ;;
  esac
done

if [ "$total" -eq 0 ]; then
  echo "no contracts found in $dir" >&2
  exit 1
fi

rate=$(( auto * 100 / total ))
echo "---"
echo "contracts: $total  auto: $auto  manual: $manual  failed: $failed"
echo "auto-discharge rate: ${rate}% (D6 trigger: < 60% forces Layer S redesign)"
if [ "$failed" -gt 0 ] || [ "$rate" -lt 60 ]; then
  exit 1
fi
exit 0
