//! Ownership handoff between Rust ranks using complete legacy records.
use super::{Member, Message, Neighborhood, Result};
use crate::distributed::{Exchange, Partition};
use std::collections::BTreeSet;

/// Authoritative records and a fresh, non-authoritative halo for this round.
/// The original C++ owner and local indices are preserved as sender metadata.
#[derive(Debug)]
pub struct RankNeighborhood {
    pub owned: Neighborhood,
    pub ghosts: Neighborhood,
}

impl Neighborhood {
    /// Collective over disjoint, complete owned sets. Pass only the updated
    /// owners into the next round. Each complex follows its lowest molecule
    /// ID, and every rank seeing any member in its slab or one-cell halo
    /// receives the complete group, including reciprocal sites.
    pub fn redistribute(
        &self,
        cells: usize,
        width: f64,
        world: &mut dyn Exchange,
    ) -> Result<RankNeighborhood> {
        let domain = Partition::new(cells, world.size())?;
        let rank = world.rank();
        if rank >= world.size() || !width.is_finite() || width <= 0.0 {
            return Err("invalid legacy exchange domain".into());
        }
        let mut sends = vec![Message::default(); world.size()];
        for group in 0..self.complexes().len() {
            let (_, destinations) = self.placement(group, domain, width)?;
            for destination in destinations {
                self.copy_group(group, &mut sends[destination]);
            }
        }
        let received = world.route(encode_sends(sends)?)?;
        if received.len() != world.size() {
            return Err("incomplete legacy exchange".into());
        }
        // Validate the union before separating replicas. Applying sends
        // sequentially would let two producers overwrite the same global ID.
        let mut union = Message::default();
        for packet in received.iter().filter(|p| !p.is_empty()) {
            let message = Message::decode(packet)?;
            union.molecules.extend(message.molecules);
            union.complexes.extend(message.complexes);
        }
        let mut local = Neighborhood::default();
        local.commit(union)?;
        let (mut primary, mut replicas) = (Message::default(), Message::default());
        for group in 0..local.complexes().len() {
            let (owner, destinations) = local.placement(group, domain, width)?;
            if !destinations.contains(&rank) {
                return Err("legacy complex sent to unrelated slab".into());
            }
            local.copy_group(
                group,
                if owner == rank {
                    &mut primary
                } else {
                    &mut replicas
                },
            );
        }
        let (mut owned, mut ghosts) = (Neighborhood::default(), Neighborhood::default());
        owned.commit(primary)?;
        ghosts.commit(replicas)?;
        Ok(RankNeighborhood { owned, ghosts })
    }

    fn placement(
        &self,
        group: usize,
        domain: Partition,
        width: f64,
    ) -> Result<(usize, BTreeSet<usize>)> {
        let mut destinations = BTreeSet::new();
        let mut root = None;
        for member in &self.topology().members[group] {
            let Member::Present(slot) = *member else {
                return Err("incomplete group".into());
            };
            let mol = &self.molecules()[slot];
            let cell = domain.cell_at(mol.center[0], width)?;
            let owner = domain.owner(cell).ok_or("missing slab")?;
            root = Some(root.map_or((mol.id, owner), |previous| {
                std::cmp::min(previous, (mol.id, owner))
            }));
            destinations.insert(owner);
            // A one-cell halo can only touch the two adjacent slabs.
            for neighbor in [owner.checked_sub(1), Some(owner + 1)]
                .into_iter()
                .flatten()
            {
                if domain.local(neighbor, cell).is_some() {
                    destinations.insert(neighbor);
                }
            }
        }
        Ok((root.ok_or("empty group")?.1, destinations))
    }

    fn copy_group(&self, group: usize, out: &mut Message) {
        out.complexes.push(self.complexes()[group].clone());
        for member in &self.topology().members[group] {
            if let Member::Present(slot) = *member {
                out.molecules.push(self.molecules()[slot].clone());
            }
        }
    }
}

