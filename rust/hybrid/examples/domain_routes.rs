//! Competing routes to the same final state across a regional restart.
mod assembly_trials;
#[path = "../../mpi/src/transport.rs"]
mod transport;
use assembly_trials::{experiment, sum, Result, Trial};
use nerdss_rs::{distributed::Exchange, Endpoint, ParticleId};

const ORIGINS: [[f64; 3]; 5] = [
    [0., 0., -247.],
    [-60., 0., 0.],
    [70., 0., 0.],
    [-0.4, 0., -245.45],
    [0.4, 0., -245.45],
];

#[derive(Default)]
struct Routes {
    owners: [u64; 5],
    squared: [u64; 5],
    // Store state+1 in each step's digit so absence differs from state U.
    history: u64,
}

impl Trial<6> for Routes {
    fn record<'a>(
        &mut self,
        t: usize,
        points: impl Iterator<Item = (ParticleId, usize, [f64; 3])>,
        states: impl Iterator<Item = (ParticleId, &'a [usize])>,
        mut bonds: impl Iterator<Item = (Endpoint, Endpoint)>,
        formed: u64,
        released: u64,
    ) -> Result<()> {
        if bonds.next().is_some() || formed != 0 || released != 0 {
            return Err(format!("unexpected bond at step {}", t + 1));
        }
        for (id, kind, p) in points {
            if kind >= ORIGINS.len() || id.0 != kind as u64 || !p.iter().all(|x| x.is_finite()) {
                return Err("unexpected member in conversion trial".into());
            }
            if kind == 0 && (p[2] - ORIGINS[0][2]).abs() > 1e-8 {
                return Err("explicit site left the plane".into());
            }
            self.owners[kind] += 1 << (4 * t);
            if t == 9 {
                self.squared[kind] = p
                    .iter()
                    .zip(ORIGINS[kind])
                    .map(|(x, origin)| (x - origin).powi(2))
                    .sum::<f64>()
                    .to_bits();
            }
        }
        for (id, sites) in states {
            if id.0 == 0 {
                let &[state @ 0..=2] = sites else {
                    return Err("expected one site with a U, P or Q state".into());
                };
                self.history += (state as u64 + 1) << (4 * t);
            }
        }
        Ok(())
    }

    fn combined(&self, team: &mut dyn Exchange) -> Result<Self> {
        let [a, b, c, d, e] = self.owners;
        let [p, q, r, s, u] = self.squared;
        let [a, b, c, d, e, p, q, r, s, u, history] =
            sum(team, [a, b, c, d, e, p, q, r, s, u, self.history])?;
        Ok(Self {
            owners: [a, b, c, d, e],
            squared: [p, q, r, s, u],
            history,
        })
    }

    fn sample(self) -> Result<[u64; 6]> {
        if self.owners != [0x1111111111; 5] {
            return Err("ownership differs from one per ID and step".into());
        }
        let mut prior = 1;
        for t in 0..10 {
            let entry = (self.history >> (4 * t)) & 15;
            if entry < prior || entry > 3 {
                return Err(format!("invalid state sequence at step {}", t + 1));
            }
            prior = entry;
        }
        let [p, q, r, s, u] = self.squared;
        Ok([self.history, p, q, r, s, u])
    }
}

fn main() -> Result<()> {
    transport::run(true, |team| experiment::<6, Routes>(team, 75001..=91384))
}
