//! P11. Free and bound axial motion on one line and with a soluble partner.
mod pair_motion;
#[path = "../../mpi/src/transport.rs"]
mod transport;

use nerdss_rs::Model;
use pair_motion::{experiment, Result, Sample, Study};

struct Fiber {
    mixed: bool,
}

impl Study for Fiber {
    fn observe(
        &self,
        row: &mut Sample,
        _: &Model,
        id: u64,
        p: [f64; 3],
        free_final: bool,
    ) -> Result<()> {
        let soluble = self.mixed && id == 1;
        if !soluble && (p[1] != 0. || p[2] != 0.) {
            return Err("point left its axial track".into());
        }
        if free_final {
            let x = if id == 0 { -50. } else { 50. };
            let n = if soluble { 3. } else { 1. };
            row[id as usize] = ((p[0] - x).powi(2) + p[1].powi(2) + p[2].powi(2)) / (40. * n);
        }
        Ok(())
    }

    fn record_final(&self, row: &mut Sample, a: [f64; 3], b: [f64; 3]) {
        row[4] = (a[0] + b[0]).powi(2) * 0.25;
    }
}

fn main() -> Result<()> {
    let mixed = match std::env::args().nth(3).as_deref() {
        Some("axial") => false,
        Some("mixed") => true,
        _ => return Err("expected input folder, scratch directory and axial or mixed".into()),
    };
    transport::run(true, |team| {
        experiment(team, &Fiber { mixed }, "fiber.inp", 30001..=62768)
    })
}