impl RankNeighborhood {
    /// Commit already selected joins and splits, then refresh owners and halos.
    /// Each event replaces complete groups without creating or deleting
    /// molecules. Only the owner of the lowest input molecule submits it.
    /// The caller assigns globally unique IDs to newly created groups.
    /// Use a fresh redistribution for the same domain before calling this.
    pub fn react_and_redistribute(
        &self,
        events: &[Message],
        cells: usize,
        width: f64,
        world: &mut dyn Exchange,
    ) -> Result<Self> {
        use std::collections::HashMap;
        let domain = Partition::new(cells, world.size())?;
        let rank = world.rank();
        if rank >= world.size() || !width.is_finite() || width <= 0.0 {
            return Err("invalid legacy reaction domain".into());
        }
        let mut residents = HashMap::new();
        for view in [&self.owned, &self.ghosts] {
            for (i, mol) in view.molecules().iter().enumerate() {
                if residents.insert(mol.id, (view, i)).is_some() {
                    return Err("duplicate resident molecule".into());
                }
            }
        }
        let mut claims = vec![Message::default(); world.size()];
        let mut touched = BTreeSet::new();
        for event in events {
            event.validate()?;
            let topology = event.topology()?;
            if topology
                .members
                .iter()
                .flatten()
                .any(|m| matches!(m, Member::External(_)))
            {
                return Err("incomplete reaction products".into());
            }
            let root = event
                .molecules
                .iter()
                .map(|m| m.id)
                .min()
                .ok_or("empty reaction")?;
            let mut input_count = 0;
            let mut inputs = BTreeSet::new();
            for mol in &event.molecules {
                let &(view, i) = residents.get(&mol.id).ok_or("unknown reactant")?;
                let old = &view.molecules()[i];
                if old.kind != mol.kind || old.sites.len() != mol.sites.len() {
                    return Err("changed reactant template".into());
                }
                let group = view.topology().complex_by_molecule[i];
                let record = &view.complexes()[group];
                if inputs.insert(record.id) {
                    if !touched.insert(record.id) {
                        return Err("competing reaction inputs".into());
                    }
                    let (owner, _) = view.placement(group, domain, width)?;
                    // Only the smallest member of an input group can be the
                    // smallest ID of the entire event, regardless of wire order.
                    if record.members.contains(&root) && owner != rank {
                        return Err("reaction submitted by another owner".into());
                    }
                    input_count += record.members.len();
                    view.copy_group(group, &mut claims[owner]);
                }
            }
            if input_count != event.molecules.len() {
                return Err("incomplete reaction inputs".into());
            }
        }
        // A claim carries the previous record, so the authoritative owner
        // can detect both stale ghost data and competing remote decisions.
        let incoming = world.route(encode_sends(claims)?)?;
        if incoming.len() != world.size() {
            return Err("incomplete legacy reaction exchange".into());
        }
        let owned: HashMap<_, _> = self
            .owned
            .complexes()
            .iter()
            .enumerate()
            .map(|(i, g)| (g.id, i))
            .collect();
        let mut retired = BTreeSet::new();
        for packet in incoming.iter().filter(|p| !p.is_empty()) {
            let claim = Message::decode(packet)?;
            let mut expected = Message::default();
            for group in &claim.complexes {
                let &i = owned.get(&group.id).ok_or("claim for unowned complex")?;
                if !retired.insert(group.id) {
                    return Err("competing claims for legacy complex".into());
                }
                self.owned.copy_group(i, &mut expected);
            }
            if expected != claim {
                return Err("stale legacy reactant".into());
            }
        }
        let mut records = Message::default();
        for (i, g) in self.owned.complexes().iter().enumerate() {
            if !retired.contains(&g.id) {
                self.owned.copy_group(i, &mut records);
            }
        }
        for event in events {
            records.molecules.extend_from_slice(&event.molecules);
            records.complexes.extend_from_slice(&event.complexes);
        }
        let mut updated = Neighborhood::default();
        updated.commit(records)?;
        updated.redistribute(cells, width, world)
    }
}

fn encode_sends(sends: Vec<Message>) -> Result<Vec<Vec<u8>>> {
    sends
        .into_iter()
        .map(|send| {
            if send.complexes.is_empty() {
                Ok(Vec::new())
            } else {
                send.encode()
            }
        })
        .collect()
}
