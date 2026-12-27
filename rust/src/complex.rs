//! Fixed inter-particle constraints. Dense vector indices are a derived cache.
//! Only particle IDs and one copy of each edge cross a checkpoint boundary.
use crate::{read, simulation::Particle, Model, Result, Simulation};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

/// Unique within one simulation history. Removing a particle retires its ID.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct ParticleId(pub u64);

/// A zero-based template site belonging to a live particle.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Endpoint {
    pub particle: ParticleId,
    pub site: usize,
}

impl Endpoint {
    /// Construct a site reference. The simulation validates it when applying links.
    pub fn new(id: u64, site: usize) -> Self {
        Self {
            particle: ParticleId(id),
            site,
        }
    }
}

/// A component is identified by its lowest member ID. A split or merge can
/// therefore change a component key without changing any particle IDs.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct ComplexId(pub ParticleId);

#[derive(Clone)]
struct Membership {
    key: ComplexId,
    group: usize,
    member: usize,
}

#[derive(Clone, Default)]
pub(crate) struct Complexes {
    partners: BTreeMap<Endpoint, Endpoint>,
    owners: BTreeMap<ParticleId, Membership>,
    // Singleton components are implicit. Members and groups are in ID order.
    pub groups: Vec<Vec<usize>>,
    // Random release selection indexes bonds in association order.
    pub dynamic_bonds: Vec<(Endpoint, Endpoint)>,
}

impl Complexes {
    pub(crate) fn partner(&self, endpoint: Endpoint) -> Option<Endpoint> {
        self.partners.get(&endpoint).copied()
    }

    pub fn owner(&self, id: ParticleId) -> ComplexId {
        self.owners
            .get(&id)
            .map_or(ComplexId(id), |entry| entry.key)
    }
    pub fn members(&self, id: ParticleId) -> Option<&[usize]> {
        self.owners
            .get(&id)
            .map(|entry| self.groups[entry.group].as_slice())
    }
    pub fn directly_linked(&self, a: ParticleId, b: ParticleId) -> bool {
        self.partners
            .range(
                Endpoint {
                    particle: a,
                    site: 0,
                }..=Endpoint {
                    particle: a,
                    site: usize::MAX,
                },
            )
            .any(|(_, p)| p.particle == b)
    }
    pub fn linked(&self, id: ParticleId) -> bool {
        self.owners.contains_key(&id)
    }
    // Removal rules only target singletons. Only the particle formerly at
    // the tail can change slots after swap_remove.
    pub fn moved(&mut self, id: ParticleId, new_slot: usize) {
        if let Some(entry) = self.owners.get(&id) {
            self.groups[entry.group][entry.member] = new_slot;
        }
    }
    pub fn len(&self) -> usize {
        self.partners.len() / 2
    }

    pub(crate) fn build(
        model: &Model,
        particles: &[Particle],
        edges: impl IntoIterator<Item = (Endpoint, Endpoint)>,
    ) -> Result<Self> {
        let mut graph = Self::default();
        // Point reactions cannot branch. A single occupied site per endpoint
        // makes each edge a complete component, even after population edits.
        let dimers = model.rules.pair.is_some()
            && model.templates.iter().all(|t| t.sites.len() == 1)
            && particles.windows(2).all(|p| p[0].id < p[1].id);
        let slots = (!dimers).then(|| {
            particles
                .iter()
                .enumerate()
                .map(|(i, p)| (p.id, i))
                .collect::<BTreeMap<_, _>>()
        });
        let slot_for = |id| match &slots {
            Some(map) => map.get(&id).copied(),
            None => crate::turnover::point_slot(particles, id),
        };
        let mut adjacent = BTreeMap::<ParticleId, Vec<ParticleId>>::new();
        for (a, b) in edges {
            if model.independent_plane() {
                return Err("independent planar points cannot carry fixed links".into());
            }
            if model.rules.parents.active() {
                return Err("independent parent creation requires unlinked particles".into());
            }
            if model.uses_dynamic_pairs() {
                graph.dynamic_bonds.push((a.min(b), a.max(b)));
            }
            if a.particle == b.particle {
                return Err("a link requires two distinct particles".into());
            }
            for (src, dst) in [(a, b), (b, a)] {
                let slot = slot_for(src.particle)
                    .ok_or_else(|| format!("unknown particle {}", src.particle.0))?;
                let p = &particles[slot];
                let t = &model.templates[p.kind];
                if src.site >= t.sites.len() {
                    return Err(format!(
                        "unknown site {} on particle {}",
                        src.site, src.particle.0
                    ));
                }
                if t.mass <= 0. {
                    return Err("rigid components require positive masses".into());
                }
                // Variable rigid populations only remove free monomers. A
                // binding product remains protected for its entire lifetime.
                if (!model.changing_assembly()
                    && model
                        .rules
                        .removal
                        .iter()
                        .any(|(pattern, _)| pattern.kind == p.kind))
                    || (!model.uses_assembly()
                        && model.rules.changes.iter().any(|c| c.from.kind == p.kind))
                {
                    return Err(format!(
                        "fixed links cannot use {} with removal or state-change rules",
                        t.name
                    ));
                }
                if graph.partners.insert(src, dst).is_some() {
                    return Err(format!(
                        "particle {} site {} is already linked",
                        src.particle.0, src.site
                    ));
                }
                if !dimers {
                    adjacent.entry(src.particle).or_default().push(dst.particle);
                }
            }
        }
        if dimers {
            // The partner map visits the lowest ID in each pair first.
            // Preserve association order separately in dynamic_bonds.
            for (&a, &b) in &graph.partners {
                if a >= b {
                    continue;
                }
                let group = graph.groups.len();
                let members = [a.particle, b.particle];
                for (member, id) in members.into_iter().enumerate() {
                    graph.owners.insert(
                        id,
                        Membership {
                            key: ComplexId(a.particle),
                            group,
                            member,
                        },
                    );
                }
                graph.groups.push(
                    members
                        .map(|id| slot_for(id).expect("validated endpoint"))
                        .to_vec(),
                );
            }
            return Ok(graph);
        }
        // Iterative traversal tolerates cycles, parallel links and long chains.
        for &root in adjacent.keys() {
            if graph.linked(root) {
                continue;
            }
            let mut pending = vec![root];
            let mut ids = BTreeSet::new();
            while let Some(id) = pending.pop() {
                if ids.insert(id) {
                    pending.extend(&adjacent[&id]);
                }
            }
            let group = graph.groups.len();
            let mut members = Vec::with_capacity(ids.len());
            for id in ids {
                graph.owners.insert(
                    id,
                    Membership {
                        key: ComplexId(root),
                        group,
                        member: members.len(),
                    },
                );
                members.push(slot_for(id).expect("validated endpoint"));
            }
            graph.groups.push(members);
        }
        Ok(graph)
    }
}

