// SPDX-License-Identifier: GPL-3.0-or-later

//! MIR node vocabulary: the formal-semantics layer.
//!
//! Lowered from [`super::pipeline::HirInput`] — the stage-0 standalone mirror
//! of `quasi_hir::HirProgram` (docs/06-compiler-architecture.md
//! §1). The node set is normative — the trust hinge over which contracts
//! become proof obligations (docs/06 §1, docs/15-rust-bootstrap.md §6 ledger).

/// Primitive types (docs/03-language-design.md §2): no hidden float
/// semantics — NaN-producing ops are opt-in (`@nan`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Primitive {
    Bool,
    U8,
    U16,
    U32,
    U64,
    U128,
    I8,
    I16,
    I32,
    I64,
    I128,
    F32,
    F64,
    /// `str` — UTF-8 text.
    Str,
    /// `char` — Unicode scalar, refined.
    Char,
    /// `void` — the unit type.
    Void,
}

impl Primitive {
    /// The canonical spec spelling (docs/03 §2 primitives table).
    pub fn name(self) -> &'static str {
        match self {
            Primitive::Bool => "bool",
            Primitive::U8 => "u8",
            Primitive::U16 => "u16",
            Primitive::U32 => "u32",
            Primitive::U64 => "u64",
            Primitive::U128 => "u128",
            Primitive::I8 => "i8",
            Primitive::I16 => "i16",
            Primitive::I32 => "i32",
            Primitive::I64 => "i64",
            Primitive::I128 => "i128",
            Primitive::F32 => "f32",
            Primitive::F64 => "f64",
            Primitive::Str => "str",
            Primitive::Char => "char",
            Primitive::Void => "void",
        }
    }
}

/// A refinement type: `type Name : Base where pred` (docs/03 §2,
/// docs/10-pseudocode.md §2) — e.g. `Month : u8 where 1..=12`,
/// `NonEmptyStr : str where len > 0`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refinement {
    pub name: String,
    pub base: Box<Type>,
    /// The enforcing predicate, in the spec language.
    pub predicate: String,
}

/// MIR type algebra (stage-0 skeleton).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Primitive(Primitive),
    /// Refinement: base + predicate, canonical declaration form
    /// `type Name : Base where pred` (docs/03 §2).
    Refinement(Refinement),
    /// `Vec<T>` — small buffers inline (≤ 24 B, docs/03 §4).
    Vec(Box<Type>),
    /// `Option<T>` — variant shorthand `.Some(x)` / `.None` (docs/03 §2).
    Option(Box<Type>),
}

/// One lowered function: the unit obligations are generated over
/// (docs/04-verification-system.md §3b). Declared effects are carried down
/// from HIR (docs/03 §3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MirFunction {
    pub name: String,
    pub ret: Type,
    /// `needs { services }` carried from HIR.
    pub needs: Vec<String>,
    /// `fails { errors }` carried from HIR.
    pub fails: Vec<String>,
}

/// A lowered MIR program.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MirProgram {
    /// Package name carried from HIR (quasi-hir, pipeline stage 2); the name
    /// flows down to obligations (quasi-prove) and backends (quasi-codegen).
    pub name: String,
    pub functions: Vec<MirFunction>,
}

/// Lower a HIR program into MIR (formal semantics).
///
/// Stage-0 stub: returns a MIR program carrying only the package name. The
/// real lowering lands with the stage-0 compiler; the Stage-2 equivalence
/// criterion is golden MIR equivalence vs `qtc0` (docs/15 §3).
pub fn lower(program: &crate::pipeline::HirInput) -> MirProgram {
    MirProgram {
        name: program.name.clone(),
        functions: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primitives_match_the_spec_table() {
        // docs/03-language-design.md §2: bool, u8..u128, i8..i128, f32, f64,
        // str, char, void — sixteen primitives, no hidden float semantics.
        let spellings: Vec<&str> = vec![
            Primitive::Bool,
            Primitive::U8,
            Primitive::U16,
            Primitive::U32,
            Primitive::U64,
            Primitive::U128,
            Primitive::I8,
            Primitive::I16,
            Primitive::I32,
            Primitive::I64,
            Primitive::I128,
            Primitive::F32,
            Primitive::F64,
            Primitive::Str,
            Primitive::Char,
            Primitive::Void,
        ]
        .iter()
        .map(|p| p.name())
        .collect();
        assert_eq!(spellings.len(), 16);
        assert!(spellings.contains(&"bool"));
        assert!(spellings.contains(&"u128"));
        assert!(spellings.contains(&"i128"));
        assert!(spellings.contains(&"str"));
        assert!(spellings.contains(&"char"));
        assert!(spellings.contains(&"void"));
    }

    #[test]
    fn refinement_uses_the_canonical_declaration_form() {
        // type Month : u8 where 1..=12 (docs/03 §2).
        let month = Type::Refinement(Refinement {
            name: "Month".to_string(),
            base: Box::new(Type::Primitive(Primitive::U8)),
            predicate: "1..=12".to_string(),
        });
        match month {
            Type::Refinement(refinement) => {
                assert_eq!(refinement.name, "Month");
                assert_eq!(refinement.predicate, "1..=12");
            }
            other => panic!("expected a refinement, got {other:?}"),
        }
    }

    #[test]
    fn lowered_functions_carry_effects() {
        // needs/fails carried down from HIR (docs/03 §3).
        let func = MirFunction {
            name: "load_page".to_string(),
            ret: Type::Vec(Box::new(Type::Primitive(Primitive::Str))),
            needs: vec!["std.sys.Fs".to_string()],
            fails: vec!["std.sys.IoError".to_string(), "Malformed".to_string()],
        };
        assert_eq!(func.needs, vec!["std.sys.Fs"]);
        assert_eq!(func.fails.len(), 2);
    }

    #[test]
    fn lower_produces_a_mir_program() {
        // The package name flows from HIR down the pipeline (quasi-hir,
        // pipeline stage 2 → MIR).
        let hir = crate::pipeline::HirInput {
            name: "paginate".to_string(),
        };
        let mir = lower(&hir);
        assert!(mir.functions.is_empty());
        assert_eq!(mir.name, "paginate");
    }
}
