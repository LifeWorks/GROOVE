//! Each old shard has one reader. Route the loaded components by their
//! anchors after checking membership, then resume the absolute step stream.
use super::super::dynamics::shards::publish;
use super::*;
use crate::checksum;
use std::{fs, path::Path};

fn version(model: &Model) -> u8 {
    if model.bulk_population() {
        4
    } else if model.before_add.is_some() {
        3
    } else if model.records_transitions() {
        2
    } else {
        1
    }
}

impl<'a> Assemblies<'a> {
    /// Use the same marginal histograms as point domains. Each member
    /// contributes one unit at its complex's anchor.
    pub fn rebalance(&mut self, team: &mut dyn Exchange) -> Result<()> {
        self.repartition(team, false)
    }

    /// Repartition weighted anchors with conditional y and z histograms.
    pub fn rebalance_hierarchical(&mut self, team: &mut dyn Exchange) -> Result<()> {
        self.repartition(team, true)
    }

    pub(super) fn repartition(
        &mut self,
        team: &mut dyn Exchange,
        hierarchical: bool,
    ) -> Result<()> {
        let grid = self.grid.balanced(
            team,
            self.local
                .iter()
                .map(|part| (part.anchor(), part.particles.len())),
            hierarchical,
        )?;
        let old = std::mem::replace(&mut self.grid, grid);
        match self.redistribute(team, self.local.clone(), self.step) {
            Ok(parts) => {
                self.local = parts;
                Ok(())
            }
            Err(e) => {
                self.grid = old;
                Err(e)
            }
        }
    }

    fn shard_header(&self, rank: usize, ranks: usize) -> Vec<u8> {
        let mut data = b"NRAS".to_vec();
        data.push(version(self.model));
        for word in [
            self.model.fingerprint,
            self.step,
            self.seed as u64,
            self.next_id,
            rank as u64,
            ranks as u64,
        ] {
            put(&mut data, word);
        }
        if version(self.model) >= 3 {
            put(&mut data, self.history_model.fingerprint);
        }
        data
    }

    /// Publish the manifest only when even the empty shards are complete.
    pub fn save(&self, team: &mut dyn Exchange, dir: &Path) -> Result<()> {
        if self.rank != team.rank() || team.size() != self.grid.ranks {
            return Err("wrong rigid checkpoint team".into());
        }
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let mut data = self.shard_header(team.rank(), team.size());
        for &count in self.switches.values() {
            put(&mut data, count as u64);
        }
        statistics::encode(&mut data, &self.transitions);
        for part in &self.local {
            part.write(&mut data);
        }
        publish(dir, &format!("rank-{}.bin", team.rank()), &data)?;
        let tag: &[u8] = if self.model.bulk_population() {
            b"NRAC\x04"
        } else {
            b""
        };
        let mut receipt = tag.to_vec();
        put(&mut receipt, checksum(&data));
        if self.model.bulk_population() {
            put(&mut receipt, self.centers().count() as u64);
        }
        let gathered = team.gather(&receipt)?;
        if gathered.len() != team.size() {
            return Err("missing rigid shard".into());
        }
        let mut hashes = Vec::with_capacity(team.size());
        let mut live = 0u64;
        for record in &gathered {
            let mut bytes = record.strip_prefix(tag).ok_or("bad rigid shard receipt")?;
            hashes.push(take(&mut bytes)?);
            if self.model.bulk_population() {
                live = live
                    .checked_add(take(&mut bytes)?)
                    .ok_or("rigid population too large")?;
            }
            if !bytes.is_empty() {
                return Err("extra rigid shard fields".into());
            }
        }
        let mut failure = Vec::new();
        if self.rank == 0 {
            let mut text = format!(
                "NRAM{} {} {} {} {} {}",
                version(self.model),
                self.model.fingerprint,
                self.step,
                self.seed,
                self.next_id,
                team.size()
            );
            if version(self.model) >= 3 {
                text.push_str(&format!(" {}", self.history_model.fingerprint));
            }
            if self.model.bulk_population() {
                // IDs can have gaps. Store the live count separately from
                // the first never-issued ID, without gathering any bodies.
                text.push_str(&format!(" {live}"));
            }
            text.push('\n');
            for table in self.transitions.0.iter().flatten() {
                text.push_str(&format!("{}\n", table.last));
            }
            for (rank, sum) in hashes.into_iter().enumerate() {
                text.push_str(&format!("{rank} {sum}\n"));
            }
            if let Err(message) = publish(dir, "manifest", text.as_bytes()) {
                failure = message.into_bytes();
            }
        }
        // An immediate resume may change the reader for every shard.
        // Workers must see the result of publication before opening it.
        let result = team.broadcast_from(0, failure)?;
        if !result.is_empty() {
            return Err(String::from_utf8_lossy(&result).into_owned());
        }
        Ok(())
    }

