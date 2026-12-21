//! Optional MPI tables and coordinates. The writer derives all partitions
//! from the same committed frame, so no stale halo can enter the counts.
use super::decimal;
use crate::{distributed::Partition, Result, Simulation};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, BufWriter, Write},
    path::Path,
};

#[derive(Clone, Copy)]
pub(super) struct Selection<'a> {
    pub rank: usize,
    owners: &'a [usize],
    size: usize,
}

impl Selection<'_> {
    pub fn includes(self, slot: usize) -> bool {
        self.owners[slot] == self.rank
    }
    pub fn len(self) -> usize {
        self.size
    }
}

impl Simulation<'_> {
    pub(super) fn start_rank_output(&self, dir: &Path, n: usize) -> io::Result<()> {
        fs::create_dir(dir.join("DATA"))?;
        fs::create_dir(dir.join("mergeOUT"))?;
        let mut header = Vec::new();
        self.model.header(&mut header)?;
        for rank in 0..n {
            fs::write(
                dir.join(format!("DATA/copy_numbers_time_{rank}.dat")),
                &header,
            )?;
            File::create(dir.join(format!("DATA/histogram_complexes_time_{rank}.dat")))?;
        }
        Ok(())
    }

    pub(super) fn rank_output(&self, dir: &Path, n: usize, tables: bool, cif: bool) -> Result<()> {
        let groups = self.motion_owners(Partition::new(n, n)?, |_| false)?;
        let mut owners = vec![0; self.population()];
        for (rank, slots) in groups.iter().enumerate() {
            for &i in slots {
                owners[i] = rank;
            }
        }
        for (rank, slots) in groups.iter().enumerate() {
            let write = || -> io::Result<()> {
                if tables {
                    let append = |key: &str| {
                        OpenOptions::new()
                            .append(true)
                            .open(dir.join(format!("DATA/{key}_{rank}.dat")))
                            .map(BufWriter::new)
                    };
                    let mut counts = append("copy_numbers_time")?;
                    let mut hist = append("histogram_complexes_time")?;
                    let selection = Selection {
                        rank,
                        owners: &owners,
                        size: slots.len(),
                    };
                    self.counts(&mut counts, &mut hist, &mut io::sink(), Some(selection))?;
                    counts.flush()?;
                    hist.flush()?;
                }
                if cif {
                    let path = dir.join(format!("PDB/{rank}_{}.cif", self.iteration));
                    let mut out = BufWriter::new(File::create(path)?);
                    self.write_rank_cif(&mut out, rank, slots)?;
                    out.flush()?;
                }
                Ok(())
            };
            write().map_err(|e| format!("{} rank {rank}: {e}", dir.display()))?;
        }
        Ok(())
    }

    fn write_rank_cif(&self, out: &mut impl Write, rank: usize, slots: &[usize]) -> io::Result<()> {
        self.model.rank_cif(
            out,
            rank,
            self.iteration,
            slots.iter().map(|&slot| {
                let p = &self.particles[slot];
                (p.id.0, p.kind, p.center, p.offsets.as_slice())
            }),
        )
    }
}

