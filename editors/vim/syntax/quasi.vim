"! syntax/quasi.vim — minimal Quasi syntax highlighting (phase-0 stub).
"
" Vocabulary mirrors editors/quasi.tmLanguage.json and the language design
" (docs/03-language-design.md, docs/10-pseudocode.md, guides/11-style.md).
" Install by copying or symlinking editors/vim into ~/.vim (syntax/ and
" ftdetect/ subtrees) or via your plugin manager. See editors/README.md.
"
" Covers: comments (// code, /// docs, # manifest), strings (double with
" $-interpolation, raw r"...", triple """, char), numbers (int, float incl.
" exponent form, hex, binary (0b...), duration literals with multi-char units
" ns/ms/min/h/s combinable like 1h30min, size literals with units b/kb/mb/gb/tb
" like 64mb; both allow _ digit separators), attributes (#[...], #![...],
" @derive(...); dialect names quick/contracted/proved scoped inside
" attribute brackets),
" [section] manifest headers, keywords (declaration / control / clause
" zones), types, variant shorthand, function calls and parameters, and
" operators incl. member dots. Stub scope: no fold expressions, no embedded
" syntax.

if exists("b:current_syntax")
  finish
endif

syntax case match

" -- comments ---------------------------------------------------------------
" Two comment forms only in sources (// and ///); # for package manifests.
syntax match quasiComment     "//.*" contains=@Spell keepend
syntax match quasiDocComment  "///.*" contains=@Spell keepend
syntax match quasiManifestComment "#.*" contains=@Spell keepend

" -- strings ----------------------------------------------------------------
syntax region quasiString      start=+"+ skip=+\\"+ end=+"+ keepend
      \ contains=quasiInterpVar,quasiInterpExpr,quasiEscape
syntax region quasiRawString   start=+\<r"+ end=+"+ keepend
syntax region quasiTripleString start=+"""+ end=+"""+ keepend
      \ contains=quasiInterpVar,quasiInterpExpr,quasiEscape
syntax match  quasiChar        /'\%([^']*\|\\.\)'/ keepend
syntax match  quasiEscape      +\\.+ contained
syntax match  quasiInterpVar   +\$\w\++ contained
syntax region quasiInterpExpr  start=+\${+ end=+}+ contained
      \ contains=quasiInterpVar

" -- numbers ----------------------------------------------------------------
syntax match quasiNumber      "\<\d[\d_]*\>"
syntax match quasiFloat       "\<\d[\d_]*\.[\d_]*\%([eE][+-]\?\d\+\)\?\>"
syntax match quasiFloatExp    "\<\d[\d_]*[eE][+-]\?\d\+\>"
syntax match quasiNumberBin   "\<0[bB][01][01_]*\>"
syntax match quasiHex         "\<0[xX][0-9a-fA-F][0-9a-fA-F_]*\>"
syntax match quasiNumberSize  "\<\d[\d_]*\%([\d_]*\%(kb\|mb\|gb\|tb\|b\)\)\+\>"
syntax match quasiDuration    "\<\d[\d_]*\%([\d_]*\%(ns\|ms\|min\|h\|s\)\)\+\>"

" -- attributes -------------------------------------------------------------
" #[total], #[perf(...)], #![dialect(...)] — attributes precede keywords.
syntax match quasiAttribute /#\(!\)\?\[\%(\w\+\)\?[^]]*]/ contains=quasiDialect
syntax match quasiAttrAt    /@\w\+\%(([^)]*)\)\?/
syntax match quasiDialect   /\v<(quick|contracted|proved)>/

" -- manifests & calls -------------------------------------------------------
" [section] headers (package.quasi manifests); call sites and parameters
" (mirror the grammar's manifest-section / function-call / parameter rules).
syntax match quasiSection   /^\s*\[[A-Za-z_][A-Za-z0-9_]*\]\s*$/
syntax match quasiFuncCall  /\l\w*\ze\s*(/
syntax match quasiParam     /\l\w*\ze\s*:/

" -- keywords (docs/03 §10a clause zones) -----------------------------------
syntax keyword quasiDeclaration pub fn struct enum trait impl service layer
      \ test const let type use macro policy embed refactor resource schedule
      \ env plugin tenant boundary domain axiom rel focus
syntax keyword quasiControl if else for while in match return is catch fail
      \ defer errdefer fork race parallel timeout unsafe mut move dyn as self
      \ Self assert ghost linear result
syntax keyword quasiClause intend requires ensures needs fails provide laws
      \ where task cache on_fail temporal

" -- types & variants -------------------------------------------------------
syntax match quasiTypePrim
      \ /\v<(bool|u8|u16|u32|u64|u128|i8|i16|i32|i64|i128|f32|f64|str|char|void)>/
syntax match quasiType "\<[A-Z]\w*\>"
syntax match quasiVariant "\.[A-Z]\w*\%(\.\w\+\)*"

" -- operators --------------------------------------------------------------
syntax match quasiArrow     /->/
syntax match quasiFatArrow  /=>/
syntax match quasiRange     /\.\.=\|\.\./
syntax match quasiMemberDot /\.\ze\l\w*/
syntax match quasiQuestion  /\v\?\?|\?/
syntax match quasiOperator  /==\|!=\|<=\|>=\|+\+\|[-*\/%=!<>]\|&&\|||/

" -- highlight links --------------------------------------------------------
highlight default link quasiComment          Comment
highlight default link quasiDocComment       PreProc
highlight default link quasiManifestComment  Comment
highlight default link quasiString           String
highlight default link quasiRawString        String
highlight default link quasiTripleString     String
highlight default link quasiChar             Character
highlight default link quasiEscape           SpecialChar
highlight default link quasiInterpVar        Identifier
highlight default link quasiInterpExpr       Identifier
highlight default link quasiNumber           Number
highlight default link quasiFloat            Float
highlight default link quasiFloatExp         Float
highlight default link quasiHex              Number
highlight default link quasiDuration         Number
highlight default link quasiNumberBin        Number
highlight default link quasiNumberSize       Number
highlight default link quasiAttribute        Function
highlight default link quasiAttrAt           Function
highlight default link quasiSection          Title
highlight default link quasiFuncCall         Function
highlight default link quasiParam            Identifier
highlight default link quasiDialect          Constant
highlight default link quasiDeclaration      Keyword
highlight default link quasiControl          Keyword
highlight default link quasiClause           Keyword
highlight default link quasiTypePrim         Type
highlight default link quasiType             Type
highlight default link quasiVariant          Constant
highlight default link quasiArrow            Keyword
highlight default link quasiFatArrow         Keyword
highlight default link quasiRange            Operator
highlight default link quasiMemberDot        Delimiter
highlight default link quasiQuestion         Operator
highlight default link quasiOperator         Operator

let b:current_syntax = "quasi"
