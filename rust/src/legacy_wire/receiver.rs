//! Reconstruct a receiving neighborhood from ordered C++ sends.
use super::{Complex, Member, Message, Molecule, Result, Topology};
use std::collections::{HashMap, HashSet};

/// A complete, locally resolved set of molecule and complex records.
/// Sender fields remain unchanged. Only the topology contains local slots.
#[derive(Clone, Debug, Default)]
pub struct Neighborhood {
    records: Message,
    topology: Topology,
}

impl Neighborhood {
    pub fn records(&self) -> &Message {
        &self.records
    }

    pub fn molecules(&self) -> &[Molecule] {
        &self.records.molecules
    }

    pub fn complexes(&self) -> &[Complex] {
        &self.records.complexes
    }

    pub fn topology(&self) -> &Topology {
        &self.topology
    }

    /// Apply a send atomically. Existing molecule slots are stable. New
    /// molecules follow in send order. Unsent members must be resident and
    /// agree with the updated complex and reciprocal sites.
    pub fn apply(&mut self, incoming: &Message) -> Result<()> {
        incoming.validate()?;
        incoming.topology()?;
        let mut next = self.records.clone();
        let slots: HashMap<_, _> = next
            .molecules
            .iter()
            .enumerate()
            .map(|(i, m)| (m.id, i))
            .collect();
        for mol in &incoming.molecules {
            if let Some(&slot) = slots.get(&mol.id) {
                if next.molecules[slot].kind != mol.kind
                    || next.molecules[slot].sites.len() != mol.sites.len()
                {
                    return Err(format!("changed template for molecule {}", mol.id));
                }
                next.molecules[slot].clone_from(mol);
            } else {
                next.molecules.push(mol.clone());
            }
        }
        // A join can retire old IDs, and a split can reuse an ID. Never
        // discard an unreported remainder of a partially replaced group.
        let assigned: HashSet<_> = incoming
            .complexes
            .iter()
            .flat_map(|g| &g.members)
            .copied()
            .collect();
        let mut updates: HashMap<_, _> = incoming.complexes.iter().map(|g| (g.id, g)).collect();
        next.complexes.retain_mut(|old| {
            if let Some(new) = updates.remove(&old.id) {
                old.clone_from(new);
                true
            } else {
                !old.members.iter().all(|id| assigned.contains(id))
            }
        });
        next.complexes.extend(
            incoming
                .complexes
                .iter()
                .filter(|g| updates.contains_key(&g.id))
                .cloned(),
        );
        self.commit(next)
    }

    /// Evict whole complexes after the caller has determined they have
    /// left its neighborhood. Silence from a neighbor never implies removal.
    pub fn retain_complexes(&mut self, mut keep: impl FnMut(&Complex) -> bool) -> Result<()> {
        let mut next = self.records.clone();
        next.complexes.retain(|g| keep(g));
        let ids: HashSet<_> = next.complexes.iter().map(|g| g.id).collect();
        next.molecules.retain(|m| ids.contains(&m.complex_index));
        self.commit(next)
    }

    pub(super) fn commit(&mut self, records: Message) -> Result<()> {
        let topology = records.topology()?;
        for member in topology.members.iter().flatten() {
            if let Member::External(id) = member {
                return Err(format!("missing resident molecule {id}"));
            }
        }
        *self = Self { records, topology };
        Ok(())
    }
}
