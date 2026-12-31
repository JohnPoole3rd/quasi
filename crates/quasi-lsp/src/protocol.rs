// SPDX-License-Identifier: GPL-3.0-or-later

//! JSON-RPC protocol envelope skeleton.
//!
//! The stage-0 LSP speaks the same JSON protocol the Quasi-written LSP will
//! speak later (docs/15-rust-bootstrap.md §4); every verdict is
//! machine-readable (docs/04-verification-system.md cross-cutting 1:
//! `--json`).

/// JSON-RPC version string (docs/15-rust-bootstrap.md §4).
pub const PROTOCOL_VERSION: &str = "2.0";

/// One JSON-RPC 2.0 envelope (stage-0 skeleton).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Envelope {
    pub jsonrpc: &'static str,
    pub id: u64,
    pub method: String,
    pub params: String,
}

/// Build an envelope for `method` (stage-0 skeleton).
pub fn envelope(method: &str, id: u64) -> Envelope {
    Envelope {
        jsonrpc: PROTOCOL_VERSION,
        id,
        method: method.to_string(),
        params: String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_is_json_rpc_2() {
        let env = envelope("initialize", 1);
        assert_eq!(env.jsonrpc, "2.0");
        assert_eq!(env.method, "initialize");
        assert_eq!(env.id, 1);
    }
}
