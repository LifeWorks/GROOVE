// Only the initializing thread holds the MPI transport.
#[path = "../../mpi/src/transport.rs"]
mod transport;
use std::{env, process::ExitCode};

fn main() -> ExitCode {
    let run = transport::run(true, |world| {
        let pool = nerdss_rs_rayon::Pool::configured()?;
        nerdss_rs::cli::run_with_workers(env::args().skip(1), Some(world), Some(pool))
    });
    if let Err(error) = run {
        eprintln!("groove-hybrid-native: {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
