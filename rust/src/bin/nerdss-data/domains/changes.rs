//! Merge per-owner change logs using the event rows as the step clock.
use super::{inputs, Frame, Result, Write};
use crate::analysis::Input;
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Counts {
    dimers: usize,
    bonds: usize,
    breaks: usize,
    classes: [usize; 6],
}

impl Counts {
    pub(super) fn parse(fields: std::str::Split<'_, char>, classified: bool) -> Result<Self> {
        let values = fields
            .map(str::parse::<usize>)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let [dimers, _, proposals, bonds, cross, breaks, _, ref rest @ ..] = values[..] else {
            return Err("expected seven event counters".into());
        };
        let classes = if classified {
            let counts: [usize; 6] = rest.try_into().map_err(|_| "expected six bond classes")?;
            if total(&counts[..3])? != bonds || total(&counts[3..])? != breaks {
                return Err("bond class totals disagree with local events".into());
            }
            counts
        } else {
            if !rest.is_empty() {
                return Err("expected seven event counters".into());
            }
            [0; 6]
        };
        if cross > bonds || bonds > proposals {
            return Err("inconsistent event counts".into());
        }
        Ok(Self {
            dimers,
            bonds,
            breaks,
            classes,
        })
    }
}

fn total(values: &[usize]) -> Result<usize> {
    values
        .iter()
        .copied()
        .try_fold(0, usize::checked_add)
        .ok_or_else(|| "bond class sum is too large".into())
}

#[derive(Default)]
pub(super) struct DimerHistory {
    previous: Option<usize>,
}

impl DimerHistory {
    pub(super) fn step(
        &mut self,
        t: u64,
        counts: &[Counts],
        frame: &Frame,
        out: &mut dyn Write,
    ) -> Result<()> {
        let mut live = 0usize;
        let mut bins = [0usize; 6];
        for rank in counts {
            live = total(&[live, rank.dimers])?;
            for (n, v) in bins.iter_mut().zip(rank.classes) {
                *n = total(&[*n, v])?;
            }
        }
        if !frame.is_empty() {
            let mut observed = vec![0; counts.len()];
            for (&id, (rank, peer, _)) in frame {
                if peer.is_some_and(|p| id < p) {
                    observed[*rank] += 1;
                }
            }
            if observed.iter().zip(counts).any(|(&n, row)| n != row.dimers) {
                return Err("dimer classes disagree with sampled ownership".into());
            }
        }
        let formed = total(&bins[..3])?;
        let broken = total(&bins[3..])?;
        if let Some(before) = self.previous {
            if before
                .checked_sub(broken)
                .and_then(|n| n.checked_add(formed))
                != Some(live)
            {
                return Err("inconsistent dimer history".into());
            }
        } else if formed != 0 || broken != 0 {
            return Err("initial point events must be zero".into());
        }
        self.previous = Some(live);
        write!(out, "{t}\t{live}\t{formed}\t{broken}")?;
        for n in bins {
            write!(out, "\t{n}")?;
        }
        writeln!(out)?;
        Ok(())
    }
}

pub(super) struct Changes {
    files: Vec<Input>,
    partners: BTreeMap<u64, u64>,
    owners: BTreeMap<u64, usize>,
    labels: BTreeMap<u64, String>,
    population: Option<usize>,
}

impl Changes {
    pub(super) fn new(n: usize, folder: &str) -> Result<Self> {
        let paths = (0..n)
            .map(|r| format!("{folder}/DATA/assoc_dissoc_time_{r}.dat"))
            .collect::<Vec<_>>();
        Ok(Self {
            files: inputs(&paths)?,
            partners: BTreeMap::new(),
            owners: BTreeMap::new(),
            labels: BTreeMap::new(),
            population: None,
        })
    }

