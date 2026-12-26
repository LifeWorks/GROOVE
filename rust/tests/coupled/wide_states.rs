use super::*;

const PAIR: &str = "A(c) + A(q) <-> A(c!1).A(q!1)";
const COO: &str = "tests/fixtures/sites/homoTrimer-cycle.txt";

fn inputs() -> (Temp, String) {
    let tmp = Temp::case("homoTrimer");
    let mol = tmp.0.join("A.mol");
    let extra = "x 0.15 0.10 0.05\ny -0.1 0.2 -0.2\nstate = c~U~P\nstate = q~U~P\nstate = x~U~P\nstate = y~U~P\n";
    fs::write(&mol, fs::read_to_string(&mol).unwrap() + "\n" + extra).unwrap();
    let text = fs::read_to_string(Path::new(COO).with_extension("inp")).unwrap();
    (tmp, text)
}

fn pair(first: &str, second: &str) -> String {
    format!("A(c~U{first}) + A(q~U{second}) <-> A(c~U!1{first}).A(q~U!1{second})")
}

fn check(tmp: &Temp, input: &str, bound: bool) {
    fs::write(tmp.input(), input).unwrap();
    let model = Model::load(tmp.input()).unwrap();
    let mut sim = Simulation::with_coordinates(&model, 123, COO).unwrap();
    sim.step().unwrap();
    assert_eq!(sim.links().count(), usize::from(bound), "{input}");
    let path = tmp.0.join("first");
    fs::write(&path, sim.snapshot()).unwrap();
    let mut resumed = Simulation::restore(&model, &path).unwrap();
    for _ in 1..10 {
        resumed.step().unwrap();
        sim.step().unwrap();
        assert_eq!(resumed.snapshot(), sim.snapshot());
    }
}

#[test]
fn both_endpoints_match_each_auxiliary_state_in_any_order() {
    let (tmp, text) = inputs();
    for x in ["U", "P"] {
        for y in ["U", "P"] {
            let header = text.replace("A : 2", &format!("A : 2(c~U,q~U,x~{x},y~{y})"));
            for (a, b) in [(",x~P,y~U", ""), ("", ",y~U,x~P"), (",y~U,x~P", ",x~P,y~U")] {
                check(
                    &tmp,
                    &header.replace(PAIR, &pair(a, b)),
                    x == "P" && y == "U",
                );
            }
        }
    }
}

#[test]
fn independent_rates_distinguish_each_site_and_reject_ambiguous_guards() {
    let (tmp, text) = inputs();
    let (header, body) = text.split_once("start reactions").unwrap();
    let first = body
        .split_once("end reactions")
        .unwrap()
        .0
        .replace(PAIR, &pair(",y~U,x~U", ""));
    let variants = |guard: &str| {
        format!(
            "{header}start reactions\n{first}\n{}\nend reactions\n",
            first
                .replace(",y~U,x~U", guard)
                .replace("onRate3Dka = 10000000.0", "onRate3Dka = 0")
        )
    };
    for guard in [",x~P,y~U", ",y~P,x~U"] {
        check(&tmp, &variants(guard), true);
        check(
            &tmp,
            &variants(guard).replace("A : 2", &format!("A : 2(c~U,q~U{guard})")),
            false,
        );
    }
    // The two-site guard wins if both match. With x in P, only
    // the one-site fallback is eligible and its rate is zero.
    let fallback = variants(",y~U");
    check(&tmp, &fallback, true);
    check(
        &tmp,
        &fallback.replace("A : 2", "A : 2(c~U,q~U,x~P,y~U)"),
        false,
    );
    for guard in [",x~U,y~U", ",x~U,x~P", ",c~P,x~U"] {
        fs::write(tmp.input(), variants(guard)).unwrap();
        assert!(Model::load(tmp.input()).is_err(), "{guard}");
    }
}

#[test]
fn free_switch_can_enable_multi_site_binding_in_the_same_step() {
    let (tmp, text) = inputs();
    let input = text.replace(PAIR, &pair(",y~U,x~P", ",x~P,y~U")).replace(
        "end reactions",
        "A(x~U,y~U) -> A(y~U,x~P)\n    rate = 1e10\nend reactions",
    );
    check(&tmp, &input, true);
    check(&tmp, &input.replace("rate = 1e10", "rate = 0"), false);
}

