//! Replay a saved follow-up window with the age sidecar from anchor_survival.
use nerdss_rs::{Endpoint, Model, Simulation};
use std::{collections::BTreeMap, env, fs};

fn main() {
    let args: Vec<_> = env::args().collect();
    let seed: u32 = args[1].parse().unwrap();
    let start: u64 = args[2].parse().unwrap();
    let witness: u64 = args[3].parse().unwrap();
    let model = Model::load("model.inp")
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let mut sim = Simulation::restore(&model, "block.rsdat").unwrap();
    let ages = fs::read_to_string("block.ages").unwrap();
    let mut rows = ages.lines();
    let head: Vec<u64> = rows
        .next()
        .unwrap()
        .split_whitespace()
        .map(|s| s.parse().unwrap())
        .collect();
    assert_eq!(head[..2], [seed as u64, start]);
    assert_eq!(sim.iteration(), start);
    let mut bodies = BTreeMap::new();
    let mut sites = BTreeMap::new();
    for line in rows {
        let mut fields = line.split_whitespace();
        let tag = fields.next().unwrap();
        let v: Vec<u64> = fields.map(|s| s.parse().unwrap()).collect();
        assert!(v[0] < head[2]);
        match (tag, v.as_slice()) {
            ("body", [id, s]) => {
                assert!(bodies.insert(*id, *s).is_none());
            }
            ("site", [id, i, s]) => {
                assert!(sites.insert(Endpoint::new(*id, *i as usize), *s).is_none());
            }
            _ => panic!("invalid age record"),
        }
    }
    assert_eq!(
        bodies.len(),
        sim.particle_surface_counts()
            .filter(|(_, n)| *n > 0)
            .count()
    );
    assert_eq!(sites.len(), sim.surface_bound());
    assert!(sim
        .multi_anchor_endpoints()
        .all(|ep| sites.contains_key(&ep) && bodies.contains_key(&ep.particle.0)));
    let mut lost = Vec::new();
    for step in start + 1..=start + 5000 {
        if step == witness {
            fs::write("before.rsdat", sim.snapshot()).unwrap();
        }
        sim.step().unwrap();
        if step == witness {
            fs::write("after.rsdat", sim.snapshot()).unwrap();
            if env::var_os("FOLLOWUP").as_deref() == Some(std::ffi::OsStr::new("1")) {
                let mut from_file = Simulation::restore(&model, "before.rsdat").unwrap();
                from_file.step().unwrap();
                assert!(from_file.snapshot() == sim.snapshot());
                let after = Simulation::restore(&model, "after.rsdat").unwrap();
                assert!(after.snapshot() == sim.snapshot());
            }
            if env::var_os("STOP_AT_WITNESS").is_some() {
                return;
            }
        }
        for (id, n) in sim.particle_surface_counts() {
            if n > 0 {
                bodies.entry(id.0).or_insert(step);
            } else if let Some(a) = bodies.remove(&id.0) {
                println!("lost\t{seed}\t{step}\t{}\t{a}\t{}", id.0, step - a);
                lost.push((id, step));
            }
        }
        assert_eq!(
            bodies.len(),
            sim.particle_surface_counts()
                .filter(|(_, n)| *n > 0)
                .count()
        );
        let mut active = BTreeMap::new();
        for ep in sim.multi_anchor_endpoints() {
            active.insert(ep, sites.remove(&ep).unwrap_or(step));
        }
        for (ep, a) in sites {
            if lost.last() == Some(&(ep.particle, step)) {
                println!(
                    "last_site\t{seed}\t{step}\t{}\t{}\t{a}",
                    ep.particle.0, ep.site
                );
            }
        }
        sites = active;
    }
    fs::write("end.rsdat", sim.snapshot()).unwrap();
    let replay = Simulation::restore(&model, "end.rsdat").unwrap();
    assert!(replay.snapshot() == sim.snapshot());
    if seed == 7 {
        assert!(lost.iter().any(|(_, t)| *t == witness));
    }
}
