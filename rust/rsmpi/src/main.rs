use std::{env, process::ExitCode};

fn main() -> ExitCode {
    nerdss_rs_rsmpi::run(false, |world| {
        nerdss_rs::cli::run(env::args().skip(1), Some(world))
    })
}
