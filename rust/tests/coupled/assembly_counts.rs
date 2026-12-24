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

fn competing_release(tmp: &Temp, catalytic_b: bool) -> String {
    let mol = tmp.0.join("A.mol");
    fs::write(
        &mol,
        fs::read_to_string(&mol).unwrap() + "\nstate = a1~U~P\nstate = a2~U~P\n",
    )
    .unwrap();
    let text = include_str!("../fixtures/trimers/shared-cycle.inp")
        .replace("A : 1", "A : 1(a1~U,a2~U)")
        .replace("A(a1)", "A(a1~U)")
        .replace("A(a1!1)", "A(a1~U!1)");
    let (first, second) = text.split_once("    A(a1~U) + B").unwrap();
    let release = |block: &str, catalytic: bool| {
        let rates = if catalytic {
            "offRatekb = 0\n    kcat = 1e9"
        } else {
            "offRatekb = 1e9\n    kcat = 0"
        };
        block.replace(
            "offRatekb = 1e9",
            &format!("{rates}\n    coupledRxnLabel = activate"),
        )
    };
    format!(
        "{}    A(a1~U) -> A(a1~P)\n    rate = 0\n    rxnLabel = activate\n    observeLabel = changed\n    A(a1~U) + B{}",
        release(first, !catalytic_b),
        release(second, catalytic_b)
    )
}

#[test]
fn shared_catalytic_switch_uses_the_bound_partner_rate_and_side() {
    use nerdss_rs::Endpoint;
    for catalytic_b in [false, true] {
        for (partner_b, coords, partner) in [
            (true, "intrinsic-cycle", Endpoint::new(1, 1)),
            (false, "shared-both", Endpoint::new(2, 0)),
        ] {
            let tmp = Temp::case("hetTrimer");
            fs::write(tmp.input(), competing_release(&tmp, catalytic_b)).unwrap();
            let model = Model::load(tmp.input())
                .unwrap()
                .with_serial_neighbors()
                .unwrap();
            let mut direct = Simulation::with_coordinates(
                &model,
                123,
                format!("tests/fixtures/trimers/{coords}.txt"),
            )
            .unwrap();
            let cut = tmp.0.join("cut");
            direct.run_to_with_cpp(1, &cut).unwrap();
            assert_eq!(
                direct.links().collect::<Vec<_>>(),
                [(Endpoint::new(0, 0), partner)]
            );
            let native = Simulation::restore(&model, cut.join("restart.rsdat")).unwrap();
            let serial = Simulation::import_cpp_with_rng(
                &model,
                cut.join("restart.dat"),
                cut.join("rng_state"),
            )
            .unwrap();
            let changed = u64::from(catalytic_b == partner_b);
            for (name, mut sim) in [("direct", direct), ("native", native), ("serial", serial)] {
                let out = tmp.0.join(name);
                sim.run_to_with_cpp(2, &out).unwrap();
                assert_eq!(sim.links().count(), 0);
                assert_eq!(values(&out).last(), Some(&vec![changed]));
                let numbers = fs::read_to_string(out.join("copy_numbers_time.dat")).unwrap();
                let row: Vec<_> = numbers
                    .lines()
                    .last()
                    .unwrap()
                    .split(',')
                    .skip(1)
                    .map(|s| s.parse::<u64>().unwrap())
                    .collect();
                assert_eq!(row, [1 - changed, changed, 1, 0, 1, 1, 1, 1, 0, 0]);
            }
        }
    }
}

#[test]
fn each_release_must_refer_to_a_unique_compatible_declaration() {
    let tmp = Temp::case("hetTrimer");
    let text = competing_release(&tmp, true);
    for bad in [
        text.replacen("coupledRxnLabel = activate", "coupledRxnLabel = missing", 1),
        text.replace("A(a1~U) + B", "A(a1~P) + B")
            .replace("A(a1~U!1).B", "A(a1~P!1).B"),
        text.replace(
            "end reactions",
            "A(a2~U) -> A(a2~P)\n rate = 1\n rxnLabel = activate\nend reactions",
        ),
    ] {
        fs::write(tmp.input(), bad).unwrap();
        assert!(Model::load(tmp.input()).is_err());
    }
}

