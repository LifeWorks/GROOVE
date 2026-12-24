//! Decisions use absolute keys. A ghost only needs the same eligibility
//! bit as its owner, and never commits a change or publishes a counter.
use super::{
    send, spatial, take, Domain, Exchange, Group, Mail, Model, Reaction, Reactions, Result, Site,
    Stream,
};
use crate::{
    reaction::{Coupling, ReleaseAction},
    simulation::population::{apply_delta, Observations},
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy)]
struct Switch<'a> {
    target: usize,
    label: Option<&'a str>,
    delta: i64,
}

impl<'a> Switch<'a> {
    fn new(change: &'a Coupling) -> Result<Self> {
        let ReleaseAction::Change(target) = change.action else {
            return Err("spatial state update requires a constant population".into());
        };
        Ok(Self {
            target,
            label: change.observable.as_deref(),
            delta: 1,
        })
    }
}

#[derive(Default)]
pub(super) struct Switches<'a> {
    edits: BTreeMap<u64, Switch<'a>>,
    frozen: BTreeSet<u64>,
    contacts: BTreeMap<u64, Contact>,
    pub(super) removals: BTreeMap<u64, Option<&'a str>>,
}

struct Contact {
    peer: u64,
    rank: usize,
    source: usize,
}

// A participant in an accepted pair cannot carry survival from any
// third point. Notify the same neighbors as the pre-move halo.
pub(super) fn retire(
    d: &mut Domain,
    team: &mut dyn Exchange,
    accepted: &BTreeMap<u64, u64>,
) -> Result<()> {
    let mut occupied = BTreeSet::new();
    let mut mail = Mail::new();
    for &id in accepted.keys() {
        occupied.insert(id);
        d.grid.visit(d.sites[&id].point.position, d.radius, |dst| {
            if dst != d.rank {
                send(&mut mail, dst, &[id]);
            }
        });
    }
    for (_, packet) in team.neighbors(mail.into_iter().collect())? {
        let mut data = &packet[..];
        while !data.is_empty() {
            occupied.insert(take(&mut data)?);
        }
    }
    for (id, g) in &mut d.owned {
        g.history.retain(|peer, _| match accepted.get(id) {
            Some(chosen) => chosen == peer,
            None => !occupied.contains(peer),
        });
    }
    Ok(())
}

impl<'a> Switches<'a> {
    pub(super) fn with_frozen(frozen: BTreeSet<u64>) -> Self {
        Self {
            frozen,
            ..Self::default()
        }
    }

    pub(super) fn frozen(&self, id: u64) -> bool {
        self.frozen.contains(&id)
    }

    pub(super) fn select(
        &mut self,
        rules: Reactions<'a>,
        domain: &mut Domain,
        seed: u32,
        step: u64,
    ) -> Result<()> {
        if rules.0.free_changes.is_empty() {
            return Ok(());
        }
        // All copies of a site use the same stream. Publish its proposed
        // key to the local contact scan, leaving the original group
        // available for cancellation if the new state cannot fit.
        for (&id, site) in &mut domain.sites {
            if !site.free || self.frozen(id) {
                continue;
            }
            if let Some(change) = rules.0.free_changes.get(&site.key()) {
                if Stream::new(seed, step, id, 0, 3).uniform() < change.free_probability {
                    let selected = Switch::new(change)?;
                    site.state = selected.target;
                    self.edits.insert(id, selected);
                }
            }
        }
        Ok(())
    }

    pub(super) fn release(
        &mut self,
        rules: Reactions<'a>,
        g: &Group,
        rule: Reaction<'_>,
        seed: u32,
        step: u64,
    ) -> Result<()> {
        let Some(change) = &rules.0.entries[rule.index].coupling else {
            return Ok(());
        };
        if Stream::new(seed, step, g.id(), g.members[1].id, 4).uniform() < change.chance {
            let key = (change.source.kind, change.source.state.unwrap_or(0));
            let index = (0..2)
                .find(|&i| g.key(i) == key)
                .ok_or("missing state change source")?;
            let id = g.members[index].id;
            if matches!(change.action, ReleaseAction::Remove) {
                self.removals.insert(id, change.observable.as_deref());
            } else {
                self.edits.insert(id, Switch::new(change)?);
            }
        }
        Ok(())
    }

    pub(super) fn selected(&self, id: u64) -> bool {
        self.frozen(id) || self.edits.contains_key(&id)
    }

    pub(super) fn apply(&self, free: &mut Group) {
        if let Some(change) = self.edits.get(&free.id()) {
            free.states[0] = change.target;
        }
    }