#[test]
fn stateful_auxiliaries_and_catalytic_release_round_trip() {
    let (tmp, text) = inputs();
    for site in ["c", "q"] {
        let input = text
            .replace(PAIR, &pair(",x~P,y~U", ",y~U,x~P"))
            .replace("A : 2", "A : 2(c~U,q~U,x~P,y~U)")
            .replace("offRatekb = 1000000000.0",
                "offRatekb = 0\n    kcat = 1e10\n    coupledRxnLabel = change")
            .replace("end reactions", &format!("A({site}~U) -> A({site}~P)\n    rate = 0\n    rxnLabel = change\nend reactions"));
        fs::write(tmp.input(), input).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::with_coordinates(&model, 123, COO).unwrap();
        let dir = tmp.0.join(site);
        sim.run_to_with_cpp(1, &dir).unwrap();
        let (a, b) = sim.links().next().unwrap();
        let target = usize::from(site == "q");
        let endpoint = if a.site == target { a } else { b };
        let mut copy =
            Simulation::import_cpp_with_rng(&model, dir.join("restart.dat"), dir.join("rng_state"))
                .unwrap();
        for run in [&mut sim, &mut copy] {
            run.step().unwrap();
            assert_eq!(run.links().count(), 0);
            for (id, row) in run.snapshot().lines().skip(3).take(2).enumerate() {
                let mut expected = [0, 0, 1, 0];
                if id as u64 == endpoint.particle.0 {
                    expected[target] = 1;
                }
                let values = row
                    .split_whitespace()
                    .rev()
                    .take(4)
                    .map(|x| x.parse::<usize>().unwrap())
                    .collect::<Vec<_>>();
                assert_eq!(values, expected.into_iter().rev().collect::<Vec<_>>());
            }
        }
    }
}

#[test]
fn whole_body_observables_restore_gains_losses_and_shared_labels() {
    let (tmp, text) = inputs();
    for scheme in ["separate", "live", "bond"] {
        let (created, removed) = if scheme == "separate" {
            ("added", "lost")
        } else {
            ("net", "net")
        };
        let rules=format!("0 -> A(y~P,x~U,q~U,c~U)\n    rate = 0.45\n    observeLabel = {created}\n    A(x~U,y~U,c~U,q~U) -> 0\n    rate = 1e10\n    observeLabel = {removed}\nend reactions");
        let mut model = text
            .replace(PAIR, &pair("", ""))
            .replace("end reactions", &rules);
        if scheme == "bond" {
            model = model.replace(
                "loopCoopFactor = 1",
                "loopCoopFactor = 1\n    observeLabel = net",
            );
        }
        fs::write(tmp.input(), model).unwrap();
        let m = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::new(&m, 123).unwrap();
        for i in 1..=4 {
            let dir = tmp.0.join(format!("{scheme}-{i}"));
            sim.run_to_with_cpp(i, &dir).unwrap();
            let report = fs::read_to_string(dir.join("observables_time.dat")).unwrap();
            let row = report.lines().last().unwrap().split_once(',').unwrap().1;
            let n = sim.population() as i64;
            let expected = match scheme {
                "separate" => format!("{},0", n + 2),
                "live" => n.to_string(),
                _ => (n - 2 + sim.links().count() as i64).to_string(),
            };
            assert_eq!(row, expected);
            let save = sim.snapshot();
            assert!(save.starts_with("NERDSS-RS 44 "));
            let mut native = Simulation::restore(&m, dir.join("restart.rsdat")).unwrap();
            assert_eq!(save, native.snapshot());
            let mut foreign =
                Simulation::import_cpp_with_rng(&m, dir.join("restart.dat"), dir.join("rng_state"))
                    .unwrap();
            for (copy, name) in [(&mut native, "native"), (&mut foreign, "foreign")] {
                copy.run_to_with_cpp(i + 1, dir.join(name)).unwrap();
            }
            let read = |name: &str| {
                fs::read_to_string(dir.join(name).join("observables_time.dat")).unwrap()
            };
            assert_eq!(read("native"), read("foreign"));
        }
    }
}

