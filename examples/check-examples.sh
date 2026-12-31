#!/bin/sh
# check-examples.sh — examples/ phase-0 gate for quasi.
#
# Verifies the examples/ set on the three phase-0 axes (docs/08-roadmap.md,
# "Three reference example apps" deliverable):
#
#   A. Layer S parse — every Layer S proposition site in every
#      examples/**/*.quasi file parses per the frozen minimal Layer S
#      grammar (docs/04-verification-system.md §3a-i). Sites recognized:
#      `requires { ... }` / `ensures  { ... }` blocks (brace-balanced,
#      multi-line, block-open brace on the keyword line), `ghost <name>:
#      { ... }` struct invariants, and `pub type <Name> : <T> where
#      <prop>` refinement predicates. One documented lexical completion:
#      STRING literals ("...") — the frozen atom list (INT | BOOL | name
#      | ...) has no quoted-literal form, but `str` is a canonical base
#      type (docs/10 §2: `pub type NonEmptyStr : str where len > 0`) and
#      §3a-iii orders equality/order over term sorts; quoted literals
#      complete the INT/BOOL/name trio. Effect sets (needs/fails),
#      `intend` goals, `task` clauses, and test statements are surface
#      language (docs/10-pseudocode.md), not Layer S, and are not parsed
#      here.
#
#   B. Canonical names — the app set matches the `examples/<name>/`
#      directory tokens docs/08-roadmap.md spells (the roadmap is SSOT);
#      each app dir carries package.quasi + README.md + src/main.quasi +
#      src/lib.quasi; each package.quasi `name = "..."` matches its
#      directory; examples/README.md indexes every canonical app.
#
#   C. README quickstart parity — per-app layout trees (fenced blocks
#      with ├──/└── entries) match the real file layout (listed-but-
#      missing = error, present-but-unlisted = warn); "Where"-column
#      `src/...quasi` paths exist; backtick code fragments (fragments
#      containing ( # { [ or an `X : T where` refinement shape;
#      ellipses split) appear verbatim in the app's .quasi sources; the
#      index README's Run & check base commands and per-app extra
#      commands appear in each app README.
#
# Usage: sh examples/check-examples.sh [examples-dir] [options]
#   examples-dir  directory to check (default: examples/ relative to the
#                 repo root; may be absolute or cwd-relative)
# Options:
#   --report PATH  machine-readable report (default:
#                  target/quasi/examples-check/report.txt, git-ignored
#                  via /target)
#   --log PATH     append a one-line UTC-timestamped run record to PATH
#   -q, --quiet    stdout shows warnings/failures/summary only
#   -h, --help     show usage
# Exit: 0 when no errors (warnings allowed), 1 on any error, 2 usage error.
set -u

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd) || exit 2

dir=""
REPORT="$ROOT/target/quasi/examples-check/report.txt"
LOG=""
QUIET=0

while [ $# -gt 0 ]; do
    case "$1" in
        --report)
            if [ $# -lt 2 ] || [ -z "$2" ]; then
                echo "check-examples.sh: --report needs a path (try --help)" >&2
                exit 2
            fi
            REPORT=$2; shift 2 ;;
        --log)
            if [ $# -lt 2 ] || [ -z "$2" ]; then
                echo "check-examples.sh: --log needs a path (try --help)" >&2
                exit 2
            fi
            LOG=$2; shift 2 ;;
        -q|--quiet)
            QUIET=1; shift ;;
        -h|--help)
            cat <<'USAGE'
usage: sh examples/check-examples.sh [examples-dir]

examples/ phase-0 gate on three axes:
  A. Layer S parse — every requires/ensures/ghost/`pub type ... where`
     proposition in every examples/**/*.quasi parses per the frozen
     minimal Layer S grammar (docs/04 §3a-i), with STRING literals as a
     documented lexical completion.
  B. Canonical names — app dirs, package.quasi names, and the index
     README match the `examples/<name>/` tokens docs/08-roadmap.md spells.
  C. README quickstart parity — layout trees, "Where" source paths,
     backtick code fragments, and Run & check commands agree between
     examples/README.md and the per-app READMEs/sources.

Options:
  examples-dir  directory to check (default: examples/ relative to the
                repo root; may be absolute or relative to the cwd)
  --report PATH
               machine-readable report (default:
               target/quasi/examples-check/report.txt, git-ignored via
               /target)
  --log PATH   append a one-line UTC-timestamped run record to PATH
  -q, --quiet  stdout shows warnings/failures/summary only
  -h, --help   show this help

