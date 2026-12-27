use std::{env, process::ExitCode};

fn main() -> ExitCode {
    nerdss_rs_rsmpi::run(true, |world| {
        let pool = nerdss_rs_rayon::Pool::configured()?;
        nerdss_rs::cli::run_with_workers(env::args().skip(1), Some(world), Some(pool))
    })
}
