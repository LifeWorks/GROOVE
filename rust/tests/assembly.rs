mod common;
use common::Temp;
use nerdss_rs::{Endpoint, Model, Simulation};
use std::fs;
const CONTACT: &str = "tests/fixtures/sites/homoTrimer-contact.txt";

fn prepare() -> Temp {
    let tmp = Temp::case("homoTrimer");
    fs::copy("tests/fixtures/sites/homoTrimer-contact.inp", tmp.input()).unwrap();
    tmp
}

#[test]
fn unsupported_parameters_and_frames() {
    for (file, old, new) in [
        ("short.inp", "2.664786", "3.22"),
        ("short.inp", "-0.238772", "inf"),
        ("short.inp", "loopCoopFactor = 1", "loopCoopFactor = -2"),
        ("short.inp", "A(q)", "A(c)"),
        ("short.inp", "A(q!1)", "A(c!1)"),
        ("short.inp", "sigma = 0.729108", "sigma = 0"),
        (
            "short.inp",
            "scaleMaxDisplace = 30.0",
            "scaleMaxDisplace = 0",
        ),
        (
            "A.mol",
            "-0.810468 1.126829 0.785970",
            "-1.515335 0.333180 0.701461",
        ),
    ] {
        let tmp = prepare();
        tmp.replace(file, old, new);
        assert!(Model::load(tmp.input()).is_err(), "{new}");
    }
}

#[test]
fn omitted_loop_cooperation_matches_explicit_unity() {
    let tmp = prepare();
    let explicit = Model::load(tmp.input()).unwrap();
    tmp.replace("short.inp", "loopCoopFactor = 1", "");
    let default = Model::load(tmp.input()).unwrap();
    let mut a = Simulation::with_coordinates(&explicit, 123, CONTACT).unwrap();
    let mut b = Simulation::with_coordinates(&default, 123, CONTACT).unwrap();
    for _ in 0..10 {
        a.step().unwrap();
        b.step().unwrap();
        // Ignore the checksum line and the input fingerprint in the body.
        fn state(text: &str) -> &str {
            text.split_once('\n').unwrap().1.split_once(' ').unwrap().1
        }
        assert_eq!(state(&a.snapshot()), state(&b.snapshot()));
    }
}

fn corrupt(
    sim: &Simulation<'_>,
    model: &Model,
    tmp: &Temp,
    line: usize,
    field: usize,
    value: &str,
) {
    let original = sim.snapshot();
    let mut rows = original
        .lines()
        .skip(1)
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let mut parts = rows[line].split_whitespace().collect::<Vec<_>>();
    assert_ne!(parts[field], value);
    parts[field] = value;
    rows[line] = parts.join(" ");
    let body = rows.join("\n") + "\n";
    let sum = body.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    let path = tmp.0.join("tampered");
    fs::write(
        &path,
        format!(
            "NERDSS-RS {} {sum:016x}\n{body}",
            original.split_whitespace().nth(1).unwrap()
        ),
    )
    .unwrap();
    assert!(
        Simulation::restore(model, path).is_err(),
        "{line}/{field} = {value}"
    );
}

#[test]
fn reject_corrupt_links_pose_and_counts() {
    let tmp = prepare();
    let model = Model::load(tmp.input()).unwrap();
    let mut s = Simulation::with_coordinates(&model, 123, CONTACT).unwrap();
    let initial = s.snapshot();
    assert!(s
        .replace_links([(Endpoint::new(0, 0), Endpoint::new(1, 1))])
        .is_err());
    assert_eq!(s.snapshot(), initial);
    s.step().unwrap();
    assert_eq!(s.links().count(), 1);
    for (line, field, value) in [
        (0, 4, "3"),
        (2, 5, "7"),
        (4, 3, "1"),
        (5, 0, "0"),
        (6, 0, "01x"),
    ] {
        corrupt(&s, &model, &tmp, line, field, value);
    }
}