#[test]
fn whole_body_population_conditions_follow_declared_site_names() {
    let (tmp, text) = inputs();
    let model = text.replace(PAIR, &pair("", ""));
    let set_rules = |rules: &str| {
        fs::write(
            tmp.input(),
            model.replace("end reactions", &format!("{rules}\nend reactions")),
        )
        .unwrap();
        Model::load(tmp.input())
    };
    let birth = "0 -> A(y~P,x~U,q~P,c~U)\n    rate = 0.45";
    let sink = "A(x~U,y~U,c~U,q~U) -> 0\n    rate = 1e10";
    for (name, rules) in [
        ("birth", birth.to_owned()),
        ("sink", sink.to_owned()),
        ("both", format!("{birth}\n    {sink}")),
    ] {
        let m = set_rules(&rules).unwrap();
        let mut sim = Simulation::new(&m, 123).unwrap();
        for i in 1..=6 {
            let out = tmp.0.join(format!("{name}-{i}"));
            sim.run_to_with_cpp(i, &out).unwrap();
            assert_eq!(sim.population() == 0, name == "sink");
            let save = sim.snapshot();
            assert!(save.starts_with(if name == "birth" {
                "NERDSS-RS 18 "
            } else {
                "NERDSS-RS 24 "
            }));
            for row in save.lines().skip(3).take(sim.population()) {
                let id = row
                    .split_whitespace()
                    .next()
                    .unwrap()
                    .parse::<usize>()
                    .unwrap();
                if id < 2 {
                    assert_eq!(name, "birth");
                    assert!(row.ends_with(" 0 0 0 0"));
                } else {
                    assert!(row.ends_with(" 0 1 0 1"));
                }
            }
            let native = Simulation::restore(&m, out.join("restart.rsdat")).unwrap();
            assert_eq!(native.snapshot(), save);
            let mut copy =
                Simulation::import_cpp_with_rng(&m, out.join("restart.dat"), out.join("rng_state"))
                    .unwrap();
            assert_eq!(
                sim.particle_ids().collect::<Vec<_>>(),
                copy.particle_ids().collect::<Vec<_>>()
            );
            if i < 6 {
                copy.step().unwrap();
                let mut expected = sim.clone();
                expected.step().unwrap();
                assert_eq!(copy.population(), expected.population());
            }
        }
    }
    for bad in [
        "0 -> A(x~U,y~P,q~U)",
        "0 -> A(x~U,c~U,q~U,c~U)",
        "A(x~U,y~P,c~U,q~H) -> 0",
        "A(x~U,y~P,c~U) -> 0",
    ] {
        assert!(set_rules(&format!("{bad}\n    rate = 1")).is_err());
    }
}

#[test]
fn spherical_sources_and_removals_preserve_states_and_ids_across_restarts() {
    for stateful in [false, true] {
        let (tmp, mut text) = inputs();
        let (born, lost) = if stateful {
            text = text.replace(PAIR, &pair("", ""));
            ("x~U,c~U,y~P,q~U", "c~U,q~U,y~U,x~U")
        } else {
            let mol = tmp.0.join("A.mol");
            let definition = fs::read_to_string(&mol).unwrap();
            fs::write(&mol, definition.split_once("state =").unwrap().0).unwrap();
            ("c,q,x,y", "c,q,x,y")
        };
        let text = text.replace(
            "WaterBox = [321.47, 321.47, 321.47]",
            "isSphere = true\n    sphereR = 160",
        );
        let rules = format!(
            "0 -> A({born})\n    rate = 0.8\n    observeLabel = net\n    A({lost}) -> 0\n    rate = 1e10\n    observeLabel = net\nend reactions"
        );
        fs::write(tmp.input(), text.replace("end reactions", &rules)).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        assert_eq!(model.sphere_radius(), Some(160.));
        let mut run = Simulation::new(&model, 123).unwrap();
        let mut births = false;
        for i in 1..=8 {
            let path = tmp.0.join(format!("sphere-{i}"));
            run.run_to_with_cpp(i, &path).unwrap();
            births |= run.population() > 0;
            for (id, center) in run.particle_centers() {
                assert!(id.0 >= 2);
                assert!(center.iter().map(|v| v * v).sum::<f64>() <= 160. * 160.);
            }
            if stateful {
                assert!(run
                    .particle_states()
                    .all(|(_, sites)| sites == [0, 0, 0, 1]));
            }
            let csv = fs::read_to_string(path.join("observables_time.dat")).unwrap();
            let total = csv.lines().last().unwrap().split_once(',').unwrap().1;
            assert_eq!(total, run.population().to_string());
            let mut native = Simulation::restore(&model, path.join("restart.rsdat")).unwrap();
            assert_eq!(run.snapshot(), native.snapshot());
            let mut serial = Simulation::import_cpp_with_rng(
                &model,
                path.join("restart.dat"),
                path.join("rng_state"),
            )
            .unwrap();
            assert!(run.particle_ids().eq(serial.particle_ids()));
            native.step().unwrap();
            serial.step().unwrap();
            check_serial_coordinates(&native, &serial, native.particle_ids().map(|_| 4));
        }
        assert!(births);
    }
}

