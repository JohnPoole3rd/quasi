// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared harness for quasi-cli integration tests.
//!
//! Cargo builds the `quasi` bin target before integration tests run and
//! exposes its path as `CARGO_BIN_EXE_quasi`, so these tests drive the real
//! binary end-to-end — complementing the unit tests in `src/`, which
//! exercise `run()` in-process.

use std::path::Path;
use std::process::Command;

/// One invocation of the `quasi` binary: captured streams + exit code.
pub struct Outcome {
    /// Everything the binary printed on stdout (verdicts, help).
    pub stdout: String,
    /// Everything the binary printed on stderr (usage errors).
    pub stderr: String,
    /// Process exit code: 0 for verdict/help, 2 for usage errors.
    pub code: i32,
}

/// Run `quasi <args>` with `dir` as the working directory.
pub fn quasi_in(dir: &Path, args: &[&str]) -> Outcome {
    let output = Command::new(env!("CARGO_BIN_EXE_quasi"))
        .current_dir(dir)
        .args(args)
        .output()
        .expect("cargo built the quasi bin target; running it should not fail");
    Outcome {
        stdout: String::from_utf8(output.stdout).expect("stdout is valid utf-8"),
        stderr: String::from_utf8(output.stderr).expect("stderr is valid utf-8"),
        code: output
            .status
            .code()
            .expect("quasi exited normally, not by signal"),
    }
}

/// Run `quasi <args>` in the current working directory.
pub fn quasi(args: &[&str]) -> Outcome {
    quasi_in(Path::new("."), args)
}
