//! Free Brownian proposals on complete owned groups.
//! Group identities follow the particles. A stream stays with its slab.
use super::{Member, Neighborhood, RankNeighborhood, Result};
use crate::{
    angles::rod,
    math::{euler, Rng},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Motion {
    Translation,
    Rigid,
}

/// One rank's MT19937 stream for free Brownian proposals.
/// The calling solver supplies the time step in microseconds and retains
/// responsibility for contacts, boundaries and migration.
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

    pub(super) fn validate(state: &RankNeighborhood, dt: f64, motion: Motion) -> Result<()> {
        if !(dt.is_finite() && dt > 0.) {
            return Err("expected positive finite diffusion time".into());
        }
        for g in state.owned.complexes() {
            let invalid = |d: &f64| *d < 0. || !(2. * dt * d).is_finite();
            if g.diffusion.iter().any(invalid)
                || (motion == Motion::Rigid && g.rotation.iter().any(invalid))
            {
                return Err(format!("invalid diffusion for group {}", g.id));
            }
        }
        if motion == Motion::Rigid
            && state
                .owned
                .molecules()
                .iter()
                .any(|m| !m.mass.is_finite() || m.mass <= 0.)
        {
            return Err("rigid diffusion requires positive molecular masses".into());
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
        self.propose(state, dt, writer, Motion::Translation)
    }

    /// Propose a box-space pose for each owned group. Draw translation
    /// before the three Euler increments, skipping immobile axes. Rebuild
    /// the mass center in member order just as Complex::propagate does.
    /// Keep the template-derived coefficients and temporary reaction poses.
    pub fn rigid_motion(
        &mut self,
        state: &RankNeighborhood,
        dt: f64,
        writer: usize,
    ) -> Result<Neighborhood> {
        self.propose(state, dt, writer, Motion::Rigid)
    }

    fn propose(
        &mut self,
        state: &RankNeighborhood,
        dt: f64,
        writer: usize,
        motion: Motion,
    ) -> Result<Neighborhood> {
        Self::validate(state, dt, motion)?;
        let writer = i32::try_from(writer).map_err(|_| "invalid motion rank")?;
        let mut random = self.random.clone();
        let mut records = state.owned.records().clone();
        let mut order: Vec<_> = (0..records.complexes.len()).collect();
        order.sort_unstable_by_key(|&i| records.complexes[i].id);
        for index in order {
            let group = &mut records.complexes[index];
            let delta = random.displacement(group.diffusion, dt);
            let center = group.center;
            let angles = if motion == Motion::Rigid {
                random.displacement(group.rotation, dt)
            } else {
                [0.; 3]
            };
            let rotation = (angles != [0.; 3]).then(|| euler(angles));
            let shift = |point: &mut [f64; 3]| {
                if let Some(q) = rotation {
                    let local = std::array::from_fn(|a| point[a] - center[a]);
                    let turned = rod::apply(q, local);
                    *point = std::array::from_fn(|a| turned[a] + center[a]);
                }
                for (x, d) in point.iter_mut().zip(delta) {
                    *x += d;
                }
            };
            let mut mass = 0.;
            let mut moment = [0.; 3];
            for member in &state.owned.topology().members[index] {
                let Member::Present(local) = *member else {
                    return Err("incomplete diffusion group".into());
                };
                let m = &mut records.molecules[local];
                shift(&mut m.center);
                if motion == Motion::Rigid {
                    mass += m.mass;
                    for (sum, value) in moment.iter_mut().zip(m.center) {
                        *sum += value * m.mass;
                    }
                }
                for site in &mut m.sites {
                    shift(&mut site.position);
                }
            }
            if motion == Motion::Rigid {
                if !mass.is_finite() || mass == 0. {
                    return Err("invalid total mass in rigid group".into());
                }
                group.center = moment.map(|v| v / mass);
            } else {
                shift(&mut group.center);
                shift(&mut group.temporary_center);
            }
            group.owner = writer;
        }
        let mut next = Neighborhood::default();
        records.validate()?;
        next.commit(records)?;
        self.random = random;
        Ok(next)
    }
}