Exit codes: 0 = pass (warnings allowed), 1 = errors found, 2 = usage error.
USAGE
            exit 0 ;;
        --)
            shift ;;
        -*)
            echo "check-examples.sh: unknown option: $1 (try --help)" >&2
            exit 2 ;;
        *)
            if [ -n "$dir" ]; then
                echo "check-examples.sh: unexpected extra argument: $1 (try --help)" >&2
                exit 2
            fi
            dir=$1
            shift ;;
    esac
done
if [ -z "$dir" ]; then
    dir="$ROOT/examples"
fi

errors=0
warnings=0

err() {
    errors=$((errors + 1))
    emit FAIL "$*"
}

warn() {
    warnings=$((warnings + 1))
    emit warn "$*"
}

emit() { # emit LEVEL message — recorded in the report; quiet hides ok-lines
    if [ -n "$1" ]; then line="[$1] $2"; else line="$2"; fi
    printf '%s\n' "$line" >> "$REPORT_TMP"
    if [ "$QUIET" -eq 0 ] || [ "$1" != "ok" ]; then
        printf '%s\n' "$line"
    fi
    return 0
}

ok() { emit ok "$1"; }

TMP=$(mktemp -d) || exit 2
REPORT_TMP="$TMP/report.txt"
trap 'rm -rf "$TMP"' EXIT

write_outputs() { # finish: machine-readable report + one-line log record
    mkdir -p "$(dirname "$REPORT")"
    cp "$REPORT_TMP" "$REPORT"
    if [ -n "$LOG" ]; then
        mkdir -p "$(dirname "$LOG")"
        if [ "$errors" -eq 0 ]; then verdict=PASS; else verdict=FAIL; fi
        printf '%s examples-check %s errors=%d warnings=%d\n' \
            "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$verdict" "$errors" "$warnings" >> "$LOG"
    fi
}

if [ ! -d "$dir" ]; then
    err "examples directory '$dir' not found (expected examples/ per docs/08)"
    write_outputs
    exit 1
fi

