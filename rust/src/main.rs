use std::{env, process::ExitCode};

fn main() -> ExitCode {
    match nerdss_rs::workflow::run(env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("groove: {e}");
            ExitCode::FAILURE
        }
    }
}
