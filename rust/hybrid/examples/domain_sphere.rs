//! P11. Free and rotating pair motion near a reflecting spherical wall.
mod pair_motion;
#[path = "../../mpi/src/transport.rs"]
mod transport;
use nerdss_rs::Model;
use pair_motion::{experiment, Result, Sample, Study};

struct Sphere;

fn radius([x, y, z]: [f64; 3]) -> f64 {
    x.hypot(y).hypot(z)
}

impl Study<11> for Sphere {
    fn observe(
        &self,
        row: &mut Sample<11>,
        _: &Model,
        id: u64,
        p: [f64; 3],
        free_final: bool,
    ) -> Result<()> {
        let gap = 40. - radius(p);
        if !gap.is_finite() || gap < -1e-10 {
            return Err("particle outside spherical wall".into());
        }
        if free_final {
            let x = if id == 0 { -39. } else { 39. };
            row[id as usize] = ((p[0] - x).powi(2) + p[1].powi(2) + p[2].powi(2)) / 120.;
            row[5 + id as usize] = gap / 40_f64.sqrt();
        }
        Ok(())
    }

    fn record_final(&self, row: &mut Sample<11>, a: [f64; 3], b: [f64; 3]) {
        let center = std::array::from_fn(|i| (a[i] + b[i]) / 2.);
        let [x, y, z] = center;
        row[4] = (x * x + (y - 39.75).powi(2) + z * z) / 54.;
        row[7] = (40. - radius(center)) / 18_f64.sqrt();
        for i in 0..3 {
            row[8 + i] = (b[i] - a[i]) / 2.;
        }
    }
}

fn main() -> Result<()> {
    transport::run(true, |team| {
        experiment(team, &Sphere, "sphere.inp", 70001..=86384)
    })
}
