//! Each old shard is read once, even when the team changes size.
//! The manifest is published after all files have been closed.
use super::*;
use crate::checksum;
use std::fs;

fn read(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}
pub(in crate::distributed::space) fn publish(dir: &Path, name: &str, data: &[u8]) -> Result<()> {
    use std::io::Write;
    let tmp = dir.join(format!("{name}.tmp"));
    let dest = dir.join(name);
    if dest.exists() {
        return Err(format!("checkpoint exists: {}", dest.display()));
    }
    fs::File::create_new(&tmp)
        .and_then(|mut f| f.write_all(data))
        .and_then(|_| fs::rename(&tmp, &dest))
        .map_err(|e| format!("{}: {e}", dest.display()))
}
// New IDs can come from several templates. Ask only the ranks already
// checking those IDs for uniqueness. A past peer can be outside the halo.
fn peer_types(
    team: &mut dyn Exchange,
    index: &BTreeMap<u64, usize>,
    peers: BTreeSet<u64>,
) -> Result<BTreeMap<u64, usize>> {
    let mut known = BTreeMap::new();
    let mut requests = Mail::new();
    for id in peers {
        let rank = id as usize % team.size();
        if rank == team.rank() {
            known.insert(id, *index.get(&id).ok_or("missing local encounter peer")?);
        } else {
            send(&mut requests, rank, &[id]);
        }
    }
    let mut replies = Mail::new();
    for (src, packet) in team.neighbors(requests.into_iter().collect())? {
        let mut bytes = &packet[..];
        while !bytes.is_empty() {
            let id = take(&mut bytes)?;
            let kind = *index.get(&id).ok_or("missing remote encounter peer")?;
            send(&mut replies, src, &[id, kind as u64]);
        }
    }
    for (_, packet) in team.neighbors(replies.into_iter().collect())? {
        let mut bytes = &packet[..];
        while !bytes.is_empty() {
            known.insert(take(&mut bytes)?, take(&mut bytes)? as usize);
        }
    }
    Ok(known)
}

impl<'a> Dynamics<'a> {
    fn shard_version(
        stateful: bool,
        rates: Rates<'_>,
        dynamic: bool,
        added: bool,
        tracked: bool,
    ) -> u8 {
        if tracked {
            7
        } else if added {
            6
        } else if rates.previous.is_some() {
            5
        } else if dynamic {
            4
        } else if rates.rules.is_some_and(|r| r.0.contact_switches()) {
            3
        } else if stateful {
            2
        } else {
            1
        }
    }

    pub fn save(&self, team: &mut dyn Exchange, dir: &Path) -> Result<()> {
        if team.rank() != self.domain.rank
            || team.size() != self.domain.grid.ranks
            || !self.domain.current
        {
            return Err("checkpoint requires a current domain".into());
        }
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let version = Self::shard_version(
            self.stateful,
            Rates::current(self.model),
            self.population.is_some(),
            !self.additions.is_empty(),
            self.model.point_transitions(),
        );
        let mut data = b"NRDS".to_vec();
        data.push(version);
        for value in [
            self.model.fingerprint,
            self.step,
            u64::from(self.seed),
            team.size() as u64,
            team.rank() as u64,
        ] {
            put(&mut data, value);
        }
        if version >= 5 {
            put(&mut data, self.history_rates.fingerprint);
        }
        if version >= 6 {
            put(&mut data, self.additions.len() as u64);
            for &start in &self.additions {
                put(&mut data, start);
            }
        }
        if let Some(pop) = &self.population {
            put(&mut data, pop.next);
            put(&mut data, pop.live);
        }
        if version >= 2 {
            put(&mut data, self.switches.len() as u64);
            for &value in self.switches.values() {
                put(&mut data, value as u64);
            }
        }
        if version >= 7 {
            statistics::encode(&mut data, &self.transitions);
        }
        for g in self.domain.owned() {
            g.pack(&mut data)
        }
        publish(dir, &format!("rank-{}.bin", team.rank()), &data)?;
        let hashes = team.gather(&checksum(&data).to_le_bytes())?;
        if team.rank() == 0 {
            let mut manifest = format!(
                "NRDM{version} {} {} {} {}",
                self.model.fingerprint,
                self.step,
                self.seed,
                team.size()
            );
            if version >= 5 {
                manifest.push_str(&format!(" {}", self.history_rates.fingerprint));
            }
            if version >= 6 {
                manifest.push_str(&format!(" {}", self.additions.len()));
                for start in &self.additions {
                    manifest.push_str(&format!(" {start}"));
                }
            }
            if let Some(pop) = &self.population {
                manifest.push_str(&format!(" {} {}", pop.next, pop.live));
            }
            for table in self.transitions.0.iter().flatten() {
                manifest.push_str(&format!(" {}", table.last));
            }
            manifest.push('\n');
            for (rank, hash) in hashes.iter().enumerate() {
                let sum = take(&mut &hash[..])?;
                manifest.push_str(&format!("{rank} {sum}\n"));
            }
            super::super::clock::save(&mut manifest, self.time_origin);
            publish(dir, "manifest", manifest.as_bytes())?;
        }
        team.gather(&[])?;
        Ok(())
    }

