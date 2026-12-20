mod common;
use common::Temp;
use nerdss_rs::{ComplexId, Endpoint as E, Model, ParticleId as Id, Simulation};
use std::{fs, path::Path};

const BOX: &str = "tests/fixtures/rigid/box.inp";
const PAIRS: &str = "tests/fixtures/rigid/pairs.links";

#[test]
fn cycles_parallel_edges_and_splits() {
    let model = Model::load(BOX).unwrap();
    let mut sim = Simulation::new(&model, 7).unwrap();
    let ab = (E::new(0, 0), E::new(1, 0));
    let bc = (E::new(1, 1), E::new(2, 0));
    let ca = (E::new(2, 1), E::new(0, 1));
    let de = (E::new(3, 1), E::new(4, 0));
    sim.replace_links([ca, ab, bc, de]).unwrap();
    assert_eq!(sim.complex_count(), 2);
    for (a, b) in [ab, bc, ca, de] {
        assert_eq!(sim.partner(a), Some(b));
        assert_eq!(sim.partner(b), Some(a));
    }
    for i in 0..5 {
        assert_eq!(
            sim.complex_id(Id(i)),
            Some(ComplexId(Id(if i < 3 { 0 } else { 3 })))
        );
    }
    let before = sim.snapshot();
    sim.replace_links([de, bc, ab, (ca.1, ca.0)]).unwrap();
    assert_eq!(before, sim.snapshot());
    sim.replace_links([ab, bc, de]).unwrap();
    assert_eq!(sim.complex_count(), 2);
    sim.replace_links([bc, de]).unwrap();
    assert_eq!(sim.complex_count(), 3);
    assert_eq!(sim.complex_id(Id(2)), Some(ComplexId(Id(1))));
    assert_eq!(sim.partner(ab.0), None);
    sim.replace_links([ab, (E::new(0, 1), E::new(1, 1))])
        .unwrap();
    assert_eq!(sim.complex_count(), 4);
    assert_eq!(sim.links().count(), 2);
    sim.replace_links([]).unwrap();
    assert_eq!(sim.complex_count(), 5);
}

#[test]
fn invalid_graph_edits_are_atomic() {
    let model = Model::load(BOX).unwrap();
    let mut sim = Simulation::new(&model, 7).unwrap();
    sim.load_links(PAIRS).unwrap();
    let before = sim.snapshot();
    for edge in [
        (E::new(1, 0), E::new(4, 0)), // occupied
        (E::new(2, 1), E::new(2, 0)), // self
        (E::new(4, 1), E::new(3, 1)), // site
        (E::new(7, 0), E::new(3, 1)), // ID
    ] {
        assert!(sim
            .replace_links([(E::new(0, 1), E::new(1, 0)), edge])
            .is_err());
        assert_eq!(sim.snapshot(), before);
    }
    let dir = Temp::new();
    for text in ["#no records", "0 0 1", "0 0 a 1", "0 0 1 0\n1 0 0 0"] {
        let file = dir.0.join("bad");
        fs::write(&file, text).unwrap();
        assert!(sim.load_links(file).is_err());
        assert_eq!(sim.snapshot(), before);
    }
}

#[test]
fn old_executable_checkpoint_upgrades_and_continues() {
    let d = Temp::case("create_destroy");
    let model = Model::load(d.input()).unwrap();
    let mut upgraded =
        Simulation::restore(&model, "tests/fixtures/create_destroy/v1.rsdat").unwrap();
    let mut original = Simulation::new(&model, 123).unwrap();
    assert!(upgraded.snapshot().starts_with("NERDSS-RS 2 "));
    assert_eq!(upgraded.snapshot(), original.snapshot());
    for _ in 0..19 {
        upgraded.step().unwrap();
        original.step().unwrap();
    }
    assert_eq!(upgraded.snapshot(), original.snapshot());

    // Only the migrated state is written. Compare future positions and
    // the GSL stream without assuming v1 persisted a retirement watermark.
    let out = d.0.join("v1-exchange");
    upgraded.clone().run_to_with_cpp(19, &out).unwrap();
    let mut imported =
        Simulation::import_cpp_with_rng(&model, out.join("restart.dat"), out.join("rng_state"))
            .unwrap();
    assert_eq!(imported.iteration(), original.iteration());
    let end = model.last_iteration();
    for _ in upgraded.iteration()..end {
        upgraded.step().unwrap();
    }
    original.run_to_with_cpp(end, out.join("direct")).unwrap();
    assert_eq!(upgraded.snapshot(), original.snapshot());
    imported.run_to_with_cpp(end, out.join("returned")).unwrap();
    for name in ["final_coords.xyz", "rng_state"] {
        assert_eq!(
            fs::read(out.join("direct").join(name)).unwrap(),
            fs::read(out.join("returned").join(name)).unwrap()
        );
    }
}