    pub(super) fn contact(
        &mut self,
        model: &Model,
        rules: Reactions<'a>,
        g: &Group,
        other: Site,
        rule: Reaction<'_>,
    ) -> Result<Group> {
        let entry = &rules.0.entries[rule.index];
        let product = entry.state_product.ok_or("missing contact product")?;
        let mut trial = g.clone();
        let a = &mut trial.members[0];
        let b = other.point;
        let r = spatial::distance(a.position, b.position);
        let ma = model.templates[a.kind].mass;
        let mb = model.templates[b.kind].mass;
        let shift = (r - rule.kernel.radius()) / r;
        for axis in 0..3 {
            let delta = (b.position[axis] - a.position[axis]) * shift;
            a.position[axis] += delta * (mb / (ma + mb));
        }
        self.contacts.insert(
            a.id,
            Contact {
                peer: b.id,
                rank: other.rank,
                source: rule.index,
            },
        );
        if a.kind == product.kind {
            self.edits.insert(
                a.id,
                Switch {
                    target: product.state.ok_or("missing contact target state")?,
                    label: entry.observable.as_deref(),
                    delta: if entry.reverse_switch { -1 } else { 1 },
                },
            );
            self.apply(&mut trial);
        }
        Ok(trial)
    }

    pub(super) fn touched(&self, id: u64) -> bool {
        self.contacts.contains_key(&id)
    }

    // Neither endpoint migrates before resolution. Mutual choices are
    // disjoint, so one exchange suffices to undo a pair across ranks.
    pub(super) fn cancel_contacts(
        &self,
        team: &mut dyn Exchange,
        conflicts: &mut BTreeSet<u64>,
    ) -> Result<()> {
        let mut more = Vec::new();
        let mut mail = Mail::new();
        for id in conflicts.iter() {
            if let Some(c) = self.contacts.get(id) {
                if c.rank == team.rank() {
                    more.push(c.peer);
                } else {
                    send(&mut mail, c.rank, &[c.peer]);
                }
            }
        }
        for (_, packet) in team.neighbors(mail.into_iter().collect())? {
            let mut data = &packet[..];
            while !data.is_empty() {
                more.push(take(&mut data)?);
            }
        }
        conflicts.extend(more);
        Ok(())
    }

    pub(super) fn commit(
        self,
        domain: &mut Domain,
        rules: Reactions<'a>,
        counters: &mut Observations,
        votes: &BTreeMap<u64, u64>,
    ) -> Result<()> {
        // The scan used the tentative free states. A canceled switch
        // returns to the original position, so it is still visible in
        // every halo that evaluated it. Discard the trial kernel's
        // observations on either endpoint before writing a checkpoint.
        let reverted: BTreeSet<_> = self
            .edits
            .iter()
            .filter_map(|(&id, change)| {
                // A contact proposes its product *after* the scan. If
                // canceled, both endpoints still use the reactant kernel.
                // Keep its survival for the contact pass below (#278).
                if self.contacts.contains_key(&id) {
                    return None;
                }
                let site = domain.sites.get(&id)?;
                (site.free && site.state != change.target).then_some(id)
            })
            .collect();
        if !reverted.is_empty() {
            for (id, g) in &mut domain.owned {
                if reverted.contains(id) {
                    g.history.clear();
                } else {
                    g.history.retain(|peer, _| !reverted.contains(peer));
                }
            }
        }
        // At convergence the halo contains the actual state of both sites.
        // Only encounters with positive survival have a history record.
        for (&id, c) in &self.contacts {
            if id > c.peer {
                continue;
            }
            let g = domain
                .owned
                .get_mut(&id)
                .ok_or("missing contact participant")?;
            let other = domain.sites.get(&c.peer).ok_or("missing contact partner")?;
            let a = g.key(0);
            let old = &rules.0.entries[c.source].kernel;
            let next = rules.get(a, other.key());
            let Some(prior) = g.history.get_mut(&c.peer) else {
                continue;
            };
            if let Some(rule) = next.filter(|r| r.kernel.radius() == old.radius()) {
                if old.weighted(prior.distance, prior.weight)?.probability() < 1. {
                    prior.peer_state = other.state;
                    prior.source = (rule.index != c.source).then_some(c.source);
                    continue;
                }
            }
            g.history.remove(&c.peer);
        }
        // A free switch followed by binding belongs to the original
        // endpoint owner. It has a local vote even when the new dimer
        // resides on the peer. Ghosts never have local votes.
        for (id, change) in self.edits {
            let bound = votes.contains_key(&id) && !self.contacts.contains_key(&id);
            let free = domain
                .owned
                .get(&id)
                .is_some_and(|g| g.members.len() == 1 && g.state(0) == change.target);
            if bound || free {
                if let Some(label) = change.label {
                    apply_delta(counters, label, change.delta)?;
                }
            }
        }
        Ok(())
    }
}
