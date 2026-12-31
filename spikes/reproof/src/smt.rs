//! SMT-LIB2 encoding of Layer-S contracts — the "SMT mapping" of
//! docs/04-verification-system.md §3a.
//!
//! Sort map: `Int` → `Int`, `List` → datatype `L` (`nil | cons(item, next)`),
//! `Bool` → `Bool`. The predicate library (length/append/take/nth/head/
//! sorted/mem) is declared as functions with structural defining axioms, so
//! quantifier-free and constructor-level goals auto-discharge; deep induction
//! goals fall to manual (or Layer D, → docs/04 §3a).
//!
//! Division: Z3's built-in `/` on `Int` is uninterpreted (measured: goals
//! come back `sat` for want of division semantics), so `a / b` encodes as
//! `(qdiv a b)` with per-occurrence Euclidean div/mod instance axioms
//! (`a = q*b + r`, `0 <= r < |b|`, guarded by `b != 0`) — quantifier-free,
//! so the script stays decidable at solver-startup speed.
//!
//! Unknown application names become uninterpreted function symbols (Int-
//! valued by default); the full language adds explicit predicate declarations
//! (→ docs/04 §3a predicate library).

use std::collections::{BTreeSet, HashMap};

use crate::grammar::{Expr, Ty};

/// Solver config folded into every obligation identity hash
/// (docs/04 §3b step 5: cache keys include solver version/config).
pub const SOLVER_CONFIG: &str = "z3;timeout=2000";

/// Symbols whose presence in an obligation's dependency set pulls the `L`
/// datatype (and its predicate library) into the script preamble.
const LIST_SYMBOLS: &[&str] = &[
    "nil", "L", "cons", "length", "append", "take", "nth", "head", "sorted", "mem",
];

/// Structural defining axioms per library predicate. Each block is
/// self-contained: it references only the predicate itself and the
/// `nil`/`cons` constructors of `L`, so any subset can be included
/// independently (on-demand preamble, → docs/04 §3a mapping).
fn axioms_for(name: &str) -> &'static str {
    match name {
        // length
        "length" => {
            "(assert (= (length nil) 0))\n\
             (assert (forall ((x Int) (y L)) (= (length (cons x y)) (+ 1 (length y)))))\n"
        }
        // append
        "append" => {
            "(assert (forall ((l L)) (= (append nil l) l)))\n\
             (assert (forall ((x Int) (y L) (r L)) (= (append (cons x y) r) (cons x (append y r)))))\n"
        }
        // take
        "take" => {
            "(assert (forall ((n Int)) (= (take nil n) nil)))\n\
             (assert (forall ((x Int) (y L) (n Int)) (= (take (cons x y) n) (ite (<= n 0) nil (cons x (take y (- n 1)))))))\n"
        }
        // nth (total: index clamped at 0 for the empty-list default;
        // guarded recursion otherwise)
        "nth" => {
            "(assert (forall ((i Int)) (= (nth nil i) 0)))\n\
             (assert (forall ((x Int) (y L) (i Int)) (=> (>= i 0) (= (nth (cons x y) i) (ite (= i 0) x (nth y (- i 1)))))))\n"
        }
        // head (nil default documented in README)
        "head" => {
            "(assert (= (head nil) 0))\n\
             (assert (forall ((x Int) (y L)) (= (head (cons x y)) x)))\n"
        }
        // sorted
        "sorted" => {
            "(assert (= (sorted nil) true))\n\
             (assert (forall ((x Int)) (= (sorted (cons x nil)) true)))\n\
             (assert (forall ((x Int) (y Int) (z L)) (= (sorted (cons x (cons y z))) (and (<= x y) (sorted (cons y z))))))\n"
        }
        // mem
        "mem" => {
            "(assert (forall ((x Int)) (= (mem x nil) false)))\n\
             (assert (forall ((x Int) (y Int) (z L)) (= (mem x (cons y z)) (or (= x y) (mem x z)))))\n"
        }
        _ => "",
    }
}

