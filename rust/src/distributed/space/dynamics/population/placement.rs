//! Parent owners retain trial positions until all newborns pass the
//! free-site exclusion test. Their halo covers the proposed coordinates.
use super::*;

pub(super) struct Trial {
    pub(super) parent: u64,
    pub(super) index: usize,
    pub(super) rng: Stream,
}

pub(super) enum Trials {
    Birth(BTreeMap<u64, Trial>, BTreeMap<u64, Stream>),
    Addition(BTreeMap<u64, Stream>),
}

pub(super) struct Placement<'m, 'a> {
    pub(super) model: &'m Model,
    pub(super) domain: &'a mut Domain,
    pub(super) rules: Reactions<'m>,
    pub(super) first: u64,
    pub(super) trials: Trials,
}

impl Placement<'_, '_> {
    fn conflicts(&mut self, team: &mut dyn Exchange) -> Result<BTreeSet<u64>> {
        let d = &mut self.domain;
        d.halo(team)?;
        let mut retry = BTreeSet::new();
        let mut mail = Mail::new();
        for c in d.contacts(self.model.workers.as_deref())? {
            let a = d.sites[&c.a.particle.0];
            let b = d.sites[&c.b.particle.0];
            // Every newborn ID follows every pre-existing ID. For two
            // concurrent trials the lower ID keeps this draw.
            // Appended templates must also clear existing bound sites.
            if b.point.id < self.first
                || (matches!(self.trials, Trials::Birth(..)) && (!a.free || !b.free))
            {
                continue;
            }
            if self
                .rules
                .contact(a, b)
                .is_some_and(|r| c.distance < r.kernel.radius())
            {
                if b.rank == d.rank {
                    retry.insert(b.point.id);
                } else {
                    send(&mut mail, b.rank, &[b.point.id]);
                }
            }
        }
        for (_, packet) in team.neighbors(mail.into_iter().collect())? {
            let mut data = &packet[..];
            while !data.is_empty() {
                retry.insert(take(&mut data)?);
            }
        }
        Ok(retry)
    }

    fn retry(&mut self, id: u64) -> Result<Vec3> {
        match &mut self.trials {
            Trials::Addition(trials) => {
                let rng = trials.get_mut(&id).ok_or("missing point addition")?;
                let kind = self.domain.owned[&id].members[0].kind;
                Ok(sample_position(self.model, kind, rng))
            }
            Trials::Birth(trials, free) => {
                if let Some(rng) = free.get_mut(&id) {
                    let kind = self.domain.owned[&id].members[0].kind;
                    return Ok(sample_position(self.model, kind, rng));
                }
                let trial = trials.get_mut(&id).ok_or("missing child trial")?;
                let rule = &self.rules.0.population.births[trial.index];
                let center = self.domain.owned[&trial.parent].anchor();
                rule.place_with(
                    self.model,
                    ParticleId(id),
                    center,
                    || trial.rng.uniform(),
                    |_| true,
                )
                .map(|p| p.center)
            }
        }
    }

    pub(super) fn resolve(&mut self, team: &mut dyn Exchange) -> Result<()> {
        for round in 1..=1024 {
            let retry = self.conflicts(team)?;
            let mut flag = u8::from(!retry.is_empty());
            for id in retry {
                if round == 1024 {
                    flag = 2;
                    break;
                }
                match self.retry(id) {
                    Ok(center) => {
                        self.domain
                            .owned
                            .get_mut(&id)
                            .ok_or("missing new particle")?
                            .members[0]
                            .position = center;
                    }
                    Err(_) => {
                        flag = 2;
                        break;
                    }
                }
            }
            let flags = team.gather(&[flag])?;
            if flags.iter().any(|v| v == &[2]) {
                return Err(match self.trials {
                    Trials::Birth(..) => "failed to place a distributed child after retries",
                    Trials::Addition(_) => "failed to place added points after retries",
                }
                .into());
            }
            if flags.iter().all(|v| v == &[0]) {
                return Ok(());
            }
        }
        Err("unresolved child placement".into())
    }

    pub(super) fn freeze(&self, team: &mut dyn Exchange, frozen: &mut BTreeSet<u64>) -> Result<()> {
        let d = &self.domain;
        // Free parents keep their positions. Bound parents may move or
        // release as usual. Only free-parent IDs need an extra message.
        let mut mail = Mail::new();
        for &id in frozen.range(..self.first) {
            d.grid.visit(d.owned[&id].anchor(), d.radius, |rank| {
                if rank != d.rank {
                    send(&mut mail, rank, &[id]);
                }
            });
        }
        for (_, packet) in team.neighbors(mail.into_iter().collect())? {
            let mut data = &packet[..];
            while !data.is_empty() {
                frozen.insert(take(&mut data)?);
            }
        }
        frozen.extend(d.sites.range(self.first..).map(|(&id, _)| id));
        Ok(())
    }
}