#[test]
fn both_surviving_site_orders_restart() {
    let tmp = prepare();
    tmp.replace("short.inp", "10000000.0", "0.001");
    let model = Model::load(tmp.input()).unwrap();
    let mut s = Simulation::with_coordinates(&model, 123, CONTACT).unwrap();
    s.step().unwrap();
    let state = s.snapshot();
    let rows = state.lines().collect::<Vec<_>>();
    assert_eq!(rows.len(), 9);
    assert!(rows[7].starts_with("0 0 1 1 "));
    assert!(rows[8].starts_with("0 1 1 0 "));
    for (field, value) in [
        (0, "3"),
        (1, "1"),
        (3, "5"),
        (4, "1.1"),
        (5, "0"),
        (6, "-1"),
    ] {
        corrupt(&s, &model, &tmp, 6, field, value);
    }
    let path = tmp.0.join("both");
    fs::write(&path, state).unwrap();
    let mut restored = Simulation::restore(&model, &path).unwrap();
    for _ in 0..9 {
        restored.step().unwrap();
        s.step().unwrap();
        assert_eq!(restored.snapshot(), s.snapshot());
    }
}

#[test]
fn rejected_association_has_no_partial_links() {
    for (old, new, index) in [
        ("overlapSepLimit = 2.3", "overlapSepLimit = 10", 3),
        ("scaleMaxDisplace = 30.0", "scaleMaxDisplace = 0.00001", 7),
    ] {
        let tmp = prepare();
        tmp.replace("short.inp", old, new);
        let model = Model::load(tmp.input()).unwrap();
        let mut s = Simulation::with_coordinates(&model, 123, CONTACT).unwrap();
        let out = tmp.0.join("out");
        s.run_to(1, &out).unwrap();
        assert_eq!((s.links().count(), s.association_count()), (0, 0));
        let text = fs::read_to_string(out.join("bound_pair_time.dat")).unwrap();
        assert_eq!(
            text.lines().last().unwrap().split_whitespace().nth(index),
            // Both ends selected a contact and both trial poses failed.
            Some("2")
        );
        assert_eq!(
            Simulation::restore(&model, out.join("restart.rsdat"))
                .unwrap()
                .snapshot(),
            s.snapshot()
        );
    }
}

#[test]
#[ignore = "original populations on PBS"]
fn unmodified_populations_resume() {
    for (folder, name) in [
        ("homoTrimer", "parmTri6.inp"),
        ("closed_homoTrimer", "parmTri6.inp"),
        ("hexamer", "parms_phex.inp"),
    ] {
        let tmp = Temp::new();
        let model =
            Model::load(format!("../sample_inputs/VALIDATE_SUITE/{folder}/{name}")).unwrap();
        let mut full = Simulation::new(&model, 123).unwrap();
        full.run_to(10, tmp.0.join("full")).unwrap();
        let mut split = Simulation::new(&model, 123).unwrap();
        split.run_to(5, tmp.0.join("part")).unwrap();
        let mut rest = Simulation::restore(&model, tmp.0.join("part/restart.rsdat")).unwrap();
        rest.run_to(10, tmp.0.join("rest")).unwrap();
        assert_eq!(rest.snapshot(), full.snapshot());
        assert_eq!(full.population(), 1000);
        assert_eq!(full.links().count(), usize::from(folder != "hexamer"));
    }
}

#[test]
fn oriented_cli_continuation() {
    let t = prepare();
    fs::copy(CONTACT, t.0.join("start.txt")).unwrap();
    for args in [
        vec![
            "-s",
            "123",
            "-c",
            "start.txt",
            "--until",
            "3",
            "--out",
            "first",
        ],
        vec!["-r", "first/restart.rsdat", "--out", "second"],
        vec!["-s", "123", "-c", "start.txt", "--out", "full"],
    ] {
        let result = t
            .cmd()
            .args(["-f", "short.inp"])
            .args(args)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(String::from_utf8_lossy(&result.stderr).contains("rigid assembly"));
    }
    assert_eq!(
        fs::read(t.0.join("second/restart.rsdat")).unwrap(),
        fs::read(t.0.join("full/restart.rsdat")).unwrap()
    );
}

#[test]
fn transition_clocks_counts_and_durations_are_checked() {
    let tmp = Temp::case("hetTrimer");
    fs::copy("tests/fixtures/trimers/intrinsic-contact.inp", tmp.input()).unwrap();
    let model = Model::load(tmp.input()).unwrap();
    let mut sim =
        Simulation::with_coordinates(&model, 123, "tests/fixtures/trimers/intrinsic-contact.txt")
            .unwrap();
    sim.step().unwrap();
    assert_eq!(sim.links().count(), 1);
    for (line, field, value) in [
        (8, 0, "2"),
        (8, 1, "2"),
        (8, 1, "1"),
        (9, 0, "10"),
        (49, 0, "2"),
        (70, 0, "1000"),
        (70, 1, "2"),
    ] {
        corrupt(&sim, &model, &tmp, line, field, value);
    }
}

