// SPDX-License-Identifier: GPL-3.0-or-later

//! Backends: the artifact shapes the pipeline emits
//! (docs/06-compiler-architecture.md §1, §7).
//!
//! Native codegen via Clang/LLVM first (Blood's proven path); own optimizing
//! backend later with the refinement theorem attached (Rattle's endgame).
//! Benchmark apps ship in-repo so speed claims are reproducible by anyone —
//! including agents.

use super::pipeline::MirInput;

/// Backend kinds per the pipeline (docs/06 §1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendKind {
    /// Native: Clang/LLVM first; own O3-class backend later with the
    /// refinement theorem attached (docs/06 §7).
    Native,
    /// WASM: wasm-ld; small modules (25–27% smaller than Rust gz, Blood).
    Wasm,
    /// GPU: later — PTX / SPIR-V / StableHLO (Rattle's accelerator matrix).
    Gpu,
}

/// One codegen artifact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeArtifact {
    pub backend: BackendKind,
    /// Module name — stage-0 placeholder; the real artifact lands with the
    /// LLVM bindings (inkwell, docs/15-rust-bootstrap.md §1).
    pub module: String,
}

/// The backend's canonical spelling.
pub fn backend_name(kind: BackendKind) -> &'static str {
    match kind {
        BackendKind::Native => "native",
        BackendKind::Wasm => "wasm",
        BackendKind::Gpu => "gpu",
    }
}

/// Generate an artifact from a MIR program.
///
/// Stage-0 stub: placeholder artifact per backend; the real backends land
/// with the stage-0 compiler (LLVM via `inkwell`, docs/15 §1). The backend
/// must prove meaning preservation (refinement theorem) before proofs can be
/// claimed to reach the executable (docs/06 §1).
pub fn codegen(_program: &MirInput, backend: BackendKind) -> CodeArtifact {
    CodeArtifact {
        backend,
        module: format!("quasi-{}", backend_name(backend)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backends_match_the_pipeline() {
        // docs/06 §1: native (Clang/LLVM first), wasm (wasm-ld), gpu later.
        let backends = [BackendKind::Native, BackendKind::Wasm, BackendKind::Gpu];
        assert_eq!(backends.len(), 3);
        assert_eq!(backend_name(BackendKind::Native), "native");
        assert_eq!(backend_name(BackendKind::Wasm), "wasm");
        assert_eq!(backend_name(BackendKind::Gpu), "gpu");
    }

    #[test]
    fn stage0_codegen_returns_an_artifact_per_backend() {
        let program = MirInput::default();
        for backend in [BackendKind::Native, BackendKind::Wasm, BackendKind::Gpu] {
            let artifact = codegen(&program, backend);
            assert_eq!(artifact.backend, backend);
            assert!(artifact.module.starts_with("quasi-"));
        }
    }
}
