//! Serial NERDSS port. Validate the entire input before starting a run.
//!
//! ```
//! use nerdss_rs::Model;
//! let model = Model::load("../sample_inputs/VALIDATE_SUITE/unimolecular_reverse/uni_reverse.inp")?;
//! assert_eq!(model.last_iteration(), 19_999_999);
//! # Ok::<(), String>(())
//! ```
#[path = "bin/nerdss-data/mod.rs"]
pub mod analysis;
mod angles;
mod archive;
mod assembly;
pub mod batch;
mod binding;
mod bonded;
mod checkpoint;
pub mod cli;
mod compartment;
mod complex;
mod coordinates;
mod describe;
pub mod distributed;
mod events;
mod export;
mod fields;
mod gsl;
mod implicit;
mod input;
mod legacy;
pub mod legacy_wire;
mod math;
mod numerics;
mod output;
mod pair;
pub mod phases;
mod placement;
mod plane;
mod reaction;
mod reservoir;
mod rigid;
mod selection;
mod serial_order;
mod simulation;
mod site_rules;
mod spatial;
mod sphere;
mod topology;
mod transitions;
mod turnover;
pub mod workers;
pub mod workflow;
pub use angles::AssociationAngles;
pub use complex::{ComplexId, Endpoint, ParticleId};
pub use input::{editor, Document, Model};
pub use output::XyzLayout;
pub use pair::{Encounter, PairKernel1D, PairKernel3D, SurfaceKernel3D};
pub use simulation::Simulation;
#[cfg(feature = "candidate-search")]
pub use spatial::batch;
pub use spatial::{write_contacts, Contact};
type Result<T> = std::result::Result<T, String>;

fn read(path: &std::path::Path) -> Result<String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

// FNV-1a for accidental changes, not authentication.
fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
    })
}
