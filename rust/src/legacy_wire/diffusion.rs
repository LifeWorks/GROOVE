//! Translation part of a Brownian step on complete owned groups.
//! Group identities follow the particles. A stream stays with its slab.
use super::{Member, Neighborhood, RankNeighborhood, Result};
use crate::math::Rng;

/// One rank's MT19937 stream for translational Brownian proposals.
/// The calling solver supplies the time step in microseconds and retains
/// responsibility for rotation, contacts, boundaries and migration.
#[derive(Clone)]
pub struct SlabDiffusion {
    random: Rng,
}

impl SlabDiffusion {
    pub fn new(seed: u32) -> Self {
        Self {
            random: Rng::new(seed),
        }
    }

    /// Import the little-endian LP64 GSL state for this same slab.
    pub fn from_gsl(bytes: &[u8]) -> Result<Self> {
        Ok(Self {
            random: Rng::decode_gsl(bytes)?,
        })
    }

    /// The generator is saved separately from the class records.
    pub fn gsl_state(&self) -> Vec<u8> {
        self.random.gsl_bytes().to_vec()
    }

    pub(super) fn validate(state: &RankNeighborhood, dt: f64) -> Result<()> {
        if !(dt.is_finite() && dt > 0.) {
            return Err("expected positive finite diffusion time".into());
        }
        for g in state.owned.complexes() {
            if g.diffusion
                .iter()
                .any(|d| *d < 0. || !(2. * dt * d).is_finite())
            {
                return Err(format!("invalid diffusion for group {}", g.id));
            }
        }
        Ok(())
    }

    /// Move each primary group once, in increasing global complex ID
    /// order. Preserve record order and keep the input and ghosts fixed.
    /// The writer identifies the rank that generated the displacement.
    pub fn translate(
        &mut self,
        state: &RankNeighborhood,
        dt: f64,
        writer: usize,
    ) -> Result<Neighborhood> {
        Self::validate(state, dt)?;
        let writer = i32::try_from(writer).map_err(|_| "invalid motion rank")?;
        let mut random = self.random.clone();
        let mut records = state.owned.records().clone();
        let mut order: Vec<_> = (0..records.complexes.len()).collect();
        order.sort_unstable_by_key(|&i| records.complexes[i].id);
        for index in order {
            let group = &mut records.complexes[index];
            let delta = random.displacement(group.diffusion, dt);
            let shift = |point: &mut [f64; 3]| {
                for (x, d) in point.iter_mut().zip(delta) {
                    *x += d;
                }
            };
            for member in &state.owned.topology().members[index] {
                let Member::Present(local) = *member else {
                    return Err("incomplete diffusion group".into());
                };
                let m = &mut records.molecules[local];
                shift(&mut m.center);
                for site in &mut m.sites {
                    shift(&mut site.position);
                }
            }
            shift(&mut group.center);
            shift(&mut group.temporary_center);
            group.owner = writer;
        }
        let mut next = Neighborhood::default();
        records.validate()?;
        next.commit(records)?;
        self.random = random;
        Ok(next)
    }
}