#[test]
fn retired_ids_never_reappear() {
    let d = Temp::case("create_destroy");
    d.replace("short.inp", "A:0", "A:5");
    d.replace("short.inp", "onRate3Dka = 1000", "onRate3Dka = 1e12");
    let model = Model::load(d.input()).unwrap();
    let mut sim = Simulation::new(&model, 123).unwrap();
    for _ in 0..20 {
        let retired: Vec<_> = sim.particle_ids().filter(|&id| id != Id(5)).collect();
        sim.step().unwrap();
        for id in retired {
            assert_eq!(sim.complex_id(id), None)
        }
        assert!(sim.complex_id(Id(5)).is_some());
    }
    let ids = sim
        .particle_ids()
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(ids.len(), sim.population());
}

#[test]
fn unrelated_removals_compact_without_retargeting_links() {
    let d = Temp::case("create_destroy");
    d.replace("short.inp", "A:0", "A:4");
    d.replace("short.inp", "Phos:1", "Phos:2");
    d.replace("short.inp", "onRate3Dka = 1000", "onRate3Dka = 1e12");
    d.replace("short.inp", "onRate3Dka = 0.01", "onRate3Dka = 0");
    let model = Model::load(d.input()).unwrap();
    let mut sim = Simulation::new(&model, 123).unwrap();
    let pair = (E::new(4, 0), E::new(5, 0));
    assert!(sim.replace_links([(E::new(0, 0), pair.0)]).is_err());
    sim.replace_links([pair]).unwrap();
    sim.run_to(1, d.0.join("out")).unwrap();
    assert_eq!(sim.population(), 2);
    assert_eq!(sim.complex_count(), 1);
    assert_eq!(sim.partner(pair.0), Some(pair.1));
    assert_eq!(sim.complex_id(Id(0)), None);
    let mut saved = Simulation::restore(&model, d.0.join("out/restart.rsdat")).unwrap();
    for _ in 0..10 {
        sim.step().unwrap();
        saved.step().unwrap()
    }
    assert_eq!(sim.snapshot(), saved.snapshot());
}

#[test]
fn rigid_restart_and_structural_outputs() {
    let dir = Temp::new();
    let model = Model::load(BOX).unwrap();
    let mut sim = Simulation::new(&model, 41).unwrap();
    sim.load_links(PAIRS).unwrap();
    let out = dir.0.join("data");
    sim.run_to(23, &out).unwrap();
    let mut resumed = Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
    assert_eq!(sim.snapshot(), resumed.snapshot());
    while sim.iteration() < 60 {
        sim.step().unwrap();
        resumed.step().unwrap()
    }
    assert_eq!(sim.snapshot(), resumed.snapshot());
    let read = |file: &str| fs::read_to_string(out.join(file)).unwrap();
    let psf = read("system.psf");
    assert!(psf.contains("total complexes: 3"));
    assert!(psf.contains("11 !NBOND"));
    assert!(psf.ends_with("       2       5       9      14"));
    let pdb = read("PDB/0.pdb");
    let labels: Vec<_> = pdb
        .lines()
        .filter(|l| l.starts_with("ATOM") && l[12..16].trim() == "COM")
        .map(|l| l[60..66].trim())
        .collect();
    assert_eq!(labels, ["0", "0", "1", "2", "1"]);
    for row in read("mono_dimer_time.dat").lines().skip(1) {
        assert!(row.ends_with("\t1\t2\t0\t1\t"))
    }
    let hist = read("histogram_complexes_time.dat");
    assert!(hist.contains("1\tA: 1. B: 1."));
    assert!(hist.contains("1\tA: 2."));
    assert_eq!(
        read("copy_numbers_time.dat").lines().nth(1),
        Some("0,4,4,1")
    );
    assert_rigid(&read("trajectory.xyz"));
}

