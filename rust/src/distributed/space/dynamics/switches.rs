//! Decisions use absolute keys. A ghost only needs the same eligibility
//! bit as its owner, and never commits a change or publishes a counter.
use super::{Domain, Group, Reaction, Reactions, Result, Stream};
use crate::{
    reaction::{Coupling, ReleaseAction},
    simulation::population::{apply_delta, Observations},
};
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
struct Switch<'a> {
    target: usize,
    label: Option<&'a str>,
}

impl<'a> Switch<'a> {
    fn new(change: &'a Coupling) -> Result<Self> {
        let ReleaseAction::Change(target) = change.action else {
            return Err("spatial state update requires a constant population".into());
        };
        Ok(Self {
            target,
            label: change.observable.as_deref(),
        })
    }
}

#[derive(Default)]
pub(super) struct Switches<'a>(BTreeMap<u64, Switch<'a>>);

impl<'a> Switches<'a> {
    pub(super) fn select(
        &mut self,
        rules: Reactions<'a>,
        domain: &Domain,
        seed: u32,
        step: u64,
    ) -> Result<()> {
        if rules.0.free_changes.is_empty() {
            return Ok(());
        }
        for (&id, &site) in &domain.sites {
            if !site.free {
                continue;
            }
            if let Some(&i) = rules.0.free_changes.get(&site.key()) {
                let change = rules.0.entries[i]
                    .coupling
                    .as_ref()
                    .ok_or("missing free state rule")?;
                if Stream::new(seed, step, id, 0, 3).uniform() < change.free_probability {
                    self.0.insert(id, Switch::new(change)?);
                }
            }
        }
        Ok(())
    }

    pub(super) fn release(
        &mut self,
        rules: Reactions<'a>,
        g: &Group,
        rule: Reaction,
        seed: u32,
        step: u64,
    ) -> Result<()> {
        let Some(change) = &rules.0.entries[rule.index].coupling else {
            return Ok(());
        };
        if Stream::new(seed, step, g.id(), g.members[1].id, 4).uniform() < change.chance {
            let key = (
                change.source.kind,
                change.source.state.ok_or("missing release state")?,
            );
            let index = (0..2)
                .find(|&i| g.key(i) == key)
                .ok_or("missing state change source")?;
            self.0.insert(g.members[index].id, Switch::new(change)?);
        }
        Ok(())
    }

    pub(super) fn selected(&self, id: u64) -> bool {
        self.0.contains_key(&id)
    }

    pub(super) fn apply(&self, free: &mut Group) {
        if let Some(change) = self.0.get(&free.id()) {
            free.states[0] = change.target;
        }
    }

    pub(super) fn commit(self, domain: &Domain, counters: &mut Observations) -> Result<()> {
        // Before migration a successful edit is still a singleton on its
        // original owner. A restored dimer and a canceled switch contribute zero.
        for (id, change) in self.0 {
            let Some(group) = domain.owned.get(&id) else {
                continue;
            };
            if group.members.len() == 1 && group.state(0) == change.target {
                if let Some(label) = change.label {
                    apply_delta(counters, label, 1)?;
                }
            }
        }
        Ok(())
    }
}
