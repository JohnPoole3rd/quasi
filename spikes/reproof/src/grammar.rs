//! Mini Layer-S grammar for the incremental-reproof spike.
//!
//! A deliberate subset of the frozen Layer-S surface (docs/04-verification-
//! system.md §3a): `fn` contracts with `requires`/`ensures` over Int
//! arithmetic, Bool, a `List` datatype with a small predicate library
//! (length/append/take/nth/head/sorted), and first-order quantifiers
//! (`forall`/`exists`). The spike measures SMT auto-discharge + incremental
//! reproof, not the full language.
//!
//! Surface rules (documented in spikes/reproof/README.md):
//! - `u64`/`i64`/`u32`/… map to `Int`; `List` is the inductive datatype;
//!   `Bool`/`bool` are booleans.
//! - `result` in a `requires`/`ensures` refers to the function's return
//!   value (defined by the body when one is present).
//! - Comparison chains (`0 <= n <= 100`) are sugar for conjunctions.
//! - Clause blocks (`requires`/`ensures`/body) accept comma-separated
//!   conjuncts, conjoined with `and`.
//! - Connectives accept symbol or word spellings: `&&`/`and`, `||`/`or`,
//!   `==>`/`implies`, `!`/`not`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    Int,
    List,
    Bool,
}

impl Ty {
    /// SMT-LIB sort name used by the encoder.
    pub fn sort(self) -> &'static str {
        match self {
            Ty::Int => "Int",
            Ty::List => "L",
            Ty::Bool => "Bool",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Int(i64),
    Var(String),
    Nil,
    True,
    False,
    App(String, Vec<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Neg(Box<Expr>),
    Not(Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Implies(Box<Expr>, Box<Expr>),
    Eq(Box<Expr>, Box<Expr>),
    Ne(Box<Expr>, Box<Expr>),
    Lt(Box<Expr>, Box<Expr>),
    Le(Box<Expr>, Box<Expr>),
    Gt(Box<Expr>, Box<Expr>),
    Ge(Box<Expr>, Box<Expr>),
    Forall(String, Ty, Box<Expr>),
    Exists(String, Ty, Box<Expr>),
}

#[derive(Debug, Clone)]
pub struct Param {
    pub name: String,
    pub ty: Ty,
}

#[derive(Debug, Clone)]
pub struct Contract {
    pub name: String,
    /// Source file stem, e.g. `001-page-count-covers`.
    pub file: String,
    pub params: Vec<Param>,
    pub ret: Ty,
    pub requires: Option<Expr>,
    pub ensures: Vec<Expr>,
    pub body: Option<Expr>,
    /// Raw source text (comment-stripped by the encoder for obligation
    /// identity hashing — docs/04 §3b step 5: statement + dependency set).
    pub source: String,
}

// ─────────────────────────────── lexer ───────────────────────────────

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Ident(String),
    Num(i64),
    LParen,
    RParen,
    LBrace,
    RBrace,
    Comma,
    Colon,
    Dot,
    Arrow,   // ->
    DArrow,  // ==>
    EqEq,    // ==
    NeEq,    // !=
    Le,      // <=
    Ge,      // >=
    Lt,      // <
    Gt,      // >
    Plus,
    Minus,
    Star,
    Slash,
    AndAnd,
    OrOr,
    Bang,
    Eof,
}

fn lex(src: &str) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = src.chars().collect();
    let mut toks = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        // line comments: `//` and `///`
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let mut s = String::new();
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                s.push(chars[i]);
                i += 1;
            }
            toks.push(Tok::Ident(s));
            continue;
        }
        if c.is_numeric() {
            let mut s = String::new();
            while i < chars.len() && chars[i].is_numeric() {
                s.push(chars[i]);
                i += 1;
            }
            let n: i64 = s
                .parse()
                .map_err(|_| format!("integer literal too large: {s}"))?;
            toks.push(Tok::Num(n));
            continue;
        }
        // three-char punctuators first (`==>` implication)
        if i + 2 < chars.len() {
            let three: String = chars[i..i + 3].iter().collect();
            if three == "==>" {
                toks.push(Tok::DArrow);
                i += 3;
                continue;
            }
        }
        // two-char punctuators next
        if i + 1 < chars.len() {
            let two: String = chars[i..i + 2].iter().collect();
            let t = match two.as_str() {
                "->" => Some(Tok::Arrow),
                "==" => Some(Tok::EqEq),
                "!=" => Some(Tok::NeEq),
                "<=" => Some(Tok::Le),
                ">=" => Some(Tok::Ge),
                "&&" => Some(Tok::AndAnd),
                "||" => Some(Tok::OrOr),
                "=>" => Some(Tok::DArrow), // `=>` also accepted as implication
                _ => None,
            };
            if let Some(t) = t {
                toks.push(t);
                i += 2;
                continue;
            }
        }
        let t = match c {
            '(' => Tok::LParen,
            ')' => Tok::RParen,
            '{' => Tok::LBrace,
            '}' => Tok::RBrace,
            ',' => Tok::Comma,
            ':' => Tok::Colon,
            '.' => Tok::Dot,
            '+' => Tok::Plus,
            '-' => Tok::Minus,
            '*' => Tok::Star,
            '/' => Tok::Slash,
            '<' => Tok::Lt,
            '>' => Tok::Gt,
            '!' => Tok::Bang,
            _ => return Err(format!("unexpected character: {c:?}")),
        };
        toks.push(t);
        i += 1;
    }
    toks.push(Tok::Eof);
    Ok(toks)
}

