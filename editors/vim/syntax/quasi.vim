"! syntax/quasi.vim — minimal Quasi syntax highlighting (phase-0 stub).
"
" Vocabulary mirrors editors/quasi.tmLanguage.json and the language design
" (docs/03-language-design.md, docs/10-pseudocode.md, guides/11-style.md).
" Install by copying or symlinking editors/vim into ~/.vim (syntax/ and
" ftdetect/ subtrees) or via your plugin manager. See editors/README.md.
"
" Covers: comments (// code, /// docs, # manifest), strings (double with
" $-interpolation, raw r"...", triple """, char), numbers (int, float, hex,
" duration literals), attributes (#[...], #![...], @derive(...)), keywords
" (declaration / control / clause zones), types, variant shorthand, and
" operators. Stub scope: no fold expressions, no embedded syntax.

if exists("b:current_syntax")
  finish
endif

syntax case match

" -- comments ---------------------------------------------------------------
" Two comment forms only in sources (// and ///); # for package manifests.
syntax match quasiComment     "//.*" contains=@Spell
syntax match quasiDocComment  "///.*" contains=@Spell
syntax match quasiManifestComment "#.*" contains=@Spell

" -- strings ----------------------------------------------------------------
syntax region quasiString      start=+"+ skip=+\\"+ end=+"+
      \ contains=quasiInterpVar,quasiInterpExpr,quasiEscape
syntax region quasiRawString   start=+\<r"+ end=+"+
syntax region quasiTripleString start=+"""+ end=+"""+
      \ contains=quasiInterpVar,quasiInterpExpr,quasiEscape
syntax match  quasiChar        "'[^']*'"
syntax match  quasiEscape      +\\.+ contained
syntax match  quasiInterpVar   +\$\w\++ contained
syntax region quasiInterpExpr  start=+\${+ end=+}+ contained
      \ contains=quasiInterpVar

" -- numbers ----------------------------------------------------------------
syntax match quasiNumber      "\<\d[\d_]*\>"
syntax match quasiFloat       "\<\d[\d_]*\.[\d_]*\%([eE][+-]\?\d\+\)\?\>"
syntax match quasiHex         "\<0[xX][0-9a-fA-F][0-9a-fA-F_]*\>"
syntax match quasiDuration    "\<\d\+\%(\d*\%(ms\|min\|h\|s\)\)\+\>"

" -- attributes -------------------------------------------------------------
" #[total], #[perf(...)], #![dialect(...)] — attributes precede keywords.
syntax match quasiAttribute /#\[\%(\w\+\)\?[^]]*]/
syntax match quasiAttrAt    /@\w\+\%(([^)]*)\)\?/
syntax match quasiDialect   /\v<(quick|contracted|proved)>/

" -- keywords (docs/03 §10a clause zones) -----------------------------------
syntax keyword quasiDeclaration pub fn struct enum trait impl service layer
      \ test const let type use macro policy embed refactor resource schedule
      \ env plugin tenant boundary domain axiom
syntax keyword quasiControl if else for in match return is catch fail defer
      \ errdefer fork race parallel timeout unsafe mut move dyn as self ghost
      \ linear
syntax keyword quasiClause intend requires ensures needs fails provide laws
      \ where task cache on_fail

" -- types & variants -------------------------------------------------------
syntax match quasiTypePrim
      \ /\v<(bool|u8|u16|u32|u64|u128|i8|i16|i32|i64|i128|f32|f64|str|char|void)>/
syntax match quasiType "\<[A-Z]\w*\>"
syntax match quasiVariant "\.[A-Z]\w*\%(\.\w\+\)*"

" -- operators --------------------------------------------------------------
syntax match quasiArrow     /->/
syntax match quasiFatArrow  /=>/
syntax match quasiRange     /\.\.=\|\.\./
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
highlight default link quasiHex              Number
highlight default link quasiDuration         Number
highlight default link quasiAttribute        Function
highlight default link quasiAttrAt           Function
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
highlight default link quasiQuestion         Operator
highlight default link quasiOperator         Operator

let b:current_syntax = "quasi"