/// On-demand script preamble: solver options always; the `L` datatype,
/// library signatures, and structural defining axioms only for the library
/// symbols the obligation actually depends on. Pure-arithmetic obligations
/// get a quantifier-free script, which Z3 decides at solver-startup speed
/// (a full quantified preamble turns even trivial linear goals into
/// multi-second MBQI churn — measured during the phase-0 spike).
///
/// Sound as an identity input: the preamble is a pure function of `deps`,
/// and `deps` is already hashed into the obligation identity (docs/04 §3b
/// step 5).
pub fn preamble_for(deps: &BTreeSet<String>) -> String {
    let mut s = String::new();
    s.push_str("; --- Layer-S spike preamble (on-demand): options + used library symbols ---\n");
    s.push_str("(set-option :timeout 2000)\n");
    s.push_str("(set-option :print-success false)\n");
    if !deps.iter().any(|d| LIST_SYMBOLS.contains(&d.as_str())) {
        // Pure Int/Bool obligation: no datatype, no quantified axioms.
        return s;
    }
    s.push_str("(declare-datatypes ((L 0)) (((nil) (cons (item Int) (next L)))))\n");
    // Fixed order for determinism; `cons` is a datatype constructor, so it
    // needs no separate declare-fun.
    for name in ["length", "append", "take", "nth", "head", "sorted", "mem"] {
        if deps.contains(name) {
            if let Some((args, ret)) = library_sig(name) {
                let sorts: Vec<String> = args.iter().map(|t| t.sort().to_string()).collect();
                s.push_str(&format!(
                    "(declare-fun {name} ({}) {})\n",
                    sorts.join(" "),
                    ret.sort()
                ));
                s.push_str(axioms_for(name));
            }
        }
    }
    s
}

/// Library signatures: (argument types, return type).
pub fn library_sig(name: &str) -> Option<(Vec<Ty>, Ty)> {
    Some(match name {
        "cons" => (vec![Ty::Int, Ty::List], Ty::List),
        "length" => (vec![Ty::List], Ty::Int),
        "head" => (vec![Ty::List], Ty::Int),
        "append" => (vec![Ty::List, Ty::List], Ty::List),
        "take" => (vec![Ty::List, Ty::Int], Ty::List),
        "nth" => (vec![Ty::List, Ty::Int], Ty::Int),
        "sorted" => (vec![Ty::List], Ty::Bool),
        "mem" => (vec![Ty::Int, Ty::List], Ty::Bool),
        _ => return None,
    })
}

/// Infer the sort of an expression from the variable type environment.
fn infer_ty(e: &Expr, tys: &HashMap<String, Ty>) -> Result<Ty, String> {
    match e {
        Expr::Int(_) => Ok(Ty::Int),
        Expr::True | Expr::False => Ok(Ty::Bool),
        Expr::Nil => Ok(Ty::List),
        Expr::Var(s) => tys
            .get(s)
            .cloned()
            .ok_or_else(|| format!("unbound variable in type inference: {s}")),
        Expr::Add(..)
        | Expr::Sub(..)
        | Expr::Mul(..)
        | Expr::Div(..)
        | Expr::Neg(..) => Ok(Ty::Int),
        Expr::Not(..)
        | Expr::And(..)
        | Expr::Or(..)
        | Expr::Implies(..)
        | Expr::Eq(..)
        | Expr::Ne(..)
        | Expr::Lt(..)
        | Expr::Le(..)
        | Expr::Gt(..)
        | Expr::Ge(..)
        | Expr::Forall(..)
        | Expr::Exists(..) => Ok(Ty::Bool),
        Expr::App(name, args) => match library_sig(name) {
            Some((_, ret)) => Ok(ret),
            None => {
                for a in args {
                    infer_ty(a, tys)?;
                }
                Ok(Ty::Int)
            }
        },
    }
}

/// Encode expressions as SMT-LIB2 terms. Tracks the dependency set (library
/// symbols used), collects declarations for uninterpreted applications, and
/// accumulates the quantifier-free division instance axioms.
pub struct Encoder {
    /// Full `(declare-fun ...)` lines for unknown application names.
    pub declares: BTreeSet<String>,
    /// Library symbols this encoding depends on (obligation identity, → docs/04 §3b step 5).
    pub deps: BTreeSet<String>,
    /// Per-division-occurrence Euclidean div/mod axioms (quantifier-free).
    pub div_axioms: Vec<String>,
    next_bound: usize,
    next_rem: usize,
}

impl Encoder {
    pub fn new() -> Self {
        Encoder {
            declares: BTreeSet::new(),
            deps: BTreeSet::new(),
            div_axioms: Vec::new(),
            next_bound: 0,
            next_rem: 0,
        }
    }