#[test]
fn replacement_births_cannot_reconstruct_survivor_ids_from_the_population() {
    for wide in [false, true] {
        let (tmp, text) = if wide {
            inputs()
        } else {
            let tmp = Temp::case("homoTrimer");
            let mol = tmp.0.join("A.mol");
            fs::write(
                &mol,
                fs::read_to_string(&mol).unwrap() + "\nstate = c~U~P\nstate = q~U~P\n",
            )
            .unwrap();
            (
                tmp,
                fs::read_to_string(Path::new(COO).with_extension("inp")).unwrap(),
            )
        };
        let rest = if wide { ",x~U,y~P" } else { "" };
        let all = if wide { ",x~U,y~U" } else { "" };
        let rules = format!(
            "0 -> A(c~P,q~U{rest})\n    rate = 0.45\n    A(c~U,q~U{all}) -> 0\n    rate = 1e10\nend reactions"
        );
        fs::write(
            tmp.input(),
            text.replace(PAIR, &pair("", ""))
                .replace("end reactions", &rules),
        )
        .unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        let saved = tmp.0.join("saved");
        sim.run_to_with_cpp(3, &saved).unwrap();
        let ids: Vec<_> = sim.particle_ids().collect();
        assert!(ids.len() >= 2 && ids[0].0 >= 2);
        let file = saved.join("restart.dat");
        let state = saved.join("rng_state");
        let copy = Simulation::import_cpp_with_rng(&model, &file, &state).unwrap();
        assert_eq!(ids, copy.particle_ids().collect::<Vec<_>>());
        let raw = fs::read_to_string(&file).unwrap();
        let plain = raw
            .lines()
            .map(|r| r.split(" RX1 ").next().unwrap())
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(&file, plain + "\n").unwrap();
        match Simulation::import_cpp_with_rng(&model, &file, &state) {
            Err(e) => assert!(e.contains("requires RX1"), "{e}"),
            Ok(copy) => panic!(
                "retired IDs were reused: expected {ids:?}, got {:?}",
                copy.particle_ids().collect::<Vec<_>>()
            ),
        }
    }
}

fn check_serial_coordinates(
    a: &Simulation<'_>,
    b: &Simulation<'_>,
    widths: impl IntoIterator<Item = usize>,
) {
    // C++ stores absolute site coordinates. Subtracting the center can
    // round an offset. Require exact states, clocks, IDs, bonds and RNG.
    let (left, right) = (a.snapshot(), b.snapshot());
    let mut x = left.lines().skip(1);
    let mut y = right.lines().skip(1);
    assert_eq!(x.next(), y.next());
    assert_eq!(x.next(), y.next());
    for sites in widths {
        let mut u = x.next().unwrap().split_whitespace();
        let mut v = y.next().unwrap().split_whitespace();
        assert_eq!(u.next(), v.next());
        assert_eq!(u.next(), v.next());
        for _ in 0..3 * (1 + sites) {
            let l = u.next().unwrap().parse::<f64>().unwrap();
            let r = v.next().unwrap().parse::<f64>().unwrap();
            assert!((l - r).abs() < 1e-12, "{l} {r}");
        }
        assert!(u.eq(v));
    }
    assert!(x.eq(y));
}

