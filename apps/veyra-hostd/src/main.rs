//! `veyra-hostd` binary entry point (M0 skeleton).
//!
//! Host service startup, configuration and shutdown are implemented in M6-09.

use std::process::ExitCode;

fn main() -> ExitCode {
    if let Err(error) = veyra_platform::logging::init_logging() {
        eprintln!("veyra-hostd: failed to initialize logging: {error}");
        return ExitCode::FAILURE;
    }
    eprintln!(
        "veyra-hostd: M0 workspace skeleton; host service implementation begins in M6 \
         (docs/PHASE_1_BACKLOG.md)."
    );
    ExitCode::FAILURE
}
