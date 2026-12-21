//! Each old shard is read once, even when the team changes size.
//! The manifest is published after all files have been closed.
use super::*;
use crate::checksum;
use std::fs;

fn read(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}
fn publish(dir: &Path, name: &str, data: &[u8]) -> Result<()> {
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
impl<'a> Dynamics<'a> {
    fn shard_version(stateful: bool, rules: Option<Reactions<'_>>) -> u8 {
        if rules.is_some_and(|r| r.0.contact_switches()) {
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
        let version = Self::shard_version(self.stateful, self.rules);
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
        if self.stateful {
            put(&mut data, self.switches.len() as u64);
            for &value in self.switches.values() {
                put(&mut data, value as u64);
            }
        }
        for g in self.domain.owned() {
            g.pack(&mut data)
        }
        publish(dir, &format!("rank-{}.bin", team.rank()), &data)?;
        let hashes = team.gather(&checksum(&data).to_le_bytes())?;
        if team.rank() == 0 {
            let mut manifest = format!(
                "NRDM{version} {} {} {} {}\n",
                self.model.fingerprint,
                self.step,
                self.seed,
                team.size()
            );
            for (rank, hash) in hashes.iter().enumerate() {
                let sum = take(&mut &hash[..])?;
                manifest.push_str(&format!("{rank} {sum}\n"));
            }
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
        let rules = Self::validate(model)?;
        let grid = Grid::new(model.size, shape)?;
        if grid.ranks != team.size() {
            return Err("grid product differs from team size".into());
        }
        let text = String::from_utf8(read(path)?).map_err(|e| e.to_string())?;
        let dir = path.parent().ok_or("missing checkpoint directory")?;
        let mut fields = text.split_whitespace();
        let stateful = Self::tracks_states(model);
        let version = Self::shard_version(stateful, rules);
        let manifest = format!("NRDM{version}");
        let mut switches = Self::initial_counts(model);
        switches.values_mut().for_each(|c| *c = 0);
        if fields.next() != Some(manifest.as_str()) {
            return Err("expected distributed checkpoint manifest".into());
        }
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
        if fingerprint != model.fingerprint || step > model.last_iteration() || previous == 0 {
            return Err("incompatible distributed checkpoint".into());
        }
        let mut mail = Mail::new();
        let mut groups = Vec::new();
        let mut checks = Mail::new();
        let mut local_ids = BTreeSet::new();
        // The fixed population is numbered in template order. Cumulative
        // counts recover the kind of a distant history partner without
        // looking up its current owner or gathering particle data.
        let mut population = 0u64;
        let ends: Vec<_> = model
            .templates
            .iter()
            .map(|t| {
                population += t.copies as u64;
                population
            })
            .collect();
        let kind = |id| ends.partition_point(|&end| end <= id);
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
            if stateful {
                if take(&mut data)? != switches.len() as u64 {
                    return Err("inconsistent state counter count".into());
                }
                // Each previous shard is read once. Keep the contribution
                // on its reader when ranks change. Future edits add locally.
                for value in switches.values_mut() {
                    let bits = take(&mut data)?;
                    let count = if version == 3 {
                        bits as i64
                    } else {
                        i64::try_from(bits).map_err(|_| "bad state counter")?
                    };
                    *value = value.checked_add(count).ok_or("bad state counter sum")?;
                }
            }
            while !data.is_empty() {
                let g = Group::unpack(&mut data)?;
                if stateful == g.states.is_empty() {
                    return Err("inconsistent site state protocol".into());
                }
                if g.members.len() > 2
                    || (g.members.len() == 2
                        && (!g.history.is_empty()
                            || !rules.and_then(|r| r.dimer(&g)).is_some_and(|r| {
                                (spatial::distance(g.anchor(), g.members[1].position)
                                    - r.kernel.radius())
                                .abs()
                                    < 1e-8
                            })))
                {
                    return Err("invalid checkpoint dimer".into());
                }
                for (i, p) in g.members.iter().enumerate() {
                    if p.id >= population || p.kind != kind(p.id) {
                        return Err("unknown particle in shard".into());
                    }
                    if g.state(i) >= model.templates[p.kind].sites[0].states.len().max(1) {
                        return Err("unknown point state in shard".into());
                    }
                    let check = p.id as usize % team.size();
                    if check == team.rank() {
                        if !local_ids.insert(p.id) {
                            return Err("repeated shard particle".into());
                        }
                    } else {
                        send(&mut checks, check, &[p.id]);
                    }
                }
                for (&peer, prior) in &g.history {
                    if peer >= population {
                        return Err("invalid encounter partner".into());
                    }
                    let rules = rules.ok_or("unexpected encounter")?;
                    let a = g.key(0);
                    let b = (kind(peer), prior.peer_state);
                    let rule = rules.get(a, b).ok_or("unexpected encounter")?;
                    rules.prior(a, b, rule, *prior)?;
                }
                let owner = grid.owner(g.anchor());
                if owner == team.rank() {
                    groups.push(g)
                } else {
                    g.pack(mail.entry(owner).or_default())
                }
            }
        }
        if fields.next().is_some() {
            return Err("unexpected manifest entries".into());
        }
        for (_, packet) in team.neighbors(checks.into_iter().collect())? {
            let mut data = &packet[..];
            while !data.is_empty() {
                if !local_ids.insert(take(&mut data)?) {
                    return Err("duplicate ID across shards".into());
                }
            }
        }
        if !local_ids
            .iter()
            .copied()
            .eq((team.rank() as u64..population).step_by(team.size()))
        {
            return Err("missing shard particles".into());
        }
        for (_, packet) in team.neighbors(mail.into_iter().collect())? {
            let mut data = &packet[..];
            while !data.is_empty() {
                groups.push(Group::unpack(&mut data)?)
            }
        }
        let mut domain = Domain::new(grid, team.rank(), rules.map_or(1., |r| r.0.cutoff), groups)?;
        domain.refresh(team)?;
        Ok(Self {
            model,
            domain,
            rules,
            seed,
            step,
            stateful,
            switches,
        })
    }
}
