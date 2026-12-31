#!/bin/sh
# check-editors.sh — editor-asset gate for quasi (root `npm test` entry point).
#
# Validates the editors/ asset tree against editors/README.md:
#
#   1. every asset promised by the README exists
#   2. every JSON asset parses (node required — it ships with the npm
#      toolchain that invokes this gate)
#   3. the VS Code stub references the shared assets one level up
#   4. no unresolved merge-conflict markers under editors/
#   5. the root package.json exposes a scripts.test entry point
#   6. the grammar-parity suite (editors/vscode/test/grammar-parity.js)
#      actually runs and passes — CI gates the 23-check coverage parity,
#      not just existence/JSON-parse/wiring
#
# Usage: npm test                 (via the root package.json)
#        sh scripts/check-editors.sh   (same check, directly)
#
# Exit 0 = pass, 1 = failure. Pure POSIX sh; offline, deterministic.
# Avoids /dev/null redirections so it works under any npm child
# environment (some sandboxes do not inherit fd 3).
# Style follows the other gates in scripts/ (see scripts/README.md).

set -u

repo_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd) || exit 1
cd "$repo_root" || exit 1

status=0
ok() { printf '[ok]   %s\n' "$1"; }
fail() { printf '[FAIL] %s\n' "$1"; status=1; }

# 1. Assets promised by editors/README.md (asset index + .editorconfig link).
for f in \
    .editorconfig \
    editors/README.md \
    editors/quasi.tmLanguage.json \
    editors/quasi.language-configuration.json \
    editors/vscode/package.json \
    editors/vscode/test/grammar-parity.js \
    editors/vim/ftdetect/quasi.vim \
    editors/vim/syntax/quasi.vim \
    editors/emacs/quasi-mode.el \
    editors/examples/demo.quasi
do
    if [ -f "$f" ]; then
        ok "exists: $f"
    else
        fail "missing: $f"
    fi
done

# 2. JSON assets parse.
json_assets="package.json
editors/quasi.tmLanguage.json
editors/quasi.language-configuration.json
editors/vscode/package.json"
if node_path=$(command -v node); then
    for j in $json_assets; do
        if json_err=$(node -e 'JSON.parse(require("fs").readFileSync(process.argv[1], "utf8"))' "$j" 2>&1); then
            ok "json parses: $j"
        else
            fail "json does not parse: $j${json_err:+ — $json_err}"
        fi
    done
else
    fail "node not on PATH — cannot validate JSON assets (npm toolchain missing?)"
fi

# 3. VS Code stub wires the shared assets one level up.
manifest=editors/vscode/package.json
if grep -q '"\.\./quasi\.tmLanguage\.json"' "$manifest" &&
    grep -q '"\.\./quasi\.language-configuration\.json"' "$manifest"; then
    ok "vscode stub references shared assets (../quasi.tmLanguage.json, ../quasi.language-configuration.json)"
else
    fail "vscode stub does not reference the shared assets"
fi

# 4. No unresolved merge-conflict markers under editors/.
conflict_hits=$(grep -rn -e '^<<<<<<<' -e '^=======$' -e '^>>>>>>>' editors/)
if [ -n "$conflict_hits" ]; then
    fail "conflict markers found under editors/:"
    printf '%s\n' "$conflict_hits"
else
    ok "no conflict markers under editors/"
fi

# 5. Root package.json exposes the npm test entry point.
if node -e '
    var p = JSON.parse(require("fs").readFileSync(process.argv[1], "utf8"));
    process.exit(p.scripts && typeof p.scripts.test === "string" ? 0 : 1)
' package.json 2>&1; then
    ok "root package.json exposes scripts.test (npm test entry point)"
else
    fail "root package.json does not expose a scripts.test entry point"
fi

# 6. The grammar-parity gate runs for real: the 23-check coverage-parity
#    suite must pass, not merely exist — CI gates syntax-coverage parity
#    across the shared grammar and the vim/vscode/emacs front ends.
parity_test=editors/vscode/test/grammar-parity.js
if [ -f "$parity_test" ]; then
    if parity_out=$(node "$parity_test" 2>&1); then
        ok "grammar parity gate passed: $parity_test (23 checks)"
    else
        fail "grammar parity gate failed: $parity_test"
        if [ -n "$parity_out" ]; then
            printf '%s\n' "$parity_out"
        fi
    fi
else
    fail "missing parity suite: $parity_test (23-check grammar-parity gate)"
fi

if [ "$status" -eq 0 ]; then
    printf 'check-editors: PASS\n'
else
    printf 'check-editors: FAIL\n'
fi
exit "$status"
