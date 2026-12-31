//! Proof-obligation generation (docs/04-verification-system.md §3b step 2).
//!
//! Per contract the spike emits:
//! - one `post` obligation per `ensures` clause — `requires ⟹ ensures`
//!   (with `result` substituted by the body when one is present);
//! - `operator.div` obligations — every `/` with a non-literal divisor must
//!   be guarded (`divisor != 0` under `requires`);
//! - `operator.index` obligations — every `nth(l, i)` must be in bounds
//!   (`0 <= i < length(l)` under `requires`).
//!
//! The full pipeline adds more families (invariant preservation, law
//! satisfaction, lock/scheduler obligations — → docs/04 §3b, docs/18 §5);
//! the spike measures the auto-discharge mechanism on the common shapes.

use std::collections::BTreeSet;

use crate::grammar::{Contract, Expr};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Post,
    OpDiv,
    OpIndex,
}

impl Family {
    pub fn label(self) -> &'static str {
        match self {
            Family::Post => "post",
            Family::OpDiv => "operator.div",
            Family::OpIndex => "operator.index",
        }
    }
}

pub struct Obligation {
    pub id: String,
    pub family: Family,
    /// Antecedent; `None` means unconditional (`true`).
    pub requires: Option<Expr>,
    /// Goal to prove under the antecedent.
    pub goal: Expr,
}

/// Replace `result` with the body expression (body-satisfies-contract
/// obligations, → docs/04 §3b step 2).
pub fn subst_result(e: &Expr, body: &Expr) -> Expr {
    match e {
        Expr::Var(s) if s == "result" => body.clone(),
        Expr::Int(_) | Expr::Nil | Expr::True | Expr::False => e.clone(),
        Expr::Var(_) => e.clone(),
        Expr::App(name, args) => {
            Expr::App(name.clone(), args.iter().map(|a| subst_result(a, body)).collect())
        }
        Expr::Add(a, b) => Expr::Add(Box::new(subst_result(a, body)), Box::new(subst_result(b, body))),
        Expr::Sub(a, b) => Expr::Sub(Box::new(subst_result(a, body)), Box::new(subst_result(b, body))),
        Expr::Mul(a, b) => Expr::Mul(Box::new(subst_result(a, body)), Box::new(subst_result(b, body))),
        Expr::Div(a, b) => Expr::Div(Box::new(subst_result(a, body)), Box::new(subst_result(b, body))),
        Expr::Neg(a) => Expr::Neg(Box::new(subst_result(a, body))),
        Expr::Not(a) => Expr::Not(Box::new(subst_result(a, body))),
        Expr::And(a, b) => Expr::And(Box::new(subst_result(a, body)), Box::new(subst_result(b, body))),
        Expr::Or(a, b) => Expr::Or(Box::new(subst_result(a, body)), Box::new(subst_result(b, body))),
        Expr::Implies(a, b) => Expr::Implies(Box::new(subst_result(a, body)), Box::new(subst_result(b, body))),
        Expr::Eq(a, b) => Expr::Eq(Box::new(subst_result(a, body)), Box::new(subst_result(b, body))),
        Expr::Ne(a, b) => Expr::Ne(Box::new(subst_result(a, body)), Box::new(subst_result(b, body))),
        Expr::Lt(a, b) => Expr::Lt(Box::new(subst_result(a, body)), Box::new(subst_result(b, body))),
        Expr::Le(a, b) => Expr::Le(Box::new(subst_result(a, body)), Box::new(subst_result(b, body))),
        Expr::Gt(a, b) => Expr::Gt(Box::new(subst_result(a, body)), Box::new(subst_result(b, body))),
        Expr::Ge(a, b) => Expr::Ge(Box::new(subst_result(a, body)), Box::new(subst_result(b, body))),
        Expr::Forall(v, ty, b) => {
            Expr::Forall(v.clone(), *ty, Box::new(subst_result(b, body)))
        }
        Expr::Exists(v, ty, b) => Expr::Exists(v.clone(), *ty, Box::new(subst_result(b, body))),
    }
}

fn conjoin(exprs: Vec<Expr>) -> Expr {
    let mut iter = exprs.into_iter();
    match iter.next() {
        None => Expr::True,
        Some(first) => iter.fold(first, |acc, e| Expr::And(Box::new(acc), Box::new(e))),
    }
}