#[test]
fn comparison_neighborhood_is_explicit_and_part_of_restart_identity() {
    let tmp = prepare();
    let result = tmp
        .cmd()
        .args(["-f", "short.inp", "--serial-neighbors", "--until", "1"])
        .output()
        .unwrap();
    assert!(result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("may omit"));
    let model = Model::load(tmp.input()).unwrap();
    let snapshot = tmp.0.join("DATA/restart.rsdat");
    assert!(Simulation::restore(&model, &snapshot).is_err());
    let compare = model
        .with_serial_neighbors()
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    assert!(Simulation::restore(&compare, snapshot).is_ok());
    assert!(Model::load(Temp::case("unimolecular_reverse").input())
        .unwrap()
        .with_serial_neighbors()
        .is_err());
}

#[test]
fn reject_ambiguous_conditions_and_invalid_transition_sizes() {
    let tmp = Temp::case("trimer");
    fs::copy("tests/fixtures/trimers/conditional-free.inp", tmp.input()).unwrap();
    // Free a1 overlaps the first A + C row. Only that first row requires
    // free c2, so the two guards have distinct specificity (#460).
    tmp.replace("short.inp", "a1!*", "a1");
    let model = Model::load(tmp.input()).unwrap();
    Simulation::new(&model, 123).unwrap().step().unwrap();
    // Giving both rows the same C condition really does duplicate a guard.
    tmp.replace(
        "short.inp",
        "A(a1,a2) + C(c1) <-> A(a1,a2!1).C(c1!1)",
        "A(a1,a2) + C(c1,c2) <-> A(a1,a2!1).C(c1!1,c2)",
    );
    assert!(Model::load(tmp.input())
        .unwrap_err()
        .contains("ambiguous site conditions"));
    for (file, old, new) in [
        (
            "A.mol",
            "transitionMatrixSize = 20",
            "transitionMatrixSize = 0",
        ),
        (
            "B.mol",
            "transitionMatrixSize = 20",
            "transitionMatrixSize = 1025",
        ),
        ("short.inp", "A(a1,a2)", "A(a1,a1)"),
        ("short.inp", "onRate3DMacro = 1.0", "onRate3DMacro = 10000"),
        ("short.inp", "transitionWrite = 1", "transitionWrite = 0"),
    ] {
        let tmp = Temp::case("trimer");
        fs::copy("tests/fixtures/trimers/conditional-free.inp", tmp.input()).unwrap();
        tmp.replace(file, old, new);
        assert!(Model::load(tmp.input()).is_err(), "{new}");
    }
}

#[test]
fn multisite_spectators_permutations_and_center_exclusion() {
    let tmp = Temp::case("clathrin");
    let base = "tests/fixtures/branches/1-same";
    fs::copy(format!("{base}.inp"), tmp.input()).unwrap();
    let model = Model::load(tmp.input()).unwrap();
    let mut sim = Simulation::with_coordinates(&model, 123, format!("{base}.txt")).unwrap();
    let same = fs::read_to_string(format!("{base}.txt")).unwrap();
    let mut lines = same.lines();
    let first = lines.next().unwrap();
    let second = lines.next().unwrap();
    let bad = tmp.0.join("overlap.txt");
    fs::write(
        &bad,
        format!("{first}\n{}{}\n", &second[..30], &first[30..]),
    )
    .unwrap();
    assert!(Simulation::with_coordinates(&model, 123, bad).is_err());
    for (row, field, v) in [(2, 14, "9"), (2, 23, "1"), (5, 0, "2"), (5, 6, "7")] {
        corrupt(&sim, &model, &tmp, row, field, v);
    }
    sim.step().unwrap();
    assert_eq!(sim.links().count(), 1);
    for (row, field, v) in [(4, 1, "6"), (4, 3, "9"), (6, 0, "3"), (7, 5, "7")] {
        corrupt(&sim, &model, &tmp, row, field, v);
    }
}