#[test]
fn point_products_share_one_free_change_and_keep_their_serial_ids() {
    for order in 0..3 {
        let tmp = case("convert");
        let e = fs::read_to_string(tmp.0.join("E.mol")).unwrap();
        fs::write(tmp.0.join("F.mol"), e.replace("= E", "= F")).unwrap();
        let raw = fs::read_to_string(tmp.input())
            .unwrap()
            .replace("E : 1", "E : 1\n    F : 1");
        let (header, rules) = raw.split_once("start reactions").unwrap();
        let (first, change) = rules.split_once("    # autoPhosphorylation").unwrap();
        let change = change.split_once("end reactions").unwrap().0.to_owned()
            + "    observeLabel = converted\n";
        let second = first
            .replace("E(kin)", "F(kin)")
            .replace("E(kin!1)", "F(kin!1)")
            .replace("offRatekb = 0", "offRatekb = 3e9");
        let mut declarations = vec![first.to_owned(), second];
        declarations.insert(order, change);
        fs::write(
            tmp.input(),
            format!(
                "{header}start reactions\n{}end reactions\n",
                declarations.join("\n")
            ),
        )
        .unwrap();
        let coords = tmp.0.join("coords");
        fs::write(
            &coords,
            include_str!("../fixtures/coupled/convert.txt").to_owned()
                + "ATOM      3 COM    F     3      30.000  30.000  30.000\n",
        )
        .unwrap();
        let model = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut direct = Simulation::with_coordinates(&model, 123, &coords).unwrap();
        let cut = tmp.0.join("cut");
        direct.run_to_with_cpp(1, &cut).unwrap();
        assert_eq!(direct.links().count(), 1);
        let text = fs::read_to_string(cut.join("restart.dat")).unwrap();
        assert!(text.contains("#Reactions\n5 3 2 0 0 6\n"));
        let id = format!("{} {order}", 2 * order);
        assert_eq!(text.matches(&format!("\n{id} autoP\n")).count(), 1);
        assert_eq!(text.matches(&format!("\n1 {id} 0 autoP ")).count(), 4);
        let serial =
            Simulation::import_cpp_with_rng(&model, cut.join("restart.dat"), cut.join("rng_state"))
                .unwrap();
        let native = Simulation::restore(&model, cut.join("restart.rsdat")).unwrap();
        for (name, mut sim) in [("fresh", direct), ("native", native), ("serial", serial)] {
            let out = tmp.0.join(name);
            sim.run_to_with_cpp(10, &out).unwrap();
            assert_eq!(sim.links().count(), 0);
            assert!(values(&out).iter().skip(1).all(|v| v == &[1]));
        }
        for name in ["native", "serial"] {
            for file in [
                "observables_time.dat",
                "copy_numbers_time.dat",
                "final_coords.xyz",
                "rng_state",
            ] {
                let load = |dir: &str| fs::read(tmp.0.join(dir).join(file)).unwrap();
                assert_eq!(load(name), load("fresh"), "{file}");
            }
        }
        let invalid = text.replacen(&format!("1 {id} 0 autoP "), "1 9 9 0 autoP ", 1);
        let bad = tmp.0.join("wrong.dat");
        fs::write(&bad, invalid).unwrap();
        assert!(Simulation::import_cpp_with_rng(&model, bad, cut.join("rng_state")).is_err());
    }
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

#[test]
fn source_position_changes_only_absolute_serial_reaction_numbers() {
    let tmp = line_edit_case(
        "tests/fixtures/bulk_population",
        "birth_held",
        "../sample_inputs/RefinedGagSphere/R65/parm_R65.inp",
        &["A_R65.mol"],
    );
    let input = fs::read_to_string(tmp.input()).unwrap();
    let (prefix, rest) = input.split_once("0 -> A").unwrap();
    let (source, pairs) = rest.split_once("A(b) + A(b)").unwrap();
    let pairs = format!("A(b) + A(b){pairs}");
    // Stock C++ writes 1/3/5 for the original order (PBS 318243).
    for (anchor, id, expected) in [
        ("A(b) + A(b)", 0, [1, 3, 5]),
        ("A(c) + A(q)", 2, [0, 3, 5]),
        ("A(d) + A(p)", 4, [0, 2, 5]),
        ("end reactions", 6, [0, 2, 4]),
    ] {
        let (before, after) = pairs.split_once(anchor).unwrap();
        let text = format!("{prefix}{before}0 -> A{source}{anchor}{after}");
        fs::write(tmp.input(), text).unwrap();
        let model = Model::load_with_template(tmp.input(), "A", tmp.0.join("A_R65.mol")).unwrap();
        let mut sim = Simulation::with_coordinates(&model, 123, tmp.0.join("coords")).unwrap();
        let out = tmp.0.join(id.to_string());
        sim.run_to_with_cpp(3, &out).unwrap();
        let file = out.join("restart.dat");
        let saved = fs::read_to_string(&file).unwrap();
        let records = saved.split_once("#Reactions").unwrap().1;
        for (local, absolute) in expected.into_iter().enumerate() {
            assert!(records.contains(&format!("\n{absolute} {local} nonspecified\n")));
            assert!(records.contains(&format!("\n{} {local}\n1 ", absolute + 1)));
        }
        assert!(records.contains(&format!("\n{id} 0\n3 0\n")));
        let rng = out.join("rng_state");
        Simulation::import_cpp_with_rng(&model, &file, &rng).unwrap();
        let wrong = saved.replacen(
            &format!("{} 0 nonspecified", expected[0]),
            "7 0 nonspecified",
            1,
        );
        fs::write(&file, wrong).unwrap();
        assert!(Simulation::import_cpp_with_rng(&model, &file, &rng).is_err());
    }
}

#[test]
fn body_edits_resolve_named_sites_and_both_null_spellings() {
    let tmp = line_edit_case(
        "tests/fixtures/bulk_population",
        "both_growth",
        "../sample_inputs/gag_coat/solution/parms.inp",
        &["gag.mol"],
    );
    let input = fs::read_to_string(tmp.input()).unwrap();
    let ordered = "gag(homo,mem,rna,het1,het2)";
    let from = format!("0 -> {ordered}");
    let to = format!("{ordered} -> 0");
    let edits = input
        .replace(&from, "NULL -> gag(het2,het1,rna,mem,homo)")
        .replace(&to, "gag(mem,rna,het2,homo,het1) -> NuLl");
    assert!(edits.contains("NULL ->") && edits.contains("-> NuLl"));
    let original = Model::load(tmp.input()).unwrap();
    let old = tmp.0.join("original");
    let new = tmp.0.join("permuted");
    Simulation::new(&original, 123)
        .unwrap()
        .run_to_with_cpp(5, &old)
        .unwrap();
    fs::write(tmp.input(), &edits).unwrap();
    let model = Model::load(tmp.input()).unwrap();
    Simulation::new(&model, 123)
        .unwrap()
        .run_to_with_cpp(5, &new)
        .unwrap();
    for file in [
        "restart.dat",
        "rng_state",
        "final_coords.xyz",
        "copy_numbers_time.dat",
    ] {
        assert!(
            fs::read(old.join(file)).unwrap() == fs::read(new.join(file)).unwrap(),
            "{file}"
        );
    }
    assert!(Simulation::restore(&model, old.join("restart.rsdat")).is_err());
    Simulation::import_cpp_with_rng(&model, old.join("restart.dat"), old.join("rng_state"))
        .unwrap();
    for invalid in [
        "het2,het1,rna,mem,mem",
        "het2,het1,rna,homo",
        "het2,het1,rna,mem,x",
        "het2,het1,rna,mem,homo!1",
        "het2,het1,rna,mem,homo~U",
    ] {
        fs::write(
            tmp.input(),
            edits.replace("het2,het1,rna,mem,homo", invalid),
        )
        .unwrap();
        assert!(Model::load(tmp.input()).is_err(), "{invalid}");
    }
}
