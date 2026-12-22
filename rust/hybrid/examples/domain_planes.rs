//! P11. Free and bound displacement on the plane and across dimensions.
mod pair_motion;
#[path = "../../mpi/src/transport.rs"]
mod transport;
use nerdss_rs::Model;
use pair_motion::{experiment, Result, Sample, Study};

struct Plane;

impl Study for Plane {
    fn observe(
        &self,
        row: &mut Sample,
        model: &Model,
        id: u64,
        p: [f64; 3],
        free_final: bool,
    ) -> Result<()> {
        let soluble = id == 0 && model.is_mixed();
        if !soluble && p[2] != -100. {
            return Err("point left the plane".into());
        }
        if free_final {
            let (x, d) = if id == 0 { (-50., 1.331) } else { (50., 0.778) };
            let n = if soluble { 3. } else { 2. };
            let dz = if soluble { p[2] } else { 0. };
            row[id as usize] = ((p[0] - x).powi(2) + p[1].powi(2) + dz.powi(2)) / (2. * n * d);
        }
        Ok(())
    }

    fn record_final(&self, row: &mut Sample, a: [f64; 3], b: [f64; 3]) {
        row[4] = ((a[0] + b[0]).powi(2) + (a[1] + b[1]).powi(2)) * 0.25;
    }
}

fn main() -> Result<()> {
    transport::run(true, |team| {
        experiment(team, &Plane, "planes.inp", 20001..=28192)
    })
}
