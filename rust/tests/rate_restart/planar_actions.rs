use super::{fs, Model, Path, Simulation, Temp};

const INPUT: &str = include_str!("../fixtures/plane/contact.inp");
const COORDS: &str = "tests/fixtures/plane/contact.txt";
const PAIR: &str = "A(a~U) + R(r) <-> A(a~U!1).R(r!1)";

fn input(plane_a: bool, plane_r: bool) -> Temp {
    let tmp = Temp::case("bimolecular_reversible/rev_2D");
    for (name, flat) in [("A.mol", plane_a), ("R.mol", plane_r)] {
        if !flat {
            tmp.replace(name, "isLipid = true", "isLipid = false");
            tmp.replace(name, "2.0,2.0,0.0", "2.0,2.0,2.0");
        }
    }
    let mol = tmp.0.join("A.mol");
    let a = fs::read_to_string(&mol).unwrap();
    fs::write(&mol, format!("{a}\nstate = a~U~P\n")).unwrap();
    let source = INPUT
        .replace("A : 1", "A : 1 (a~U)")
        .replace("A(a) + R(r) <-> A(a!1).R(r!1)", PAIR)
        .replace("offRatekb = 500.0", "offRatekb = 0\n    kcat = 1e9\n    coupledRxnLabel = convert\n    observeLabel = links")
        .replace("end reactions", "A(a~U) -> A(a~P)\nrate=0\nrxnLabel=convert\nobserveLabel=switched\nend reactions");
    fs::write(tmp.input(), source).unwrap();
    tmp
}

fn state(sim: &Simulation<'_>) -> usize {
    sim.particle_states().next().unwrap().1[0]
}

fn serial<'a>(model: &'a Model, dir: &Path) -> Simulation<'a> {
    Simulation::import_cpp_with_rng(model, dir.join("restart.dat"), dir.join("rng_state")).unwrap()
}

#[test]
fn planar_or_soluble_endpoint_switches_at_release_or_on_the_following_free_step() {
    for (a, r) in [(true, true), (true, false), (false, true)] {
        let tmp = input(a, r);
        let model = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut bound = Simulation::with_coordinates(&model, 1, COORDS).unwrap();
        let start = tmp.0.join("bound");
        bound.run_to_with_cpp(1, &start).unwrap();
        assert_eq!(bound.links().count(), 1);
        assert_eq!(state(&bound), 0);
        let rate = tmp.0.join("release.inp");
        fs::write(&rate, format!("start reactions\n{PAIR}\nonRate3Dka=0\noffRatekb=1e9\nkcat=0\nA(a~U) -> A(a~P)\nrate=1e9\nend reactions\n")).unwrap();
        let edit = Model::load_with_add(tmp.input(), rate)
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        for (parent, step2) in [(&model, 1), (&edit, 0)] {
            let mut native = Simulation::restore(parent, start.join("restart.rsdat")).unwrap();
            let mut imported = serial(parent, &start);
            let out = tmp.0.join(format!("release-{step2}"));
            native.run_to_with_cpp(2, &out).unwrap();
            imported.step().unwrap();
            assert_eq!(native.links().count(), 0);
            assert_eq!(state(&native), step2);
            assert_eq!(native.snapshot(), imported.snapshot());
            let mut reread = serial(parent, &out);
            for _ in 3..=10 {
                native.step().unwrap();
                reread.step().unwrap();
                assert_eq!(state(&native), 1);
                assert_eq!(native.snapshot(), reread.snapshot());
                for ((_, center), planar) in native.particle_centers().zip([a, r]) {
                    if planar {
                        assert_eq!(center[2], -5.);
                    }
                }
            }
        }
    }
}

#[test]
fn planar_free_encounter_survives_until_late_capture_and_switch() {
    let tmp = input(true, true);
    let model = Model::load(tmp.input())
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let mut direct = Simulation::with_coordinates(&model, 123, COORDS).unwrap();
    let cut = tmp.0.join("unbound");
    direct.run_to_with_cpp(1, &cut).unwrap();
    assert_eq!(direct.links().count(), 0);
    let mut native = Simulation::restore(&model, cut.join("restart.rsdat")).unwrap();
    let mut replay = serial(&model, &cut);
    for t in 2..=10 {
        direct.step().unwrap();
        native.step().unwrap();
        replay.step().unwrap();
        assert_eq!(direct.links().count(), usize::from(t == 6));
        assert_eq!(state(&direct), usize::from(t >= 7));
        assert_eq!(direct.snapshot(), native.snapshot());
        assert_eq!(direct.snapshot(), replay.snapshot());
    }
}

#[test]
fn planar_points_require_explicit_states_and_fixed_counts() {
    let tmp = input(true, true);
    tmp.replace("short.inp", "A(a~U) -> A(a~P)", "A(a~U) -> NULL");
    assert!(Model::load(tmp.input())
        .unwrap_err()
        .contains("fixed populations"));
    let tmp = input(true, false);
    tmp.replace("short.inp", PAIR, "A(a) + R(r) <-> A(a!1).R(r!1)");
    assert!(Model::load(tmp.input())
        .unwrap_err()
        .contains("explicit state"));
}