fn assert_rigid(text: &str) {
    let mut lines = text.lines();
    let mut initial = Vec::new();
    for step in 0..=23 {
        assert_eq!(lines.next(), Some("14"));
        assert_eq!(lines.next().unwrap(), format!("iteration: {step}"));
        let mut coords = vec![];
        for _ in 0..14 {
            let p: Vec<_> = lines
                .next()
                .unwrap()
                .split_whitespace()
                .skip(1)
                .map(|x| x.parse::<f64>().unwrap())
                .collect();
            for (x, half) in p.iter().zip([9., 8., 7.]) {
                assert!(x.abs() <= half)
            }
            coords.push(p);
        }
        let mut distances = vec![];
        for group in [&[0, 1, 2, 3, 4, 5][..], &[6, 7, 8, 12, 13][..]] {
            for &i in group {
                for &j in group {
                    let r = coords[i]
                        .iter()
                        .zip(&coords[j])
                        .map(|(x, y)| (x - y).powi(2))
                        .sum::<f64>()
                        .sqrt();
                    distances.push(r)
                }
            }
        }
        if step == 0 {
            initial = distances
        } else {
            for (a, b) in distances.iter().zip(&initial) {
                assert!((a - b).abs() < 4e-6, "frame {step}")
            }
        }
    }
    assert!(lines.next().is_none());
}

#[test]
fn cli_fixed_link_restart() {
    let dir = Temp::new();
    let input = Path::new(BOX).canonicalize().unwrap();
    let links = Path::new(PAIRS).canonicalize().unwrap();
    let run = |flags: &[&str]| {
        dir.cmd()
            .arg("-f")
            .arg(&input)
            .args(flags)
            .output()
            .unwrap()
    };
    let file = links.to_str().unwrap();
    assert!(run(&["--links", file, "--until", "5"]).status.success());
    assert!(
        run(&["-r", "DATA/restart.rsdat", "--until", "10", "--out", "next"])
            .status
            .success()
    );
    assert!(run(&["--links", file, "--until", "10", "--out", "all"])
        .status
        .success());
    assert_eq!(
        fs::read(dir.0.join("all/restart.rsdat")).unwrap(),
        fs::read(dir.0.join("next/restart.rsdat")).unwrap()
    );
    assert!(!run(&[
        "--links",
        file,
        "-r",
        "DATA/restart.rsdat",
        "--out",
        "conflict"
    ])
    .status
    .success());
    assert!(!dir.0.join("conflict").exists());
}

#[test]
fn contact_queries_preserve_state_and_skip_internal_pairs() {
    let model = Model::load(BOX).unwrap();
    let mut sim = Simulation::new(&model, 23).unwrap();
    let before = sim.snapshot();
    // Four two-site particles plus one single-site particle.
    assert_eq!(sim.nearby_sites(100.).unwrap().len(), 32);
    for radius in [0., -1., f64::INFINITY, f64::NAN] {
        assert!(sim.nearby_sites(radius).is_err());
        assert!(sim.has_site_overlap(radius).is_err());
    }
    assert_eq!(before, sim.snapshot());
    sim.load_links(PAIRS).unwrap();
    let pairs = sim.nearby_sites(100.).unwrap();
    // Two linked pairs remove all 4 + 2 internal contacts.
    assert_eq!(pairs.len(), 26);
    let mut prev = None;
    for pair in &pairs {
        assert!(pair.a < pair.b);
        assert!(prev < Some((pair.a, pair.b)));
        assert_ne!(
            sim.complex_id(pair.a.particle),
            sim.complex_id(pair.b.particle)
        );
        prev = Some((pair.a, pair.b));
    }
    let min = pairs.iter().map(|x| x.distance).reduce(f64::min).unwrap();
    assert!(!sim.nearby_sites(min).unwrap().is_empty());
    assert!(!sim.has_site_overlap(min).unwrap());
    assert!(sim.has_site_overlap(min.next_up()).unwrap());
    sim.step().unwrap();
    assert_ne!(sim.nearby_sites(100.).unwrap(), pairs);
}

