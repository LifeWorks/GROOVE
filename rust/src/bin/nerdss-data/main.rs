use std::{env, io, process::ExitCode};
fn main() -> ExitCode {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let mut out = io::BufWriter::new(io::stdout().lock());
    if let Err(e) = nerdss_rs::analysis::write(&args, &mut out) {
        eprintln!("nerdss-data: {e}");
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
