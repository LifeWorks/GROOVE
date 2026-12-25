//! P11. Reversible attachment to an explicitly diffusing membrane point.
mod assembly_trials;
#[path = "../../mpi/src/transport.rs"]
mod transport;
use assembly_trials::{experiment, sum, Result, Trial};
use nerdss_rs::{distributed::Exchange, Endpoint, ParticleId};

const START: [[f64; 3]; 3] = [[-0.047, -0.016, -374.85], [50., 50., 0.], [0., 0., -376.]];

#[derive(Default)]
struct Localization {
    owners: [u64; 3],
    squared: [u64; 3],
    // Counts of bonds, formations and releases in four bits per step.
    events: [u64; 3],
}

impl Trial<4> for Localization {
    fn record<'a>(
        &mut self,
        t: usize,
        points: impl Iterator<Item = (ParticleId, usize, [f64; 3])>,
        _states: impl Iterator<Item = (ParticleId, &'a [usize])>,
        bonds: impl Iterator<Item = (Endpoint, Endpoint)>,
        formed: u64,
        released: u64,
    ) -> Result<()> {
        for (id, kind, p) in points {
            if kind >= 3 || id.0 != kind as u64 || !p.iter().all(|x| x.is_finite()) {
                return Err("unexpected member in localization trial".into());
            }
            if kind == 2 && (p[2] - START[2][2]).abs() > 1e-8 {
                return Err("membrane center moved off the plane".into());
            }
            self.owners[kind] += 1 << (4 * t);
            if t == 9 {
                self.squared[kind] = p
                    .iter()
                    .zip(START[kind])
                    .map(|(x, origin)| (x - origin).powi(2))
                    .sum::<f64>()
                    .to_bits();
            }
        }
        for (a, b) in bonds {
            if (a.min(b), a.max(b)) != (Endpoint::new(0, 1), Endpoint::new(2, 0)) {
                return Err("unexpected partner in localization trial".into());
            }
            self.events[0] += 1 << (4 * t);
        }
        self.events[1] += formed << (4 * t);
        self.events[2] += released << (4 * t);
        Ok(())
    }

    fn combined(&self, team: &mut dyn Exchange) -> Result<Self> {
        let [a, b, c] = self.owners;
        let [x, y, z] = self.squared;
        let [l, m, n] = self.events;
        let [a, b, c, x, y, z, l, m, n] = sum(team, [a, b, c, x, y, z, l, m, n])?;
        Ok(Self {
            owners: [a, b, c],
            squared: [x, y, z],
            events: [l, m, n],
        })
    }

    fn sample(self) -> Result<[u64; 4]> {
        if self.owners != [0x1111111111; 3] {
            return Err("incorrect particle ownership".into());
        }
        let mut mask = 0;
        let mut previous = 0;
        for t in 0..10 {
            let [bound, plus, minus] = self.events.map(|v| (v >> (4 * t)) & 15);
            if bound > 1 || plus + minus > 1 || previous + plus != bound + minus {
                return Err(format!("inconsistent bond event at step {}", t + 1));
            }
            previous = bound;
            mask |= bound << t;
        }
        let [a, b, m] = self.squared;
        Ok([mask, a, b, m])
    }
}

fn main() -> Result<()> {
    transport::run(true, |team| {
        experiment::<4, Localization>(team, 41001..=57384)
    })
}
