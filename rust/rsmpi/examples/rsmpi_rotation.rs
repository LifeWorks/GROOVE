//! Run the same P11 sample generator and oracle with the portable adapter.
#[path = "../../hybrid/examples/rotation/mod.rs"]
mod rotation;

fn main() -> std::process::ExitCode {
    nerdss_rs_rsmpi::run(true, rotation::experiment)
}
