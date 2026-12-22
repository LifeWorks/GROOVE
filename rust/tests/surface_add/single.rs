//! One mobile type, one shared site. C++ output from PBS 317811.
use super::{prepare, Temp};
use nerdss_rs::{Model, Simulation};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn data() -> PathBuf {
    PathBuf::from("tests/fixtures/surface_add/single")
}

fn setup(shape: &str) -> (Temp, Model) {
    let (tmp, _) = prepare(shape == "sphere");
    fs::copy(data().join(format!("{shape}.inp")), tmp.input()).unwrap();
    tmp.replace("A.mol", "[50.0,50.0,50.0]", "[0.25,0.25,0.25]");
    tmp.replace("M.mol", "[0.5,0.5,0]", "[0.025,0.025,0]");
    let model = Model::load(tmp.input()).unwrap();
    (tmp, model)
}

fn check(path: &Path, label: &str) {
    assert_eq!(
        fs::read_to_string(path.join("final_coords.xyz")).unwrap(),
        fs::read_to_string(data().join(format!("{label}.txt"))).unwrap(),
        "{label}"
    );
    let actual = fs::read(path.join("rng_state")).unwrap();
    let expected = fs::read(data().join(format!("{label}.bin"))).unwrap();
    assert!(actual[..4996] == expected[..4996], "MT differs in {label}");
}

#[test]
fn single_rule_placement_capture_and_exhaustion_follow_the_serial_stream() {
    // #202 no visits after exhaustion, #203 the planar bend, #198
    // encounter range and #204 carrier checks before COM translation.
    for (shape, seed) in [
        ("box", 17),
        ("box", 24),
        ("box", 60),
        ("box", 56),
        ("sphere", 7),
        ("sphere", 6),
        ("sphere", 30),
    ] {
        let (tmp, model) = setup(shape);
        let mut sim =
            Simulation::with_coordinates(&model, seed, data().join(format!("{shape}.txt")))
                .unwrap();
        let cut = tmp.0.join("cut");
        sim.run_to_with_cpp(2, &cut).unwrap();
        if (shape, seed) == ("box", 17) {
            assert_eq!((sim.surface_free(), sim.association_count()), (Some(0), 1));
        }
        let mut split = Simulation::restore(&model, cut.join("restart.rsdat")).unwrap();
        let mut imported =
            Simulation::import_cpp_with_rng(&model, cut.join("restart.dat"), cut.join("rng_state"))
                .unwrap();
        for (name, run) in [
            ("direct", &mut sim),
            ("split", &mut split),
            ("serial", &mut imported),
        ] {
            let out = tmp.0.join(name);
            run.run_to_with_cpp(10, &out).unwrap();
            check(&out, &format!("{shape}-{seed}"));
            assert_eq!(run.surface_free().unwrap() + run.surface_bound(), 1);
        }
        assert_eq!(sim.snapshot(), split.snapshot());
    }
}

#[test]
fn occupied_planar_surface_reads_legacy_native_and_unmarked_serial_files() {
    let (tmp, model) = setup("box");
    let legacy = Simulation::restore(&model, data().join("box-17-v8.rsdat")).unwrap();
    assert!(legacy.snapshot().starts_with("NERDSS-RS 8 "));
    let serial = Simulation::import_cpp_with_rng(
        &model,
        data().join("box-17-cpp2.bin"),
        data().join("box-17-mt2.bin"),
    )
    .unwrap();
    for (name, mut sim) in [("legacy", legacy), ("unmarked", serial)] {
        assert_eq!((sim.iteration(), sim.surface_free()), (2, Some(0)));
        let out = tmp.0.join(name);
        sim.run_to_with_cpp(10, &out).unwrap();
        check(&out, "box-17");
    }
}