#[test]
fn cli_contacts_after_restore_do_not_create_output() {
    let d = Temp::new();
    let input = Path::new(BOX).canonicalize().unwrap();
    let model = Model::load(&input).unwrap();
    let mut sim = Simulation::new(&model, 55).unwrap();
    sim.load_links(PAIRS).unwrap();
    sim.step().unwrap();
    fs::write(d.0.join("checkpoint"), sim.snapshot()).unwrap();
    let run = |args: &[&str]| {
        d.cmd()
            .arg("-f")
            .arg(&input)
            .args(["-r", "checkpoint", "--contacts"])
            .args(args)
            .output()
            .unwrap()
    };
    let result = run(&["100"]);
    assert!(result.status.success());
    let text = String::from_utf8(result.stdout).unwrap();
    assert_eq!(text.lines().count(), 27);
    assert_eq!(
        text.lines().next().unwrap(),
        "particle_a,site_a,particle_b,site_b,distance_nm"
    );
    for (row, pair) in text.lines().skip(1).zip(sim.nearby_sites(100.).unwrap()) {
        assert_eq!(
            row,
            format!(
                "{},{},{},{},{}",
                pair.a.particle.0, pair.a.site, pair.b.particle.0, pair.b.site, pair.distance
            )
        );
    }
    assert!(!run(&["NaN"]).status.success());
    assert!(!run(&["100", "--until", "4"]).status.success());
    assert!(!d.0.join("DATA").exists());
}

#[test]
fn valid_checksums_cannot_hide_inconsistent_graphs() {
    let dir = Temp::new();
    let m = Model::load(BOX).unwrap();
    let mut sim = Simulation::new(&m, 15).unwrap();
    sim.load_links(PAIRS).unwrap();
    let original = sim.snapshot();
    let (_, body) = original.split_once('\n').unwrap();
    let rows: Vec<_> = body.lines().collect();
    let malformed = [
        (0, 4, "4"),  // allocation cursor below population
        (0, 5, "3"),  // missing edge
        (3, 0, "0"),  // duplicate ID
        (3, 0, "5"),  // ID outside allocated range
        (7, 0, "1"),  // self-link
        (7, 1, "2"),  // site index
        (8, 0, "99"), // retired or unknown
        (8, 3, "1"),  // site on single-site B
    ];
    let path = dir.0.join("invalid");
    for (line, col, value) in malformed {
        let mut changed = rows.clone();
        let mut fields: Vec<_> = rows[line].split_whitespace().collect();
        fields[col] = value;
        let row = fields.join(" ");
        changed[line] = &row;
        let raw = changed.join("\n") + "\n";
        let digest = raw.bytes().fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        });
        fs::write(&path, format!("NERDSS-RS 2 {digest:016x}\n{raw}")).unwrap();
        assert!(
            Simulation::restore(&m, &path).is_err(),
            "accepted change {line} {col} {value}"
        );
    }
}

#[test]
fn every_subset_of_a_cycle_has_the_expected_membership() {
    // Compare the production traversal with transitive closure for every
    // subset of four possible links, including the closed ring.
    let m = Model::load(BOX).unwrap();
    let mut sim = Simulation::new(&m, 1).unwrap();
    for mask in 0..16 {
        let mut edges = vec![];
        let mut reach = [[false; 5]; 5];
        for i in 0..5 {
            reach[i][i] = true;
            if i < 4 && mask & (1 << i) != 0 {
                let j = (i + 1) % 4;
                edges.push((E::new(i as u64, 1), E::new(j as u64, 0)));
                reach[i][j] = true;
                reach[j][i] = true;
            }
        }
        sim.replace_links(edges).unwrap();
        for k in 0..5 {
            for i in 0..5 {
                for j in 0..5 {
                    reach[i][j] |= reach[i][k] && reach[k][j]
                }
            }
        }
        for (i, row) in reach.iter().enumerate() {
            let expected = row.iter().position(|&v| v).unwrap();
            assert_eq!(
                sim.complex_id(Id(i as u64)),
                Some(ComplexId(Id(expected as u64))),
                "mask {mask}"
            );
        }
    }
}

