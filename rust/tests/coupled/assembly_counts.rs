use super::*;

const SOURCE: &str = "tests/fixtures/sites/homoTrimer-cycle.inp";

fn sample(label: &str, paired: bool, early: bool, rate: &str) -> Temp {
    let tmp = Temp::case("homoTrimer");
    let mol = tmp.0.join("A.mol");
    fs::write(
        &mol,
        fs::read_to_string(&mol).unwrap() + "\nstate = c~U~P\nstate = q~U~P\n",
    )
    .unwrap();
    let text = fs::read_to_string(SOURCE).unwrap();
    let (header, rest) = text.split_once("start reactions").unwrap();
    let mut bond = rest
        .split_once("end reactions")
        .unwrap()
        .0
        .replace(
            "A(c) + A(q) <-> A(c!1).A(q!1)",
            "A(c~U) + A(q~U) <-> A(c~U!1).A(q~U!1)",
        )
        .replace(
            "offRatekb = 1000000000.0",
            "offRatekb = 0\n    observeLabel = bound",
        );
    let mut switch = format!("\nA(c~U) -> A(c~P)\n    rate = {rate}\n    observeLabel = {label}\n");
    if paired {
        bond.push_str("    kcat = 1e10\n    coupledRxnLabel = activate\n");
        switch.push_str("    rxnLabel = activate\n");
    }
    let body = if early {
        switch + &bond
    } else {
        bond + &switch
    };
    fs::write(
        tmp.input(),
        format!("{header}start reactions{body}end reactions\n"),
    )
    .unwrap();
    tmp
}

fn values(path: &Path) -> Vec<Vec<u64>> {
    fs::read_to_string(path.join("observables_time.dat"))
        .unwrap()
        .lines()
        .skip(1)
        .map(|r| r.split(',').skip(1).map(|v| v.parse().unwrap()).collect())
        .collect()
}

#[test]
fn free_and_release_switch_counts_survive_each_restart() {
    for (paired, rate) in [(true, "0"), (false, "1e10"), (true, "1e6")] {
        for (label, early) in [("bound", false), ("activated", true)] {
            let tmp = sample(label, paired, early, rate);
            let model = Model::load(tmp.input()).unwrap();
            let mut direct =
                Simulation::with_coordinates(&model, 123, Path::new(SOURCE).with_extension("txt"))
                    .unwrap();
            let dir = tmp.0.join("cut");
            direct.run_to_with_cpp(1, &dir).unwrap();
            assert!(direct.snapshot().starts_with("NERDSS-RS 44 "));
            let mut local = Simulation::restore(&model, dir.join("restart.rsdat")).unwrap();
            let mut imported = Simulation::import_cpp_with_rng(
                &model,
                dir.join("restart.dat"),
                dir.join("rng_state"),
            )
            .unwrap();
            for (s, name) in [
                (&mut direct, "direct"),
                (&mut local, "local"),
                (&mut imported, "imported"),
            ] {
                s.run_to_with_cpp(10, dir.join(name)).unwrap();
            }
            assert_eq!(local.snapshot(), direct.snapshot());
            let expected = values(&dir.join("direct"));
            assert_eq!(expected, values(&dir.join("local")));
            assert_eq!(expected, values(&dir.join("imported")));
            let counts = fs::read_to_string(dir.join("direct/copy_numbers_time.dat")).unwrap();
            let mut samples = 0;
            for (r, obs) in counts.lines().skip(1).zip(&expected) {
                let row = r
                    .split(',')
                    .skip(1)
                    .map(|v| v.parse::<u64>().unwrap())
                    .collect::<Vec<_>>();
                let target = if label == "bound" {
                    vec![row[1] + row[4]]
                } else {
                    vec![row[1], row[4]]
                };
                assert_eq!(&target, obs);
                samples += 1;
            }
            assert_eq!(samples, 10);
            if rate == "0" && label == "bound" {
                assert_eq!(&expected[..4], &[vec![1], vec![1], vec![2], vec![2]]);
            }
        }
    }
}

#[test]
fn refuse_inconsistent_switch_counts_and_layouts() {
    let tmp = sample("activated", true, true, "0");
    let model = Model::load(tmp.input()).unwrap();
    let mut sim =
        Simulation::with_coordinates(&model, 123, Path::new(SOURCE).with_extension("txt")).unwrap();
    let dir = tmp.0.join("cut");
    sim.run_to_with_cpp(3, &dir).unwrap();
    let file = dir.join("restart.dat");
    let raw = fs::read_to_string(&file).unwrap();
    let marker = "\nactivated 1\n";
    assert!(raw.contains(marker));
    for replacement in ["\nchanged 1\n", "\nactivated 100\n", "\nactivated -1\n"] {
        fs::write(&file, raw.replace(marker, replacement)).unwrap();
        assert!(Simulation::import_cpp(&model, &file, 123).is_err());
    }
    let saved = dir.join("restart.rsdat");
    fs::write(
        &saved,
        sim.snapshot().replacen("NERDSS-RS 44 ", "NERDSS-RS 5 ", 1),
    )
    .unwrap();
    assert!(Simulation::restore(&model, &saved).is_err());
}