#[test]
fn shared_observable_counts_survive_split_and_release() {
    let tmp = Temp::case("clathrin");
    let base = "tests/fixtures/branches/1-cycle";
    fs::copy(format!("{base}.inp"), tmp.input()).unwrap();
    let model = Model::load(tmp.input()).unwrap();
    let mut sim = Simulation::with_coordinates(&model, 123, format!("{base}.txt")).unwrap();
    let prefix = tmp.0.join("prefix");
    sim.run_to(5, &prefix).unwrap();
    let mut split = Simulation::restore(&model, prefix.join("restart.rsdat")).unwrap();
    split.run_to(10, tmp.0.join("suffix")).unwrap();
    let expected = fs::read_to_string(format!("{base}-observables.txt")).unwrap();
    let actual = fs::read_to_string(tmp.0.join("suffix/observables_time.dat")).unwrap();
    assert_eq!(
        actual.lines().collect::<Vec<_>>(),
        expected
            .lines()
            .take(1)
            .chain(expected.lines().skip(6))
            .collect::<Vec<_>>()
    );
    assert_eq!(split.association_count(), 5);
}

#[test]
fn reject_reactive_center_and_ambiguous_observables() {
    for (old, new) in [
        ("onRate3Dka = 0.0", "onRate3Dka = 0.01"),
        ("observeLabel = leg", "observeLabel = leg,arm"),
        ("clat(cd1)", "clat(cd1,td1)"),
        ("norm1 = [0,0,1]", "norm1 = [0,0,0]"),
    ] {
        let tmp = Temp::case("clathrin");
        tmp.replace("short.inp", old, new);
        assert!(Model::load(tmp.input()).is_err(), "{new}");
    }
}

#[test]
fn implicit_surface_rejects_corrupt_occupancy_and_pose() {
    let tmp = Temp::case("implicit_lipid");
    fs::copy("tests/fixtures/implicit/contact.inp", tmp.input()).unwrap();
    let model = Model::load(tmp.input()).unwrap();
    let mut sim =
        Simulation::with_coordinates(&model, 123, "tests/fixtures/implicit/contact.txt").unwrap();
    corrupt(&sim, &model, &tmp, 3, 0, "1");
    sim.step().unwrap();
    assert_eq!(sim.surface_bound(), 1);
    for (row, field, value) in [
        (0, 6, "1"),
        (0, 7, "0"),
        (2, 4, "-99"),
        (2, 8, "1"),
        (3, 0, "0"),
        (3, 0, "2"),
        (3, 0, "11"),
    ] {
        corrupt(&sim, &model, &tmp, row, field, value);
    }
}

#[test]
fn surface_model_validates_capacity_orientation_and_coordinates() {
    for (file, old, new) in [
        ("short.inp", "IL : 3900", "IL : 100000"),
        ("short.inp", "1.5707963", "0.1"),
        ("short.inp", "B(m!1)", "B(b!1)"),
        ("short.inp", "offRatekb", "offRateMacro"),
        ("IL.mol", "[1,1,0]", "[1,2,0]"),
        ("B.mol", "-0.1000", "-0.2000"),
    ] {
        let tmp = Temp::case("implicit_lipid");
        fs::copy("tests/fixtures/implicit/contact.inp", tmp.input()).unwrap();
        tmp.replace(file, old, new);
        assert!(Model::load(tmp.input()).is_err(), "{new}");
    }
    let tmp = Temp::case("implicit_lipid");
    fs::copy("tests/fixtures/implicit/contact.inp", tmp.input()).unwrap();
    let path = tmp.0.join("bad.txt");
    let lines = fs::read_to_string("tests/fixtures/implicit/contact.txt").unwrap();
    fs::write(&path, lines.replace(" B ", "IL ")).unwrap();
    let model = Model::load(tmp.input()).unwrap();
    assert!(Simulation::with_coordinates(&model, 123, path).is_err());
}

#[test]
fn depleted_plane_never_overdraws_capacity() {
    let tmp = Temp::case("implicit_lipid");
    fs::copy("tests/fixtures/implicit/contact.inp", tmp.input()).unwrap();
    tmp.replace("short.inp", "IL : 3900", "IL : 1");
    tmp.replace("short.inp", "B  : 1", "B  : 2");
    tmp.replace("short.inp", "200.0,200.0,200.0", "3.2,3.2,200.0");
    let start = tmp.0.join("start.txt");
    let lines = fs::read_to_string("tests/fixtures/implicit/contact.txt").unwrap();
    fs::write(&start, lines.repeat(2)).unwrap();
    let model = Model::load(tmp.input()).unwrap();
    let mut filled = false;
    for seed in 1..=8 {
        let mut sim = Simulation::with_coordinates(&model, seed, &start).unwrap();
        for _ in 0..10 {
            sim.step().unwrap();
            assert_eq!(sim.surface_free().unwrap() + sim.surface_bound(), 1);
            assert_eq!(sim.surface_bound() as u64, sim.association_count());
            filled |= sim.surface_free() == Some(0);
        }
    }
    assert!(filled);
}