    /// Restart on any Cartesian grid. A new rank reads its share of
    /// old ranks and keeps their cumulative observable contributions.
    pub fn resume(
        model: &'a Model,
        path: &Path,
        shape: [usize; 3],
        team: &mut dyn Exchange,
    ) -> Result<Self> {
        Self::validate_model(model)?;
        let grid = Grid::new(model.size, shape)?;
        let dir = path.parent().ok_or("missing rigid checkpoint directory")?;
        let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let mut fields = text.split_whitespace();
        let tag = fields.next();
        let mut next = || {
            fields
                .next()
                .and_then(|s| s.parse::<u64>().ok())
                .ok_or("invalid rigid manifest")
        };
        let fingerprint = next()?;
        let mut pending = Vec::new();
        let mut writer = model;
        while writer.fingerprint != fingerprint {
            pending.push(writer);
            writer = writer
                .before_add
                .as_deref()
                .ok_or("incompatible rigid checkpoint prefix")?;
        }
        if tag != Some(format!("NRAM{}", version(writer)).as_str()) || grid.ranks != team.size() {
            return Err("incompatible rigid checkpoint".into());
        }
        let step = next()?;
        let seed = u32::try_from(next()?).map_err(|_| "invalid rigid seed")?;
        let next_id = next()?;
        let old = next()? as usize;
        let history_model = if version(writer) >= 3 {
            Self::rate_source(writer, next()?)?
        } else {
            writer
        };
        let live = if writer.bulk_population() {
            next()?
        } else {
            next_id
        };
        let initial = writer
            .templates
            .iter()
            .map(|t| t.copies as u64)
            .sum::<u64>();
        if old == 0
            || step > model.last_iteration()
            || live > next_id
            || next_id < initial
            || ((step == 0 || writer.rules.sources.is_empty()) && next_id != initial)
            || ((step == 0 || writer.rules.removal.is_empty()) && live != next_id)
        {
            return Err("wrong rigid checkpoint population or step".into());
        }
        let mut state = Self {
            model: writer,
            history_model,
            grid,
            seed,
            step,
            next_id,
            local: vec![],
            rank: team.rank(),
            switches: Self::empty_switches(writer),
            transitions: Transitions::new(writer, 0),
            changes: vec![],
            created_ids: vec![],
            removed_ids: vec![],
        };
        for table in state.transitions.0.iter_mut().flatten() {
            table.last = next()?;
            if table.last > step {
                return Err("rigid transition time after checkpoint".into());
            }
        }
        let mut parts = vec![];
        for rank in 0..old {
            if next()? != rank as u64 {
                return Err("unexpected rigid shard ID".into());
            }
            let expected = next()?;
            if rank % team.size() != team.rank() {
                continue;
            }
            let data = fs::read(dir.join(format!("rank-{rank}.bin"))).map_err(|e| e.to_string())?;
            if checksum(&data) != expected {
                return Err("rigid shard differs from manifest".into());
            }
            let mut bytes = data
                .strip_prefix(state.shard_header(rank, old).as_slice())
                .ok_or("wrong rigid shard identity")?;
            for count in state.switches.values_mut() {
                *count = count
                    .checked_add(take(&mut bytes)? as i64)
                    .ok_or("observable total too large")?;
            }
            statistics::absorb(&mut state.transitions, &mut bytes)?;
            while !bytes.is_empty() {
                let part = Piece::read(writer, &mut bytes)?;
                let graph = Complexes::build(writer, &part.particles, part.edges.iter().copied())?;
                if part
                    .particles
                    .iter()
                    .any(|p| graph.owner(p.id).0 != part.particles[0].id)
                {
                    return Err("disconnected rigid shard component".into());
                }
                parts.push(part);
            }
        }
        if fields.next().is_some() {
            return Err("unexpected rigid manifest entry".into());
        }
        state.verify_ids(team, &parts, live)?;
        state.local = state.redistribute(team, parts, step)?;
        let mut changed_rates = false;
        for child in pending.into_iter().rev() {
            if child.templates.len() > state.model.templates.len() {
                state.append_templates(team, child)?;
            } else {
                state.model = child;
                changed_rates = true;
            }
        }
        if changed_rates {
            state.apply_rates(team)?;
        }
        Ok(state)
    }