#[test]
fn append_wide_competitors_across_two_native_and_serial_restarts() {
    fn check_serial(a: &Simulation<'_>, b: &Simulation<'_>) {
        check_serial_coordinates(a, b, [2, 2, 2, 4, 4, 7, 7]);
    }
    for sphere in [false, true] {
        let tmp = Temp::case("hetTrimer");
        let mut text = include_str!("../fixtures/trimers/shared-cycle.inp")
            .replace("offRatekb = 1e9", "offRatekb = 0");
        if sphere {
            text = text.replace(
                "WaterBox = [321.47, 321.47, 321.47]",
                "isSphere = true\n    sphereR = 25",
            );
        }
        fs::write(tmp.input(), &text).unwrap();
        let (_, tail) = text.split_once("    A(a1) + B").unwrap();
        let mol = fs::read_to_string(tmp.0.join("B.mol")).unwrap();
        let d = tmp.0.join("D.inp");
        let e = tmp.0.join("E.inp");
        for (kind, more, file) in [
            ("D", "", &d),
            ("E", "i 0.2 0.3 0.4\nj 0.4 0.3 0.2\nk 0.1 0.3 0.4\n", &e),
        ] {
            let extra = format!("x 0.15 0.10 0.05\ny -0.1 0.2 -0.2\n{more}# bonds");
            let template = mol
                .replace("Name = B", &format!("Name = {kind}"))
                .replace("# bonds", &extra);
            fs::write(
                tmp.0.join(format!("{kind}.mol")),
                template + "\nstate = x~U~P\nstate = y~U~P\n",
            )
            .unwrap();
            let rule = format!("start molecules\n {kind} : 2(x~U,y~P)\nend molecules\nstart reactions\n    A(a1) + B{tail}")
                .replace("B(", &format!("{kind}("))
                .replace("b2)", "b2,x~P,y~P)").replace("b2!1)", "b2!1,x~P,y~P)")
                .replace("end reactions",&format!("{kind}(x~U) -> {kind}(x~P)\n    rate = 1e10\nend reactions"));
            fs::write(file, rule).unwrap();
        }
        let base = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let once = Model::load_with_add(tmp.input(), &d)
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let twice = Model::load_with_additions(tmp.input(), &[&d, &e])
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut parent =
            Simulation::with_coordinates(&base, 123, "tests/fixtures/trimers/shared-both.txt")
                .unwrap();
        let start = tmp.0.join("parent");
        parent.run_to_with_cpp(1, &start).unwrap();
        assert_eq!(parent.links().count(), 1);
        let mut first = Simulation::restore(&once, start.join("restart.rsdat")).unwrap();
        let mut both = Simulation::restore(&twice, start.join("restart.rsdat")).unwrap();
        let file = tmp.0.join("first.rsdat");
        fs::write(&file, first.snapshot()).unwrap();
        assert_eq!(
            Simulation::restore(&twice, &file).unwrap().snapshot(),
            both.snapshot()
        );
        let mut from_cpp = Simulation::import_cpp_with_rng(
            &twice,
            start.join("restart.dat"),
            start.join("rng_state"),
        )
        .unwrap();
        for _ in 1..5 {
            both.step().unwrap();
            from_cpp.step().unwrap();
            check_serial(&from_cpp, &both);
        }
        let intermediate = tmp.0.join("between");
        first.run_to_with_cpp(3, &intermediate).unwrap();
        let mut resumed = Simulation::restore(&twice, intermediate.join("restart.rsdat")).unwrap();
        let mut returned = Simulation::import_cpp_with_rng(
            &twice,
            intermediate.join("restart.dat"),
            intermediate.join("rng_state"),
        )
        .unwrap();
        assert_eq!(resumed.population(), 7);
        for _ in 3..6 {
            resumed.step().unwrap();
            returned.step().unwrap();
            check_serial(&returned, &resumed);
            assert_eq!(resumed.links().count(), 1);
        }
        let out = tmp.0.join("out");
        resumed.run_to_with_cpp(8, &out).unwrap();
        assert_eq!(
            Simulation::restore(&twice, out.join("restart.rsdat"))
                .unwrap()
                .snapshot(),
            resumed.snapshot()
        );
        assert!(Simulation::restore(&once, out.join("restart.rsdat")).is_err());
        let mut last =
            Simulation::import_cpp_with_rng(&twice, out.join("restart.dat"), out.join("rng_state"))
                .unwrap();
        resumed.step().unwrap();
        last.step().unwrap();
        check_serial(&last, &resumed);
    }
}

#[test]
fn all_coordinates_belong_to_the_com_block_before_bonds_and_states() {
    let tmp = Temp::case("hetTrimer");
    fs::write(
        tmp.input(),
        include_str!("../fixtures/trimers/shared-cycle.inp"),
    )
    .unwrap();
    let path = tmp.0.join("C.mol");
    let text = fs::read_to_string(&path).unwrap();
    for body in [
        text.clone(),
        text.split_once("# bonds").unwrap().0.to_owned() + "state = c2~U~P\n",
    ] {
        fs::write(&path, body + "\nw 0.5 -0.25 1.0\n").unwrap();
        match Model::load(tmp.input()) {
            Err(e) => assert!(e.contains("put w in the COM block"), "{e}"),
            Ok(_) => panic!("accepted a coordinate outside the COM block"),
        }
    }
    fs::write(
        &path,
        text.replace("# bonds", "w 0.5 -0.25 1.0\n# bonds") + "\nstate = w~U~P\n",
    )
    .unwrap();
    Model::load(tmp.input()).unwrap();
}