#[test]
fn sphere_cli_rejects_positions_inside_cube_but_outside_sphere() {
    let tmp = Temp::case("sphere");
    fs::copy("tests/fixtures/sphere/near.inp", tmp.input()).unwrap();
    let coords = fs::read_to_string("tests/fixtures/sphere/near.txt").unwrap();
    fs::write(
        tmp.0.join("outside.txt"),
        coords.replace("70.000", "75.000"),
    )
    .unwrap();
    let output = tmp
        .cmd()
        .args(["-f", "short.inp", "-c", "outside.txt", "--until", "1"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("outside sphere"));
    assert!(!tmp.0.join("DATA").exists());
}

#[test]
fn spherical_checkpoint_consistency_and_invalid_model() {
    let tmp = Temp::case("sphere");
    fs::copy("tests/fixtures/sphere/contact.inp", tmp.input()).unwrap();
    let model = Model::load(tmp.input()).unwrap();
    let mut s =
        Simulation::with_coordinates(&model, 123, "tests/fixtures/sphere/contact.txt").unwrap();
    s.step().unwrap();
    assert_eq!(s.surface_bound(), 1);
    for (row, field, value) in [(2, 2, "80"), (2, 3, "50"), (2, 5, "0.1"), (3, 0, "0")] {
        corrupt(&s, &model, &tmp, row, field, value);
    }
    for (old, new) in [
        ("sphereR  = 100", "sphereR = 0"),
        ("isSphere = true", "isSphere = false"),
        ("[M_PI, M_PI", "[1, M_PI"),
        (
            "isSphere = true",
            "isSphere = true\n WaterBox = [200,200,200]",
        ),
    ] {
        let dir = Temp::case("sphere");
        dir.replace("short.inp", old, new);
        assert!(Model::load(dir.input()).is_err());
    }
}

#[test]
fn cooperative_variants_reject_ambiguity_and_missing_geometry() {
    let tmp = Temp::case("clathrin_coat/cooperative_flat_clat.dir");
    let initial = fs::read_to_string(tmp.input()).unwrap();
    let (base, variants) = initial
        .split_once("### MONOMER -- NON-MONOMER ###")
        .unwrap();
    // One conditional row inside the serial 1% tolerance still shares
    // the product's first population release rate (#170).
    let close = variants.replacen("offRatekb = 1.00022", "offRatekb = 1.00023", 1);
    assert_ne!(close, variants);
    fs::write(tmp.input(), format!("{base}{close}")).unwrap();
    Model::load(tmp.input()).unwrap();
    // A leg with cd2 occupied has a different condition from one with cd3
    // occupied, including the state where either guard could apply.
    let fast = variants.replacen("onRate3Dka = 0.00332", "onRate3Dka = 0.008", 1);
    assert_ne!(fast, variants);
    fs::write(tmp.input(), format!("{base}{fast}")).unwrap();
    let model = Model::load(tmp.input()).unwrap();
    Simulation::new(&model, 123).unwrap().step().unwrap();
    for changed in [
        variants.replacen("offRatekb = 1.00022", "offRatekb = 1.01023", 1),
        variants.replacen("offRatekb = 1.00022", "offRatekb = 1.00022\n sigma = 1", 1),
        variants
            .replacen("clat(cd1,cd2!*)", "clat(cd1,cd3!*)", 1)
            .replacen("clat(cd1!1,cd2!*)", "clat(cd1!1,cd3!*)", 1),
    ] {
        assert_ne!(changed, variants);
        fs::write(tmp.input(), format!("{base}{changed}")).unwrap();
        assert!(Model::load(tmp.input()).is_err());
    }
    let prefix = base.split_once("### MONOMER - MONOMER ###").unwrap().0;
    fs::write(tmp.input(), format!("{prefix}{variants}")).unwrap();
    assert!(Model::load(tmp.input())
        .unwrap_err()
        .contains("earlier product geometry"));
}

#[test]
fn spherical_assembly_rejects_impossible_spans_and_exterior_sites() {
    let tmp = Temp::case("clathrin");
    fs::copy("tests/fixtures/sphere_assembly/seven.inp", tmp.input()).unwrap();
    let model = Model::load(tmp.input()).unwrap();
    let coords = tmp.0.join("start.txt");
    // COM lies in the sphere. The second site is beyond the curved wall
    // even though all of its Cartesian coordinates fit the bounding box.
    fs::write(
        &coords,
        "ATOM      1 COM  clat    1      90.000   0.000 -15.000\n",
    )
    .unwrap();
    assert!(Simulation::with_coordinates(&model, 123, &coords)
        .err()
        .unwrap()
        .contains("outside sphere"));
    let sim =
        Simulation::with_coordinates(&model, 123, "tests/fixtures/sphere_assembly/seven-wall.txt")
            .unwrap();
    corrupt(&sim, &model, &tmp, 2, 4, "-15");
    tmp.replace("short.inp", "sphereR = 100", "sphereR = 8");
    assert!(Model::load(tmp.input()).unwrap_err().contains("cannot fit"));
    tmp.replace("short.inp", "sphereR = 8", "sphereR = 0.5");
    assert!(Model::load(tmp.input())
        .unwrap_err()
        .contains("contact distance"));
}

#[test]
fn spherical_assembly_rejects_a_projected_site_at_the_wall() {
    let tmp = Temp::case("clathrin");
    fs::copy("tests/fixtures/sphere_assembly/seven.inp", tmp.input()).unwrap();
    let coords = tmp.0.join("start.txt");
    fs::write(&coords, "ATOM      1 COM  clat    1      90.000   0.000  -6.500\nATOM      2 COM  clat    2      81.195 -15.710   0.821\n").unwrap();
    let model = Model::load(tmp.input()).unwrap();
    let mut s = Simulation::with_coordinates(&model, 123, &coords).unwrap();
    let out = tmp.0.join("sphere");
    s.run_to(1, &out).unwrap();
    assert_eq!(s.links().count(), 0);
    assert!(fs::read_to_string(out.join("bound_pair_time.dat"))
        .unwrap()
        .ends_with("1e-07\t0\t0\t0\t0\t2\t0\t0\t0\t0\n"));
    assert_eq!(
        Simulation::restore(&model, out.join("restart.rsdat"))
            .unwrap()
            .snapshot(),
        s.snapshot()
    );
    // The explicit serial mode first translates the two partners
    // together, as in the separate 311745 seven-site control.
    let serial = model.with_serial_neighbors().unwrap();
    let mut reflected = Simulation::with_coordinates(&serial, 123, &coords).unwrap();
    reflected.step().unwrap();
    assert_eq!(reflected.links().count(), 1);
    tmp.replace(
        "short.inp",
        "isSphere = true\n    sphereR = 100",
        "waterBox = [200,200,200]",
    );
    let cube = Model::load(tmp.input()).unwrap();
    let mut control = Simulation::with_coordinates(&cube, 123, &coords).unwrap();
    control.step().unwrap();
    assert_eq!(control.links().count(), 1);
}

#[test]
fn disabling_center_checks_preserves_join_displacement_limits() {
    let tmp = prepare();
    tmp.replace("A.mol", "checkOverlap = true", "checkOverlap = maybe");
    assert!(Model::load(tmp.input())
        .unwrap_err()
        .contains("invalid checkOverlap"));
    tmp.replace("A.mol", "checkOverlap = maybe", "checkOverlap = 0");
    tmp.replace(
        "short.inp",
        "scaleMaxDisplace = 30.0",
        "scaleMaxDisplace = 0.00001",
    );
    let model = Model::load(tmp.input()).unwrap();
    let mut sim = Simulation::with_coordinates(&model, 123, CONTACT).unwrap();
    sim.step().unwrap();
    assert_eq!(sim.links().count(), 0);
    assert_eq!(sim.association_count(), 0);
    let checkpoint = tmp.0.join("saved");
    fs::write(&checkpoint, sim.snapshot()).unwrap();
    tmp.replace("A.mol", "checkOverlap = 0", "checkOverlap = 1");
    let changed = Model::load(tmp.input()).unwrap();
    assert!(Simulation::restore(&changed, &checkpoint).is_err());
}