# --- awk program: Layer S site extractor + frozen-grammar parser ----------
# Extractor: recognizes requires/ensures blocks (brace-balanced, multi-line,
# block-open brace on the keyword line), ghost <name>: { ... } struct
# invariants, and single-line `pub type <Name> : <T> where <prop>`
# refinements; strips // comments (string-aware) before matching.
# Parser: recursive descent over the frozen grammar (docs/04 §3a-i):
#   prop ::= imp; imp ::= or { ("=>" | "<=>") or }; or ::= and { "||" and };
#   and ::= rel { "&&" rel }; rel ::= arith [ cmpop arith | "in" range/collection ];
#   arith ::= unary { ("+" | "-") unary }; unary ::= "!" prop | "-" arith | mul;
#   mul ::= postfix { ("*" | "/" | "%") postfix };
#   postfix ::= primary { "." name [ "(" args ")" ] | "[" arith "]" };
#   primary ::= "(" prop ")" | quant | ite | variant | atom;
#   quant ::= ("forall" | "exists") name ":" type [ "|" prop ] "." prop;
#   ite ::= "if" prop "then" prop "else" prop;
#   variant ::= "." CONSTRUCTOR [ "(" args ")" | "{" field [ ":" prop ] { "," ... } "}" ];
#   atom ::= INT | BOOL | STRING | name | name "(" args ")"  (STRING = documented
#   completion; the `arith "in" range` atom form is handled at rel level, the
#   frozen reading — compare corpus/layer-s/check.sh p_rel).
AWK_PROG='
function perr(msg) { if (!FAILED) { FAILED = 1; ERRMSG = msg } }
function peek(t) { return TP <= NT && TOK[TP] == t }
function accept(t) { if (peek(t)) { TP++; return 1 } return 0 }
function eat(t) {
    if (!accept(t)) {
        near = (TP <= NT ? TOK[TP] : "<end>")
        perr("expected \x27" t "\x27 at token " TP " (near \x27" near "\x27)")
    }
}
function eat_name(   t, near) {
    if (TP <= NT && TOK[TP] ~ /^[A-Za-z_][A-Za-z0-9_]*$/) { t = TOK[TP]; TP++; return t }
    near = (TP <= NT ? TOK[TP] : "<end>")
    perr("expected identifier at token " TP " (found \x27" near "\x27)")
    return ""
}
function tokenize(s,   i, n, c, buf, t2, t3) {
    NT = 0; delete TOK; i = 1; n = length(s)
    while (i <= n) {
        c = substr(s, i, 1)
        if (c ~ /[ \t]/) { i++; continue }
        if (c ~ /[A-Za-z_]/) {
            buf = ""
            while (i <= n && substr(s, i, 1) ~ /[A-Za-z0-9_]/) { buf = buf substr(s, i, 1); i++ }
            TOK[++NT] = buf; continue
        }
        if (c ~ /[0-9]/) {
            buf = ""
            while (i <= n && substr(s, i, 1) ~ /[0-9_]/) { buf = buf substr(s, i, 1); i++ }
            if (buf ~ /__/) perr("bad integer literal: " buf)
            TOK[++NT] = buf; continue
        }
        if (c == "\"") {
            buf = ""; i++
            while (i <= n && substr(s, i, 1) != "\"") {
                if (substr(s, i, 1) == "\\" && i < n) { buf = buf substr(s, i+1, 1); i += 2 }
                else { buf = buf substr(s, i, 1); i++ }
            }
            if (i > n) { perr("unterminated string literal"); return }
            i++
            TOK[++NT] = "\"" buf "\""; continue
        }
        if (i + 2 <= n) {
            t3 = substr(s, i, 3)
            if (t3 == "<=>") { TOK[++NT] = "<=>"; i += 3; continue }
            if (t3 == "..=") { TOK[++NT] = "..="; i += 3; continue }
        }
        if (i + 1 <= n) {
            t2 = substr(s, i, 2)
            if (t2 == "=>" || t2 == "==" || t2 == "!=" || t2 == "<=" || t2 == ">=" ||
                t2 == "&&" || t2 == "||" || t2 == ".." || t2 == "->") {
                TOK[++NT] = t2; i += 2; continue
            }
        }
        if (c ~ /[!().[\]{,}:|<>+\-*\/%]/) { TOK[++NT] = c; i++; continue }
        perr("bad character in proposition: " c); return
    }
}
# --- frozen-grammar recursive descent (docs/04 §3a-i) ---
function p_prop() { if (FAILED) return; return p_imp() }
function p_imp(   l) {
    if (FAILED) return
    l = p_or()
    if (accept("=>")) p_imp()
    else if (accept("<=>")) p_imp()
    return l
}
function p_or(   l) { if (FAILED) return; l = p_and(); while (accept("||")) p_and(); return l }
function p_and(   l) { if (FAILED) return; l = p_rel(); while (accept("&&")) p_rel(); return l }
function p_rel(   l) {
    if (FAILED) return
    l = p_arith()
    if (accept("in")) {
        p_arith()                                     # lower bound, or collection (membership)
        if (accept("..") || accept("..=")) p_arith()   # upper bound (range form)
        return l
    }
    if (TP <= NT && TOK[TP] ~ /^(==|!=|<=|>=|<|>)$/) { TP++; p_arith() }
    return l
}
function p_arith(   l) {
    if (FAILED) return
    l = p_unary()
    while (TP <= NT && (peek("+") || peek("-"))) { TP++; p_unary() }
    return l
}
function p_unary() {
    if (FAILED) return
    if (accept("!")) p_prop()
    else if (accept("-")) p_unary()
    else p_mul()
}
function p_mul(   l) {
    if (FAILED) return
    l = p_postfix()
    while (TP <= NT && (peek("*") || peek("/") || peek("%"))) { TP++; p_postfix() }
    return l
}
function p_postfix(   l, nm) {
    if (FAILED) return
    l = p_primary()
    while (TP <= NT && (peek(".") || peek("["))) {
        if (accept(".")) {
            nm = eat_name()
            if (accept("(")) p_args()
        } else {
            TP++; p_arith(); eat("]")
        }
    }
    return l
}
function p_args(   first) {
    # caller has consumed the opening "("; parse the arg list and close it
    first = 1
    while (TP <= NT && !peek(")")) {
        if (!first) eat(",")
        p_prop()
        first = 0
    }
    eat(")")
}
function p_type(   nm) {
    if (FAILED) return
    nm = eat_name()
    if (accept("<")) {
        while (TP <= NT && !peek(">")) {
            p_type_elem()
            if (!accept(",")) break
        }
        eat(">")
    }
    if (accept("->")) p_type()
}
function p_type_elem() {
    if (FAILED) return
    if (peek("Vec")) { TP++; eat("<"); p_type_elem(); eat(">"); return }
    eat_name()
}
function p_primary(   t, nm, nm2) {
    if (FAILED) return
    if (TP > NT) { perr("unexpected end of proposition"); return }
    t = TOK[TP]
    if (t == "(") { TP++; p_prop(); eat(")"); return }
    if (t == "forall" || t == "exists") {
        TP++
        nm = eat_name()
        eat(":")
        p_type()
        if (accept("|")) p_prop()      # optional guard
        eat(".")
        p_prop()
        return
    }
    if (t == "if") { TP++; p_prop(); eat("then"); p_prop(); eat("else"); p_prop(); return }
    if (t == ".") {                    # variant literal: .Ctor / .Ctor(args) / .Ctor { f: t, ... }
        TP++
        nm = eat_name()
        if (nm !~ /^[A-Z][A-Za-z0-9_]*$/) perr("variant name must be a constructor: " nm)
        if (accept("(")) p_args()
        else if (accept("{")) {
            while (TP <= NT && !peek("}")) {
                nm2 = eat_name()            # field name
                if (accept(":")) p_prop()   # optional field value
                if (!accept(",")) break
            }
            eat("}")
        }
        return
    }
    if (TP <= NT && TOK[TP] ~ /^[0-9][0-9_]*$/) { TP++; return }        # INT
    if (TP <= NT && (peek("true") || peek("false"))) { TP++; return }   # BOOL
    if (TP <= NT && TOK[TP] ~ /^".*"$/) { TP++; return }                # STRING (documented completion)
    nm = eat_name()
    if (accept("(")) p_args()
    return
}
# --- extractor: comment strip + brace tracking ---
function clean_line(s,   i, n, c, out, instr, esc) {
    out = ""; instr = 0; esc = 0
    n = length(s)
    for (i = 1; i <= n; i++) {
        c = substr(s, i, 1)
        if (esc) { out = out c; esc = 0; continue }
        if (c == "\\" && instr) { out = out c; esc = 1; continue }
        if (instr) {
            if (c == "\"") { out = out c; instr = 0 } else out = out c
            continue
        }
        if (c == "\"") { out = out c; instr = 1; continue }
        if (c == "/" && i < n && substr(s, i+1, 1) == "/") break
        out = out c
    }
    CLEANED = out
}
function brace_delta(s,   i, n, c, instr, d) {
    d = 0; instr = 0
    n = length(s)
    for (i = 1; i <= n; i++) {
        c = substr(s, i, 1)
        if (instr) { if (c == "\"") instr = 0; continue }
        if (c == "\"") { instr = 1; continue }
        if (c == "{") d++
        else if (c == "}") d--
    }
    DELTA = d
}
{
    clean_line($0)
    cl = CLEANED
    brace_delta(cl)
    if (STATE == 0) {
        if (cl ~ /^[ \t]*(requires|ensures)[ \t]*\{/) {
            NS++
            SKIND[NS] = (cl ~ /requires/ ? "requires" : "ensures")
            SFILE[NS] = FILENAME
            SLINE[NS] = FNR
            cap = cl
            sub(/^[ \t]*(requires|ensures)[ \t]*\{/, "", cap)
            CONTENT[NS] = cap
            DEPTH[NS] = DELTA
            if (DEPTH[NS] <= 0) {
                # single-line block: drop the closing brace (+ field comma)
                c2 = CONTENT[NS]
                sub(/\}[ \t]*,?[ \t]*$/, "", c2)
                CONTENT[NS] = c2
                STATE = 0
            } else STATE = 1
        } else if (cl ~ /^[ \t]*ghost[ \t]+[A-Za-z_][A-Za-z0-9_]*[ \t]*:[ \t]*\{/) {
            NS++
            SKIND[NS] = "ghost"
            SFILE[NS] = FILENAME
            SLINE[NS] = FNR
            cap = cl
            sub(/^[ \t]*ghost[ \t]+[A-Za-z_][A-Za-z0-9_]*[ \t]*:[ \t]*\{/, "", cap)
            CONTENT[NS] = cap
            DEPTH[NS] = DELTA
            if (DEPTH[NS] <= 0) {
                c2 = CONTENT[NS]
                sub(/\}[ \t]*,?[ \t]*$/, "", c2)
                CONTENT[NS] = c2
                STATE = 0
            } else STATE = 1
        } else if (cl ~ /^[ \t]*pub[ \t]+type[ \t]+[A-Za-z_][A-Za-z0-9_]*[ \t]*:/ &&
                   cl ~ /[ \t]+where[ \t]+/) {
            NS++
            SKIND[NS] = "where"
            SLINE[NS] = NR
            cap = cl
            sub(/^.*[ \t]+where[ \t]+/, "", cap)
            CONTENT[NS] = cap
            DEPTH[NS] = 0
        }
    } else {
        CONTENT[NS] = CONTENT[NS] " " cl
        DEPTH[NS] += DELTA
        if (DEPTH[NS] <= 0) {
            STATE = 0
            # block closed on this line: drop the closing brace (+ field comma)
            c2 = CONTENT[NS]
            sub(/\}[ \t]*,?[ \t]*$/, "", c2)
            CONTENT[NS] = c2
        }
    }
}
END {
    for (k = 1; k <= NS; k++) {
        FAILED = 0; ERRMSG = ""
        prop = CONTENT[k]
        gsub(/[ \t]+/, " ", prop)
        sub(/^ /, "", prop); sub(/ $/, "", prop)
        if (prop == "") {
            perr("empty proposition block")
        } else {
            TP = 1; tokenize(prop)
            if (!FAILED) {
                p_prop()
                if (!FAILED && TP <= NT)
                    perr("trailing tokens at " TP ": \x27" TOK[TP] "\x27")
            }
        }
        if (FAILED)
            printf "FAIL\t%s\t%d\t%s\t%s\t%s\n", SFILE[k], SLINE[k], SKIND[k], ERRMSG, prop
        else
            printf "OK\t%s\t%d\t%s\t%s\n", SFILE[k], SLINE[k], SKIND[k], prop
    }
}
'

# --- axis A: Layer S parse of every .quasi file -----------------------------

find "$dir" -type f -name '*.quasi' | sort > "$TMP/files.txt"

site_total=0
site_fail=0
n_req=0; n_ens=0; n_ghost=0; n_where=0
while IFS= read -r f; do
    [ -f "$f" ] || continue
    # .quasi files directly at the examples/ root are layout drift: the
    # shared convention is one directory per app (docs/10 §15).
    parent=$(dirname -- "$f")
    if [ "$parent" = "$dir" ]; then
        warn "${f#"$dir"/}: .quasi file at the examples/ root — apps live in per-app directories (docs/10 §15)"
    fi
    if ! awk "$AWK_PROG" "$f" > "$TMP/sites.txt" 2>"$TMP/awkerr.txt"; then
        err "${f#"$dir"/}: Layer S extractor crashed: $(head -n 1 "$TMP/awkerr.txt")"
        continue
    fi
    while IFS= read -r line; do
        [ -n "$line" ] || continue
        site_total=$((site_total + 1))
        status=${line%%$'\t'*}
        rest=${line#*$'\t'}
        sfile=${rest%%$'\t'*}
        rest=${rest#*$'\t'}
        sline=${rest%%$'\t'*}
        rest=${rest#*$'\t'}
        skind=${rest%%$'\t'*}
        detail=${rest#*$'\t'}
        case "$status" in
            OK)
                case "$skind" in
                    requires) n_req=$((n_req + 1)) ;;
                    ensures)  n_ens=$((n_ens + 1)) ;;
                    ghost)    n_ghost=$((n_ghost + 1)) ;;
                    where)    n_where=$((n_where + 1)) ;;
                esac ;;
            FAIL)
                site_fail=$((site_fail + 1))
                detail=$(printf '%s' "$detail" | tr '\t' ' ')
                err "${sfile#"$dir"/}:${sline}: ${skind} does not parse per the frozen Layer S grammar — ${detail}" ;;
            *)
                err "${sfile}: unexpected extractor status '$status' — the checker awk program needs a fix" ;;
        esac
    done < "$TMP/sites.txt"