    // Rate changes leave positions, clocks and random streams untouched.
    // Bring both ends of each live encounter together so that conditional
    // channels can be retired even when the file is saved immediately.
    fn apply_rates(&mut self, team: &mut dyn Exchange) -> Result<()> {
        if any(team, self.local.iter().any(Piece::has_history))? {
            let mut retained = Vec::new();
            for parts in self.collect_regions(team)?.into_values() {
                let sim = self.simulation(self.seed, &parts)?;
                retained.extend(Piece::split(&sim));
            }
            self.local = self.redistribute(team, retained, self.step)?;
            if any(team, self.local.iter().any(Piece::has_history))? {
                return Ok(());
            }
        }
        self.history_model = self.model;
        Ok(())
    }

    // The fixed template counts determine the expected global ID ranges.
    // Partition that check independently of spatial migration.
    fn verify_ids(&self, team: &mut dyn Exchange, parts: &[Piece], live: u64) -> Result<()> {
        let mut mail = Mail::new();
        for p in parts.iter().flat_map(|part| &part.particles) {
            let out = mail.entry(p.id.0 as usize % team.size()).or_default();
            put(out, p.id.0);
            put(out, p.kind as u64);
        }
        let mut index = BTreeMap::new();
        for (_, packet) in exchange(team, mail)? {
            let mut bytes = packet.as_slice();
            while !bytes.is_empty() {
                if index
                    .insert(take(&mut bytes)?, take(&mut bytes)? as usize)
                    .is_some()
                {
                    return Err("duplicate distributed rigid ID".into());
                }
            }
        }
        if self.model.bulk_population() {
            let invalid = index.iter().any(|(&id, &kind)| {
                id >= self.next_id || self.model.bulk_kind_for_id(id) != Some(kind)
            });
            // This rank received every ID congruent to rank modulo size.
            // Count its fixed partners from the original template ranges.
            // The global live total still needs only one u64 per rank.
            let owned = |end: u64| {
                end.saturating_sub(self.rank as u64)
                    .div_ceil(team.size() as u64)
            };
            let mut expected = 0;
            let mut start = 0;
            for (kind, t) in self.model.templates.iter().enumerate() {
                let end = start + t.copies as u64;
                if !self.model.body_sink(kind) {
                    expected += owned(end) - owned(start);
                }
                start = end;
            }
            if self
                .model
                .rules
                .sources
                .first()
                .is_some_and(|(pat, _)| !self.model.body_sink(pat.kind))
            {
                expected += owned(self.next_id) - owned(start);
            }
            let fixed = index
                .values()
                .filter(|&&kind| !self.model.body_sink(kind))
                .count() as u64;
            let counts = team.gather(&(index.len() as u64).to_le_bytes())?;
            let mut total = 0u64;
            for bytes in counts {
                total = total
                    .checked_add(take(&mut bytes.as_slice())?)
                    .ok_or("rigid population too large")?;
            }
            if total != live || any(team, invalid || fixed != expected)? {
                return Err("incorrect live rigid population".into());
            }
            return Ok(());
        }
        let mut id = self.rank as u64;
        let mut limit = 0u64;
        for (kind, t) in self.model.templates.iter().enumerate() {
            limit += t.copies as u64;
            while id < limit {
                if index.remove(&id) != Some(kind) {
                    return Err("wrong distributed rigid member or type".into());
                }
                id += team.size() as u64;
            }
        }
        if !index.is_empty() {
            return Err("unallocated rigid ID".into());
        }
        Ok(())
    }
}