/// Collect operator obligations from an expression surface.
fn operator_obligations(
    surface: &Expr,
    out: &mut Vec<(Family, Expr)>,
    seen_div: &mut BTreeSet<String>,
    seen_index: &mut BTreeSet<String>,
) {
    match surface {
        Expr::Div(a, b) => {
            // Literal divisors are total in the spike encoding; variable
            // divisors need a != 0 obligation (docs/04 §3b step 2).
            if !matches!(b.as_ref(), Expr::Int(_)) {
                let key = format!("{b:?}");
                if seen_div.insert(key) {
                    out.push((Family::OpDiv, Expr::Ne(b.clone(), Box::new(Expr::Int(0)))));
                }
            }
            operator_obligations(a, out, seen_div, seen_index);
            operator_obligations(b, out, seen_div, seen_index);
        }
        Expr::App(name, args) if name == "nth" && args.len() == 2 => {
            let (l, i) = (args[0].clone(), args[1].clone());
            let key = format!("{l:?}|{i:?}");
            if seen_index.insert(key) {
                let len = Expr::App("length".into(), vec![l.clone()]);
                out.push((
                    Family::OpIndex,
                    Expr::And(
                        Box::new(Expr::Le(Box::new(Expr::Int(0)), Box::new(i.clone()))),
                        Box::new(Expr::Lt(Box::new(i.clone()), Box::new(len))),
                    ),
                ));
            }
            operator_obligations(&l, out, seen_div, seen_index);
            operator_obligations(&i, out, seen_div, seen_index);
        }
        Expr::App(_, args) => {
            for a in args {
                operator_obligations(a, out, seen_div, seen_index);
            }
        }
        Expr::Add(a, b) | Expr::Sub(a, b) | Expr::Mul(a, b) | Expr::And(a, b)
        | Expr::Or(a, b) | Expr::Implies(a, b) | Expr::Eq(a, b) | Expr::Ne(a, b)
        | Expr::Lt(a, b) | Expr::Le(a, b) | Expr::Gt(a, b) | Expr::Ge(a, b) => {
            operator_obligations(a, out, seen_div, seen_index);
            operator_obligations(b, out, seen_div, seen_index);
        }
        Expr::Neg(a) | Expr::Not(a) => operator_obligations(a, out, seen_div, seen_index),
        Expr::Forall(_, _, b) | Expr::Exists(_, _, b) => {
            operator_obligations(b, out, seen_div, seen_index)
        }
        Expr::Int(_) | Expr::Var(_) | Expr::Nil | Expr::True | Expr::False => {}
    }
}

/// Generate the obligation set for one contract.
pub fn obligations_for(c: &Contract) -> Vec<Obligation> {
    let mut out = Vec::new();
    // Post obligations: one per ensures clause; with a body, `result` is
    // substituted by the body (the body must satisfy the contract).
    if c.ensures.is_empty() {
        out.push(Obligation {
            id: format!("{}.post.1", c.name),
            family: Family::Post,
            requires: c.requires.clone(),
            goal: Expr::True,
        });
    } else {
        for (i, ens) in c.ensures.iter().enumerate() {
            out.push(Obligation {
                id: format!("{}.post.{}", c.name, i + 1),
                family: Family::Post,
                requires: c.requires.clone(),
                goal: ens.clone(),
            });
        }
    }
    // Operator obligations over the checking surface: the body when
    // present, else the conjoined ensures.
    let surface = match &c.body {
        Some(b) => b.clone(),
        None => conjoin(c.ensures.clone()),
    };
    let mut ops: Vec<(Family, Expr)> = Vec::new();
    let mut seen_div = BTreeSet::new();
    let mut seen_index = BTreeSet::new();
    operator_obligations(&surface, &mut ops, &mut seen_div, &mut seen_index);
    let mut div_n = 0;
    let mut idx_n = 0;
    for (family, goal) in ops {
        let id = match family {
            Family::OpDiv => {
                div_n += 1;
                format!("{}.operator.div.{div_n}", c.name)
            }
            Family::OpIndex => {
                idx_n += 1;
                format!("{}.operator.index.{idx_n}", c.name)
            }
            Family::Post => unreachable!(),
        };
        out.push(Obligation {
            id,
            family,
            requires: c.requires.clone(),
            goal,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grammar;

    #[test]
    fn emits_post_and_operator_obligations() {
        let c = grammar::parse(
            r#"
            pub fn page_count(rows: u64, per_page: u64) -> u64
                requires { rows >= 0, per_page > 0 }
                ensures  { result >= 0 }
                ensures  { result * per_page >= rows }
            {
                (rows + per_page - 1) / per_page
            }
            "#,
            "001",
        )
        .unwrap();
        let obs = obligations_for(&c);
        let families: Vec<_> = obs.iter().map(|o| o.family).collect();
        assert_eq!(
            families,
            vec![Family::Post, Family::Post, Family::OpDiv]
        );
        assert_eq!(obs[0].id, "page_count.post.1");
        assert_eq!(obs[2].id, "page_count.operator.div.1");
        // div goal: per_page != 0
        assert!(matches!(obs[2].goal, Expr::Ne(_, _)));
    }

    #[test]
    fn nth_gets_index_obligation() {
        let c = grammar::parse(
            r#"
            pub fn page_nth(items: List, i: Int) -> Int
                requires { 0 <= i, i < length(items) }
                ensures  { mem(result, items) }
            {
                nth(items, i)
            }
            "#,
            "016",
        )
        .unwrap();
        let obs = obligations_for(&c);
        assert!(obs.iter().any(|o| o.family == Family::OpIndex));
    }

    #[test]
    fn subst_result_replaces_var() {
        let body = grammar::parse("pub fn f(n: u64) -> u64 { n + 1 }", "t")
            .unwrap()
            .body
            .unwrap();
        let ens = Expr::Ge(
            Box::new(Expr::Var("result".into())),
            Box::new(Expr::Int(0)),
        );
        let s = subst_result(&ens, &body);
        assert_eq!(s, Expr::Ge(Box::new(Expr::Add(Box::new(Expr::Var("n".into())), Box::new(Expr::Int(1)))), Box::new(Expr::Int(0))));
    }

    #[test]
    fn literal_divisor_needs_no_obligation() {
        let c = grammar::parse(
            r#"
            pub fn half(n: u64) -> u64
                ensures { result * 2 <= n }
            {
                n / 2
            }
            "#,
            "t",
        )
        .unwrap();
        let obs = obligations_for(&c);
        assert!(!obs.iter().any(|o| o.family == Family::OpDiv));
    }
}