done < "$TMP/files.txt"

# per-app Layer S presence (advisory): an app with zero proposition sites
# demonstrates no contracts — fine for a types-only app, but worth a look.
for appdir in "$dir"/*/; do
    [ -d "$appdir" ] || continue
    appname=$(basename -- "$appdir")
    n=$(find "$appdir" -type f -name '*.quasi' -exec awk "$AWK_PROG" {} + 2>/dev/null | grep -c '^OK' || true)
    if [ "$n" -eq 0 ]; then
        warn "$appname: no Layer S proposition sites found (requires/ensures/ghost/refinement) — add contracts to demonstrate the tier-3 rung"
    fi
done

if [ "$site_total" -gt 0 ] && [ "$site_fail" -eq 0 ]; then
    ok "Layer S: $site_total proposition site(s) parse per the frozen grammar (docs/04 §3a-i) — requires×$n_req ensures×$n_ens ghost×$n_ghost where×$n_where"
fi

# --- axis B: canonical names vs docs/08 --------------------------------------

roadmap="$ROOT/docs/08-roadmap.md"
if [ ! -f "$roadmap" ]; then
    err "docs/08-roadmap.md not found — canonical example names have no SSOT to check against"
else
    canonical=$(grep -oE 'examples/[a-z0-9][a-z0-9-]*/' "$roadmap" | sed 's|^examples/||; s|/$||' | sort -u)
    if [ -z "$canonical" ]; then
        err "docs/08-roadmap.md spells no examples/<name>/ directory tokens — the roadmap must name the reference apps"
    else
        actual=$(find "$dir" -mindepth 1 -maxdepth 1 -type d -exec basename {} \; | sort -u)
        # canonical names must exist on disk
        for name in $canonical; do
            if [ ! -d "$dir/$name" ]; then
                err "docs/08 names '$name' (examples/$name/) but no such directory exists under '$dir'"
            fi
        done
        # every on-disk app dir must be named by docs/08 (SSOT)
        for name in $actual; do
            if ! printf '%s\n' $canonical | grep -qxF "$name"; then
                err "examples/$name/ exists but docs/08-roadmap.md does not name it — update the roadmap evidence lines (SSOT)"
            fi
        done
        # per-app structure + manifest name + index link
        for name in $canonical; do
            [ -d "$dir/$name" ] || continue
            for req in package.quasi README.md src/main.quasi src/lib.quasi; do
                if [ ! -f "$dir/$name/$req" ]; then
                    err "examples/$name/: missing $req (docs/10 §15 package layout)"
                fi
            done
            if [ -f "$dir/$name/package.quasi" ]; then
                pkgname=$(grep -E '^name[[:space:]]*=' "$dir/$name/package.quasi" | head -n 1 | sed -E 's/^name[[:space:]]*=[[:space:]]*"([^"]*)".*/\1/')
                if [ -z "$pkgname" ]; then
                    err "examples/$name/package.quasi: no name = \"...\" field (docs/10 §15 manifest)"
                elif [ "$pkgname" != "$name" ]; then
                    err "examples/$name/package.quasi: name = \"$pkgname\" does not match the directory name '$name'"
                fi
            fi
            if [ -f "$dir/README.md" ]; then
                if ! grep -q "]($name/)" "$dir/README.md"; then
                    err "examples/README.md does not link the '$name' app (index link ]($name/) missing)"
                fi
            fi
        done
        if [ "$errors" -eq 0 ]; then
            ok "names: app set matches the docs/08 canonical names ($(printf '%s ' $canonical))"
        fi
    fi