    pub fn term(
        &mut self,
        e: &Expr,
        syms: &HashMap<String, String>,
        tys: &HashMap<String, Ty>,
    ) -> Result<String, String> {
        match e {
            Expr::Int(n) => Ok(if *n < 0 {
                format!("(- 0 {})", -n)
            } else {
                format!("{n}")
            }),
            Expr::Var(s) => syms
                .get(s)
                .cloned()
                .ok_or_else(|| format!("unbound variable: {s}")),
            Expr::Nil => {
                self.deps.insert("nil".into());
                self.deps.insert("L".into());
                Ok("nil".into())
            }
            Expr::True => Ok("true".into()),
            Expr::False => Ok("false".into()),
            Expr::App(name, args) => {
                self.deps.insert(name.clone());
                let mut ts = Vec::with_capacity(args.len());
                if let Some((sig, _)) = library_sig(name) {
                    if sig.len() != args.len() {
                        return Err(format!(
                            "`{name}` takes {} argument(s), got {}",
                            sig.len(),
                            args.len()
                        ));
                    }
                    for (i, (a, expect)) in args.iter().zip(sig.iter()).enumerate() {
                        let got = infer_ty(a, tys)?;
                        if got != *expect {
                            return Err(format!(
                                "argument {} of `{name}` has type {:?}, expected {:?}",
                                i + 1,
                                got,
                                expect
                            ));
                        }
                        ts.push(self.term(a, syms, tys)?);
                    }
                } else {
                    // Uninterpreted application: infer argument sorts, declare it.
                    let mut sorts = Vec::with_capacity(args.len());
                    for a in args {
                        let t = infer_ty(a, tys)?;
                        if t == Ty::List {
                            self.deps.insert("L".into());
                        }
                        sorts.push(t.sort().to_string());
                        ts.push(self.term(a, syms, tys)?);
                    }
                    self.declares.insert(format!(
                        "(declare-fun {name} ({}) Int)",
                        sorts.join(" ")
                    ));
                }
                Ok(format!("({name} {})", ts.join(" ")))
            }
            Expr::Add(a, b) => self.binop("+", a, b, syms, tys),
            Expr::Sub(a, b) => self.binop("-", a, b, syms, tys),
            Expr::Mul(a, b) => self.binop("*", a, b, syms, tys),
            Expr::Div(a, b) => {
                // Euclidean division, quantifier-free: `(qdiv a b)` plus a
                // per-occurrence remainder instance axiom guarded by
                // `b != 0` (Z3's built-in `/` is uninterpreted — measured).
                let ta = self.term(a, syms, tys)?;
                let tb = self.term(b, syms, tys)?;
                self.deps.insert("qdiv".into());
                self.declares
                    .insert("(declare-fun qdiv (Int Int) Int)".into());
                let rem = format!("rem{}", self.next_rem);
                self.next_rem += 1;
                self.declares
                    .insert(format!("(declare-fun {rem} () Int)"));
                self.div_axioms.push(format!(
                    "(assert (=> (distinct {tb} 0) (and (= {ta} (+ (* (qdiv {ta} {tb}) {tb}) {rem})) (>= {rem} 0) (< {rem} (abs {tb})))))"
                ));
                Ok(format!("(qdiv {ta} {tb})"))
            }
            Expr::Neg(a) => Ok(format!("(- {})", self.term(a, syms, tys)?)),
            Expr::Not(a) => Ok(format!("(not {})", self.term(a, syms, tys)?)),
            Expr::And(a, b) => self.binop("and", a, b, syms, tys),
            Expr::Or(a, b) => self.binop("or", a, b, syms, tys),
            Expr::Implies(a, b) => self.binop("=>", a, b, syms, tys),
            Expr::Eq(a, b) => self.binop("=", a, b, syms, tys),
            Expr::Ne(a, b) => self.binop("distinct", a, b, syms, tys),
            Expr::Lt(a, b) => self.binop("<", a, b, syms, tys),
            Expr::Le(a, b) => self.binop("<=", a, b, syms, tys),
            Expr::Gt(a, b) => self.binop(">", a, b, syms, tys),
            Expr::Ge(a, b) => self.binop(">=", a, b, syms, tys),
            Expr::Forall(v, ty, body) => self.quantifier("forall", v, *ty, body, syms, tys),
            Expr::Exists(v, ty, body) => self.quantifier("exists", v, *ty, body, syms, tys),
        }
    }

    fn binop(
        &mut self,
        op: &str,
        a: &Expr,
        b: &Expr,
        syms: &HashMap<String, String>,
        tys: &HashMap<String, Ty>,
    ) -> Result<String, String> {
        Ok(format!(
            "({op} {} {})",
            self.term(a, syms, tys)?,
            self.term(b, syms, tys)?
        ))
    }

