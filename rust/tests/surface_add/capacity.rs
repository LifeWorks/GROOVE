//! Reference poses and random streams for the last free surface site.
use super::{prefix, prepare, Temp};
use nerdss_rs::{Model, Simulation};
use std::{fs, path::PathBuf};

fn data() -> PathBuf {
    PathBuf::from("tests/fixtures/surface_add/scarce")
}

fn setup(shape: &str, sites: usize) -> (Temp, Model) {
    let (tmp, _) = prepare(shape == "sphere");
    fs::copy(data().join(format!("{shape}.inp")), tmp.input()).unwrap();
    if sites != 1 {
        tmp.replace("short.inp", "M : 1", &format!("M : {sites}"));
    }
    for label in ["A", "B", "C", "D"] {
        tmp.replace(
            &format!("{label}.mol"),
            "[50.0,50.0,50.0]",
            "[0.25,0.25,0.25]",
        );
    }
    tmp.replace("M.mol", "[0.5,0.5,0]", "[0.025,0.025,0]");
    let model = prefix(&tmp, &[], false, true);
    (tmp, model)
}

fn compare(out: &std::path::Path, name: &str) {
    assert_eq!(
        fs::read_to_string(out.join("final_coords.xyz")).unwrap(),
        fs::read_to_string(data().join(format!("{name}.txt"))).unwrap(),
        "{name}"
    );
    assert!(
        fs::read(out.join("rng_state")).unwrap()
            == fs::read(data().join(format!("{name}.bin"))).unwrap(),
        "different MT in {name}"
    );
}

#[test]
fn initial_order_last_site_and_release_follow_the_serial_carrier() {
    // #195, #200 placement. #196 exhausted search, #197 pose,
    // #198 a visit at the edge of the capture region, #199 release.
    for (shape, sites, seed) in [
        ("sphere", 1, 123),
        ("sphere", 1, 7),
        ("box", 1, 24),
        ("box", 1, 17),
        ("box", 2, 123),
        ("box", 1, 43),
    ] {
        let (tmp, model) = setup(shape, sites);
        let mut run =
            Simulation::with_coordinates(&model, seed, data().join(format!("{shape}.txt")))
                .unwrap();
        let out = tmp.0.join("all");
        run.run_to_with_cpp(10, &out).unwrap();
        compare(&out, &format!("{shape}-{sites}-{seed}"));
        assert_eq!(run.surface_free().unwrap() + run.surface_bound(), sites);
    }
}

#[test]
fn old_and_rounded_carrier_mobility_restore_the_same_occupied_site() {
    let (tmp, model) = setup("box", 1);
    for label in ["cpp2", "old2"] {
        let mut cut = Simulation::import_cpp_with_rng(
            &model,
            data().join(format!("{label}.bin")),
            data().join("mt2.bin"),
        )
        .unwrap();
        assert_eq!((cut.iteration(), cut.surface_free()), (2, Some(0)));
        let save = tmp.0.join(format!("save-{label}"));
        cut.run_to_with_cpp(2, &save).unwrap();
        let text = fs::read_to_string(save.join("restart.dat")).unwrap();
        let component = text
            .split_once("#All Complexes")
            .unwrap()
            .1
            .lines()
            .nth(6)
            .unwrap();
        let values = component
            .split_whitespace()
            .map(|s| s.parse::<f64>().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(values, [0.03, 0.03, 0.]);
        let out = tmp.0.join(label);
        cut.run_to_with_cpp(10, &out).unwrap();
        compare(&out, "box-1-17");
    }
}