#[test]
fn oriented_components_preserve_geometry_across_restart() {
    use nerdss_rs::AssociationAngles;
    let model = Model::load(BOX).unwrap();
    let mut sim = Simulation::new(&model, 123).unwrap();
    let angles = AssociationAngles {
        theta: [Some(2.3), Some(1.9)],
        phi: [Some(0.35), Some(-0.7)],
        omega: Some(-0.4),
        ..Default::default()
    };
    let ends = [E::new(0, 0), E::new(1, 0)];
    sim.orient_and_link(ends, 0.5, angles).unwrap();
    let initial = sim.snapshot();
    assert!(sim.orient_and_link(ends, 0.5, angles).is_err());
    assert!(sim
        .orient_and_link([E::new(0, 1), E::new(1, 1)], 0.5, angles)
        .is_err());
    assert_eq!(initial, sim.snapshot());
    let tmp = Temp::new();
    let file = tmp.0.join("pose");
    fs::write(&file, initial).unwrap();
    let mut restarted = Simulation::restore(&model, &file).unwrap();
    for _ in 0..60 {
        sim.step().unwrap();
        restarted.step().unwrap();
        assert_eq!(sim.snapshot(), restarted.snapshot());
        let xyz = sim
            .snapshot()
            .lines()
            .skip(3)
            .take(2)
            .map(|line| {
                let values = line
                    .split_whitespace()
                    .skip(2)
                    .take(6)
                    .map(|s| s.parse::<f64>().unwrap())
                    .collect::<Vec<_>>();
                [0, 1, 2].map(|i| values[i] + values[3 + i])
            })
            .collect::<Vec<_>>();
        let squared = (0..3).map(|i| (xyz[0][i] - xyz[1][i]).powi(2)).sum::<f64>();
        assert!((squared - 0.25).abs() < 1e-12);
    }
}

#[test]
fn sphere_reflects_whole_rotating_components() {
    let tmp = Temp::new();
    for f in ["A.mol", "B.mol", "box.inp"] {
        fs::copy(Path::new(BOX).with_file_name(f), tmp.0.join(f)).unwrap();
    }
    tmp.replace(
        "box.inp",
        "waterBox = [18, 16, 14]",
        "isSphere = true\n    sphereR = 6",
    );
    let model = Model::load(tmp.0.join("box.inp")).unwrap();
    let mut sim = Simulation::new(&model, 123).unwrap();
    sim.load_links(PAIRS).unwrap();
    let mut split = sim.clone();
    sim.run_to(23, tmp.0.join("full")).unwrap();
    split.run_to(11, tmp.0.join("first")).unwrap();
    split = Simulation::restore(&model, tmp.0.join("first/restart.rsdat")).unwrap();
    split.run_to(23, tmp.0.join("last")).unwrap();
    assert_eq!(sim.snapshot(), split.snapshot());
    let text = fs::read_to_string(tmp.0.join("full/trajectory.xyz")).unwrap();
    assert_rigid(&text);
    for frame in text.lines().collect::<Vec<_>>().as_chunks::<16>().0 {
        for row in &frame[2..] {
            let r = row
                .split_whitespace()
                .skip(1)
                .map(|s| s.parse::<f64>().unwrap().powi(2))
                .sum::<f64>()
                .sqrt();
            assert!(r <= 6.000001);
        }
    }
}

#[test]
fn import_and_export_rotating_bodies_preserves_all_printed_sites() {
    let dir = Temp::new();
    let base = Path::new("tests/fixtures/rigid");
    let m = Model::load(base.join("short.inp")).unwrap();
    check_rigid_restarts(&m, &base.join("serial"));
    let mut s = Simulation::new(&m, 123).unwrap();
    s.load_links(PAIRS).unwrap();
    let bad = dir.0.join("bad");
    assert!(s.run_to_with_cpp(2, &bad).is_err());
    assert!(!bad.exists());
}