impl Simulation<'_> {
    /// IDs in trajectory order. The order may change during compaction.
    pub fn particle_ids(&self) -> impl Iterator<Item = ParticleId> + '_ {
        self.particles.iter().map(|p| p.id)
    }
    /// Current component key, or None for a retired or unknown ID.
    pub fn complex_id(&self, id: ParticleId) -> Option<ComplexId> {
        self.particle_ids()
            .any(|x| x == id)
            .then(|| self.complexes.owner(id))
    }
    /// Total connected components, including singletons.
    pub fn complex_count(&self) -> usize {
        self.population() - self.complexes.owners.len() + self.complexes.groups.len()
    }
    /// Each edge once, sorted by its endpoints.
    pub fn links(&self) -> impl Iterator<Item = (Endpoint, Endpoint)> + '_ {
        self.complexes
            .partners
            .iter()
            .filter(|(a, b)| a < b)
            .map(|(&a, &b)| (a, b))
    }
    /// Return the reciprocal partner, if any.
    pub fn partner(&self, endpoint: Endpoint) -> Option<Endpoint> {
        self.complexes.partner(endpoint)
    }
    /// Atomically replace all fixed constraints at the current geometry.
    /// An empty set detaches all components. This does not consume randomness.
    pub fn replace_links(
        &mut self,
        edges: impl IntoIterator<Item = (Endpoint, Endpoint)>,
    ) -> Result<()> {
        if self.model.uses_dynamic_pairs() {
            return Err("fixed links cannot be mixed with dynamic pairs".into());
        }
        self.complexes = Complexes::build(self.model, &self.particles, edges)?;
        Ok(())
    }
    /// Load rows of the form `particle site particle site`. All indices are zero based.
    pub fn load_links(&mut self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        let mut edges = vec![];
        for (i, line) in read(path)?.lines().enumerate() {
            let line = line.split('#').next().unwrap().trim();
            if line.is_empty() {
                continue;
            }
            let bad = || {
                format!(
                    "{}:{}: expected particle site particle site",
                    path.display(),
                    i + 1
                )
            };
            let words: Vec<_> = line.split_whitespace().collect();
            let [a, x, b, y] = words.as_slice() else {
                return Err(bad());
            };
            let endpoint = |id: &str, site: &str| -> Result<Endpoint> {
                Ok(Endpoint::new(
                    id.parse().map_err(|_| bad())?,
                    site.parse().map_err(|_| bad())?,
                ))
            };
            edges.push((endpoint(a, x)?, endpoint(b, y)?));
        }
        if edges.is_empty() {
            return Err("empty link file".into());
        }
        self.replace_links(edges)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_dimers_keep_sparse_ids_group_order_and_release_order() {
        let model = Model::load("tests/fixtures/point_types/crowded/model.inp").unwrap();
        let mut sim = Simulation::new(&model, 5).unwrap();
        assert!(model.rules.pair.is_some() && sim.particles.len() == 8);
        for (i, p) in sim.particles.iter_mut().enumerate() {
            p.id = ParticleId(3 * i as u64 + 1);
        }
        let e = |i: usize| Endpoint::new(sim.particles[i].id.0, 0);
        let edges = [(e(7), e(2)), (e(0), e(5))];
        let fast = Complexes::build(&model, &sim.particles, edges).unwrap();
        assert_eq!(fast.dynamic_bonds, [(e(2), e(7)), (e(0), e(5))]);
        assert_eq!(fast.groups, [vec![0, 5], vec![2, 7]]);
        let mut reversed = sim.particles.clone();
        reversed.reverse();
        let general = Complexes::build(&model, &reversed, edges).unwrap();
        assert_eq!(fast.partners, general.partners);
        assert_eq!(fast.dynamic_bonds, general.dynamic_bonds);
        for p in &sim.particles {
            assert_eq!(fast.owner(p.id), general.owner(p.id));
            assert_eq!(
                fast.members(p.id).map(|m| m.to_vec()),
                general
                    .members(p.id)
                    .map(|m| m.iter().map(|i| 7 - i).collect::<Vec<_>>())
            );
        }
        assert!(Complexes::build(&model, &sim.particles, [edges[0], (e(2), e(4))]).is_err());
    }
}