fi

# --- axis C: README quickstart parity ----------------------------------------

# C1+C2+C3 per app README; C4 index <-> per-app Run parity.
for appdir in "$dir"/*/; do
    [ -d "$appdir" ] || continue
    appname=$(basename -- "$appdir")
    readme="$appdir/README.md"
    [ -f "$readme" ] || continue   # structure errors already reported by axis B

    # C1: layout tree — fenced blocks whose lines carry ├──/└── connectors.
    # Tree entries are compared as paths relative to the app dir.
    awk -v app="$appname" '
        /^```/ { infence = !infence; next }
        !infence { next }
        {
            line = $0
            sub(/[ \t]+\/\/.*$/, "", line)          # drop trailing tree comments
            if (root == "" && line ~ /^[ \t]*[A-Za-z0-9_-]+\/[ \t]*$/) {
                root = line
                gsub(/[ \t/]/, "", root)
                next
            }
            if (line ~ /^[ \t]*[│ ]*(├──|└──)[ \t]+/) {
                depth = 0
                while (substr(line, depth*4+1, 4) ~ /^(│   |    )$/) depth++
                name = line
                sub(/^[ \t]*[│ ]*(├──|└──)[ \t]+/, "", name)
                sub(/[ \t]+$/, "", name)
                sub(/\/$/, "", name)                    # dir entries carry a trailing slash
                path[depth] = name
                for (i = depth + 1; i <= 8; i++) delete path[i]
                full = ""
                for (i = 0; i <= depth; i++) {
                    if (full != "") full = full "/"
                    full = full path[i]
                }
                print full
            }
        }
        END { if (root == "") print "NOTREE" }
    ' "$readme" > "$TMP/tree.txt"
    if grep -q '^NOTREE$' "$TMP/tree.txt"; then
        warn "examples/$appname/README.md has no layout tree (fenced block with ├──/└── entries)"
    else
        # listed-but-missing = error
        while IFS= read -r p; do
            [ -n "$p" ] || continue
            if [ ! -d "$appdir/$p" ] && [ ! -f "$appdir/$p" ]; then
                err "examples/$appname/README.md layout tree lists '$p' — no such file or directory"
            fi
        done < "$TMP/tree.txt"
        # present-but-unlisted = warn
        find "$appdir" -type f | sed "s|^$appdir||" | sort -u > "$TMP/real.txt"
        while IFS= read -r p; do
            [ -n "$p" ] || continue
            if ! grep -qxF "$p" "$TMP/tree.txt"; then
                warn "examples/$appname/README.md layout tree does not list '$p' (tree may abbreviate — keep it complete where it can)"
            fi
        done < "$TMP/real.txt"
    fi

    # C2: "Where"-column source paths exist.
    : > "$TMP/c2.txt"
    grep -oE 'src/[A-Za-z0-9_/-]+\.quasi' "$readme" | sort -u | while IFS= read -r p; do
        if [ ! -f "$appdir/$p" ]; then
            printf '%s\n' "$p" >> "$TMP/c2.txt"
        fi
    done
    if [ -s "$TMP/c2.txt" ]; then
        while IFS= read -r p; do
            err "examples/$appname/README.md references '$p' — no such source file"
        done < "$TMP/c2.txt"
    fi

    # C3: backtick code fragments appear verbatim in the app's .quasi sources.
    : > "$TMP/c3.txt"
    grep -oE '`[^`]+`' "$readme" | sed 's/^`//; s/`$//' | sort -u | while IFS= read -r frag; do
        [ -n "$frag" ] || continue
        codey=0
        case "$frag" in
            *"("*|*"#"*|*"{"*|*"["*) codey=1 ;;
        esac
        if [ "$codey" -eq 0 ]; then
            if printf '%s' "$frag" | grep -qE '^[A-Za-z]+[A-Za-z0-9_]*[ \t]*:[ \t]*[A-Za-z0-9_<>]+[ \t]+where[ \t]+'; then
                codey=1
            fi
        fi
        [ "$codey" -eq 1 ] || continue
        # split on ellipses; each substantive part must appear verbatim
        printf '%s\n' "$frag" | sed 's/…/\n/g; s/\.\.\./\n/g' | while IFS= read -r part; do
            part=$(printf '%s' "$part" | sed 's/^[ \t]*//; s/[ \t]*$//')
            [ ${#part} -ge 4 ] || continue
            if ! grep -rq --include='*.quasi' -F -e "$part" "$appdir"; then
                printf '%s | %s\n' "$frag" "$part" >> "$TMP/c3.txt"
            fi
        done
    done
    if [ -s "$TMP/c3.txt" ]; then
        while IFS= read -r line; do
            err "examples/$appname/README.md quotes a code fragment not found in the app's .quasi sources: $line"
        done < "$TMP/c3.txt"
    fi

    # C4: this app's Run block carries the shared base commands.
    awk '
        /^##[ \t]+Run/ { inrun = 1; next }
        inrun && /^##[ \t]/ { inrun = 0 }
        inrun { print }
    ' "$readme" | grep -E '^[ \t]*quasi[ \t]' |
        sed 's/[ \t]*#.*$//; s/^[ \t]*//; s/[ \t]*$//' | grep -v '^$' | sort -u > "$TMP/run.txt"
    if [ ! -s "$TMP/run.txt" ]; then
        warn "examples/$appname/README.md has no '## Run' quickstart commands (quasi ... lines)"
    else
        for cmd in "quasi check" "quasi test"; do
            if ! grep -qxF "$cmd" "$TMP/run.txt"; then
                err "examples/$appname/README.md Run block is missing the shared base command '$cmd' (examples/README.md Run & check)"
            fi
        done
    fi
done

# C4 (index side): the index README's base commands + per-app extra commands
# must appear in each app's README. Index-README fragments (C3) are checked
# against the whole examples tree.
index_readme="$dir/README.md"
if [ -f "$index_readme" ]; then
    : > "$TMP/c3idx.txt"
    grep -oE '`[^`]+`' "$index_readme" | sed 's/^`//; s/`$//' | sort -u | while IFS= read -r frag; do
        [ -n "$frag" ] || continue
        codey=0
        case "$frag" in
            *"("*|*"#"*|*"{"*|*"["*) codey=1 ;;
        esac
        if [ "$codey" -eq 0 ]; then
            if printf '%s' "$frag" | grep -qE '^[A-Za-z]+[A-Za-z0-9_]*[ \t]*:[ \t]*[A-Za-z0-9_<>]+[ \t]+where[ \t]+'; then
                codey=1
            fi
        fi
        [ "$codey" -eq 1 ] || continue
        printf '%s\n' "$frag" | sed 's/…/\n/g; s/\.\.\./\n/g' | while IFS= read -r part; do
            part=$(printf '%s' "$part" | sed 's/^[ \t]*//; s/[ \t]*$//')
            [ ${#part} -ge 4 ] || continue
            if ! grep -rq --include='*.quasi' -F -e "$part" "$dir"; then
                printf '%s | %s\n' "$frag" "$part" >> "$TMP/c3idx.txt"
            fi
        done
    done
    if [ -s "$TMP/c3idx.txt" ]; then
        while IFS= read -r line; do
            err "examples/README.md quotes a code fragment not found in any example's .quasi sources: $line"
        done < "$TMP/c3idx.txt"
    fi
    # base commands: fenced block under Run & check
    awk '
        /^##[ \t]+Run[ \t]&[ \t]*check/ { insec = 1; next }
        insec && /^##[ \t]/ { insec = 0 }
        insec && /^```/ { infence = !infence; next }
        insec && infence { print }
    ' "$index_readme" | grep -E '^quasi[ \t]' |
        sed 's/[ \t]*#.*$//; s/^[ \t]*//; s/[ \t]*$//' | grep -v '^$' | sort -u > "$TMP/base.txt"
    if [ ! -s "$TMP/base.txt" ]; then
        warn "examples/README.md Run & check block lists no 'quasi ...' base commands"
    else
        for appdir in "$dir"/*/; do
            [ -d "$appdir" ] || continue
            appname=$(basename -- "$appdir")
            if [ ! -f "$appdir/README.md" ]; then continue; fi
            while IFS= read -r cmd; do
                [ -n "$cmd" ] || continue
                if ! grep -qF -- "$cmd" "$appdir/README.md"; then
                    err "examples/README.md base command '$cmd' does not appear in examples/$appname/README.md"
                fi
            done < "$TMP/base.txt"
        done
    fi
    # per-app extra commands: rows of the app-specific table, keyed by the
    # first ](<name>/) link target; each backtick `quasi ...` command in the
    # row must appear in that app's README.
    awk '
        /^\|/ {
            if (match($0, /\]\([a-z0-9-]+\/\)/)) {
                app = substr($0, RSTART + 2, RLENGTH - 4)
                s = $0
                while (match(s, /`quasi[^`]*`/)) {
                    cmd = substr(s, RSTART + 1, RLENGTH - 2)
                    printf "%s\t%s\n", app, cmd
                    s = substr(s, RSTART + RLENGTH)
                }
            }
        }
    ' "$index_readme" > "$TMP/extras.txt"
    if [ -s "$TMP/extras.txt" ]; then
        while IFS="$(printf '\t')" read -r app cmd; do
            [ -n "$app" ] && [ -n "$cmd" ] || continue
            if [ ! -d "$dir/$app" ]; then
                err "examples/README.md app-specific table names '$app' — no such app directory"
                continue
            fi
            if ! grep -qF -- "$cmd" "$dir/$app/README.md"; then
                err "examples/README.md lists '$cmd' for '$app' but examples/$app/README.md does not run it"
            fi
        done < "$TMP/extras.txt"
    fi
fi

# --- summary -------------------------------------------------------------------

if [ "$site_fail" -eq 0 ] && [ "$errors" -eq 0 ]; then
    ok "$dir: Layer S parse + canonical names + README parity all clean"
fi
emit "" "summary: $errors error(s), $warnings warning(s)"
write_outputs
if [ "$errors" -gt 0 ]; then
    exit 1
fi
exit 0
