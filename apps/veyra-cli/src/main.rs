//! `veyra` CLI binary entry point (M0 skeleton).
//!
//! CLI commands are implemented in M6-10/M6-12.

use std::process::ExitCode;

fn main() -> ExitCode {
    eprintln!(
        "veyra: M0 workspace skeleton; CLI implementation begins in M6 \
         (docs/PHASE_1_BACKLOG.md)."
    );
    ExitCode::FAILURE
}
