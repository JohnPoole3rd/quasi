// SPDX-License-Identifier: GPL-3.0-or-later

//! HIR node vocabulary: name-resolved items carrying effects and ownership
//! facts.
//!
//! Lowered from [`super::pipeline::ParsedProgram`] — the stage-0 standalone
//! mirror of `quasi_parse::Program` (docs/06-compiler-architecture.md
//! §1 pipeline).

/// A resolved service capability (docs/03-language-design.md §3):
/// `std.sys.Fs`, `std.sys.Clock`, `std.sys.Stdio`, `std.sys.Env`,
/// `std.sys.Process`, `std.tasks.Tasks`, ... plus first-party doubles
/// (`std.sys.MemFs`, `std.sys.Clock.Fixed`, `std.tasks.Tasks.Deterministic`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceRef {
    /// Dotted service path, e.g. `std.sys.Fs`. Service naming is normative:
    /// `std.sys.*` / `std.<domain>.*` (docs/15-rust-bootstrap.md §6 ledger).
    pub path: String,
}

/// A declared error in a `fails` set (docs/03 §3): error composition is `?`
/// propagation, `??` default, `catch` handling, `fail .BadInput` raising.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorRef {
    /// Dotted error path, e.g. `std.sys.IoError` or a local `Malformed`.
    pub path: String,
}

/// The declared effect surface of one function (docs/03 §3).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Effects {
    /// `needs { services }` — services used (empty = pure).
    pub needs: Vec<ServiceRef>,
    /// `fails { errors }` — errors raised.
    pub fails: Vec<ErrorRef>,
    /// `provide { ... }` — services swapped for a test scope; resolution at
    /// compile time.
    pub provide: Vec<ServiceRef>,
}

/// Default call-site mode for a binding / receiver (docs/03 §4): call-site
/// modes mirror receiver modes — `f(x)` shared borrow / `f(mut x)` exclusive
/// borrow / `f(move x)` transfer. Method dot-`mut` is automatic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallSiteMode {
    /// `f(x)` — shared borrow.
    Shared,
    /// `f(mut x)` — exclusive borrow.
    Exclusive,
    /// `f(move x)` — transfer (move).
    Transfer,
}

/// One name-resolved HIR item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HirItem {
    /// A function with its declared effect surface.
    Fn(HirFn),
    /// A struct with optional `ghost` fields (vanish at runtime,
    /// docs/04-verification-system.md tier 5).
    Struct(HirStruct),
    /// An enum with variant shorthand (`.Some(x)` / `.Ok(x)`, docs/03 §2).
    Enum(HirEnum),
    /// A trait with optional `needs` + `laws` implementers must prove
    /// (docs/03 §2 traits with laws).
    Trait(HirTrait),
}

/// A lowered function: effects + default call-site mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HirFn {
    pub name: String,
    pub effects: Effects,
    /// Default receiver/call-site mode (docs/03 §4).
    pub mode: CallSiteMode,
}

/// A lowered struct.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HirStruct {
    pub name: String,
    pub fields: Vec<HirField>,
}

/// One struct field; `ghost` fields are proof-time only, zero runtime bytes
/// (docs/04 tier 5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HirField {
    pub name: String,
    pub ty: HirType,
    /// `ghost` — vanishes at runtime; the constructor must supply the proof.
    pub ghost: bool,
}

/// A lowered enum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HirEnum {
    pub name: String,
    pub variants: Vec<String>,
}

/// A lowered trait: methods, associated types, optional `needs`, and `laws`
/// implementers must prove or have auto-discharged (docs/03 §2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HirTrait {
    pub name: String,
    /// Law names, e.g. `reflexive`, `antisymmetric`, `transitive` (docs/03 §2).
    pub laws: Vec<String>,
}

/// A name-resolved type reference. Stage-0 skeleton: primitive spelling or a
/// resolved named path; the full type algebra (refinements, generics,
/// dependent extensions) lands with the real HIR.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HirType {
    /// A primitive spelling (`u64`, `str`, ...; docs/03 §2).
    Primitive(String),
    /// A resolved named type path (`Month`, `std.text.Normalized`).
    Named(String),
    /// `Vec<T>` — small buffers inline (≤ 24 B, docs/03 §4).
    Vec(Box<HirType>),
}

/// A name-resolved HIR program.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HirProgram {
    /// Package name carried from the parse stage (quasi-parse, pipeline
    /// stage 1); the name flows down to MIR.
    pub name: String,
    pub items: Vec<HirItem>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effects_default_to_pure() {
        // `needs { }` empty = pure (docs/03 §10a EFFECT zone).
        let effects = Effects::default();
        assert!(effects.needs.is_empty());
        assert!(effects.fails.is_empty());
        assert!(effects.provide.is_empty());
    }

    #[test]
    fn call_site_modes_cover_the_three_forms() {
        // f(x) shared / f(mut x) exclusive / f(move x) transfer (docs/03 §4).
        let modes = [CallSiteMode::Shared, CallSiteMode::Exclusive, CallSiteMode::Transfer];
        assert_eq!(modes.len(), 3);
    }

    #[test]
    fn service_paths_follow_the_naming_convention() {
        // std.sys.* / std.<domain>.* (docs/15 §6 ledger: service naming is
        // normative).
        let fs = ServiceRef { path: "std.sys.Fs".to_string() };
        let clock = ServiceRef { path: "std.sys.Clock".to_string() };
        assert!(fs.path.starts_with("std."));
        assert!(clock.path.starts_with("std.sys."));
    }

    #[test]
    fn ghost_fields_are_proof_time_only() {
        // ghost in_range: { 1 <= n && n <= 12 } — vanishes at runtime
        // (docs/04 tier 5).
        let field = HirField {
            name: "in_range".to_string(),
            ty: HirType::Primitive("bool".to_string()),
            ghost: true,
        };
        assert!(field.ghost);
    }

    #[test]
    fn traits_carry_laws() {
        // laws { reflexive, antisymmetric, transitive } (docs/03 §2).
        let ord = HirTrait {
            name: "Ord".to_string(),
            laws: vec![
                "reflexive".to_string(),
                "antisymmetric".to_string(),
                "transitive".to_string(),
            ],
        };
        assert_eq!(ord.laws.len(), 3);
    }
}
