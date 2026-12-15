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
        ("A.mol", "true", "false"),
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
    fs::write(&path, format!("NERDSS-RS 5 {sum:016x}\n{body}")).unwrap();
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
            Some("1")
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
        assert!(String::from_utf8_lossy(&result.stderr).contains("two-site assembly"));
    }
    assert_eq!(
        fs::read(t.0.join("second/restart.rsdat")).unwrap(),
        fs::read(t.0.join("full/restart.rsdat")).unwrap()
    );
}