#[test]
fn conditional_release_uses_first_rate_and_keeps_each_reverse_record() {
    let (tmp, text) = inputs();
    let base = text
        .replace("A : 2", "A : 2(c~U,q~U,x~P,y~U)")
        .replace(PAIR, &pair(",x~U,y~U", ",y~U"))
        .replace("onRate3Dka = 10000000.0", "onRate3Dka = 1000");
    let with_rates = |first: &str, second: &str| {
        let extra = format!(
            "{}\n    onRate3Dka = 1e7\n    offRatekb = {second}\nend reactions",
            pair(",y~U,x~P", ",y~U")
        );
        fs::write(
            tmp.input(),
            base.replace("1000000000.0", first)
                .replace("end reactions", &extra),
        )
        .unwrap();
        Model::load(tmp.input())
    };
    for (x, y) in [
        ("0", "1"),
        ("1", "0"),
        ("2000000", "1979999.99"),
        ("2000000", "2020000.01"),
    ] {
        assert!(with_rates(x, y)
            .unwrap_err()
            .contains("inconsistent release rates"));
    }
    let control = with_rates("2000000", "2000000").unwrap();
    for second in ["1980000", "1990000", "2020000"] {
        let model = with_rates("2000000", second).unwrap();
        let mut active = Simulation::with_coordinates(&model, 17, COO).unwrap();
        let mut original = Simulation::with_coordinates(&control, 17, COO).unwrap();
        let d = tmp.0.join(second);
        active.run_to_with_cpp(1, &d).unwrap();
        assert_eq!(active.links().count(), 1);
        let file = d.join("restart.dat");
        let rng = d.join("rng_state");
        assert!(Simulation::import_cpp_with_rng(&control, &file, &rng).is_err());
        let mut imported = Simulation::import_cpp_with_rng(&model, &file, &rng).unwrap();
        let final_dir = d.join("final");
        let comparison = d.join("control");
        let serial = d.join("import");
        active.run_to_with_cpp(10, &final_dir).unwrap();
        original.run_to_with_cpp(10, &comparison).unwrap();
        imported.run_to_with_cpp(10, &serial).unwrap();
        for path in ["final_coords.xyz", "rng_state"] {
            let want = fs::read(comparison.join(path)).unwrap();
            assert!(want == fs::read(final_dir.join(path)).unwrap());
            assert!(want == fs::read(serial.join(path)).unwrap());
        }
    }
}

#[test]
fn conditional_joins_preserve_the_earlier_encounter_in_mixed_groups_and_spheres() {
    check_survivors(include_str!("../fixtures/trimers/conditional-join.inp"));
}

