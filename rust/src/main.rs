use std::{env, process::ExitCode};

fn main() -> ExitCode {
    match nerdss_rs::cli::run(env::args().skip(1), None) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("groove: {e}");
            ExitCode::FAILURE
        }
    }
}