    pub fn resume(
        model: &'a Model,
        path: &Path,
        shape: [usize; 3],
        team: &mut dyn Exchange,
    ) -> Result<Self> {
        let text = String::from_utf8(read(path)?).map_err(|e| e.to_string())?;
        let fingerprint = text
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse::<u64>().ok())
            .ok_or("expected distributed checkpoint manifest")?;
        let (base, stages) = Self::point_stages(model, fingerprint)?;
        let run = Self::read_shards(base, &stages, path, &text, shape, team)?;
        run.apply_stages(team, stages)
    }

    pub(super) fn point_stages(
        model: &'a Model,
        fingerprint: u64,
    ) -> Result<(&'a Model, Vec<&'a Model>)> {
        // The writer may have fewer templates, columns and site states.
        // Decode that stage first. Then place the requested blocks in order.
        let mut stages = Vec::new();
        let mut base = model;
        while let Some(parent) = base.before_add.as_deref() {
            if Rates::current(base).prefix(fingerprint, false).is_ok() {
                break;
            }
            stages.push(base);
            base = parent;
        }
        Rates::current(base).prefix(fingerprint, false)?;
        Ok((base, stages))
    }

    pub(super) fn apply_stages(
        mut self,
        team: &mut dyn Exchange,
        stages: Vec<&'a Model>,
    ) -> Result<Self> {
        for stage in stages.into_iter().rev() {
            if self.step > stage.last_iteration() {
                return Err("add duration precedes checkpoint".into());
            }
            self = self.extend(stage, team)?;
        }
        Ok(self)
    }

    fn read_shards(
        model: &'a Model,
        stages: &[&Model],
        path: &Path,
        text: &str,
        shape: [usize; 3],
        team: &mut dyn Exchange,
    ) -> Result<Self> {
        let rules = Self::validate(model)?;
        let grid = Grid::new(model.size, shape)?;
        if grid.ranks != team.size() {
            return Err("grid product differs from team size".into());
        }
        let dir = path.parent().ok_or("missing checkpoint directory")?;
        let mut fields = text.split_whitespace();
        let stateful = Self::tracks_states(model);
        let mut active = Population::start(model);
        let manifest = fields
            .next()
            .ok_or("expected distributed checkpoint manifest")?;
        let mut switches = Self::initial_counts(model);
        switches.values_mut().for_each(|c| *c = 0);
        let mut field = || {
            fields
                .next()
                .and_then(|s| s.parse::<u64>().ok())
                .ok_or("invalid manifest field")
        };
        let fingerprint = field()?;
        let step = field()?;
        let seed = u32::try_from(field()?).map_err(|_| "invalid seed")?;
        let previous = field()? as usize;
        if step > model.last_iteration() || previous == 0 {
            return Err("incompatible distributed checkpoint".into());
        }
        let saved = Rates::current(model).prefix(fingerprint, false)?;
        let version = Self::shard_version(
            stateful,
            saved,
            active.is_some(),
            model.point_batches().next().is_some(),
            model.point_transitions(),
        );
        if manifest != format!("NRDM{version}") {
            return Err("expected distributed checkpoint manifest".into());
        }
        let history_rates = if version >= 5 {
            saved.prefix(field()?, true)?
        } else {
            saved
        };
        let mut additions = Vec::new();
        if version >= 6 {
            let n = field()?;
            if n > model.templates.len() as u64 {
                return Err("unexpected addition count".into());
            }
            for _ in 0..n {
                additions.push(field()?);
            }
        }
        let has_children = rules.is_some_and(|r| r.0.population.has_births());
        let ranges = continuation::Ranges::read(model, &additions, has_children && step != 0)?;
        if let Some(pop) = &mut active {
            let initial = pop.live;
            pop.next = field()?;
            pop.live = field()?;
            if pop.next < ranges.end()
                || pop.live > pop.next
                || (step == 0 && (pop.live != initial || pop.next != initial))
            {
                return Err("inconsistent dynamic population".into());
            }
        }
        let mut transitions = Self::tables(model);
        let clocks = transitions.0.iter().flatten().count();
        for table in transitions.0.iter_mut().flatten() {
            table.last = field()?;
            if table.last > step {
                return Err("invalid point transition time".into());
            }
        }
        let mut mail = Mail::new();
        let mut groups = Vec::new();
        let mut checks = Mail::new();
        let mut local_ids = BTreeMap::new();
        let mut pending = BTreeSet::new();
        for rank in 0..previous {
            if field()? != rank as u64 {
                return Err("unordered shard index".into());
            }
            let hash = field()?;
            if rank % team.size() != team.rank() {
                continue;
            }
            let bytes = read(&dir.join(format!("rank-{rank}.bin")))?;
            if checksum(&bytes) != hash {
                return Err("shard differs from manifest".into());
            }
            let mut data = bytes
                .strip_prefix(&[b'N', b'R', b'D', b'S', version])
                .ok_or("invalid domain shard")?;
            for expected in [
                fingerprint,
                step,
                u64::from(seed),
                previous as u64,
                rank as u64,
            ] {
                if take(&mut data)? != expected {
                    return Err("inconsistent shard header".into());
                }
            }
            if version >= 5 && take(&mut data)? != history_rates.fingerprint {
                return Err("inconsistent encounter rates in shard".into());
            }
            if version >= 6 {
                if take(&mut data)? != additions.len() as u64 {
                    return Err("wrong shard addition count".into());
                }
                for &first in &additions {
                    if take(&mut data)? != first {
                        return Err("inconsistent shard addition IDs".into());
                    }
                }
            }
            if let Some(pop) = &active {
                if take(&mut data)? != pop.next || take(&mut data)? != pop.live {
                    return Err("inconsistent population shard".into());
                }
            }
            if version >= 2 {
                if take(&mut data)? != switches.len() as u64 {
                    return Err("inconsistent state counter count".into());
                }
                // Each previous shard is read once. Keep the contribution
                // on its reader when ranks change. Future edits add locally.
                for value in switches.values_mut() {
                    let bits = take(&mut data)?;
                    let count = if version >= 3 {
                        bits as i64
                    } else {
                        i64::try_from(bits).map_err(|_| "bad state counter")?
                    };
                    *value = value.checked_add(count).ok_or("bad state counter sum")?;
                }
            }
            if version >= 7 {
                statistics::absorb(&mut transitions, &mut data)?;
            }
            while !data.is_empty() {
                let g = Group::unpack(&mut data)?;
                if g.clocks.len() != clocks || g.clocks.iter().any(|&t| t > step) {
                    return Err("inconsistent point transition clocks".into());
                }
                if stateful == g.states.is_empty() {
                    return Err("inconsistent site state protocol".into());
                }
                g.validate_dimer(model, rules)?;
                for (i, p) in g.members.iter().enumerate() {
                    if !ranges.accepts(model, p.id, p.kind, active.as_ref().map(|pop| pop.next)) {
                        return Err("unknown particle in shard".into());
                    }
                    if model
                        .sphere_radius()
                        .is_some_and(|r| crate::sphere::length(p.position) > r)
                    {
                        return Err("checkpoint point outside the sphere".into());
                    }
                    if model.templates[p.kind].fiber
                        && p.site(model)[0].abs() > 0.5 * model.size[0] + 1e-12
                    {
                        return Err("checkpoint axial site outside the box".into());
                    }
                    if model.templates[p.kind].planar && p.position[2] != -0.5 * model.size[2] {
                        return Err("checkpoint particle outside the lower membrane plane".into());
                    }
                    if g.state(i) >= model.templates[p.kind].sites[0].states.len().max(1) {
                        return Err("unknown point state in shard".into());
                    }
                    let check = p.id as usize % team.size();
                    if check == team.rank() {
                        if local_ids.insert(p.id, p.kind).is_some() {
                            return Err("repeated shard particle".into());
                        }
                    } else if has_children {
                        send(&mut checks, check, &[p.id, p.kind as u64]);
                    } else {
                        send(&mut checks, check, &[p.id]);
                    }
                }
                for &peer in g.history.keys() {
                    if ranges.kind(peer).is_none() {
                        if !has_children || active.as_ref().is_none_or(|pop| peer >= pop.next) {
                            return Err("invalid encounter partner".into());
                        }
                        pending.insert(peer);
                    }
                }
                groups.push(g);
            }
        }
        let time_origin = super::super::clock::restore(model, step, fields)?;
        for (_, packet) in team.neighbors(checks.into_iter().collect())? {
            let mut data = &packet[..];
            while !data.is_empty() {
                let id = take(&mut data)?;
                let peer_kind = if has_children {
                    take(&mut data)? as usize
                } else {
                    0
                };
                if local_ids.insert(id, peer_kind).is_some() {
                    return Err("duplicate ID across shards".into());
                }
            }
        }
        if let Some(pop) = &active {
            ranges.validate_added(team, &local_ids)?;
            // Duplicate detection is distributed by ID. A reduction of
            // the resulting cardinalities also catches missing records.
            let mut count = 0u64;
            for bytes in team.gather(&(local_ids.len() as u64).to_le_bytes())? {
                count = count
                    .checked_add(take(&mut &bytes[..])?)
                    .ok_or("invalid ID totals")?;
            }
            if count != pop.live {
                return Err("missing population records".into());
            }
        } else if !local_ids
            .keys()
            .copied()
            .eq((team.rank() as u64..ranges.end()).step_by(team.size()))
        {
            return Err("missing shard particles".into());
        }
        let types = if has_children {
            peer_types(team, &local_ids, pending)?
        } else {
            BTreeMap::new()
        };
        for g in &mut groups {
            let a = g.key(0);
            let mut retired = Vec::new();
            for (&peer, &prior) in &g.history {
                let other = if let Some(kind) = ranges.kind(peer) {
                    kind
                } else {
                    *types.get(&peer).ok_or("missing encounter partner type")?
                };
                let b = (other, prior.peer_state);
                history_rates.encounter(a, b, prior)?;
                if saved
                    .rules
                    .and_then(|r| r.0.history_channel(a, b))
                    .is_none()
                {
                    return Err("inactive encounter in shard".into());
                }
                // The current prefix or any subsequent addition can turn
                // off a reverse channel before the next update. The peer
                // kind is known here even if it is outside the new halo.
                if !model.retained_channel(Some(fingerprint), a, b)
                    || stages.iter().any(|m| !m.retained_channel(None, a, b))
                {
                    retired.push(peer);
                }
            }
            for peer in retired {
                g.history.remove(&peer);
            }
        }
        groups.retain(|g| {
            let owner = grid.owner(g.anchor());
            if owner == team.rank() {
                true
            } else {
                g.pack(mail.entry(owner).or_default());
                false
            }
        });
        for (_, packet) in team.neighbors(mail.into_iter().collect())? {
            let mut data = &packet[..];
            while !data.is_empty() {
                groups.push(Group::unpack(&mut data)?)
            }
        }
        let mut domain = Domain::new(
            grid,
            team.rank(),
            rules.map_or(1., |r| model.point_search_width(r.0.cutoff)),
            groups,
        )?;
        domain.refresh(team)?;
        Ok(Self {
            model,
            domain,
            rules,
            seed,
            step,
            time_origin,
            history_rates,
            additions,
            stateful,
            population: active,
            transitions,
            switches,
        })
    }
}