#[test]
fn unconditional_joins_retain_the_other_encounter_at_its_old_mobility() {
    let initial = include_str!("../fixtures/trimers/conditional-join.inp");
    let (prefix, _) = initial.split_once("#Trimer reactions").unwrap();
    let mut formulas = [
        "A(a1) + B(b2) <-> A(a1!1).B(b2!1)",
        "A(a2) + C(c1) <-> A(a2!1).C(c1!1)",
        "C(c2) + B(b1) <-> C(c2!1).B(b1!1)",
    ]
    .into_iter();
    let mut text = prefix
        .lines()
        .map(|line| {
            if line.contains("<->") {
                formulas.next().unwrap()
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        .replacen("onRate3Dka = 1\n", "onRate3Dka = 1e4\n", 1);
    assert_eq!(formulas.next(), None);
    text.push_str("\nend reactions\n");
    check_survivors(&text);
}

fn check_survivors(input: &str) {
    for sphere in [false, true] {
        for extra in ["", "A", "BC", "ABC"] {
            let tmp = Temp::case("trimer");
            let mut text = input.to_owned();
            if sphere {
                text = text.replace(
                    "WaterBox = [118.41,118.41,118.41]",
                    "isSphere = true\n    sphereR = 100",
                );
            }
            fs::write(tmp.input(), text).unwrap();
            for name in extra.chars() {
                let path = tmp.0.join(format!("{name}.mol"));
                let input = fs::read_to_string(&path)
                    .unwrap()
                    .replace("# bonds", "x 0.15 0.1 0.05\ny -0.1 0.2 -0.2\n# bonds");
                fs::write(path, input).unwrap();
            }
            let m = Model::load(tmp.input())
                .unwrap()
                .with_serial_neighbors()
                .unwrap();
            let mut direct = Simulation::with_coordinates(
                &m,
                123,
                "tests/fixtures/trimers/conditional-join.txt",
            )
            .unwrap();
            let out = tmp.0.join("first");
            direct.run_to_with_cpp(1, &out).unwrap();
            assert_eq!(direct.links().count(), 1);
            let mut resumed = Simulation::restore(&m, out.join("restart.rsdat")).unwrap();
            let mut imported =
                Simulation::import_cpp_with_rng(&m, out.join("restart.dat"), out.join("rng_state"))
                    .unwrap();
            for _ in 1..10 {
                direct.step().unwrap();
                resumed.step().unwrap();
                imported.step().unwrap();
                assert_eq!(direct.links().count(), 1, "{sphere} {extra}");
                assert!(direct.snapshot() == resumed.snapshot());
                assert_eq!(
                    imported.links().collect::<Vec<_>>(),
                    direct.links().collect::<Vec<_>>()
                );
            }
        }
    }
}

#[test]
fn a_catalytic_split_precedes_state_selected_removal_and_survives_a_rate_edit() {
    let (tmp, text) = inputs();
    for (site, product, active) in [("c", "c~P,q~U", 0), ("q", "c~U,q~P", 1)] {
        let expr = pair("", "");
        let input = text
            .replace(PAIR, &expr)
            .replace("A : 2", "A : 2(c~U,q~U,x~U,y~U)")
            .replace(
                "offRatekb = 1000000000.0",
                "offRatekb = 0\n    kcat = 1e10\n    coupledRxnLabel = release\n    observeLabel = bound",
            )
            .replace(
                "end reactions",
                &format!(
                    "A({site}~U) -> A({site}~P)\n    rate = 0\n    rxnLabel = release\n    observeLabel = changed\n\
                     A(y~U,x~U,{product}) -> 0\n    rate = 1e10\n    observeLabel = lost\nend reactions"
                ),
            );
        fs::write(tmp.input(), input).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::with_coordinates(&model, 123, COO).unwrap();
        sim.step().unwrap();
        let (a, b) = sim.links().next().unwrap();
        let gone = if a.site == active { a } else { b };
        let out = tmp.0.join(site);
        sim.run_to_with_cpp(2, &out).unwrap();
        assert_eq!(sim.links().count(), 0);
        assert_eq!(sim.population(), 2);
        let snapshot = out.join("restart.rsdat");
        let mut native = Simulation::restore(&model, &snapshot).unwrap();
        let mut serial =
            Simulation::import_cpp_with_rng(&model, out.join("restart.dat"), out.join("rng_state"))
                .unwrap();
        assert_eq!(native.snapshot(), sim.snapshot());
        let edit = tmp.0.join("ordinary.inp");
        fs::write(
            &edit,
            format!(
            "start reactions\n{expr}\nonRate3Dka = 0\noffRatekb = 1e9\nkcat = 0\nend reactions\n"
        ),
        )
        .unwrap();
        let changed = Model::load_with_add(tmp.input(), &edit).unwrap();
        let held = Simulation::restore(&changed, &snapshot).unwrap();
        let immediate = out.join("ordinary.rsdat");
        fs::write(&immediate, held.snapshot()).unwrap();
        let mut edited = Simulation::restore(&changed, immediate).unwrap();
        for (run, id) in [
            (&mut sim, "direct"),
            (&mut native, "native"),
            (&mut serial, "serial"),
        ] {
            let dest = out.join(id);
            run.run_to(3, &dest).unwrap();
            assert_eq!(run.population(), 1);
            assert!(!run.particle_ids().any(|p| p == gone.particle));
            let observations = fs::read_to_string(dest.join("observables_time.dat")).unwrap();
            assert_eq!(
                observations.lines().next(),
                Some("Time (s),bound,changed,lost")
            );
            assert!(observations.lines().last().unwrap().ends_with(",0,1,1"));
        }
        edited.step().unwrap();
        assert_eq!(
            edited.particle_ids().collect::<Vec<_>>(),
            sim.particle_ids().collect::<Vec<_>>()
        );
        assert_eq!(sim.snapshot(), native.snapshot());
    }
}

fn conditional_release(text: &str, site: &str, initial: &str, reversed: bool) -> String {
    let (prefix, rest) = text.split_once("start reactions").unwrap();
    let rule = rest.split_once("end reactions").unwrap().0.replace(
        "offRatekb = 1000000000.0",
        "offRatekb = 0\n    kcat = 1e10\n    coupledRxnLabel = flip\n    observeLabel = bound",
    );
    let prefix = prefix.replace("A : 2", &format!("A : 2(c~U,q~U,x~{initial},y~U)"));
    let first = rule
        .replace(PAIR, &pair(",x~U", ""))
        .replace("onRate3Dka = 10000000.0", "onRate3Dka = 0");
    let second = if reversed {
        rule.replace(PAIR, "A(q~U) + A(c~U,x~P) <-> A(q~U!1).A(c~U!1,x~P)")
            .replace(
                "2.664786,2.493340,0.333380,-0.238772",
                "2.493340,2.664786,-0.238772,0.333380",
            )
    } else {
        rule.replace(PAIR, &pair(",x~P", ""))
    };
    format!(
        "{prefix}start reactions\n{first}\nA({site}~U) -> A({site}~P)\nrate = 0\nrxnLabel = flip\n\
         observeLabel = changed\n{second}\nend reactions\n"
    )
}

#[test]
fn conditional_encounters_share_a_release_action_in_both_orders() {
    let (tmp, text) = inputs();
    for site in ["c", "q"] {
        for reversed in [false, true] {
            let disabled = conditional_release(&text, site, "U", reversed);
            check(&tmp, &disabled, false);
            let enabled = conditional_release(&text, site, "P", reversed);
            fs::write(tmp.input(), &enabled).unwrap();
            let model = Model::load(tmp.input()).unwrap();
            let mut sim = Simulation::with_coordinates(&model, 123, COO).unwrap();
            let dir = tmp.0.join(format!("{site}-{reversed}"));
            sim.run_to_with_cpp(1, &dir).unwrap();
            let (a, b) = sim.links().next().unwrap();
            let index = usize::from(site == "q");
            let active = if a.site == index { a } else { b };
            let mut native = Simulation::restore(&model, dir.join("restart.rsdat")).unwrap();
            let mut serial = Simulation::import_cpp_with_rng(
                &model,
                dir.join("restart.dat"),
                dir.join("rng_state"),
            )
            .unwrap();
            for run in [&mut sim, &mut native, &mut serial] {
                run.step().unwrap();
                assert_eq!(run.links().count(), 0);
                for (id, row) in run.snapshot().lines().skip(3).take(2).enumerate() {
                    let mut states = [0, 0, 1, 0];
                    if id as u64 == active.particle.0 {
                        states[index] = 1;
                    }
                    let actual: Vec<_> = row
                        .split_whitespace()
                        .rev()
                        .take(4)
                        .map(|s| s.parse::<usize>().unwrap())
                        .collect();
                    assert_eq!(actual, states.into_iter().rev().collect::<Vec<_>>());
                }
            }
            assert_eq!(sim.snapshot(), native.snapshot());
        }
    }
}

#[test]
fn different_release_branches_cannot_share_a_conditional_bond_pool() {
    let (tmp, text) = inputs();
    let enabled = conditional_release(&text, "c", "P", false);
    for change in [
        "offRatekb = 1e10",
        "offRatekb = 1e10\n    kcat = 0\n    coupledRxnLabel = flip",
        "offRatekb = 0\n    kcat = 1e10\n    coupledRxnLabel = other",
    ] {
        let mut input = enabled.replacen(
            "offRatekb = 0\n    kcat = 1e10\n    coupledRxnLabel = flip",
            change,
            1,
        );
        if change.contains("other") {
            input = input.replace(
                "end reactions",
                "A(q~U) -> A(q~P)\nrate = 0\nrxnLabel = other\nend reactions",
            );
        }
        fs::write(tmp.input(), input).unwrap();
        assert!(Model::load(tmp.input())
            .unwrap_err()
            .contains("inconsistent catalytic release"));
    }
}
