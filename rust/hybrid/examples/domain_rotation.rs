//! Run the common P11 experiment with the direct MPI adapter.
mod rotation;
#[path = "../../mpi/src/transport.rs"]
mod transport;

fn main() -> Result<(), String> {
    transport::run(true, |team| rotation::experiment(team))
}
