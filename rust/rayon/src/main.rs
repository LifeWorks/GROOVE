use std::{env, process::ExitCode};

fn main() -> ExitCode {
    let run = nerdss_rs_rayon::Pool::configured()
        .and_then(|pool| nerdss_rs::cli::run_with_workers(env::args().skip(1), None, Some(pool)));
    match run {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("nerdss-rs-rayon: {e}");
            ExitCode::FAILURE
        }
    }
}
