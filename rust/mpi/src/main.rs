mod transport;
use std::{env, process::ExitCode};

fn main() -> ExitCode {
    if let Err(e) = transport::run(false, |world| {
        nerdss_rs::cli::run(env::args().skip(1), Some(world))
    }) {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