#[test]
fn rigid_import_rejects_corrupt_indices_geometry_and_membership() {
    let dir = Temp::new();
    let m = Model::load("tests/fixtures/rigid/short.inp").unwrap();
    let path = dir.0.join("changed.dat");
    let text = fs::read_to_string("tests/fixtures/rigid/serial/frame.txt").unwrap();
    for (before, after) in [
        ("numTotalUnits = 14", "numTotalUnits = 15"),
        ("3 0 1 0\n", "3 1 0 0\n"),
        ("2 0 1\n0\n0\n2", "2 1 1\n0\n0\n2"),
        ("0 0 0 0 \0 0\n37.76", "0 0 0 0 \0 0\n37.86"),
        ("1 1 0 0 \0 0", "1 1 0 0 \0 1"),
        ("1 0\n2 1 0\n2 0 0", "1 1\n2 1 0\n2 0 0"),
        ("0.50000000000000033307", "0.55"),
    ] {
        let damaged = text.replacen(before, after, 1);
        assert_ne!(damaged, text, "missing {before}");
        fs::write(&path, damaged).unwrap();
        assert!(Simulation::import_cpp(&m, &path, 1).is_err(), "{before}");
    }
}

#[test]
fn rigid_transitions_retain_site_state_and_species_numbers() {
    let base = Path::new("tests/fixtures/rigid/labeled");
    let m = Model::load(base.join("model.inp")).unwrap();
    check_rigid_restarts(&m, base);
}

fn check_rigid_restarts(m: &Model, base: &Path) {
    let dir = Temp::new();
    let full = dir.0.join("full");
    Simulation::new(m, 123)
        .unwrap()
        .run_to_with_cpp(10, &full)
        .unwrap();
    for step in 0..=10 {
        let (record, stream) = if step == 0 {
            (base.join("frame.txt"), base.join("frame.bin"))
        } else {
            (
                full.join(format!("RESTARTS/restart{step}.dat")),
                full.join(format!("RESTARTS/rng_state{step}")),
            )
        };
        let mut restored = Simulation::import_cpp_with_rng(m, record, stream).unwrap();
        assert_eq!(restored.iteration(), step.max(1));
        let out = dir.0.join(format!("resume{step}"));
        restored.run_to_with_cpp(10, &out).unwrap();
        for file in [
            "trajectory.xyz",
            "copy_numbers_time.dat",
            "final_coords.xyz",
            "rng_state",
        ] {
            let bytes = fs::read(out.join(file)).unwrap();
            assert!(!bytes.is_empty());
            let expected = fs::read(full.join(file)).unwrap();
            if file == "copy_numbers_time.dat" {
                let (header, data) =
                    bytes.split_at(bytes.iter().position(|b| *b == b'\n').unwrap() + 1);
                assert!(
                    !data.is_empty() && expected.starts_with(header) && expected.ends_with(data),
                    "{step} {file}"
                );
            } else if file != "trajectory.xyz" {
                assert_eq!(expected, bytes, "{step} {file}");
            } else {
                assert!(expected.ends_with(&bytes), "{step} {file}");
            }
        }
    }
}

#[test]
fn rigid_transitions_reject_inconsistent_reaction_and_site_records() {
    let dir = Temp::new();
    let base = Path::new("tests/fixtures/rigid/labeled");
    let m = Model::load(base.join("model.inp")).unwrap();
    let path = dir.0.join("bad.dat");
    let text = fs::read_to_string(base.join("frame.txt")).unwrap();
    Simulation::import_cpp(&m, base.join("frame.txt"), 1).unwrap();
    for (before, after) in [
        ("6 0 0 1 1 0 0", "6 0 1 0 1 0 0"),
        ("1 2 -1", "1 0 -1"),
        ("2 0 1\n4 0", "2 1 0\n4 0"),
        ("4 4 0 0 0 6", "4 4 0 0 0 5"),
        ("y 2 1", "y 2 0"),
        ("900000.000", "900001.000"),
        ("2 1 0 0 U 0", "2 1 0 1 V 0"),
        ("3 1 0 1 V 0", "3 1 0 1 U 0"),
        ("4 0 1 0 Q 0", "4 0 1 2 Q 0"),
    ] {
        let damaged = text.replacen(before, after, 1);
        assert_ne!(damaged, text, "missing {before}");
        fs::write(&path, damaged).unwrap();
        assert!(Simulation::import_cpp(&m, &path, 1).is_err(), "{before}");
    }
}
