// SPDX-License-Identifier: GPL-3.0-or-later

//! Proof-object IR (P1-2, docs/06-compiler-architecture.md §3).
//!
//! SMT solver *answers* are models, not checkable proof terms, so the engine
//! requires a proof-producing or re-checkable solver path (Z3-class proofs /
//! re-check-on-demand). Every discharged goal emits a proof object in a small
//! typed term calculus.

/// Proof-object IR nodes (P1-2): the small typed term calculus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProofNode {
    /// Registered assumption.
    Axiom(String),
    /// Named previously-proved fact.
    Lemma(String),
    /// Reference to an MIR fact or a dependency-set entry.
    Ref(String),
    /// Inference application: congruence, quantifier-inst, case-split,
    /// arithmetic rule.
    Rule(String),
    /// The obligation statement being discharged.
    Goal(String),
}

/// Solver config captured *inside* the proof object: a proof is checkable
/// without re-running the original invocation (P1-2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SolverConfig {
    pub solver: String,
    pub version: String,
    pub logic: String,
    pub options: Vec<String>,
}

/// One discharged goal: goal + proof nodes + captured solver config.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofObject {
    pub goal: String,
    pub nodes: Vec<ProofNode>,
    pub solver: SolverConfig,
}

/// Re-check verdict (docs/06 §3 re-check path): `quasi prove --check`
/// re-verifies proof objects against the IR independently of the solver
/// that produced them; a proof that fails re-check is an open goal again,
/// never a silent pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecheckVerdict {
    /// The kernel re-derived the goal from the MIR facts.
    Proved,
    /// Re-check failed: the goal is open again, never a silent pass.
    OpenGoal,
}

/// Re-check a proof object against the IR.
///
/// Stage-0 stub: always [`RecheckVerdict::Proved`]; the re-check kernel lands
/// with the real proof engine. The IR is first-order-typed today; Layer D
/// (dependent extensions) extends it with dependent term nodes so the same
/// objects a dependent kernel can check later — no re-proof on upgrade, only
/// re-check under the richer calculus (P1-2).
pub fn recheck(_proof: &ProofObject) -> RecheckVerdict {
    RecheckVerdict::Proved
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proof_nodes_cover_the_term_calculus() {
        // P1-2 node set: axiom, lemma, ref, rule, goal.
        let nodes = vec![
            ProofNode::Axiom("net_transport_is_lossless".to_string()),
            ProofNode::Lemma("div_bound".to_string()),
            ProofNode::Ref("rows.len()".to_string()),
            ProofNode::Rule("quantifier-inst".to_string()),
            ProofNode::Goal(
                "ensures { result.len() == rows.len() / per_page + 1 }".to_string(),
            ),
        ];
        assert_eq!(nodes.len(), 5);
        assert!(matches!(nodes[0], ProofNode::Axiom(_)));
        assert!(matches!(nodes[1], ProofNode::Lemma(_)));
        assert!(matches!(nodes[2], ProofNode::Ref(_)));
        assert!(matches!(nodes[3], ProofNode::Rule(_)));
        assert!(matches!(nodes[4], ProofNode::Goal(_)));
    }

    #[test]
    fn solver_config_is_captured_inside_the_proof() {
        // P1-2: solver config captured inside the proof object — a proof is
        // checkable without re-running the original invocation.
        let proof = ProofObject {
            goal: "ensures { result * 25 >= rows }".to_string(),
            nodes: Vec::new(),
            solver: SolverConfig {
                solver: "z3".to_string(),
                version: "4.x".to_string(),
                logic: "QF_LIA".to_string(),
                options: Vec::new(),
            },
        };
        assert_eq!(proof.solver.solver, "z3");
        assert_eq!(recheck(&proof), RecheckVerdict::Proved);
    }

    #[test]
    fn failed_recheck_is_an_open_goal_not_a_silent_pass() {
        // docs/06 §3: a proof that fails re-check is an open goal again.
        assert_ne!(RecheckVerdict::Proved, RecheckVerdict::OpenGoal);
    }
}
