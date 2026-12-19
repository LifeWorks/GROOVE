//! One seed of the PBS follow-up. Ages use end-of-step observations.
use nerdss_rs::{Model, Simulation};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
};

fn main() {
    let seed: u32 = env::args().nth(1).unwrap().parse().unwrap();
    let end: usize = env::args().nth(2).map_or(30000, |v| v.parse().unwrap());
    assert!(end > 0 && end.is_multiple_of(5000));
    let model = Model::load("model.inp")
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let mut sim = Simulation::with_coordinates(&model, seed, "start.txt").unwrap();
    let mut live = BTreeSet::from([0u64]);
    let mut sites = BTreeMap::new();
    let mut cursor = 1;
    let mut bound = BTreeMap::new();
    let mut bins = BTreeMap::<_, usize>::new();
    let mut edits = BTreeMap::<_, usize>::new();
    let mut groups = BTreeMap::<_, usize>::new();
    for step in 1..=end {
        let linked: BTreeSet<_> = sim
            .links()
            .flat_map(|(a, b)| [a.particle.0, b.particle.0])
            .collect();
        let eligible = |id: &u64| !linked.contains(id) && !bound.contains_key(id);
        sim.step().unwrap_or_else(|e| panic!("{seed}/{step} {e}"));
        let now: BTreeSet<_> = sim.particle_ids().map(|id| id.0).collect();
        let births = now.difference(&live).count();
        let deaths = live.difference(&now).count();
        assert!(live.difference(&now).all(eligible));
        assert!(now
            .difference(&live)
            .copied()
            .eq(cursor..cursor + births as u64));
        cursor += births as u64;
        *edits
            .entry((
                live.iter().copied().filter(eligible).count(),
                births,
                deaths,
            ))
            .or_default() += 1;
        // Eligibility uses the old graph. Sizes must include links formed
        // during this step, and exclude links which have just broken.
        let linked: BTreeSet<_> = sim
            .links()
            .flat_map(|(a, b)| [a.particle.0, b.particle.0])
            .collect();
        let mut anchors = 0;
        let mut sizes = BTreeMap::new();
        for (id, count) in sim.particle_surface_counts() {
            anchors += count;
            if count > 0 {
                bound.entry(id.0).or_insert(step);
            } else if let Some(start) = bound.remove(&id.0) {
                println!("age\t{seed}\t{start}\t{}\t1", step - start);
            }
            if linked.contains(&id.0) {
                *sizes.entry(sim.complex_id(id).unwrap()).or_insert(0usize) += 1;
            }
        }
        let active: BTreeSet<_> = sim.multi_anchor_endpoints().collect();
        assert_eq!(active.len(), anchors);
        sites.retain(|e, start| {
            if active.contains(e) {
                return true;
            }
            println!("site\t{seed}\t{start}\t{}\t1", step - *start);
            false
        });
        for id in active {
            sites.entry(id).or_insert(step);
        }
        assert_eq!(anchors, sim.surface_bound());
        assert_eq!(sim.surface_free(), Some(9000 - anchors));
        assert_eq!(sim.complex_count(), sizes.len() + now.len() - linked.len());
        *groups.entry(1).or_default() += now.len() - linked.len();
        for n in sizes.values() {
            *groups.entry(*n).or_default() += 1;
        }
        *bins
            .entry(((step - 1) / 10000, now.len(), bound.len()))
            .or_default() += 1;
        live = now;
        if step % 5000 == 0 {
            use std::fmt::Write;
            let state = sim.snapshot();
            let mut ages = format!("{seed} {step} {cursor}\n");
            for (id, start) in &bound {
                writeln!(ages, "body {id} {start}").unwrap();
            }
            for (ep, start) in &sites {
                writeln!(ages, "site {} {} {start}", ep.particle.0, ep.site).unwrap();
            }
            fs::write(format!("{step}.ages"), ages).unwrap();
            fs::write(format!("{step}.rsdat"), &state).unwrap();
            fs::write("resume.rsdat", &state).unwrap();
            let mut other = Simulation::restore(&model, "resume.rsdat").unwrap();
            assert!(other.snapshot() == state);
            if step < end {
                let mut probe = sim.clone();
                for _ in 0..8 {
                    probe.step().unwrap();
                    other.step().unwrap();
                    assert!(other.snapshot() == probe.snapshot());
                }
            }
        }
    }
    for start in sites.values() {
        println!("site\t{seed}\t{start}\t{}\t0", end + 1 - start);
    }
    for start in bound.values() {
        println!("age\t{seed}\t{start}\t{}\t0", end + 1 - start);
    }
    for ((block, n, b), k) in bins {
        println!("population\t{seed}\t{block}\t{n}\t{b}\t{k}");
    }
    for ((n, b, d), k) in edits {
        println!("edit\t{seed}\t{n}\t{b}\t{d}\t{k}");
    }
    for (n, k) in groups {
        println!("group\t{seed}\t{n}\t{k}");
    }
}
