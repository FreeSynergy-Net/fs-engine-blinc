//! The window binary of FreeSynergy on Blinc, as the starter spawns it: `fs-engine-blinc-window --program <name> --frontend <name>`.
//!
//! It judges its start (arguments and `XDG_RUNTIME_DIR`) and ends with the exit code the starter reads. The attach to the program host
//! (the private runtime folder, the `attach` socket, the peer check, A1 row 15112) follows with the crates it needs; until then a valid
//! start ends with the contract exit code and says why on stderr, never a window without a host.
//!
//! Pattern: Facade – one function judges the start, `main` only maps the result to an exit code.

use fs_engine_blinc_window::args::{EXIT_CONTRACT, Start};

fn main() {
    let start = Start::read(
        std::env::args().skip(1),
        std::env::var_os("XDG_RUNTIME_DIR"),
    );
    let code = match start {
        Err((code, why)) => {
            eprintln!("fs-engine-blinc-window: {why}");
            code
        }
        Ok(start) => {
            eprintln!(
                "fs-engine-blinc-window: {} / {}: the attach to the program host is not built into this window yet",
                start.args.program, start.args.frontend
            );
            EXIT_CONTRACT
        }
    };
    std::process::exit(code);
}
