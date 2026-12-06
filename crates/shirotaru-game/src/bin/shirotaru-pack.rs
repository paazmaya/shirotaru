//! `shirotaru-pack`: see [`shirotaru_game::cli`].

use std::process::ExitCode;

fn main() -> ExitCode {
    let code = shirotaru_game::cli::run(
        std::env::args_os(),
        &mut std::io::stdout(),
        &mut std::io::stderr(),
    );
    ExitCode::from(code)
}
