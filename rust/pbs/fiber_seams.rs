//! Emit full-precision free and bound centers on both sides of a restart.
use nerdss_rs::{Model, Simulation};
use std::{env, fs, io::Write, path::Path};

fn record(out: &mut fs::File, sim: &Simulation<'_>, origin: &str) {
    let mut partners = std::collections::BTreeMap::new();
    for (a, b) in sim.links() {
        assert_eq!((a.site, b.site), (0, 0));
        assert!(partners.insert(a.particle, b.particle).is_none());
        assert!(partners.insert(b.particle, a.particle).is_none());
    }
    for (id, [x, y, z]) in sim.particle_centers() {
        let partner = partners
            .get(&id)
            .map_or("-".to_string(), |p| p.0.to_string());
        writeln!(
            out,
            "{origin}\t{}\t{}\t{x}\t{y}\t{z}\t{partner}",
            sim.iteration(),
            id.0
        )
        .unwrap();
    }
}

fn main() {
    let args: Vec<_> = env::args().collect();
    let seed = args[1].parse().unwrap();
    let cut: u64 = args[2].parse().unwrap();
    let m = Model::load("model.inp")
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let end = m.last_iteration();
    let mut sim = Simulation::with_coordinates(&m, seed, "coords").unwrap();
    let mut out = fs::File::create("centers").unwrap();
    let mut reference = sim.clone();
    reference.run_to(end, "rs").unwrap();
    for t in 1..=end {
        sim.step().unwrap();
        record(&mut out, &sim, "direct");
        if t == cut {
            let text = sim.snapshot();
            if args.get(3).is_some_and(|s| s == "restore") {
                assert_eq!(fs::read_to_string("before.rsdat").unwrap(), text);
            } else {
                fs::write("before.rsdat", &text).unwrap();
            }
            let mut restored = Simulation::restore(&m, "before.rsdat").unwrap();
            assert_eq!(restored.snapshot(), text);
            let mut original = sim.clone();
            for _ in t + 1..=end {
                original.step().unwrap();
                restored.step().unwrap();
                assert_eq!(original.snapshot(), restored.snapshot());
            }
            match Simulation::import_cpp_with_rng(&m, Path::new("cpp.dat"), "cpp.rng") {
                Ok(mut imported) => {
                    assert_eq!(imported.iteration(), cut);
                    record(&mut out, &imported, "import");
                    let mut independent = imported.clone();
                    for _ in t + 1..=end {
                        imported.step().unwrap();
                        record(&mut out, &imported, "import");
                    }
                    independent.run_to(end, "import").unwrap();
                    assert_eq!(independent.snapshot(), imported.snapshot());
                }
                Err(message) => fs::write("reason", message).unwrap(),
            }
        }
    }
    assert_eq!(reference.snapshot(), sim.snapshot());
}