    fn quantifier(
        &mut self,
        kw: &str,
        v: &str,
        ty: Ty,
        body: &Expr,
        syms: &HashMap<String, String>,
        tys: &HashMap<String, Ty>,
    ) -> Result<String, String> {
        // Fresh binder symbol avoids capture with same-named parameters.
        let binder = format!("b{}", self.next_bound);
        self.next_bound += 1;
        if ty == Ty::List {
            self.deps.insert("L".into());
        }
        let mut syms2 = syms.clone();
        let mut tys2 = tys.clone();
        syms2.insert(v.to_string(), binder.clone());
        tys2.insert(v.to_string(), ty);
        let body_smt = self.term(body, &syms2, &tys2)?;
        Ok(format!(
            "({kw} (({binder} {})) {body_smt})",
            ty.sort()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grammar;

    fn env() -> (HashMap<String, String>, HashMap<String, Ty>) {
        let mut syms = HashMap::new();
        let mut tys = HashMap::new();
        syms.insert("n".into(), "n".into());
        tys.insert("n".into(), Ty::Int);
        (syms, tys)
    }

    #[test]
    fn preamble_is_trimmed_to_dependencies() {
        let deps: BTreeSet<String> = ["length".to_string(), "L".to_string()]
            .into_iter()
            .collect();
        let p = preamble_for(&deps);
        assert!(p.contains("(declare-datatypes ((L 0))"));
        assert!(p.contains("(declare-fun length (L) Int)"));
        assert!(p.contains("(assert (= (length nil) 0))"));
        // Unused library predicates stay out of the script.
        assert!(!p.contains("(declare-fun append"));
        assert!(!p.contains("(assert (forall ((l L))"));
        assert!(p.contains("(set-option :timeout 2000)"));
    }

    #[test]
    fn pure_arithmetic_preamble_has_no_quantifiers() {
        let deps: BTreeSet<String> = BTreeSet::new();
        let p = preamble_for(&deps);
        assert!(!p.contains("(declare-datatypes"));
        assert!(!p.contains("forall"));
        assert!(p.contains("(set-option :timeout 2000)"));
        assert!(p.contains("(set-option :print-success false)"));
    }

    #[test]
    fn encodes_arithmetic_and_chain() {
        let (syms, tys) = env();
        let mut enc = Encoder::new();
        // 0 <= n <= 100 folds to (0 <= n) && (n <= 100)
        let e = grammar::parse(
            "pub fn f(n: u64) -> bool requires { 0 <= n <= 100 }",
            "t",
        )
        .unwrap();
        let s = enc.term(e.requires.as_ref().unwrap(), &syms, &tys).unwrap();
        assert_eq!(s, "(and (<= 0 n) (<= n 100))");
    }

    #[test]
    fn encodes_quantifier_with_fresh_binder() {
        let (syms, tys) = env();
        let mut enc = Encoder::new();
        let e = grammar::parse(
            "pub fn f(n: u64) -> bool ensures { forall n: List. length(n) >= 0 }",
            "t",
        )
        .unwrap();
        let s = enc.term(&e.ensures[0], &syms, &tys).unwrap();
        // binder must not capture the parameter `n`
        assert!(s.starts_with("(forall ((b0 L))"));
        assert!(s.contains("(length b0)"));
        assert!(enc.deps.contains("length"));
        assert!(enc.deps.contains("L"));
    }

    #[test]
    fn unknown_app_becomes_declared_uninterpreted() {
        let (syms, tys) = env();
        let mut enc = Encoder::new();
        let e = grammar::parse(
            "pub fn f(n: u64) -> bool ensures { score(n) >= 0 }",
            "t",
        )
        .unwrap();
        let s = enc.term(&e.ensures[0], &syms, &tys).unwrap();
        assert_eq!(s, "(>= (score n) 0)");
        assert!(enc.declares.contains("(declare-fun score (Int) Int)"));
    }

    #[test]
    fn division_encodes_euclidean_quotient_and_remainder() {
        let mut syms = HashMap::new();
        let mut tys = HashMap::new();
        for name in ["n", "d"] {
            syms.insert(name.to_string(), name.to_string());
            tys.insert(name.to_string(), Ty::Int);
        }
        let mut enc = Encoder::new();
        let e = grammar::parse("pub fn f(n: u64, d: u64) -> u64 { n / d }", "t").unwrap();
        let s = enc.term(e.body.as_ref().unwrap(), &syms, &tys).unwrap();
        // Built-in `/` is uninterpreted in Z3, so division gets its own
        // function symbol plus per-occurrence Euclidean axioms.
        assert_eq!(s, "(qdiv n d)");
        assert!(enc.declares.contains("(declare-fun qdiv (Int Int) Int)"));
        assert_eq!(enc.div_axioms.len(), 1);
        let ax = &enc.div_axioms[0];
        assert!(ax.contains("(distinct d 0)"));
        assert!(ax.contains("(= n (+ (* (qdiv n d) d) rem0))"));
        assert!(ax.contains("(>= rem0 0)"));
        assert!(ax.contains("(< rem0 (abs d))"));
    }

    #[test]
    fn library_arity_is_checked() {
        let (syms, tys) = env();
        let mut enc = Encoder::new();
        let e = grammar::parse(
            "pub fn f(n: u64) -> bool ensures { take(n, 3) }",
            "t",
        );
        // take expects (List, Int); passing an Int first must fail encoding
        match e {
            Ok(c) => {
                let err = enc.term(&c.ensures[0], &syms, &tys);
                assert!(err.is_err());
            }
            Err(_) => panic!("parse should succeed; type check happens at encode"),
        }
    }
}
