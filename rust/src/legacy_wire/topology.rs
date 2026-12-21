//! Resolve IDs within one neighbor send, without a receiving rank's state.
use super::{Message, Result};
use std::collections::{HashMap, HashSet};

/// A member is either a position in Message::molecules or a global C++ ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Member {
    Present(usize),
    External(i32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Partner {
    Free,
    ImplicitLipid,
    Explicit { molecule: Member, site: usize },
}

/// Indices refer only to the original message, in its original order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Topology {
    /// For each molecule, the position of its complex in Message::complexes.
    pub complex_by_molecule: Vec<usize>,
    /// For each complex, its members in C++ member-list order.
    pub members: Vec<Vec<Member>>,
    /// For each molecule, one partner per interface, in interface order.
    pub partners: Vec<Vec<Partner>>,
}

impl Message {
    /// Resolve complex membership and reciprocal bindings. A ghost can arrive
    /// without all its partners, but the complex must still name those IDs.
    /// The original bytes and sender-local fields stay available for re-encoding.
    pub fn topology(&self) -> Result<Topology> {
        let mut slots = HashMap::new();
        for (i, mol) in self.molecules.iter().enumerate() {
            if mol.empty || mol.implicit || mol.id < 0 || slots.insert(mol.id, i).is_some() {
                return Err(format!(
                    "invalid or duplicate transmitted molecule {}",
                    mol.id
                ));
            }
        }
        let resolve = |id| match slots.get(&id) {
            Some(&i) => Member::Present(i),
            None => Member::External(id),
        };
        let mut ids = HashSet::new();
        let mut owner = HashMap::new();
        let mut members = Vec::new();
        for (i, group) in self.complexes.iter().enumerate() {
            if group.empty || group.id < 0 || !ids.insert(group.id) {
                return Err(format!("invalid or duplicate complex {}", group.id));
            }
            let mut list = Vec::new();
            for &id in &group.members {
                if id < 0 || owner.insert(id, i).is_some() {
                    return Err(format!("invalid or repeated complex member {id}"));
                }
                list.push(resolve(id));
            }
            if !list.iter().any(|m| matches!(m, Member::Present(_))) {
                return Err(format!("complex {} has no transmitted member", group.id));
            }
            members.push(list);
        }

        let mut complex_by_molecule = Vec::new();
        let mut partners = Vec::new();
        let mut external_sites = HashSet::new();
        for mol in &self.molecules {
            let Some(&group) = owner.get(&mol.id) else {
                return Err(format!(
                    "missing complex membership for molecule {}",
                    mol.id
                ));
            };
            // indices_to_IDs writes the current global ID into myComIndex.
            // The separate complex_id can still describe a previous complex.
            if self.complexes[group].id != mol.complex_index {
                return Err(format!("inconsistent complex for molecule {}", mol.id));
            }
            complex_by_molecule.push(group);
            let mut sites = Vec::new();
            for (i, iface) in mol.sites.iter().enumerate() {
                let invalid = || format!("inconsistent partner for molecule {} site {i}", mol.id);
                let partner = match (iface.bound, iface.partner_id) {
                    (false, -1) => Partner::Free,
                    (true, -3) => Partner::ImplicitLipid,
                    (true, id) if id != mol.id && owner.get(&id) == Some(&group) => {
                        let site = usize::try_from(iface.partner_site).map_err(|_| invalid())?;
                        let molecule = resolve(id);
                        if let Member::Present(j) = molecule {
                            let back = self.molecules[j].sites.get(site).ok_or_else(invalid)?;
                            if !back.bound
                                || back.partner_id != mol.id
                                || usize::try_from(back.partner_site) != Ok(i)
                            {
                                return Err(invalid());
                            }
                        } else if !external_sites.insert((id, site)) {
                            return Err(format!(
                                "multiple bonds to external molecule {id} site {site}"
                            ));
                        }
                        Partner::Explicit { molecule, site }
                    }
                    _ => return Err(invalid()),
                };
                sites.push(partner);
            }
            partners.push(sites);
        }
        let topology = Topology {
            complex_by_molecule,
            members,
            partners,
        };
        topology.check_components(self)?;
        Ok(topology)
    }
}

impl Topology {
    // A connected component with no outgoing bond is the whole complex.
    // Several components may still be linked via members outside this send.
    fn check_components(&self, message: &Message) -> Result<()> {
        let mut seen = vec![false; self.partners.len()];
        let mut pending = Vec::new();
        for (start, &group) in self.complex_by_molecule.iter().enumerate() {
            if seen[start] || self.members[group].len() == 1 {
                continue;
            }
            pending.push(start);
            seen[start] = true;
            let mut count = 0;
            let mut external = false;
            while let Some(i) = pending.pop() {
                count += 1;
                for partner in &self.partners[i] {
                    if let Partner::Explicit { molecule, .. } = *partner {
                        match molecule {
                            Member::External(_) => external = true,
                            Member::Present(j) if !seen[j] => {
                                seen[j] = true;
                                pending.push(j);
                            }
                            _ => (),
                        }
                    }
                }
            }
            if !external && count != self.members[group].len() {
                return Err(format!(
                    "disconnected complex {}",
                    message.complexes[group].id
                ));
            }
        }
        Ok(())
    }
}