    pub(super) fn step(
        &mut self,
        t: u64,
        particles: &[usize],
        counts: &[Counts],
        frame: &Frame,
        live: Option<&super::population::Live>,
        out: &mut dyn Write,
    ) -> Result<()> {
        if self.population.is_none() {
            if counts.iter().any(|e| e.bonds != 0 || e.breaks != 0) {
                return Err("the starting frame must have zero changes".into());
            }
            self.population = Some(frame.len());
            for (&id, (_, other, _)) in frame {
                if let Some(peer) = other {
                    self.partners.insert(id, *peer);
                }
            }
        }
        let population =
            live.map_or_else(|| self.population.expect("initial frame"), |s| s.ids.len());
        if particles
            .iter()
            .copied()
            .try_fold(0usize, usize::checked_add)
            != Some(population)
            || particles.iter().zip(counts).any(|(&n, e)| e.dimers > n / 2)
        {
            return Err("particle totals disagree with point population".into());
        }
        let mut touched = BTreeSet::new();
        let mut merged = BTreeMap::new();
        let mut dimers = 0usize;
        for (rank, (file, summary)) in self.files.iter_mut().zip(counts).enumerate() {
            dimers = dimers
                .checked_add(summary.dimers)
                .ok_or("bad dimer count")?;
            for (release, amount) in [(false, summary.bonds), (true, summary.breaks)] {
                for _ in 0..amount {
                    let row = file
                        .next()?
                        .ok_or_else(|| file.error("missing bond event"))?;
                    let fields = row.split(',').collect::<Vec<_>>();
                    let [step, action, left, a, "0", right, b, "0"] = fields[..] else {
                        return Err(file.error("invalid point event").into());
                    };
                    let a = a.parse::<u64>()?;
                    let b = b.parse::<u64>()?;
                    if step != format!("ITR:{t}")
                        || action != if release { "BREAK" } else { "BOND" }
                    {
                        return Err(file.error("event step or action mismatch").into());
                    }
                    for (id, name) in [(a, left), (b, right)] {
                        // An accepted release can remove its source in
                        // this step. Its prior bond still identifies it.
                        let present = live.map_or(id < population as u64, |s| {
                            s.ids.contains(&id) || (release && self.partners.contains_key(&id))
                        });
                        if !present
                            || !touched.insert(id)
                            || name.is_empty()
                            || self.labels.entry(id).or_insert_with(|| name.to_string()) != name
                        {
                            return Err(file
                                .error("inconsistent point identity or repeated change")
                                .into());
                        }
                    }
                    if self.owners.get(&a.min(b)).is_some_and(|&r| r != rank) {
                        return Err(file.error("change on wrong owner").into());
                    }
                    for (x, y) in [(a, b), (b, a)] {
                        let valid = if release {
                            self.partners.remove(&x) == Some(y)
                        } else {
                            self.partners.insert(x, y).is_none()
                        };
                        if !valid {
                            return Err(file.error("change conflicts with prior bonds").into());
                        }
                    }
                    merged.insert((release, a.min(b)), row);
                }
            }
        }
        if dimers != self.partners.len() / 2 {
            return Err("dimer count disagrees with changes".into());
        }
        if let Some(live) = live {
            if self.partners.keys().any(|id| !live.ids.contains(id)) {
                return Err("removed point retained a bond".into());
            }
            self.labels.retain(|id, _| live.ids.contains(id));
        }
        self.owners.clear();
        if !frame.is_empty() {
            if frame.len() != population {
                return Err("unexpected point population change".into());
            }
            let mut local = vec![0; counts.len()];
            for (&id, (rank, other, _)) in frame {
                if self.partners.get(&id) != other.as_ref() {
                    return Err("trajectory disagrees with changes".into());
                }
                local[*rank] += usize::from(other.is_some_and(|p| id < p));
                self.owners.insert(id, *rank);
            }
            if local.iter().zip(counts).any(|(&n, e)| n != e.dimers) {
                return Err("rank dimer count disagrees with trajectory".into());
            }
        }
        for row in merged.values() {
            writeln!(out, "{row}")?;
        }
        Ok(())
    }

    pub(super) fn finish(self) -> Result<()> {
        for mut file in self.files {
            if file.next()?.is_some() {
                return Err(file.error("unreported bond event").into());
            }
        }
        Ok(())
    }
}