impl crate::Model {
    pub(crate) fn rank_cif<'a>(
        &self,
        out: &mut impl Write,
        rank: usize,
        iteration: u64,
        particles: impl Iterator<Item = (u64, usize, crate::input::Vec3, &'a [crate::input::Vec3])>,
    ) -> io::Result<()> {
        let tag = format!("{rank}_{iteration}");
        writeln!(out, "data_{tag}\n#")?;
        for (axis, length) in ["a", "b", "c"].into_iter().zip(self.size) {
            writeln!(out, "_cell.length_{axis} {}", decimal(length))?;
        }
        writeln!(out,"_cell.angle_alpha 90\n_cell.angle_beta 90\n_cell.angle_gamma 90\n_cell.entry_id {tag}\n#\nloop_")?;
        for field in [
            "group_PDB",
            "id",
            "type_symbol",
            "label_atom_id",
            "label_comp_id",
            "label_entity_id",
            "label_seq_id",
            "Cartn_x",
            "Cartn_y",
            "Cartn_z",
            "occupancy",
            "B_iso_or_equiv",
        ] {
            writeln!(out, "_atom_site.{field}")?;
        }
        let mut atom = 0usize;
        for (id, kind, center, offsets) in particles {
            let template = &self.templates[kind];
            let kind: String = template.name.chars().take(3).collect();
            for (name, delta) in std::iter::once(("COM", [0.; 3])).chain(
                template
                    .sites
                    .iter()
                    .zip(offsets)
                    .map(|(s, v)| (s.name.as_str(), *v)),
            ) {
                atom += 1;
                let label: String = name.chars().take(3).collect();
                let [x, y, z]: [f64; 3] =
                    std::array::from_fn(|k| center[k] + delta[k] + 0.5 * self.size[k]);
                writeln!(
                    out,
                    "ATOM {atom} CL {label} {kind} {id} ? {x:.3} {y:.3} {z:.3} 0.00 0.00"
                )?;
            }
        }
        writeln!(out, "#")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Model;

    #[test]
    fn crossing_component_is_one_histogram_entry_and_two_centers() {
        let model = Model::load("tests/fixtures/rigid/box.inp").unwrap();
        let mut sim =
            Simulation::with_coordinates(&model, 123, "tests/fixtures/rigid/crossing.txt").unwrap();
        sim.load_links("tests/fixtures/rigid/pairs.links").unwrap();
        let slots = sim
            .motion_owners(Partition::new(4, 4).unwrap(), |_| false)
            .unwrap();
        let rank = slots.iter().position(|g| g.contains(&0)).unwrap();
        assert!(slots[rank].contains(&1));
        let mut owners = vec![0; sim.population()];
        for (r, group) in slots.iter().enumerate() {
            for &slot in group {
                owners[slot] = r;
            }
        }
        let mut centers = vec![];
        let mut total = 0usize;
        for (r, group) in slots.iter().enumerate() {
            let mut data = Vec::new();
            sim.write_rank_cif(&mut data, r, group).unwrap();
            let text = String::from_utf8(data).unwrap();
            for row in text.lines().filter(|row| row.contains(" CL COM ")) {
                centers.push(
                    row.split_whitespace()
                        .nth(5)
                        .unwrap()
                        .parse::<u64>()
                        .unwrap(),
                );
            }
            let mut histogram = Vec::new();
            sim.counts(
                &mut io::sink(),
                &mut histogram,
                &mut io::sink(),
                Some(Selection {
                    rank: r,
                    owners: &owners,
                    size: group.len(),
                }),
            )
            .unwrap();
            total += String::from_utf8(histogram)
                .unwrap()
                .lines()
                .skip(1)
                .map(|s| {
                    s.split_whitespace()
                        .next()
                        .unwrap()
                        .parse::<usize>()
                        .unwrap()
                })
                .sum::<usize>();
        }
        centers.sort_unstable();
        assert_eq!(centers, vec![0, 1, 2, 3, 4]);
        assert_eq!(total, 3);
    }

    #[test]
    fn product_counts_are_not_duplicated_across_empty_ranks() {
        let model = Model::load("tests/fixtures/pair/short.inp").unwrap();
        let mut sim =
            Simulation::with_coordinates(&model, 1, "tests/fixtures/pair/contact.txt").unwrap();
        let mut bound = false;
        for _ in 0..10 {
            sim.step().unwrap();
            let slots = sim
                .motion_owners(Partition::new(8, 8).unwrap(), |_| false)
                .unwrap();
            let mut owners = vec![0; 2];
            for (rank, group) in slots.iter().enumerate() {
                for &i in group {
                    owners[i] = rank;
                }
            }
            let mut counts = [0usize; 3];
            for (rank, group) in slots.iter().enumerate() {
                let mut data = Vec::new();
                sim.counts(
                    &mut data,
                    &mut io::sink(),
                    &mut io::sink(),
                    Some(Selection {
                        rank,
                        owners: &owners,
                        size: group.len(),
                    }),
                )
                .unwrap();
                for (count, value) in counts
                    .iter_mut()
                    .zip(String::from_utf8(data).unwrap().trim().split(',').skip(1))
                {
                    *count += value.parse::<usize>().unwrap();
                }
            }
            let n = sim.links().count();
            assert_eq!(counts, [1 - n, 1 - n, n]);
            bound |= n > 0;
        }
        assert!(bound);
    }
}
