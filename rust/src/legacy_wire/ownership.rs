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
        let packets = sends
            .into_iter()
            .map(|send| {
                if send.complexes.is_empty() {
                    Ok(Vec::new())
                } else {
                    send.encode()
                }
            })
            .collect::<Result<_>>()?;
        let received = world.route(packets)?;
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
