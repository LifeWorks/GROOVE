//! Expose saved state names for one matching observation, without advancing a solver.
use super::{Model, Path, Point, Result};
use crate::Simulation;

#[derive(Debug)]
pub struct Particle {
    pub id: u64,
    pub name: String,
    pub center: Point,
    pub states: Vec<(String, String)>,
    pub group: u64,
}

#[derive(Debug)]
pub struct Endpoint {
    pub id: u64,
    pub site: usize,
}

#[derive(Debug)]
pub struct Checkpoint {
    pub step: u64,
    pub seconds: f64,
    pub particles: Vec<Particle>,
    pub links: Vec<[Endpoint; 2]>,
}

impl Checkpoint {
    /// Use the existing decoder and the original template order. Identity
    /// and group keys apply to this checkpoint, never to adjacent frames.
    pub fn read(model: &Model, path: &Path) -> Result<Self> {
        let sim = Simulation::restore(model, path)?;
        let mut particles = Vec::with_capacity(sim.population());
        for p in &sim.particles {
            let template = &model.templates[p.kind];
            let states = template
                .sites
                .iter()
                .zip(&p.states)
                .filter_map(|(site, &value)| {
                    site.states
                        .get(value)
                        .map(|s| (site.name.clone(), s.clone()))
                })
                .collect();
            let owner = sim.complexes.owner(p.id).0;
            particles.push(Particle {
                id: p.id.0,
                name: template.name.clone(),
                center: p.center,
                states,
                group: owner.0,
            });
        }
        let links = sim
            .links()
            .map(|(a, b)| {
                [a, b].map(|x| Endpoint {
                    id: x.particle.0,
                    site: x.site,
                })
            })
            .collect();
        Ok(Self {
            step: sim.iteration(),
            seconds: sim.time_seconds(),
            particles,
            links,
        })
    }
}