// ─────────────────────────────── parser ───────────────────────────────

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> &Tok {
        &self.toks[self.pos.min(self.toks.len() - 1)]
    }

    fn advance(&mut self) {
        if self.pos < self.toks.len() - 1 {
            self.pos += 1;
        }
    }

    fn eat(&mut self, t: &Tok, what: &str) -> Result<(), String> {
        if self.peek() == t {
            self.advance();
            Ok(())
        } else {
            Err(format!("expected {what}, found {:#?}", self.peek()))
        }
    }

    fn eat_kw(&mut self, kw: &str) -> Result<(), String> {
        match self.peek() {
            Tok::Ident(s) if s == kw => {
                self.advance();
                Ok(())
            }
            _ => Err(format!("expected `{kw}`, found {:#?}", self.peek())),
        }
    }

    fn eat_ident(&mut self) -> Result<String, String> {
        match self.peek().clone() {
            Tok::Ident(s) => {
                self.advance();
                Ok(s)
            }
            _ => Err(format!("expected identifier, found {:#?}", self.peek())),
        }
    }

    fn at_kw(&self, kw: &str) -> bool {
        matches!(self.peek(), Tok::Ident(s) if s == kw)
    }

    fn parse_ty(&mut self) -> Result<Ty, String> {
        let s = self.eat_ident()?;
        match s.as_str() {
            "Int" | "u64" | "i64" | "u32" | "i32" | "u8" | "usize" | "isize" => Ok(Ty::Int),
            "List" => Ok(Ty::List),
            "Bool" | "bool" => Ok(Ty::Bool),
            other => Err(format!("unknown type: {other}")),
        }
    }

    fn parse_contract(&mut self) -> Result<Contract, String> {
        if self.at_kw("pub") {
            self.advance();
        }
        self.eat_kw("fn")?;
        let name = self.eat_ident()?;
        self.eat(&Tok::LParen, "`(` after fn name")?;
        let mut params = Vec::new();
        if self.peek() != &Tok::RParen {
            loop {
                let pname = self.eat_ident()?;
                self.eat(&Tok::Colon, "`:` in parameter")?;
                let pty = self.parse_ty()?;
                params.push(Param {
                    name: pname,
                    ty: pty,
                });
                if self.peek() == &Tok::Comma {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.eat(&Tok::RParen, "`)` closing parameters")?;
        let mut ret = Ty::Int;
        if self.peek() == &Tok::Arrow {
            self.advance();
            ret = self.parse_ty()?;
        }
        let mut requires = None;
        let mut ensures = Vec::new();
        loop {
            if self.at_kw("requires") {
                self.advance();
                self.eat(&Tok::LBrace, "`{` after requires")?;
                if requires.is_some() {
                    return Err("duplicate requires clause".into());
                }
                requires = Some(self.parse_clause()?);
                self.eat(&Tok::RBrace, "`}` closing requires")?;
            } else if self.at_kw("ensures") {
                self.advance();
                self.eat(&Tok::LBrace, "`{` after ensures")?;
                ensures.push(self.parse_clause()?);
                self.eat(&Tok::RBrace, "`}` closing ensures")?;
            } else {
                break;
            }
        }
        // optional body block
        let body = if self.peek() == &Tok::LBrace {
            self.advance();
            let b = self.parse_clause()?;
            self.eat(&Tok::RBrace, "`}` closing body")?;
            Some(b)
        } else {
            None
        };
        if self.peek() != &Tok::Eof {
            return Err(format!("trailing input: {:#?}", self.peek()));
        }
        Ok(Contract {
            name,
            file: String::new(), // filled by the corpus reader
            params,
            ret,
            requires,
            ensures,
            body,
            source: String::new(),
        })
    }

    fn parse_expr(&mut self) -> Result<Expr, String> {
        self.parse_implication()
    }

    fn parse_implication(&mut self) -> Result<Expr, String> {
        let left = self.parse_or()?;
        if self.peek() == &Tok::DArrow || self.at_kw("implies") {
            self.advance();
            let right = self.parse_implication()?;
            return Ok(Expr::Implies(Box::new(left), Box::new(right)));
        }
        Ok(left)
    }

    fn parse_or(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_and()?;
        while self.peek() == &Tok::OrOr || self.at_kw("or") {
            self.advance();
            let right = self.parse_and()?;
            left = Expr::Or(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_cmp()?;
        while self.peek() == &Tok::AndAnd || self.at_kw("and") {
            self.advance();
            let right = self.parse_cmp()?;
            left = Expr::And(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_cmp(&mut self) -> Result<Expr, String> {
        // Comparison chains (`0 <= n <= 100`) fold into conjunctions of
        // pairwise comparisons, per the surface rules in the module doc.
        let mut operands = vec![self.parse_add()?];
        let mut ops: Vec<&'static str> = Vec::new();
        loop {
            let op = match self.peek() {
                Tok::EqEq => "==",
                Tok::NeEq => "!=",
                Tok::Lt => "<",
                Tok::Le => "<=",
                Tok::Gt => ">",
                Tok::Ge => ">=",
                _ => break,
            };
            self.advance();
            ops.push(op);
            operands.push(self.parse_add()?);
        }
        // Fold pairwise comparisons into a conjunction: each link shares
        // its right operand with the next link's left operand (`0 <= n <=
        // 100` → `And(Le(0, n), Le(n, 100))`); a single comparison stays
        // a bare comparison, not `And(operand, comparison)`.
        let mut iter = operands.into_iter();
        let mut prev = iter
            .next()
            .ok_or_else(|| "comparison chain without operands".to_string())?;
        let mut acc: Option<Expr> = None;
        for (op, right) in ops.into_iter().zip(iter) {
            let cmp = match op {
                "==" => Expr::Eq(Box::new(prev.clone()), Box::new(right.clone())),
                "!=" => Expr::Ne(Box::new(prev.clone()), Box::new(right.clone())),
                "<" => Expr::Lt(Box::new(prev.clone()), Box::new(right.clone())),
                "<=" => Expr::Le(Box::new(prev.clone()), Box::new(right.clone())),
                ">" => Expr::Gt(Box::new(prev.clone()), Box::new(right.clone())),
                _ => Expr::Ge(Box::new(prev.clone()), Box::new(right.clone())),
            };
            acc = Some(match acc {
                Some(a) => Expr::And(Box::new(a), Box::new(cmp)),
                None => cmp,
            });
            prev = right;
        }
        Ok(acc.unwrap_or(prev))
    }

    /// A clause block (`requires` / `ensures` / body): comma-separated
    /// expressions conjoined with `and`.
    fn parse_clause(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_expr()?;
        while self.peek() == &Tok::Comma {
            self.advance();
            let right = self.parse_expr()?;
            left = Expr::And(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_add(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_mul()?;
        loop {
            match self.peek() {
                Tok::Plus => {
                    self.advance();
                    let right = self.parse_mul()?;
                    left = Expr::Add(Box::new(left), Box::new(right));
                }
                Tok::Minus => {
                    self.advance();
                    let right = self.parse_mul()?;
                    left = Expr::Sub(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_mul(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_unary()?;
        loop {
            match self.peek() {
                Tok::Star => {
                    self.advance();
                    let right = self.parse_unary()?;
                    left = Expr::Mul(Box::new(left), Box::new(right));
                }
                Tok::Slash => {
                    self.advance();
                    let right = self.parse_unary()?;
                    left = Expr::Div(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        match self.peek() {
            Tok::Minus => {
                self.advance();
                Ok(Expr::Neg(Box::new(self.parse_unary()?)))
            }
            Tok::Bang => {
                self.advance();
                Ok(Expr::Not(Box::new(self.parse_unary()?)))
            }
            Tok::Ident(s) if s == "not" => {
                self.advance();
                Ok(Expr::Not(Box::new(self.parse_unary()?)))
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        match self.peek().clone() {
            Tok::Num(n) => {
                self.advance();
                Ok(Expr::Int(n))
            }
            Tok::LParen => {
                self.advance();
                let e = self.parse_expr()?;
                self.eat(&Tok::RParen, "`)`")?;
                Ok(e)
            }
            Tok::Ident(s) => match s.as_str() {
                "nil" => {
                    self.advance();
                    Ok(Expr::Nil)
                }
                "true" => {
                    self.advance();
                    Ok(Expr::True)
                }
                "false" => {
                    self.advance();
                    Ok(Expr::False)
                }
                "forall" | "exists" => {
                    self.advance();
                    let var = self.eat_ident()?;
                    self.eat(&Tok::Colon, "`:` in quantifier")?;
                    let ty = self.parse_ty()?;
                    self.eat(&Tok::Dot, "`.` after quantifier type")?;
                    let body = self.parse_expr()?;
                    Ok(if s == "forall" {
                        Expr::Forall(var, ty, Box::new(body))
                    } else {
                        Expr::Exists(var, ty, Box::new(body))
                    })
                }
                _ => {
                    self.advance();
                    if self.peek() == &Tok::LParen {
                        self.advance();
                        let mut args = Vec::new();
                        if self.peek() != &Tok::RParen {
                            loop {
                                args.push(self.parse_expr()?);
                                if self.peek() == &Tok::Comma {
                                    self.advance();
                                } else {
                                    break;
                                }
                            }
                        }
                        self.eat(&Tok::RParen, "`)` closing application")?;
                        Ok(Expr::App(s, args))
                    } else {
                        Ok(Expr::Var(s))
                    }
                }
            },
            other => Err(format!("unexpected token in expression: {other:?}")),
        }
    }
}

/// Parse one contract from source text. `file` names the source file stem.
pub fn parse(src: &str, file: &str) -> Result<Contract, String> {
    let toks = lex(src)?;
    let mut p = Parser { toks, pos: 0 };
    let mut c = p.parse_contract()?;
    c.file = file.to_string();
    c.source = src.to_string();
    Ok(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_arithmetic_contract() {
        let src = r#"
            // a pagination contract
            pub fn page_count(rows: u64) -> u64
                requires { rows >= 0 }
                ensures  { result * 25 >= rows }
            {
                (rows + 24) / 25
            }
        "#;
        let c = parse(src, "t").unwrap();
        assert_eq!(c.name, "page_count");
        assert_eq!(c.params[0].ty, Ty::Int);
        assert!(c.requires.is_some());
        assert_eq!(c.ensures.len(), 1);
        assert!(c.body.is_some());
    }

    #[test]
    fn parses_chain_and_quantifiers() {
        let src = r#"
            pub fn ok(n: u64) -> bool
                requires { 0 <= n <= 10 }
                ensures  { forall k: u64. k >= n ==> nth(nil, k) == 0 }
        "#;
        let c = parse(src, "t").unwrap();
        assert_eq!(c.ensures.len(), 1);
        assert!(c.body.is_none());
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse("pub fn () -> ", "t").is_err());
        assert!(parse("", "t").is_err());
    }

    #[test]
    fn comma_separated_clauses_conjoin() {
        let src = r#"
            pub fn f(rows: u64, per_page: u64) -> u64
                requires { rows >= 0, per_page > 0 }
                ensures  { result >= 0, result * per_page >= rows }
            {
                (rows + per_page - 1) / per_page
            }
        "#;
        let c = parse(src, "t").unwrap();
        assert!(c.requires.is_some());
        assert_eq!(c.ensures.len(), 1); // one clause block, comma-conjoined
        assert_eq!(c.ensures[0], Expr::And(
            Box::new(Expr::Ge(Box::new(Expr::Var("result".into())), Box::new(Expr::Int(0)))),
            Box::new(Expr::Ge(
                Box::new(Expr::Mul(
                    Box::new(Expr::Var("result".into())),
                    Box::new(Expr::Var("per_page".into())),
                )),
                Box::new(Expr::Var("rows".into())),
            )),
        ));
    }

    #[test]
    fn arrow_implication_token() {
        let src = r#"
            pub fn f(n: u64) -> bool
                requires { n > 0 }
                ensures  { n > 10 ==> result }
        "#;
        let c = parse(src, "t").unwrap();
        assert!(matches!(c.ensures[0], Expr::Implies(_, _)));
    }

    #[test]
    fn comparison_chain_folds_to_conjunction() {
        let src = r#"
            pub fn f(n: u64) -> bool
                requires { 0 <= n <= 100 }
        "#;
        let c = parse(src, "t").unwrap();
        // 0 <= n <= 100  ==>  (0 <= n) && (n <= 100)
        assert_eq!(c.requires, Some(Expr::And(
            Box::new(Expr::Le(Box::new(Expr::Int(0)), Box::new(Expr::Var("n".into())))),
            Box::new(Expr::Le(Box::new(Expr::Var("n".into())), Box::new(Expr::Int(100)))),
        )));
    }
}
