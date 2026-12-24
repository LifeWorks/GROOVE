use super::{fs, Model, Path, Simulation, Temp};
use nerdss_rs::ParticleId;

// E is already bound when F joins. A later addition of G must retain
// the result of that release, including the F,E visit order after a sink.
fn sequence(remove: bool, sphere: bool) {
    let tmp = Temp::case("michaelis_menten");
    let fixture = Path::new("tests/fixtures/coupled/convert.inp");
    let mut source = fs::read_to_string(fixture).unwrap().replace(
        "rxnLabel = autoP",
        "rxnLabel = autoP\n    observeLabel = finish",
    );
    if sphere {
        source = source.replace(
            "waterBox = [144.22,144.22,144.22]",
            "isSphere = true\n    sphereR = 100",
        );
    }
    let mut substrate = "S(ser~U)".to_owned();
    let mut action = "S(ser~U) -> S(ser~P)".to_owned();
    if remove {
        tmp.replace("S.mol", "state = ser~U~P", "");
        substrate = "S(ser)".into();
        source = source
            .replace(&action, "S(ser) -> NULL")
            .replace(" (ser~U)", "")
            .replace("ser~U", "ser");
        action = "S(ser) -> NULL".into();
    }
    fs::write(tmp.input(), source).unwrap();
    let bind = |name: &str| {
        let other = format!("{name}(kin)");
        let (a, b) = if name == "F" {
            (&substrate, &other)
        } else {
            (&other, &substrate)
        };
        format!(
            "{a} + {b} <-> {}.{}",
            a.replace(')', "!1)"),
            b.replace(')', "!1)")
        )
    };
    let added = |k: &str, label: &str| {
        let path = tmp.0.join(format!("{k}.add"));
        let template = fs::read_to_string(tmp.0.join("E.mol")).unwrap();
        fs::write(
            tmp.0.join(format!("{k}.mol")),
            template.replace("= E", &format!("= {k}")),
        )
        .unwrap();
        fs::write(&path, format!(
            "start molecules\n{k}:1\nend molecules\nstart reactions\n{}\nonRate3Dka=1e6\noffRatekb=2e7\nkcat=1e7\nsigma=1\ncoupledRxnLabel={label}\nobserveLabel=extra\nend reactions\n", bind(k)
        )).unwrap();
        path
    };
    let edit = |name: &str, body: &str| {
        let path = tmp.0.join(name);
        fs::write(&path, format!("start reactions\n{body}\nend reactions\n")).unwrap();
        path
    };
    let hold = edit("hold", &format!("{}\nkcat=1e-12", bind("E")));
    let release = edit(
        "release",
        &format!(
            "{}\nkcat=1e9\n{action}\nrate=0\n{}\nonRate3Dka=0\noffRatekb=1e9\nkcat=0",
            bind("E"),
            bind("F")
        ),
    );
    let f = added("F", "autoP");
    let g = added("G", "autoP");
    let invalid = added("H", "absent");
    assert!(Model::load_with_add(tmp.input(), &invalid).is_err());
    let edits = [&hold, &f, &release, &g];
    let load = |n| {
        Model::load_with_additions(tmp.input(), &edits[..n])
            .unwrap()
            .with_serial_neighbors()
            .unwrap()
    };
    let base = load(0);
    let mut sim = Simulation::with_coordinates(&base, 123, fixture.with_extension("txt")).unwrap();
    let bound = tmp.0.join("bound");
    sim.run_to_with_cpp(1, &bound).unwrap();
    assert_eq!(sim.links().count(), 1);
    fn import<'a>(m: &'a Model, p: &Path) -> Simulation<'a> {
        Simulation::import_cpp_with_rng(m, p.join("restart.dat"), p.join("rng_state")).unwrap()
    }
    let paused = load(1);
    let with_f = load(2);
    let active = load(3);
    let all = load(4);
    let pause = tmp.0.join("pause");
    Simulation::restore(&paused, bound.join("restart.rsdat"))
        .unwrap()
        .run_to_with_cpp(1, &pause)
        .unwrap();
    let mut held = Simulation::restore(&with_f, bound.join("restart.rsdat")).unwrap();
    assert_eq!(held.population(), 3);
    assert_eq!(held.snapshot(), import(&with_f, &bound).snapshot());
    assert_eq!(held.snapshot(), import(&with_f, &pause).snapshot());
    let cut = tmp.0.join("cut");
    held.run_to_with_cpp(3, &cut).unwrap();
    assert_eq!(held.links().count(), 1);
    let mut direct = Simulation::restore(&active, cut.join("restart.rsdat")).unwrap();
    let mut exchange = import(&active, &cut);
    let released = tmp.0.join("released");
    direct.run_to_with_cpp(4, &released).unwrap();
    exchange.step().unwrap();
    assert_eq!(direct.snapshot(), exchange.snapshot());
    assert_eq!(direct.links().count(), 0);
    assert_eq!(direct.population(), 3 - usize::from(remove));
    assert_eq!(direct.snapshot().starts_with("NERDSS-RS 47 "), remove);
    let mut final_run = Simulation::restore(&all, released.join("restart.rsdat")).unwrap();
    let mut tagged = import(&all, &released);
    let expected = (u64::from(remove)..4).map(ParticleId).collect::<Vec<_>>();
    assert_eq!(final_run.particle_ids().collect::<Vec<_>>(), expected);
    assert_eq!(final_run.snapshot(), tagged.snapshot());
    let late = tmp.0.join("late");
    final_run.run_to_with_cpp(5, &late).unwrap();
    tagged.step().unwrap();
    assert_eq!(final_run.snapshot(), tagged.snapshot());
    let mut reread = import(&all, &late);
    let mut native = Simulation::restore(&all, late.join("restart.rsdat")).unwrap();
    for _ in 0..5 {
        final_run.step().unwrap();
        reread.step().unwrap();
        native.step().unwrap();
        assert_eq!(final_run.snapshot(), reread.snapshot());
        assert_eq!(final_run.snapshot(), native.snapshot());
    }
}

#[test]
fn append_partners_around_a_catalytic_switch() {
    for sphere in [false, true] {
        sequence(false, sphere);
    }
}

#[test]
fn append_partners_before_and_after_a_catalytic_removal() {
    for sphere in [false, true] {
        sequence(true, sphere);
    }
}
