#[path = "coupled/assembly_counts.rs"]
mod assembly_counts;
mod common;
#[path = "common/line_edit.rs"]
mod line_edit;
use line_edit::line_edit_case;
#[path = "coupled/plane_rates.rs"]
mod plane_rates;
#[path = "coupled/transit.rs"]
mod transit;
#[path = "coupled/wide_states.rs"]
mod wide_states;
use common::Temp;
use nerdss_rs::{Model, Simulation};
use std::{fs, path::Path};

const BASE: &str = "tests/fixtures/coupled";
const REAL: &str = "../sample_inputs/VALIDATE_SUITE/michaelis_menten";

fn case(name: &str) -> Temp {
    let tmp = Temp::case("michaelis_menten");
    fs::copy(Path::new(BASE).join(format!("{name}.inp")), tmp.input()).unwrap();
    tmp
}

fn start<'a>(model: &'a Model, name: &str) -> Simulation<'a> {
    if name == "original" {
        Simulation::new(model, 123)
    } else {
        Simulation::with_coordinates(model, 123, Path::new(BASE).join(format!("{name}.txt")))
    }
    .unwrap()
}

fn check(name: &str, ns: usize, ne: usize) {
    let tmp = case(name);
    let model = Model::load(tmp.input()).unwrap();
    let mut previous = 0;
    verify_trace(
        &tmp,
        &model,
        BASE,
        name,
        || start(&model, name),
        |split, values| {
            let [u, p, e, bound]: [usize; 4] = values.try_into().unwrap();
            assert_eq!(u + p + bound, ns);
            assert_eq!(e + bound, ne);
            assert!(p >= previous);
            previous = p;
            assert_eq!(split.links().count(), bound);
            assert_eq!(split.complex_count() + bound, ns + ne);
        },
    );
}

// Move an entire declaration, including its fields, without changing the
// templates, geometry or values in the reference input.
fn edit_rules(tmp: &Temp, edit: impl FnOnce(&mut Vec<String>)) {
    let text = fs::read_to_string(tmp.input()).unwrap();
    let mut starts = Vec::new();
    let mut offset = 0;
    for row in text.split_inclusive('\n') {
        let code = row.split('#').next().unwrap().trim();
        if code.contains("->") {
            starts.push(offset);
        } else if code.eq_ignore_ascii_case("end reactions") {
            starts.push(offset);
            break;
        }
        offset += row.len();
    }
    assert!(starts.len() >= 2);
    let mut rows = starts
        .windows(2)
        .map(|pair| text[pair[0]..pair[1]].to_owned())
        .collect();
    edit(&mut rows);
    let mut output = text[..starts[0]].to_owned();
    output.push_str(&rows.concat());
    output.push_str(&text[*starts.last().unwrap()..]);
    fs::write(tmp.input(), output).unwrap();
}

fn observed_body_run(tmp: &Temp, labels: [&str; 2], layout: usize) -> (usize, Vec<i64>) {
    edit_rules(tmp, |rows| {
        let mut edits = rows.iter_mut().filter(|row| {
            let text = row
                .lines()
                .next()
                .unwrap()
                .split_whitespace()
                .collect::<String>();
            text.starts_with("0->") || text.ends_with("->0")
        });
        for label in labels {
            edits
                .next()
                .unwrap()
                .push_str(&format!("    observeLabel = {label}\n"));
        }
        assert!(edits.next().is_none());
    });
    let m = Model::load(tmp.input()).unwrap();
    let mut run = Simulation::new(&m, 123).unwrap();
    let cut = tmp.0.join("mid");
    run.run_to_with_cpp(3, &cut).unwrap();
    let snapshot = run.snapshot();
    assert!(snapshot.starts_with("NERDSS-RS 44 "));
    assert_eq!(
        snapshot
            .lines()
            .nth(1)
            .unwrap()
            .split_whitespace()
            .nth(1)
            .unwrap(),
        layout.to_string()
    );
    let mut native = Simulation::restore(&m, cut.join("restart.rsdat")).unwrap();
    let mut text =
        Simulation::import_cpp_with_rng(&m, cut.join("restart.dat"), cut.join("rng_state"))
            .unwrap();
    for (sim, tag) in [
        (&mut run, "full"),
        (&mut native, "native"),
        (&mut text, "text"),
    ] {
        sim.run_to_with_cpp(10, cut.join(tag)).unwrap();
    }
    assert_eq!(run.snapshot(), native.snapshot());
    let values =
        |tag: &str| fs::read_to_string(cut.join(tag).join("observables_time.dat")).unwrap();
    let data = values("full");
    assert_eq!(data, values("native"));
    assert_eq!(data, values("text"));
    let row = data
        .lines()
        .last()
        .unwrap()
        .split(',')
        .skip(1)
        .map(|v| v.parse().unwrap())
        .collect();
    (run.population(), row)
}

fn compare_reordered_population(tmp: &Temp, edit: impl FnOnce(&mut Vec<String>)) {
    let model = Model::load(tmp.input()).unwrap();
    edit_rules(tmp, edit);
    let changed = Model::load(tmp.input()).unwrap();
    let mut original = Simulation::new(&model, 123).unwrap();
    let mut reordered = Simulation::new(&changed, 123).unwrap();
    for (sim, dir) in [(&mut original, "before"), (&mut reordered, "after")] {
        sim.run_to(10, tmp.0.join(dir)).unwrap();
    }
    for file in ["copy_numbers_time.dat", "final_coords.xyz"] {
        assert_eq!(
            fs::read(tmp.0.join("before").join(file)).unwrap(),
            fs::read(tmp.0.join("after").join(file)).unwrap()
        );
    }
    let save = tmp.0.join("after/restart.rsdat");
    assert!(Simulation::restore(&model, &save).is_err());
    assert_eq!(
        Simulation::restore(&changed, &save).unwrap().snapshot(),
        reordered.snapshot()
    );
}

fn digest_bytes(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325u64, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}

fn verify_trace<'a>(
    tmp: &Temp,
    model: &'a Model,
    base: &str,
    name: &str,
    start: impl Fn() -> Simulation<'a>,
    mut verify: impl FnMut(&Simulation<'_>, &[usize]),
) {
    let mut sim = start();
    let out = tmp.0.join("out");
    let first = sim.iteration();
    let last = model.last_iteration().min(first + 10);
    sim.run_to(last, &out).unwrap();
    let xyz = fs::read_to_string(out.join("trajectory.xyz")).unwrap();
    let counts = fs::read_to_string(out.join("copy_numbers_time.dat")).unwrap();
    let reference = fs::read_to_string(Path::new(base).join(format!("{name}.trace"))).unwrap();
    let mut expected = reference.lines();
    let mut actual = counts.lines();
    assert_eq!(actual.next(), expected.next());
    // Network fixtures store the full serial run including iteration zero.
    let from_cpp = (base == NETWORK || base == sphere_pair::DIR) && first != 0;
    if from_cpp {
        for _ in 0..first {
            expected.next().unwrap();
        }
    }
    let mut split = start();
    let path = tmp.0.join("split.rsdat");
    let rows = xyz.split_inclusive('\n').collect::<Vec<_>>();
    let mut remaining = rows.as_slice();
    for step in 0..=(last - first) as usize {
        let width = 2 + remaining[0].trim().parse::<usize>().unwrap();
        let (frame, tail) = remaining.split_at(width);
        remaining = tail;
        if step > 0 {
            split.step().unwrap();
        }
        let snapshot = split.snapshot();
        let cursor = if step == 0 && !from_cpp {
            "-"
        } else {
            snapshot
                .lines()
                .nth(1)
                .unwrap()
                .split_whitespace()
                .nth(3)
                .unwrap()
        };
        let count = actual.next().unwrap();
        let expected_row = expected.next().unwrap();
        let redraw = base == slab::DIR && name.starts_with("kd") && step == 10;
        let expected_cursor = if redraw {
            assert_eq!(cursor, "281");
            "253"
        } else {
            cursor
        };
        let prefix = format!("{} {expected_cursor} {count} ", split.iteration());
        let digests = expected_row
            .strip_prefix(&prefix)
            .unwrap_or_else(|| panic!("{name} step {step}, expected {expected_row}, got {prefix}"));
        let digest = |s: &str| digest_bytes(s.as_bytes());
        let text = frame.concat();
        let (raw, normalized) = digests
            .split_once(' ')
            .map_or((digests, None), |(a, b)| (a, Some(b)));
        let hash = format!("{:016x}", digest(&text));
        if redraw {
            slab::check_redraw(frame, raw, &hash);
        } else if raw == "-" {
            assert_eq!((first, step, base), (10, 0, "tests/fixtures/add"));
        } else if hash != raw && base == localization::BASE && name == "equal-mem" {
            assert!(matches!(step, 2 | 5 | 7));
            let text = fs::read_to_string(Path::new(base).join("equal-mem-xyz.txt")).unwrap();
            let rows = text.split_inclusive('\n').collect::<Vec<_>>();
            let expected = &rows[step * 10..step * 10 + 10];
            assert_eq!(format!("{:016x}", digest(&expected.concat())), raw);
            assert_eq!(frame.len(), expected.len());
            for (index, (a, b)) in frame.iter().zip(expected).enumerate() {
                let rounded = match step {
                    2 | 5 => index >= 8,
                    7 => (2..5).contains(&index),
                    _ => false,
                };
                if !rounded {
                    assert_eq!(a, b);
                    continue;
                }
                let a = a.split_whitespace().collect::<Vec<_>>();
                let b = b.split_whitespace().collect::<Vec<_>>();
                assert_eq!(a.len(), 4);
                assert_eq!(b.len(), 4);
                assert_eq!([a[0], a[1], a[3]], [b[0], b[1], b[3]]);
                assert!(
                    (a[2].parse::<f64>().unwrap() - b[2].parse::<f64>().unwrap()).abs() <= 1.01e-6
                );
            }
        } else if hash != raw
            && (base == surface_pair::DIR
                || base == surface_network::DIR
                || base == axial_surface::DIR)
        {
            let (file, width, axes): (_, _, &[(usize, usize)]) = match (name, step) {
                ("carry4", 7) => ("carry4-7.xyz", 17, &[(13, 1)]),
                ("probe2_1", 1) => ("probe2_1-1.xyz", 17, &[(15, 3)]),
                ("probe2_2", 1) => ("probe2_2-1.xyz", 17, &[(15, 3)]),
                ("probe2_4", 1) => ("probe2_4-1.xyz", 17, &[(15, 3)]),
                ("probe1_1", 6) => ("probe1-6.xyz", 17, &[(15, 3)]),
                ("two", 10) => ("two-last.xyz", 12, &[(6, 1), (11, 2)]),
                ("carry", 8) => ("carry-8.xyz", 19, &[(2, 2), (3, 2), (5, 2)]),
                ("closure" | "chain", 10) => ("closure-last.xyz", 31, &[(30, 2)]),
                _ => panic!("{name} step {step} unexpected frame {hash}"),
            };
            let saved = fs::read_to_string(Path::new(base).join(file)).unwrap();
            assert_eq!(format!("{:016x}", digest(&saved)), raw);
            assert_eq!(frame.len(), width);
            for (i, (a, b)) in frame.iter().zip(saved.split_inclusive('\n')).enumerate() {
                let Some(&(_, axis)) = axes.iter().find(|&&(row, _)| row == i) else {
                    assert_eq!(*a, b);
                    continue;
                };
                let mut a = a.split_whitespace().collect::<Vec<_>>();
                let b = b.split_whitespace().collect::<Vec<_>>();
                assert!(
                    (a[axis].parse::<f64>().unwrap() - b[axis].parse::<f64>().unwrap()).abs()
                        <= 1.01e-6
                );
                a[axis] = b[axis];
                assert_eq!(a, b);
            }
        } else if hash != raw
            && (base == cross::DIR || base == cluster::DIR || base == binders::DIR)
        {
            check_rounded_frame(base, name, step, frame, raw);
        } else if hash != raw {
            // Only frames with negative zeros in the serial trace have
            // an additional independently computed canonical digest.
            let canonical = format!("{:016x}", digest(&text.replace(" -0.000000", "  0.000000")));
            assert_eq!(
                Some(canonical.as_str()),
                normalized,
                "{name} step {step}, got {hash}, expected {raw}"
            );
        }
        let values = count
            .split(',')
            .skip(1)
            .map(|x| x.parse::<usize>().unwrap())
            .collect::<Vec<_>>();
        verify(&split, &values);
        fs::write(&path, &snapshot).unwrap();
        split = Simulation::restore(model, &path).unwrap();
        assert_eq!(split.snapshot(), snapshot);
    }
    assert!(remaining.is_empty() && actual.next().is_none() && expected.next().is_none());
    assert_eq!(split.snapshot(), sim.snapshot());
}

#[test]
fn full_initial_population() {
    check("original", 108, 9);
}
#[test]
fn converted_state_loses_eligibility() {
    check("convert", 1, 1);
}
#[test]
fn ordinary_release_retains_eligibility() {
    check("return", 1, 1);
}
#[test]
fn initially_mixed_states() {
    check("mixed", 2, 1);
}
#[test]
fn simultaneous_releases_and_partial_conversion() {
    check("many", 4, 4);
}
#[test]
fn free_encounters_with_state() {
    check("survive", 1, 1);
}

#[test]
fn unmodified_example_resumes() {
    let tmp = Temp::new();
    let model = Model::load(Path::new(REAL).join("michaelis.inp")).unwrap();
    assert_eq!(model.last_iteration(), 19_999_999);
    let mut full = Simulation::new(&model, 123).unwrap();
    full.run_to(10, tmp.0.join("full")).unwrap();
    let mut seg = Simulation::new(&model, 123).unwrap();
    seg.run_to(4, tmp.0.join("first")).unwrap();
    let mut resumed = Simulation::restore(&model, tmp.0.join("first/restart.rsdat")).unwrap();
    resumed.run_to(10, tmp.0.join("rest")).unwrap();
    assert_eq!(full.snapshot(), resumed.snapshot());
    let ref_case = case("original");
    let short = Model::load(ref_case.input()).unwrap();
    let mut shortened = start(&short, "original");
    shortened.run_to(10, tmp.0.join("short")).unwrap();
    for file in [
        "final_coords.xyz",
        "mono_dimer_time.dat",
        "copy_numbers_time.dat",
    ] {
        let read = |dir: &str| fs::read_to_string(tmp.0.join(dir).join(file)).unwrap();
        let full = read("full");
        let short = read("short");
        if file.ends_with("xyz") {
            assert_eq!(full, short);
        } else {
            assert_eq!(full.lines().last(), short.lines().last());
        }
    }
}

#[test]
fn invalid_coupling_is_rejected_before_simulation() {
    for (old, new) in [
        ("rxnLabel = autoP", "rxnLabel = other"),
        ("coupledRxnLabel", "coupledRxn"),
        ("rate = 0.0", "rate = -0.001"),
        ("kcat = 1000000000.0", "kcat = -1"),
        ("kcat = 1000000000.0", "kcat = 0"),
        ("kcat = 1000000000.0", ""),
        ("S(ser~U) -> S(ser~P)", "S(ser~P) -> S(ser~U)"),
        ("S(ser~U) -> S(ser~P)", "S(ser~U) -> S(ser~U)"),
        ("S(ser~U) -> S(ser~P)", "S(ser~U) -> E(kin)"),
        ("S(ser~U!1)", "S(ser~P!1)"),
        ("~U", ""),
        ("onRate3Dka = 100000000.0", "onRate3DMacro = 1"),
        (
            "end reactions",
            "S(ser~U) -> S(ser~P)\nrate = 1\nend reactions",
        ),
    ] {
        let tmp = case("convert");
        tmp.replace("short.inp", old, new);
        assert!(Model::load(tmp.input()).is_err(), "{new}");
    }
}

#[test]
fn independent_point_return_changes_once_per_step_and_survives_both_formats() {
    for (label, coupled) in [("", true), ("rxnLabel = back", true), ("", false)] {
        let tmp = case("convert");
        let mut input=fs::read_to_string(tmp.input()).unwrap()
            .replace("rate = 0.0", "observeLabel = activated\n    rate = 1e10")
            .replace("end reactions",&format!(
                "S(ser~P) -> S(ser~U)\nrate = 1e10\n{label}\nobserveLabel = returned\nend reactions"));
        if !coupled {
            input = input
                .lines()
                .filter(|s| {
                    !s.contains("kcat") && !s.contains("coupledRxnLabel") && !s.contains("rxnLabel")
                })
                .collect::<Vec<_>>()
                .join("\n")
                .replace("offRatekb = 0", "offRatekb = 1000");
        }
        fs::write(tmp.input(), input).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = start(&model, "convert");
        for t in 1..=3 {
            sim.step().unwrap();
            assert_eq!(sim.particle_states().next().unwrap().1, &[t % 2]);
            assert_eq!(sim.links().count(), 0);
        }
        let mid = tmp.0.join("cut");
        sim.run_to_with_cpp(5, &mid).unwrap();
        let mut native = Simulation::restore(&model, mid.join("restart.rsdat")).unwrap();
        let mut imported =
            Simulation::import_cpp_with_rng(&model, mid.join("restart.dat"), mid.join("rng_state"))
                .unwrap();
        for (tag, run) in [
            ("full", &mut sim),
            ("native", &mut native),
            ("import", &mut imported),
        ] {
            run.run_to_with_cpp(10, mid.join(tag)).unwrap();
            let text = fs::read_to_string(mid.join(tag).join("observables_time.dat")).unwrap();
            assert!(text.lines().last().unwrap().ends_with(",5,6"), "{text}");
        }
        assert_eq!(sim.snapshot(), native.snapshot());
        assert_eq!(sim.snapshot(), imported.snapshot());
    }
}

#[test]
fn independent_point_activation_can_bind_in_the_same_step_in_both_visit_orders() {
    for reverse in [false, true] {
        let tmp = case("convert");
        let copies = if reverse {
            "E : 1\n    S : 1 (ser~P)"
        } else {
            "S : 1 (ser~P)\n    E : 1"
        };
        tmp.replace("short.inp", "S : 1 (ser~U)\n    E : 1", copies);
        tmp.replace(
            "short.inp",
            "end reactions",
            "S(ser~P) -> S(ser~U)\nrate = 1e10\nend reactions",
        );
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = start(&model, "convert");
        sim.step().unwrap();
        assert_eq!(sim.links().count(), 1);
        assert_eq!(sim.association_count(), 1);
        sim.step().unwrap();
        assert_eq!(sim.links().count(), 0);
        assert_eq!(
            sim.particle_states().nth(usize::from(reverse)).unwrap().1,
            &[1]
        );
    }
}

#[test]
fn bound_point_is_not_eligible_for_an_uncoupled_change() {
    let tmp = case("convert");
    tmp.replace(
        "short.inp",
        "end reactions",
        "S(ser~P) -> S(ser~U)\nrate = 1e10\nend reactions",
    );
    let model = Model::load(tmp.input()).unwrap();
    let mut sim = start(&model, "convert");
    sim.step().unwrap();
    assert_eq!(sim.links().count(), 1);
    sim.step().unwrap();
    assert_eq!(sim.links().count(), 0);
    assert_eq!(sim.particle_states().next().unwrap().1, &[1]);
    sim.step().unwrap();
    assert_eq!(sim.particle_states().next().unwrap().1, &[0]);
}

#[test]
fn cli_label_mismatch_creates_no_output() {
    let tmp = case("convert");
    tmp.replace("short.inp", "rxnLabel = autoP", "rxnLabel = other");
    let result = tmp
        .cmd()
        .args(["-f", "short.inp", "--until", "1"])
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("no matching state change"));
    assert!(!tmp.0.join("DATA").exists());
}

#[test]
fn reject_ineligible_bound_or_surviving_state() {
    for name in ["convert", "survive"] {
        let tmp = case(name);
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = start(&model, name);
        sim.step().unwrap();
        let saved = sim.snapshot();
        let mut rows = saved
            .lines()
            .skip(1)
            .map(str::to_string)
            .collect::<Vec<_>>();
        assert!(rows[2].ends_with(" 0"));
        rows[2].pop();
        rows[2].push('1');
        let body = rows.join("\n") + "\n";
        let hash = body.bytes().fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        });
        let path = tmp.0.join("damaged");
        fs::write(&path, format!("NERDSS-RS 4 {hash:016x}\n{body}")).unwrap();
        let error = Simulation::restore(&model, &path).err().unwrap();
        assert!(
            error.contains(if name == "convert" {
                "bond geometry"
            } else {
                "pair history"
            }),
            "{error}"
        );
    }
}

const NETWORK: &str = "tests/fixtures/network";

fn network(name: &str) {
    let tmp = Temp::new();
    let path = Path::new(NETWORK).join(name);
    let model = Model::load(path.with_extension("inp")).unwrap();
    let start = || Simulation::with_coordinates(&model, 123, path.with_extension("txt")).unwrap();
    let mut initial = None;
    verify_trace(&tmp, &model, NETWORK, name, start, |sim, counts| {
        let (free, products) = counts.split_at(counts.len() - 2);
        let mut totals = free.to_vec();
        let pairs = match name {
            "reverse" => [(0, 2), (0, 1)],
            "self" => [(0, 0), (0, 1)],
            _ => [(0, 1), (0, 2)],
        };
        for ((a, b), n) in pairs.into_iter().zip(products) {
            totals[a] += n;
            totals[b] += n;
        }
        assert_eq!(&totals, initial.get_or_insert_with(|| totals.clone()));
        assert_eq!(sim.links().count(), products.iter().sum::<usize>());
        assert_eq!(sim.complex_count() + sim.links().count(), sim.population());
        if name == "history" && sim.iteration() == 1 {
            assert_eq!(sim.snapshot().lines().nth(3 + sim.population()), Some("2"));
        }
    });
}

#[test]
fn competing_rules_use_spatial_order() {
    network("compete");
    network("reverse");
}

#[test]
fn simultaneous_distinct_products() {
    network("dual");
    network("partial");
}

#[test]
fn multiple_surviving_kernels() {
    network("history");
}

#[test]
fn spectator_and_symmetric_competition() {
    network("spectator");
    network("self");
}

#[test]
fn duplicate_unordered_pair_fails_before_output() {
    for expr in [
        "A(a) + R(r) <-> A(a!1).R(r!1)",
        "R(r) + A(a) <-> R(r!1).A(a!1)",
    ] {
        let tmp = Temp::new();
        for file in ["A.mol", "B.mol", "R.mol", "compete.inp"] {
            fs::copy(Path::new(NETWORK).join(file), tmp.0.join(file)).unwrap();
        }
        tmp.replace("compete.inp", "A(a) + B(b) <-> A(a!1).B(b!1)", expr);
        let result = tmp.cmd().args(["-f", "compete.inp"]).output().unwrap();
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains("ambiguous point pair"));
        assert!(!tmp.0.join("DATA").exists());
    }
}

#[test]
fn same_types_select_different_kernels_by_state() {
    let tmp = case("mixed");
    let input = fs::read_to_string(tmp.input()).unwrap();
    let input = input.split_once("start reactions").unwrap().0.to_owned()
        + r#"start reactions
E(kin) + S(ser~U) <-> E(kin!1).S(ser~U!1)
    sigma = 1
    onRate3Dka = 0
    offRatekb = 0
E(kin) + S(ser~P) <-> E(kin!1).S(ser~P!1)
    sigma = 1.499
    onRate3Dka = 1e9
    offRatekb = 0
end reactions
"#;
    fs::write(tmp.input(), input).unwrap();
    let model = Model::load(tmp.input()).unwrap();
    let mut sim = start(&model, "mixed");
    let out = tmp.0.join("seg");
    sim.run_to(1, &out).unwrap();
    assert_eq!(sim.links().count(), 1);
    let (a, b) = sim.links().next().unwrap();
    assert_eq!((a.particle.0, b.particle.0), (1, 2));
    let counts = fs::read_to_string(out.join("copy_numbers_time.dat")).unwrap();
    assert_eq!(counts.lines().last(), Some("1e-06,1,0,0,0,1"));
    let mut resumed = Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
    sim.step().unwrap();
    resumed.step().unwrap();
    assert_eq!(sim.snapshot(), resumed.snapshot());
}

#[test]
fn cpp_association_tables_and_resume_suffix() {
    for name in [
        "compete",
        "reverse",
        "dual",
        "history",
        "partial",
        "self",
        "spectator",
    ] {
        let tmp = Temp::new();
        let path = Path::new(NETWORK).join(name);
        let model = Model::load(path.with_extension("inp")).unwrap();
        let mut sim =
            Simulation::with_coordinates(&model, 123, path.with_extension("txt")).unwrap();
        let first = tmp.0.join("first");
        let rest = tmp.0.join("rest");
        sim.run_to(3, &first).unwrap();
        assert_eq!(sim.association_origin(), 0);
        let mut resumed = Simulation::restore(&model, first.join("restart.rsdat")).unwrap();
        assert_eq!(resumed.association_count(), sim.association_count());
        resumed.run_to(10, &rest).unwrap();
        assert!(!rest.join("event_counter_origin.txt").exists());
        for (suffix, file) in [
            ("pairs", "bound_pair_time.dat"),
            ("events", "event_counters_time.dat"),
        ] {
            let reference =
                fs::read_to_string(format!("tests/fixtures/events/{name}-{suffix}.txt")).unwrap();
            let begin = fs::read_to_string(first.join(file)).unwrap();
            assert!(reference.starts_with(&begin), "{name} {suffix} first");
            let second = fs::read_to_string(rest.join(file)).unwrap();
            let expected = if suffix == "pairs" {
                let header = reference.lines().next().unwrap();
                format!(
                    "{header}\n{}",
                    reference.split_inclusive('\n').skip(4).collect::<String>()
                )
            } else {
                reference[reference.find("time (s): 3e-07\n").unwrap()..].to_owned()
            };
            assert_eq!(second, expected, "{name} {suffix} restart");
        }
    }
}

#[test]
fn v3_counter_origin_survives_v4_restart() {
    let tmp = Temp::new();
    let path = Path::new(NETWORK).join("partial");
    let model = Model::load(path.with_extension("inp")).unwrap();
    let mut old = Simulation::restore(&model, "tests/fixtures/events/partial-v3.txt").unwrap();
    assert_eq!(old.association_count(), 0);
    assert_eq!(old.association_origin(), 3);
    let mut full = Simulation::with_coordinates(&model, 123, path.with_extension("txt")).unwrap();
    full.run_to(10, tmp.0.join("full")).unwrap();
    old.run_to(5, tmp.0.join("migrated")).unwrap();
    let mut next = Simulation::restore(&model, tmp.0.join("migrated/restart.rsdat")).unwrap();
    next.run_to(10, tmp.0.join("second")).unwrap();
    assert_eq!(
        fs::read_to_string(tmp.0.join("second/event_counter_origin.txt")).unwrap(),
        "3\n"
    );
    assert_eq!(next.association_count() + 6, full.association_count());
    let snapshot = |s: &Simulation<'_>| {
        s.snapshot()
            .lines()
            .skip(2)
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(snapshot(&next), snapshot(&full));
}

#[test]
fn impossible_association_counters_fail_even_with_updated_checksum() {
    let tmp = Temp::new();
    let path = Path::new(NETWORK).join("dual");
    let model = Model::load(path.with_extension("inp")).unwrap();
    let mut sim = Simulation::with_coordinates(&model, 123, path.with_extension("txt")).unwrap();
    sim.step().unwrap();
    let saved = sim.snapshot();
    let body = saved.split_once('\n').unwrap().1;
    let (first, rest) = body.split_once('\n').unwrap();
    let prefix = first.strip_suffix(" 0 2").unwrap();
    for invalid in ["2 0", "0 1", "0 3", "1 1"] {
        let new = format!("{prefix} {invalid}\n{rest}");
        let sum = new.bytes().fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        });
        let file = tmp.0.join("tampered");
        fs::write(&file, format!("NERDSS-RS 4 {sum:016x}\n{new}")).unwrap();
        let err = Simulation::restore(&model, file).err().unwrap();
        assert!(err.contains("association counters"), "{err}");
    }
}

mod plane {
    use super::*;
    const DIR: &str = "tests/fixtures/plane";
    const CASE: &str = "bimolecular_reversible/rev_2D";
    fn prepare(name: &str) -> Temp {
        let tmp = Temp::case(CASE);
        fs::copy(Path::new(DIR).join(format!("{name}.inp")), tmp.input()).unwrap();
        tmp
    }
    fn compare(name: &str, copies: usize, seed: u32) {
        compare_surface(name, [copies; 2], seed, false)
    }
    fn compare_surface(name: &str, copies: [usize; 2], seed: u32, mixed: bool) {
        let (dir, case) = if mixed {
            ("tests/fixtures/mixed", "bimolecular_reversible/rev_3Dto2D")
        } else {
            (DIR, CASE)
        };
        let tmp = Temp::case(case);
        fs::copy(Path::new(dir).join(format!("{name}.inp")), tmp.input()).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        assert_eq!(model.is_planar(), !mixed);
        assert_eq!(model.is_mixed(), mixed);
        verify_trace(
            &tmp,
            &model,
            dir,
            name,
            || {
                if name == "population" {
                    Simulation::new(&model, seed)
                } else {
                    Simulation::with_coordinates(
                        &model,
                        seed,
                        Path::new(dir).join(format!("{name}.txt")),
                    )
                }
                .unwrap()
            },
            |sim, values| {
                let [a, b, bound]: [usize; 3] = values.try_into().unwrap();
                assert_eq!([a + bound, b + bound], copies);
                assert_eq!(sim.links().count(), bound);
                let z = if mixed { "-500" } else { "-5" };
                let snapshot = sim.snapshot();
                let mut rows = snapshot.lines().skip(3);
                for (i, &n) in copies.iter().enumerate() {
                    for _ in 0..n {
                        let mut fields = rows.next().unwrap().split_whitespace();
                        assert_eq!(fields.nth(1).unwrap().parse::<usize>().unwrap(), i);
                        if !mixed || i == 1 {
                            assert_eq!(fields.nth(2), Some(z));
                        }
                    }
                }
            },
        );
        for (table, suffix) in [
            ("bound_pair_time.dat", "pairs"),
            ("event_counters_time.dat", "events"),
        ] {
            assert_eq!(
                fs::read(tmp.0.join("out").join(table)).unwrap(),
                fs::read(Path::new(dir).join(format!("{name}-{suffix}.txt"))).unwrap()
            );
        }
    }

    #[test]
    fn mixed_contact_and_motion() {
        for name in ["normal", "oblique", "weak", "cycle"] {
            compare_surface(name, [1; 2], 123, true)
        }
    }
    #[test]
    #[ignore = "full population on PBS"]
    fn mixed_population() {
        compare_surface("population", [850, 3000], 123, true)
    }
    #[test]
    fn a_membrane_spectator_does_not_reclassify_a_bulk_homodimer() {
        let t = Temp::case("bimolecular_reversible/rev_3Dto2D");
        for (old, new) in [
            ("A : 850", "A : 2"),
            ("M : 3000", "M : 1"),
            (
                "A(a) + M(r) <-> A(a!1).M(r!1)",
                "A(a) + A(a) <-> A(a!1).A(a!1)",
            ),
        ] {
            t.replace("short.inp", old, new);
        }
        let model = Model::load(t.input()).unwrap();
        let positions = t.0.join("coords.txt");
        fs::write(
            &positions,
            concat!(
                "ATOM      1 COM    A     1      -1.000   0.000   0.000\n",
                "ATOM      2 COM    A     2       1.000   0.000   0.000\n",
                "ATOM      3 COM    M     3       0.000   0.000-500.000\n"
            ),
        )
        .unwrap();
        let mut sim = (1..=128)
            .find_map(|seed| {
                let mut s = Simulation::with_coordinates(&model, seed, &positions).unwrap();
                s.step().unwrap();
                (s.association_count() == 1).then_some(s)
            })
            .expect("soluble pair can bind");
        assert_eq!(sim.point_association_counts(), Some([1, 0, 0]));
        let out = t.0.join("bound");
        sim.run_to_with_cpp(1, &out).unwrap();
        assert!(sim.snapshot().starts_with("NERDSS-RS 4 "));
        let mut other =
            Simulation::import_cpp_with_rng(&model, out.join("restart.dat"), out.join("rng_state"))
                .unwrap();
        assert_eq!(other.snapshot(), sim.snapshot());
        other.step().unwrap();
        sim.step().unwrap();
        assert_eq!(other.snapshot(), sim.snapshot());
    }

    #[test]
    fn mixed_input_guards() {
        for (old, new) in [
            (
                "onRate3Dka",
                "length3Dto2D = 4
    onRate3Dka",
            ),
            ("onRate3Dka = 242.41", "onRate3DMacro = 0.1"),
        ] {
            let t = Temp::case("bimolecular_reversible/rev_3Dto2D");
            t.replace("short.inp", old, new);
            if new.contains("Macro") {
                t.replace("short.inp", "offRatekb", "offRateMacro");
            }
            assert!(Model::load(t.input()).is_err());
        }
    }
    const BRIDGE: &str = "tests/fixtures/serial_plane_pairs";

    #[test]
    fn serial_surface_pairs_restore_bound_and_free_states() {
        for (key, case, seed) in [
            ("plane", CASE, 1),
            ("mixed", "bimolecular_reversible/rev_3Dto2D", 123),
        ] {
            let tmp = Temp::case(case);
            let dir = Path::new("tests/fixtures").join(key);
            fs::copy(dir.join("cycle.inp"), tmp.input()).unwrap();
            let model = Model::load(tmp.input()).unwrap();
            let mut control =
                Simulation::with_coordinates(&model, seed, dir.join("cycle.txt")).unwrap();
            let out = tmp.0.join("out");
            control.run_to_with_cpp(10, &out).unwrap();
            for i in 1..=10 {
                let path = out.join("RESTARTS");
                let mut replay = Simulation::import_cpp_with_rng(
                    &model,
                    path.join(format!("restart{i}.dat")),
                    path.join(format!("rng_state{i}")),
                )
                .unwrap();
                for _ in i..10 {
                    replay.step().unwrap();
                }
                assert_eq!(control.snapshot(), replay.snapshot());
            }
            for i in [1, 2] {
                let path = Path::new(BRIDGE).join(format!("{key}-{i}"));
                let mut sim = Simulation::import_cpp_with_rng(
                    &model,
                    path.with_extension("txt"),
                    path.with_extension("bin"),
                )
                .unwrap();
                assert_eq!(sim.links().count(), 2 - i);
                let resumed = tmp.0.join(format!("resumed{i}"));
                sim.run_to_with_cpp(10, &resumed).unwrap();
                for file in ["rng_state", "final_coords.xyz"] {
                    assert_eq!(
                        fs::read(resumed.join(file)).unwrap(),
                        fs::read(out.join(file)).unwrap()
                    );
                }
            }
        }
    }

    #[test]
    fn planar_conversion_length_and_live_encounter_survive_export() {
        let tmp = prepare("contact");
        tmp.replace(
            "short.inp",
            "onRate3Dka = 400.0",
            "length3Dto2D = 8\n    onRate3Dka = 40.0",
        );
        let model = Model::load(tmp.input()).unwrap();
        let coords = Path::new(DIR).join("contact.txt");
        let mut sim = Simulation::with_coordinates(&model, 123, coords).unwrap();
        let out = tmp.0.join("out");
        sim.run_to_with_cpp(1, &out).unwrap();
        assert_eq!(sim.links().count(), 0);
        let file = out.join("restart.dat");
        let text = fs::read_to_string(&file).unwrap();
        assert!(text.contains("\n8\n"));
        let mut imported =
            Simulation::import_cpp_with_rng(&model, &file, out.join("rng_state")).unwrap();
        assert_eq!(sim.snapshot(), imported.snapshot());
        sim.step().unwrap();
        imported.step().unwrap();
        assert_eq!(sim.snapshot(), imported.snapshot());
        fs::write(&file, text.replacen("\n8\n", "\n4\n", 1)).unwrap();
        assert!(Simulation::import_cpp(&model, file, 123)
            .err()
            .unwrap()
            .contains("conversion length"));
    }

    #[test]
    fn only_captured_planar_contacts_can_have_negative_serial_survival() {
        // Give the two-slot fixture the reweighting from population step
        // 95. The bound slot retains the prior distance for one step.
        let tmp = prepare("cycle");
        let m = Model::load(tmp.input()).unwrap();
        let original = Path::new(BRIDGE).join("plane-1.txt");
        let expected = Simulation::import_cpp(&m, &original, 1).unwrap().snapshot();
        let raw = fs::read_to_string(&original).unwrap();
        let file = tmp.0.join("edited.dat");
        let prior =
            "1 1\n1 0\n1 0\n1 1.80988695172285263268\n1 -0.01963897260110525345\n1 2.03636341758890138109\n";
        let before = concat!(
            "1 1\n1 0\n1 0\n1 1.00000000000000000000\n",
            "1 0.40760312721463598518\n1 2.00000000000000000000\n"
        );
        let record = raw.replacen(before, prior, 1);
        assert_ne!(raw, record);
        fs::write(&file, &record).unwrap();
        assert_eq!(
            Simulation::import_cpp(&m, &file, 1).unwrap().snapshot(),
            expected
        );
        for invalid in [
            record.replace("-0.01963897260110525345", "-0.08"),
            record.replace("-0.01963897260110525345", "0"),
            record.replace("1.80988695172285263268", "-1"),
            record.replace("2.03636341758890138109", "20"),
        ] {
            assert_ne!(invalid, record);
            fs::write(&file, invalid).unwrap();
            assert!(Simulation::import_cpp(&m, &file, 1).is_err());
        }
        let free = fs::read_to_string(Path::new(BRIDGE).join("plane-2.txt")).unwrap();
        let bad = free.replacen(
            "\n0\n0\n0\n0\n0\n0\n1 0 1 1 ",
            &format!("\n{prior}1 0 1 1 "),
            1,
        );
        assert_ne!(bad, free);
        fs::write(&file, bad).unwrap();
        assert!(Simulation::import_cpp(&m, &file, 1).is_err());
    }

    #[test]
    fn malformed_surface_pair_restart_is_rejected() {
        let tmp = prepare("cycle");
        let model = Model::load(tmp.input()).unwrap();
        let source = fs::read_to_string(Path::new(BRIDGE).join("plane-1.txt")).unwrap();
        let file = tmp.0.join("restart.dat");
        for (before, after) in [
            ("numLipids = 2", "numLipids = 1"),
            ("implicitLipidsParams = 0 1", "implicitLipidsParams = 0 0"),
            ("\n1 0 0 1 0 0 500", "\n0 0 0 1 0 0 500"),
            (
                "0.00010000000000000000 1 0 0 0 0\n",
                "0.00010000000000000000 0 0 0 0 0\n",
            ),
            ("\n0 0 1\n0\n", "\n0 0 0\n0\n"),
            (
                "1.00000000000000000000 1.00000000000000000000 0.00000000000000000000\n",
                "1 1 1\n",
            ),
            ("0.40760312721463598518", "0.401"),
            ("\n4.00000000000000000000\n", "\n4.1\n"),
            ("0 1 20\n0 0", "0 1 20\n1 0"),
        ] {
            assert!(source.contains(before), "{before}");
            fs::write(&file, source.replacen(before, after, 1)).unwrap();
            assert!(
                Simulation::import_cpp(&model, &file, 1).is_err(),
                "{before}"
            );
        }
    }

    #[test]
    fn planar_contact_and_bound_motion() {
        compare("contact", 1, 123);
    }
    #[test]
    fn planar_release_and_rebinding() {
        compare("cycle", 1, 1);
    }
    #[test]
    #[ignore = "full population on PBS"]
    fn planar_population() {
        compare("population", 800, 123);
    }
    #[test]
    #[ignore = "original planar population, seed 1, on PBS"]
    fn certain_contact_across_a_planar_restart() {
        use nerdss_rs::Endpoint;
        let dir = Temp::new();
        let m = Model::load(
            Path::new("../sample_inputs/VALIDATE_SUITE")
                .join(CASE)
                .join("parms2D.inp"),
        )
        .unwrap();
        let mut continuous = Simulation::new(&m, 1).unwrap();
        for _ in 0..94 {
            continuous.step().unwrap();
        }
        assert_eq!(continuous.links().count(), 96);
        let checkpoint = dir.0.join("before.rsdat");
        fs::write(&checkpoint, continuous.snapshot()).unwrap();
        let mut resumed = Simulation::restore(&m, checkpoint).unwrap();
        for sim in [&mut continuous, &mut resumed] {
            sim.step().unwrap();
            assert_eq!(sim.links().count(), 98);
            assert_eq!(
                sim.partner(Endpoint::new(584, 0)),
                Some(Endpoint::new(1298, 0))
            );
            while sim.iteration() < 200 {
                sim.step().unwrap();
            }
            assert_eq!(sim.links().count(), 137);
        }
        assert_eq!(continuous.snapshot(), resumed.snapshot());
    }
    #[test]
    fn reject_wrong_plane_and_invalid_rates() {
        let tmp = prepare("contact");
        let model = Model::load(tmp.input()).unwrap();
        let file = tmp.0.join("start.txt");
        fs::write(
            &file,
            fs::read_to_string(Path::new(DIR).join("contact.txt"))
                .unwrap()
                .replace("-5.000", "-4.000"),
        )
        .unwrap();
        assert!(Simulation::with_coordinates(&model, 123, file)
            .err()
            .unwrap()
            .contains("membrane plane"));
        for (file, old, new) in [
            (
                "short.inp",
                "onRate3Dka",
                "length3Dto2D = 0\n    onRate3Dka",
            ),
            ("short.inp", "onRate3Dka", "onRate3DMacro"),
            ("A.mol", "true", "maybe"),
            ("A.mol", "2.0,2.0,0.0", "2.0,2.0,1.0"),
            ("A.mol", "2.0,2.0,0.0", "2.0,3.0,0.0"),
        ] {
            let t = prepare("contact");
            t.replace(file, old, new);
            assert!(Model::load(t.input()).is_err());
        }
    }
}

mod assembly {
    use super::*;
    const BASE: &str = "tests/fixtures/sites";
    const SERIAL: &str = "tests/fixtures/serial_assembly";

    fn typed_model(tmp: &Temp) -> Model {
        fs::copy("tests/fixtures/trimers/intrinsic-cycle.inp", tmp.input()).unwrap();
        Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap()
    }

    fn conditional_model(tmp: &Temp) -> Model {
        fs::copy("tests/fixtures/trimers/conditional-join.inp", tmp.input()).unwrap();
        Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap()
    }

    #[test]
    fn conditional_restart_recovers_pre_join_rate_and_mobility() {
        let tmp = Temp::case("trimer");
        let model = conditional_model(&tmp);
        let base = Path::new(SERIAL);
        // A+B join before A+C visit their next encounter. Replacing the
        // pre-join rate of 1 with the occupied rate of 1e7 changes step 2.
        let mut original = Simulation::import_cpp_with_rng(
            &model,
            base.join("conditional-1.txt"),
            base.join("conditional-1.bin"),
        )
        .unwrap();
        let mut fresh = Simulation::with_coordinates(
            &model,
            123,
            "tests/fixtures/trimers/conditional-join.txt",
        )
        .unwrap();
        let save = tmp.0.join("save");
        original.run_to_with_cpp(1, &save).unwrap();
        fresh.step().unwrap();
        let native = Simulation::restore(&model, save.join("restart.rsdat")).unwrap();
        assert!(native.snapshot() == original.snapshot());
        let converted = Simulation::import_cpp_with_rng(
            &model,
            save.join("restart.dat"),
            save.join("rng_state"),
        )
        .unwrap();
        for (mode, mut sim) in [
            ("fresh", fresh),
            ("stock", original),
            ("native", native),
            ("converted", converted),
        ] {
            let out = tmp.0.join(mode);
            assert_eq!(sim.links().count(), 1);
            sim.run_to_with_cpp(2, &out).unwrap();
            assert_eq!(sim.links().count(), 1, "{mode}");
            assert!(
                fs::read(out.join("rng_state")).unwrap()
                    == fs::read(base.join("conditional-next.bin")).unwrap(),
                "{mode}"
            );
            let frame = fs::read_to_string(out.join("final_coords.xyz")).unwrap();
            assert_eq!(
                frame.splitn(3, '\n').nth(2).unwrap(),
                fs::read_to_string(base.join("conditional-next.txt")).unwrap(),
                "{mode}"
            );
        }
    }

    #[test]
    fn conditional_restart_rejects_corrupt_rates_and_auxiliary_sites() {
        let tmp = Temp::case("trimer");
        let model = conditional_model(&tmp);
        let text = fs::read_to_string(Path::new(SERIAL).join("conditional-1.txt")).unwrap();
        let bad = tmp.0.join("bad.dat");
        let (prefix, records) = text.split_once("#Reactions").unwrap();
        for (from, to, reverse) in [
            ("0 a2 1 1 \0 0", "0 a2 1 1 \0 1", false),
            ("1 b1 2 0 \0 1", "1 b1 3 0 \0 1", false),
            ("2 c1 4 0 \0 1", "2 c1 4 0 \0 0", true),
            ("0 a1 0 0 \0 1", "0 a1 0 1 \0 1", true),
            (
                "10000000.00000000000000000000\n2\n1\n0 a1",
                "20000000.00000000000000000000\n2\n1\n0 a1",
                false,
            ),
            (
                "0.00000000000000000000\n2\n1\n2 c1",
                "1.00000000000000000000\n2\n1\n2 c1",
                true,
            ),
        ] {
            let mut changed = records.to_owned();
            let i = if reverse {
                records.rfind(from)
            } else {
                records.find(from)
            }
            .unwrap();
            changed.replace_range(i..i + from.len(), to);
            fs::write(&bad, format!("{prefix}#Reactions{changed}")).unwrap();
            let error = Simulation::import_cpp(&model, &bad, 123).err().unwrap();
            assert!(error.contains("binary reaction mismatch"), "{error}");
        }
    }

    #[test]
    fn stateful_competition_tracks_the_correct_partner_in_a_sphere() {
        use nerdss_rs::Endpoint;
        for (gate, activate, expected) in [
            (['U', 'U'], false, Some((1, 1))),
            (['U', 'P'], false, Some((2, 0))),
            (['P', 'U'], false, Some((1, 1))),
            (['P', 'P'], false, None),
            (['P', 'U'], true, Some((2, 0))),
            (['U', 'P'], true, Some((1, 1))),
        ] {
            let tmp = Temp::case("hetTrimer");
            let name = tmp.0.join("A.mol");
            let template = fs::read_to_string(&name).unwrap();
            fs::write(
                name,
                format!("{template}\nstate = a1~U~P\nstate = a2~U~P\n"),
            )
            .unwrap();
            let text = include_str!("fixtures/trimers/shared-cycle.inp")
                .replace(
                    "WaterBox = [321.47, 321.47, 321.47]",
                    "isSphere = true\n    sphereR = 100",
                )
                .replace("A : 1", "A : 1(a1~U,a2~U)");
            let text = if activate {
                text.replace(
                    "end reactions",
                    "A(a1~U) -> A(a1~P)\n    rate = 1e10\nend reactions",
                )
            } else {
                text
            };
            let (first, second) = text.split_once("    A(a1) + B").unwrap();
            let specify = |part: &str, label| {
                part.replace("A(a1)", &format!("A(a1~{label})"))
                    .replace("A(a1!1)", &format!("A(a1~{label}!1)"))
            };
            fs::write(
                tmp.input(),
                specify(first, gate[0]) + &specify(&format!("    A(a1) + B{second}"), gate[1]),
            )
            .unwrap();
            let model = Model::load(tmp.input())
                .unwrap()
                .with_serial_neighbors()
                .unwrap();
            let mut sim =
                Simulation::with_coordinates(&model, 123, "tests/fixtures/trimers/shared-both.txt")
                    .unwrap();
            let dir = tmp.0.join("step1");
            sim.run_to_with_cpp(1, &dir).unwrap();
            let links: Vec<_> = expected
                .into_iter()
                .map(|(p, s)| (Endpoint::new(0, 0), Endpoint::new(p, s)))
                .collect();
            let native = Simulation::restore(&model, dir.join("restart.rsdat")).unwrap();
            let serial = Simulation::import_cpp_with_rng(
                &model,
                dir.join("restart.dat"),
                dir.join("rng_state"),
            )
            .unwrap();
            for mut run in [sim, native, serial] {
                assert_eq!(run.links().collect::<Vec<_>>(), links, "{gate:?}");
                run.step().unwrap();
                assert_eq!(run.links().count(), 0);
            }
        }
    }

    #[test]
    fn add_two_site_competitors_to_a_bound_parent() {
        let tmp = Temp::case("hetTrimer");
        let text = include_str!("fixtures/trimers/shared-cycle.inp")
            .replace("offRatekb = 1e9", "offRatekb = 0");
        let (_, tail) = text.split_once("    A(a1) + B").unwrap();
        fs::write(tmp.input(), &text).unwrap();
        let coords = Path::new("tests/fixtures/trimers/shared-both.txt");
        let mol = fs::read_to_string(tmp.0.join("B.mol")).unwrap();
        fs::write(tmp.0.join("E.mol"), mol.replace("Name = B", "Name = E")).unwrap();
        let added = tmp.0.join("add.inp");
        let body =
            format!("start molecules\n E : 2\nend molecules\nstart reactions\n    A(a1) + B{tail}")
                .replace("B(", "E(");
        fs::write(&added, &body).unwrap();
        let base = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut start = Simulation::with_coordinates(&base, 123, coords).unwrap();
        let dir = tmp.0.join("parent");
        start.run_to_with_cpp(1, &dir).unwrap();
        assert_eq!(start.links().count(), 1);
        let expanded = Model::load_with_add(tmp.input(), &added)
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut expanded_run = Simulation::restore(&expanded, dir.join("restart.rsdat")).unwrap();
        assert_eq!(expanded_run.population(), 5);
        assert_eq!(
            expanded_run.links().collect::<Vec<_>>(),
            start.links().collect::<Vec<_>>()
        );
        let first = tmp.0.join("first");
        expanded_run.run_to_with_cpp(3, &first).unwrap();
        let mut imported = Simulation::import_cpp_with_rng(
            &expanded,
            dir.join("restart.dat"),
            dir.join("rng_state"),
        )
        .unwrap();
        let other = tmp.0.join("imported");
        imported.run_to_with_cpp(3, &other).unwrap();
        for file in [
            "final_coords.xyz",
            "transition_matrix_time.dat",
            "rng_state",
        ] {
            assert!(
                fs::read(first.join(file)).unwrap() == fs::read(other.join(file)).unwrap(),
                "{file}"
            );
        }
        let again = tmp.0.join("again.inp");
        let mol = fs::read_to_string(tmp.0.join("B.mol"))
            .unwrap()
            .replace("Name = B", "Name = D");
        fs::write(tmp.0.join("D.mol"), mol).unwrap();
        fs::write(&again, body.replace("E :", "D :").replace("E(", "D(")).unwrap();
        let twice = Model::load_with_additions(tmp.input(), &[&added, &again])
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let resumed = Simulation::restore(&twice, first.join("restart.rsdat")).unwrap();
        let returned = Simulation::import_cpp_with_rng(
            &twice,
            first.join("restart.dat"),
            first.join("rng_state"),
        )
        .unwrap();
        for mut run in [resumed, returned] {
            assert_eq!(run.population(), 7);
            run.step().unwrap();
            assert_eq!(run.links().count(), 1);
        }
        // Replaying a prefix adds each declared batch exactly once.
        let mut direct = Simulation::restore(&twice, dir.join("restart.rsdat")).unwrap();
        assert_eq!(direct.population(), 7);
        let out = tmp.0.join("both");
        direct.run_to(3, &out).unwrap();
        assert_eq!(
            Simulation::restore(&twice, out.join("restart.rsdat"))
                .unwrap()
                .population(),
            7
        );
        assert!(Simulation::restore(&expanded, out.join("restart.rsdat")).is_err());
        fs::write(&added, body.replace("E(b2", "C(c1")).unwrap();
        assert!(Model::load_with_add(tmp.input(), added).is_err());
    }

    fn shared_model(tmp: &Temp) -> Model {
        fs::copy("tests/fixtures/trimers/shared-cycle.inp", tmp.input()).unwrap();
        Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap()
    }

    #[test]
    fn shared_site_rejects_swapped_partners_and_inconsistent_product_ids() {
        let tmp = Temp::case("hetTrimer");
        let model = shared_model(&tmp);
        let original = fs::read_to_string(Path::new(SERIAL).join("shared-both-1.txt")).unwrap();
        let bad = tmp.0.join("bad.dat");
        let (head, molecules) = original.split_once("#All Molecules").unwrap();
        let reject = |data: String, reason: &str| {
            assert!(data != original);
            fs::write(&bad, data).unwrap();
            let error = Simulation::import_cpp(&model, &bad, 123).err().unwrap();
            assert!(error.contains(reason), "{error}");
        };
        // The C+A product was declared first. C's species number follows B's.
        for changed in ["2 4 3\n2 0 1", "2 3 4\n2 1 0", "1 4\n1 0"] {
            reject(
                original.replacen("2 3 4\n2 0 1", changed, 1),
                "template site partners",
            );
        }
        for (from, to, reason) in [
            ("6 0 0 0 \0 1", "7 0 0 0 \0 1", "site partner"),
            ("\n2 0 0\n1 1 0", "\n2 0 1\n1 1 0", "site partner"),
            ("\n2 0 0\n1 1 0", "\n2 1 0\n1 1 0", "reciprocal"),
            ("\n0 0 0\n5 1 2", "\n0 1 0\n5 1 2", "reciprocal"),
            ("\n1\n 2\n0\n\n", "\n0\n\n1\n 2\n", "reciprocal"),
        ] {
            reject(
                format!("{head}#All Molecules{}", molecules.replacen(from, to, 1)),
                reason,
            );
        }
        // Even a locally consistent substitution of the competing product
        // must agree with the reciprocal site and per-product sampling list.
        let swapped = molecules
            .replacen("6 0 0 0 \0 1", "7 0 0 0 \0 1", 1)
            .replacen("\n2 0 0\n1 1 0", "\n2 0 1\n1 1 0", 1);
        reject(format!("{head}#All Molecules{swapped}"), "reciprocal");
    }

    #[test]
    fn serial_distinct_products_keep_clocks_and_release_order() {
        use nerdss_rs::Endpoint;
        use std::path::PathBuf;
        let base = Path::new(SERIAL);
        for (name, first, second) in [
            ("ac", Endpoint::new(0, 1), Endpoint::new(2, 0)),
            // The C+B product lists the higher slot first in the C++ sampling list.
            ("cb", Endpoint::new(1, 0), Endpoint::new(2, 1)),
            ("shared-ab", Endpoint::new(0, 0), Endpoint::new(1, 1)),
            ("shared-both", Endpoint::new(0, 0), Endpoint::new(2, 0)),
        ] {
            let tmp = Temp::case("hetTrimer");
            let (model, coords) = match name {
                "shared-ab" => (
                    shared_model(&tmp),
                    PathBuf::from("tests/fixtures/trimers/intrinsic-cycle.txt"),
                ),
                "shared-both" => (
                    shared_model(&tmp),
                    PathBuf::from("tests/fixtures/trimers/shared-both.txt"),
                ),
                _ => (typed_model(&tmp), base.join(format!("{name}-start.txt"))),
            };
            let mut original = Simulation::import_cpp_with_rng(
                &model,
                base.join(format!("{name}-1.txt")),
                base.join(format!("{name}-1.bin")),
            )
            .unwrap();
            assert_eq!(original.links().collect::<Vec<_>>(), [(first, second)]);
            let save = tmp.0.join("save");
            original.run_to_with_cpp(1, &save).unwrap();
            let native = Simulation::restore(&model, save.join("restart.rsdat")).unwrap();
            let converted = Simulation::import_cpp_with_rng(
                &model,
                save.join("restart.dat"),
                save.join("rng_state"),
            )
            .unwrap();
            let mut control = Simulation::with_coordinates(&model, 123, &coords).unwrap();
            control.step().unwrap();
            assert_eq!(control.links().collect::<Vec<_>>(), [(first, second)]);
            let fresh = tmp.0.join("fresh");
            control.run_to_with_cpp(2, &fresh).unwrap();
            let expected = fs::read_to_string(fresh.join("transition_matrix_time.dat")).unwrap();
            for (mode, mut sim) in [
                ("original", original),
                ("native", native),
                ("converted", converted),
            ] {
                let out = tmp.0.join(mode);
                sim.run_to_with_cpp(2, &out).unwrap();
                assert_eq!(sim.links().count(), 0);
                let xyz = fs::read_to_string(out.join("final_coords.xyz")).unwrap();
                assert_eq!(
                    xyz.splitn(3, '\n').nth(2).unwrap(),
                    fs::read_to_string(base.join(format!("{name}-next.txt"))).unwrap()
                );
                assert!(
                    fs::read(out.join("rng_state")).unwrap()
                        == fs::read(base.join(format!("{name}-next.bin"))).unwrap()
                );
                assert!(
                    fs::read_to_string(out.join("transition_matrix_time.dat")).unwrap() == expected,
                    "{name} {mode}"
                );
            }
        }
    }

    #[test]
    fn reject_damaged_serial_products_and_transitions() {
        let tmp = Temp::case("hetTrimer");
        let model = typed_model(&tmp);
        let original = fs::read_to_string(Path::new(SERIAL).join("cb-1.txt")).unwrap();
        let file = tmp.0.join("bad.dat");
        for (from, to) in [
            ("8 0 1 0 \0 1", "7 0 1 0 \0 1"),
            ("8 1 2 0 \0 1", "8 1 1 0 \0 1"),
            ("\n1 0 1 1 283", "\n1 0 1 2 283"),
            ("\n3 0 1 1\n3 0 0 0", "\n3 1 0 1\n3 0 0 0"),
            ("\n3 0 1 1\n3 0 0 0", "\n3 0 1 1\n3 0 0 2"),
            ("\n3 0 1 0\n#Mol", "\n3 0 2 0\n#Mol"),
            ("1 0.00000030000000000000", "1 0.00000031000000000000"),
            ("\n 2 0 0 0 0 0 0", "\n 100 0 0 0 0 0 0"),
            ("\n0\n\n1\n 2\n", "\n0\n\n1\n 1\n"),
        ] {
            let damaged = original.replacen(from, to, 1);
            assert!(damaged != original, "missing {from}");
            fs::write(&file, damaged).unwrap();
            assert!(
                Simulation::import_cpp(&model, &file, 123).is_err(),
                "{from}"
            );
        }
    }

    #[test]
    fn serial_growth_survives_native_and_serial_reload() {
        // A split immediately after a join, simultaneous growth on
        // both ends and rejection by a third molecule's site.
        for (seed, step) in [(1, 87), (17, 12), (123, 164)] {
            let tmp = Temp::case("hexamer");
            let base = Path::new(SERIAL);
            fs::copy(base.join("growth.inp"), tmp.input()).unwrap();
            let model = Model::load(tmp.input())
                .unwrap()
                .with_serial_neighbors()
                .unwrap();
            let name = format!("growth-{seed}-{step}");
            let mut original = Simulation::import_cpp_with_rng(
                &model,
                base.join(format!("{name}.txt")),
                base.join(format!("{name}.bin")),
            )
            .unwrap();
            let checkpoint = tmp.0.join("start");
            original.run_to_with_cpp(step, &checkpoint).unwrap();
            let native = Simulation::restore(&model, checkpoint.join("restart.rsdat")).unwrap();
            assert_eq!(native.snapshot(), original.snapshot());
            let converted = Simulation::import_cpp_with_rng(
                &model,
                checkpoint.join("restart.dat"),
                checkpoint.join("rng_state"),
            )
            .unwrap();
            for (mode, mut sim) in [
                ("original", original),
                ("native", native),
                ("converted", converted),
            ] {
                let out = tmp.0.join(mode);
                sim.run_to_with_cpp(step + 1, &out).unwrap();
                let frame = fs::read_to_string(out.join("final_coords.xyz")).unwrap();
                assert_eq!(
                    frame.splitn(3, '\n').nth(2).unwrap(),
                    fs::read_to_string(base.join(format!("{name}-next.txt"))).unwrap(),
                    "{name} {mode}"
                );
                assert!(
                    fs::read(out.join("rng_state")).unwrap()
                        == fs::read(base.join(format!("{name}-next.bin"))).unwrap(),
                    "{name} {mode}"
                );
            }
        }
    }

    #[test]
    fn serial_two_site_capture_release_and_sampling_order() {
        for template in ["homoTrimer", "hexamer"] {
            let tmp = Temp::case(template);
            let path = Path::new(BASE).join(format!("{template}-cycle"));
            fs::copy(path.with_extension("inp"), tmp.input()).unwrap();
            let model = Model::load(tmp.input()).unwrap();
            let mut control =
                Simulation::with_coordinates(&model, 123, path.with_extension("txt")).unwrap();
            let out = tmp.0.join("direct");
            control.run_to_with_cpp(10, &out).unwrap();
            for i in 1..=10 {
                let dir = out.join("RESTARTS");
                let mut resumed = Simulation::import_cpp_with_rng(
                    &model,
                    dir.join(format!("restart{i}.dat")),
                    dir.join(format!("rng_state{i}")),
                )
                .unwrap();
                assert_eq!(resumed.links().count(), i % 2);
                assert_eq!(resumed.complex_count(), 2 - i % 2);
                let dest = tmp.0.join(format!("scheduled{i}"));
                resumed.run_to_with_cpp(10, &dest).unwrap();
                for name in ["rng_state", "final_coords.xyz"] {
                    assert_eq!(
                        fs::read(dest.join(name)).unwrap(),
                        fs::read(out.join(name)).unwrap(),
                        "{template} {i} {name}"
                    );
                }
            }
            for i in [1, 2] {
                let pair = Path::new(SERIAL).join(format!("{template}-{i}"));
                let mut imported = Simulation::import_cpp_with_rng(
                    &model,
                    pair.with_extension("txt"),
                    pair.with_extension("bin"),
                )
                .unwrap();
                assert_eq!(imported.association_count(), 1);
                assert_eq!(imported.links().count(), 2 - i);
                for (a, b) in imported.links() {
                    assert_ne!(a.site, b.site);
                    assert_eq!(imported.partner(b), Some(a));
                    assert_eq!(a.site, usize::from(template == "homoTrimer"));
                }
                let native = tmp.0.join("native.rsdat");
                fs::write(&native, imported.snapshot()).unwrap();
                let restored = Simulation::restore(&model, &native).unwrap();
                assert_eq!(restored.snapshot(), imported.snapshot());
                let dest = tmp.0.join(format!("cpp{i}"));
                imported.run_to_with_cpp(10, &dest).unwrap();
                for name in ["rng_state", "final_coords.xyz"] {
                    assert_eq!(
                        fs::read(dest.join(name)).unwrap(),
                        fs::read(out.join(name)).unwrap(),
                        "{template} {i} {name}"
                    );
                }
            }
        }
    }

    #[test]
    fn reject_damaged_serial_assembly() {
        let tmp = Temp::case("homoTrimer");
        fs::copy(Path::new(BASE).join("homoTrimer-cycle.inp"), tmp.input()).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let original = fs::read_to_string(Path::new(SERIAL).join("homoTrimer-1.txt")).unwrap();
        let file = tmp.0.join("damaged.dat");
        for (from, to) in [
            ("\n1 0\n1 1\n1 1\n2\n", "\n1 1\n1 1\n1 1\n2\n"),
            ("2 1 0 0 \0 1", "2 1 0 0 \0 0"),
            ("\n1 0 0\n2 1 1\n", "\n1 1 0\n2 1 1\n"),
            ("\n2 1 0\n1 2\n1 0\n", "\n2 0 0\n1 2\n1 0\n"),
            ("0.234033919", "1.234033919"),
            ("0.234033919", "0.334033919"),
            ("-0.10813085", "-0.11813085"),
            ("3.4622342", "4.4622342"),
            ("-1.199948526", "-2.199948526"),
            ("0 0 0 0 0 0 0 1 20", "0 0 0 0 0 0 0 0 20"),
            ("10000000.00000000", "90000000.00000000"),
            ("\n0\n\n0\n\n1\n 1\n", "\n0\n\n0\n\n1\n 0\n"),
        ] {
            let changed = original.replacen(from, to, 1);
            assert_ne!(original, changed, "missing token {from}");
            fs::write(&file, changed).unwrap();
            assert!(
                Simulation::import_cpp(&model, &file, 123).is_err(),
                "{from}"
            );
        }
    }

    fn three_body(tmp: &Temp, flag: bool) -> Model {
        let source =
            fs::read_to_string(format!("tests/fixtures/bound_volume/third-{flag}.inp")).unwrap();
        fs::write(tmp.input(), source.replace("nItr = 11", "nItr = 51")).unwrap();
        Model::load(tmp.input()).unwrap()
    }

    #[test]
    fn serial_chain_and_ring_keep_bond_order_and_loop_counts() {
        for (flag, seed, joined) in [(false, 22, 4), (true, 7, 7)] {
            let tmp = Temp::case("homoTrimer");
            let model = three_body(&tmp, flag);
            for step in [joined, joined + 1] {
                let pair = Path::new(SERIAL).join(format!("{flag}-{seed}-{step}"));
                let path = pair.with_extension("txt");
                let mut sim =
                    Simulation::import_cpp_with_rng(&model, &path, pair.with_extension("bin"))
                        .unwrap();
                assert_eq!(sim.complex_count(), 1);
                assert_eq!(sim.links().count(), 2 + usize::from(step > joined));
                assert_eq!(sim.association_count(), 2);
                let out = tmp.0.join(format!("step{step}"));
                sim.run_to_with_cpp(step, &out).unwrap();
                let original = fs::read_to_string(&path).unwrap();
                let exported = fs::read_to_string(out.join("restart.dat")).unwrap();
                let ordered = |s: &str| {
                    s.split_once("#counterArrays.bindPairList")
                        .unwrap()
                        .1
                        .split_whitespace()
                        .map(str::to_string)
                        .collect::<Vec<_>>()
                };
                assert_eq!(ordered(&original), ordered(&exported));
                let mut other = Simulation::import_cpp_with_rng(
                    &model,
                    out.join("restart.dat"),
                    out.join("rng_state"),
                )
                .unwrap();
                for _ in step..50 {
                    sim.step().unwrap();
                    other.step().unwrap();
                }
                assert_eq!(other.association_count(), 2);
                assert_eq!(other.links().count(), 3);
                let last = tmp.0.join(format!("last{step}"));
                other.run_to_with_cpp(50, &last).unwrap();
                let native = Simulation::restore(&model, last.join("restart.rsdat")).unwrap();
                assert_eq!(native.snapshot(), other.snapshot());
                let control = tmp.0.join(format!("control{step}"));
                sim.run_to_with_cpp(50, &control).unwrap();
                for file in ["rng_state", "final_coords.xyz", "bound_pair_time.dat"] {
                    assert_eq!(
                        fs::read(last.join(file)).unwrap(),
                        fs::read(control.join(file)).unwrap()
                    );
                }
            }
        }
    }

    #[test]
    fn serial_dimer_retains_another_sites_survival_probability() {
        let tmp = Temp::case("homoTrimer");
        let model = three_body(&tmp, true);
        let fixtures = Path::new(SERIAL);
        let mut direct =
            Simulation::with_coordinates(&model, 11, "tests/fixtures/bound_volume/third-true.txt")
                .unwrap();
        let start = tmp.0.join("start");
        direct.run_to_with_cpp(3, &start).unwrap();
        assert_eq!(direct.links().count(), 1);
        let native = Simulation::restore(&model, start.join("restart.rsdat")).unwrap();
        assert_eq!(native.snapshot(), direct.snapshot());
        let imported = Simulation::import_cpp_with_rng(
            &model,
            fixtures.join("true-11-3.txt"),
            fixtures.join("true-11-3.bin"),
        )
        .unwrap();
        let converted = Simulation::import_cpp_with_rng(
            &model,
            start.join("restart.dat"),
            start.join("rng_state"),
        )
        .unwrap();
        for (i, mut resumed) in [direct, native, imported, converted]
            .into_iter()
            .enumerate()
        {
            for step in 4..=8 {
                resumed.step().unwrap();
                assert_eq!(
                    resumed.links().count(),
                    match step {
                        4..=6 => 1,
                        7 => 2,
                        _ => 3,
                    },
                    "{i} step {step}"
                );
            }
            let dest = tmp.0.join(format!("continued{i}"));
            resumed.run_to_with_cpp(50, &dest).unwrap();
            assert_eq!(
                fs::read(dest.join("rng_state")).unwrap(),
                fs::read(fixtures.join("true-11-50.bin")).unwrap()
            );
            assert_eq!(
                fs::read(dest.join("final_coords.xyz")).unwrap(),
                fs::read(fixtures.join("true-11-final.txt")).unwrap()
            );
        }
    }

    #[test]
    fn serial_ring_accepts_independently_ordered_partner_lists() {
        let tmp = Temp::case("homoTrimer");
        let model = three_body(&tmp, false);
        let path = Path::new(SERIAL).join("false-22-5.txt");
        let source = fs::read_to_string(&path).unwrap();
        let shuffled = source.replacen("\n2 0 1\n2 2 1\n", "\n2 0 1\n2 1 2\n", 1);
        assert_ne!(shuffled, source);
        let alternative = tmp.0.join("shuffled.dat");
        fs::write(&alternative, shuffled).unwrap();
        let original = Simulation::import_cpp(&model, &path, 123).unwrap();
        let reordered = Simulation::import_cpp(&model, &alternative, 123).unwrap();
        assert_eq!(original.snapshot(), reordered.snapshot());
    }

    #[test]
    fn serial_ring_rejects_topology_and_event_corruption() {
        let tmp = Temp::case("homoTrimer");
        let path = Path::new(SERIAL).join("false-22-5.txt");
        assert!(Simulation::import_cpp(&three_body(&tmp, true), &path, 123).is_err());
        let model = three_body(&tmp, false);
        let source = fs::read_to_string(path).unwrap();
        let bad = tmp.0.join("altered.dat");
        for (from, to) in [
            ("1 0 0 0 0 0 0 2 20", "0 0 0 0 0 0 0 2 20"),
            (
                "1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 ",
                "1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 ",
            ),
            (
                "1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 ",
                "1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 ",
            ),
            ("\n3 0 2 1\n", "\n3 0 2 2\n"),
            ("\n 0 2 1\n", "\n 0 2 2\n"),
            ("\n2 0 1\n2 2 1\n", "\n2 0 0\n2 2 1\n"),
        ] {
            let changed = source.replacen(from, to, 1);
            assert_ne!(changed, source);
            fs::write(&bad, changed).unwrap();
            assert!(Simulation::import_cpp(&model, &bad, 123).is_err(), "{from}");
        }
    }

    #[test]
    fn assembly_cancellation_order_is_preserved() {
        let tmp = Temp::case("hexamer");
        fs::copy(Path::new(BASE).join("hexamer-cycle.inp"), tmp.input()).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let original = fs::read_to_string(Path::new(SERIAL).join("hexamer-2.txt")).unwrap();
        let path = tmp.0.join("counters.dat");
        let expected = "0 1 2 0 4 0 3 1 20";
        fs::write(&path, original.replace("0 0 0 0 0 0 0 1 20", expected)).unwrap();
        let mut sim = Simulation::import_cpp(&model, &path, 123).unwrap();
        let out = tmp.0.join("serial");
        sim.run_to_with_cpp(2, &out).unwrap();
        assert!(fs::read_to_string(out.join("restart.dat"))
            .unwrap()
            .lines()
            .any(|line| line == expected));
        let table = fs::read_to_string(out.join("bound_pair_time.dat")).unwrap();
        assert_eq!(
            table
                .lines()
                .nth(1)
                .unwrap()
                .split_whitespace()
                .skip(2)
                .collect::<Vec<_>>(),
            ["0", "1", "2", "3", "0", "4", "0", "1"]
        );
    }
    fn compare(template: &str, mode: &str) {
        let name = format!("{template}-{mode}");
        let tmp = Temp::case(template);
        let file = Path::new(BASE).join(&name);
        fs::copy(file.with_extension("inp"), tmp.input()).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        assert!(model.uses_assembly());
        let copies = if mode == "population" { 1000 } else { 2 };
        verify_trace(
            &tmp,
            &model,
            BASE,
            &name,
            || {
                if matches!(mode, "contact" | "cycle") {
                    Simulation::with_coordinates(&model, 123, file.with_extension("txt"))
                } else {
                    Simulation::new(&model, 123)
                }
                .unwrap()
            },
            |sim, values| {
                let [a, b, n]: [usize; 3] = values.try_into().unwrap();
                assert_eq!([a + n, b + n], [copies; 2]);
                assert_eq!(sim.links().count(), n);
                for (x, y) in sim.links() {
                    assert_ne!(x.site, y.site);
                    assert_eq!(sim.partner(y), Some(x));
                }
                assert!(sim.snapshot().starts_with("NERDSS-RS 5 "));
            },
        );
        for (table, suffix) in [
            ("bound_pair_time.dat", "pairs"),
            ("event_counters_time.dat", "events"),
        ] {
            assert_eq!(
                fs::read_to_string(tmp.0.join("out").join(table)).unwrap(),
                fs::read_to_string(Path::new(BASE).join(format!("{name}-{suffix}.txt"))).unwrap()
            );
        }
    }
    #[test]
    fn small_oriented_cases() {
        for template in ["homoTrimer", "hexamer"] {
            for mode in ["free", "contact", "cycle"] {
                compare(template, mode)
            }
        }
    }
    #[test]
    #[ignore = "population on PBS"]
    fn homo_population() {
        compare("homoTrimer", "population")
    }
    #[test]
    #[ignore = "population on PBS"]
    fn hex_population() {
        compare("hexamer", "population")
    }
}

mod trimers {
    use super::*;
    const BASE: &str = "tests/fixtures/trimers";
    const MODELS: [(&str, &str, &str); 3] = [
        ("intrinsic", "hetTrimer", "parm_autodiff_hetTri.inp"),
        ("macro", "trimer", "parm_autodiff_hetTri.inp"),
        ("conditional", "trimer", "parm_hetTri.inp"),
    ];

    fn compare(label: &str, template: &str, mode: &str) {
        let name = format!("{label}-{mode}");
        let tmp = Temp::case(template);
        let file = Path::new(BASE).join(&name);
        fs::copy(file.with_extension("inp"), tmp.input()).unwrap();
        let mut model = Model::load(tmp.input()).unwrap();
        let copies = match (mode, label) {
            ("population", "intrinsic") => 333,
            ("population", _) => {
                model = model.with_serial_neighbors().unwrap();
                100
            }
            _ => 1,
        };
        verify_trace(
            &tmp,
            &model,
            BASE,
            &name,
            || {
                if matches!(mode, "contact" | "cycle") {
                    Simulation::with_coordinates(&model, 123, file.with_extension("txt"))
                } else {
                    Simulation::new(&model, 123)
                }
                .unwrap()
            },
            |sim, values| {
                let [a1, a2, b1, b2, c1, c2, ab, ac, cb]: [usize; 9] = values.try_into().unwrap();
                assert_eq!(
                    [a1 + ab, a2 + ac, b1 + cb, b2 + ab, c1 + ac, c2 + cb],
                    [copies; 6]
                );
                assert_eq!(sim.links().count(), ab + ac + cb);
                assert!(sim.snapshot().starts_with("NERDSS-RS 6 "));
            },
        );
        for (table, suffix) in [
            ("bound_pair_time.dat", "pairs"),
            ("event_counters_time.dat", "events"),
        ] {
            assert_eq!(
                fs::read_to_string(tmp.0.join("out").join(table)).unwrap(),
                fs::read_to_string(Path::new(BASE).join(format!("{name}-{suffix}.txt"))).unwrap()
            );
        }
        let data = fs::read_to_string(tmp.0.join("out/transition_matrix_time.dat")).unwrap();
        let rows = data.split_inclusive('\n').collect::<Vec<_>>();
        assert_eq!(rows.len(), 11 * 189);
        let hashes = rows
            .as_chunks::<189>()
            .0
            .iter()
            .map(|frame| {
                let h = frame.concat().bytes().fold(0xcbf29ce484222325u64, |h, b| {
                    (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
                });
                format!("{h:016x}\n")
            })
            .collect::<String>();
        assert_eq!(
            hashes,
            fs::read_to_string(Path::new(BASE).join(format!("{name}-transitions.txt"))).unwrap(),
            "{name}"
        );
    }

    #[test]
    fn three_species_and_conditional_rules() {
        for (label, template, _) in MODELS {
            for mode in ["free", "contact", "cycle"] {
                compare(label, template, mode);
            }
        }
    }
    #[test]
    #[ignore = "population on PBS"]
    fn trimer_reference_populations() {
        for (label, template, _) in MODELS {
            compare(label, template, "population");
        }
    }
    #[test]
    #[ignore = "population on PBS"]
    fn unmodified_trimers_resume_with_complete_search() {
        for (label, template, filename) in MODELS {
            let tmp = Temp::new();
            let path = Path::new("../sample_inputs/VALIDATE_SUITE")
                .join(template)
                .join(filename);
            let model = Model::load(path).unwrap();
            let mut direct = Simulation::new(&model, 123).unwrap();
            let mut split = Simulation::new(&model, 123).unwrap();
            for _ in 0..10 {
                direct.step().unwrap();
            }
            for _ in 0..5 {
                split.step().unwrap();
            }
            let snap = tmp.0.join("state");
            fs::write(&snap, split.snapshot()).unwrap();
            let mut restored = Simulation::restore(&model, snap).unwrap();
            for _ in 5..10 {
                restored.step().unwrap();
            }
            assert_eq!(direct.snapshot(), restored.snapshot(), "{label}");
        }
    }
}

mod branches {
    use super::*;
    const BASE: &str = "tests/fixtures/branches";
    fn compare(label: &str, mode: &str) {
        let name = format!("{label}-{mode}");
        let tmp = Temp::case(match label {
            "coop" => "clathrin_coat/cooperative_flat_clat.dir",
            "flat" => "clathrin_coat/flat_clat.dir",
            "pucker" | "puckered" => "clathrin_coat/puckered_clat.dir",
            _ => "clathrin",
        });
        let reference = |suffix: &str| Path::new(BASE).join(format!("{name}{suffix}"));
        if label == "coop" {
            tmp.replace(
                "short.inp",
                "start parameters",
                "start parameters\n    checkPoint = 1",
            );
            tmp.replace("short.inp", "    nItr = 2\n", "    nItr = 11\n");
            if mode != "population" {
                tmp.replace("short.inp", "clat : 100", "clat : 2");
            }
            if !matches!(mode, "free" | "population") {
                let off = if mode == "cycle" { "1e9" } else { "0" };
                tmp.replace("short.inp", "onRate3Dka = 0.00332", "onRate3Dka = 1e7");
                tmp.replace(
                    "short.inp",
                    "offRatekb = 1.00022",
                    &format!("offRatekb = {off}"),
                );
            }
        } else {
            fs::copy(reference(".inp"), tmp.input()).unwrap();
        }
        let model = Model::load(tmp.input()).unwrap();
        let copies = if mode == "population" { 100 } else { 2 };
        verify_trace(
            &tmp,
            &model,
            BASE,
            &name,
            || {
                if matches!(mode, "free" | "population") {
                    Simulation::new(&model, 123)
                } else {
                    Simulation::with_coordinates(&model, 123, reference(".txt"))
                }
                .unwrap()
            },
            |sim, values| {
                let sites = if label == "coop" {
                    3
                } else if matches!(label, "pucker" | "puckered") {
                    6
                } else {
                    7
                };
                let (free, products) = values.split_at(sites);
                assert!(free[3..].iter().all(|&n| n == copies));
                let [a, b, c] = [free[0], free[1], free[2]];
                let (same, different) = if matches!(label, "flat" | "puckered") {
                    (&products[3..6], &products[..3])
                } else {
                    (&products[..3], &products[3..6])
                };
                let [aa, bb, cc]: [usize; 3] = same.try_into().unwrap();
                let [ab, ac, bc]: [usize; 3] = different.try_into().unwrap();
                assert_eq!(
                    [
                        a + 2 * aa + ab + ac,
                        b + 2 * bb + ab + bc,
                        c + 2 * cc + ac + bc
                    ],
                    [copies; 3]
                );
                if sites == 7 && label != "flat" {
                    assert_eq!(&products[6..], &[0]);
                } else {
                    assert_eq!(products.len(), 6);
                }
                assert_eq!(sim.links().count(), aa + bb + cc + ab + ac + bc);
                assert!(sim.snapshot().starts_with("NERDSS-RS 7 "));
            },
        );
        for (table, suffix) in [
            ("bound_pair_time.dat", "pairs"),
            ("event_counters_time.dat", "events"),
            ("observables_time.dat", "observables"),
        ] {
            assert_eq!(
                fs::read_to_string(tmp.0.join("out").join(table)).unwrap(),
                fs::read_to_string(reference(&format!("-{suffix}.txt"))).unwrap(),
                "{name} {table}"
            );
        }
    }
    #[test]
    fn cooperative_three_site_contacts() {
        for mode in ["free", "same", "distinct", "cycle"] {
            compare("coop", mode);
        }
    }
    #[test]
    #[ignore = "population on PBS"]
    fn cooperative_three_site_population() {
        compare("coop", "population");
    }
    #[test]
    fn macroscopic_same_and_distinct_sites() {
        for label in ["macro", "rapid"] {
            for mode in ["same", "distinct"] {
                compare(label, mode);
            }
        }
    }
    #[test]
    fn default_cooperation_six_and_seven_sites() {
        for label in ["flat", "puckered", "pucker"] {
            for mode in ["free", "same", "distinct", "cycle"] {
                compare(label, mode);
            }
        }
    }
    #[test]
    #[ignore = "population on PBS"]
    fn default_cooperation_populations() {
        for label in ["flat", "puckered", "pucker"] {
            compare(label, "population");
        }
    }
    #[test]
    fn symmetric_distinct_and_spectator_sites() {
        for label in ["1", "0.2", "100"] {
            compare(label, "free");
        }
        for mode in ["same", "distinct", "cycle"] {
            compare("1", mode);
        }
    }
    #[test]
    #[ignore = "population on PBS"]
    fn clathrin_populations() {
        for label in ["1", "0.2", "100"] {
            compare(label, "population");
        }
    }
    #[test]
    #[ignore = "population on PBS"]
    fn original_clathrin_continuations() {
        for label in ["1", "0.2", "100"] {
            let tmp = Temp::new();
            let path =
                format!("../sample_inputs/VALIDATE_SUITE/clathrin/parms_clath_kon{label}uM.inp");
            let model = Model::load(path).unwrap();
            let mut direct = Simulation::new(&model, 123).unwrap();
            let mut split = Simulation::new(&model, 123).unwrap();
            for _ in 0..10 {
                direct.step().unwrap();
            }
            for _ in 0..5 {
                split.step().unwrap();
            }
            let path = tmp.0.join("state");
            fs::write(&path, split.snapshot()).unwrap();
            let mut restored = Simulation::restore(&model, path).unwrap();
            for _ in 5..10 {
                restored.step().unwrap();
            }
            assert_eq!(direct.snapshot(), restored.snapshot());
        }
    }
}

mod implicit {
    use super::*;
    const SERIAL: &str = "tests/fixtures/serial_implicit";

    #[test]
    fn free_lipid_changes_keep_the_catalyst_mobile_and_the_xyz_layout_unbound() {
        let tmp = Temp::case("sphere");
        let fixture = Path::new("tests/fixtures/sphere/cycle.inp");
        let path = tmp.0.join("IL.mol");
        let lipid = fs::read_to_string(&path).unwrap();
        fs::write(&path, format!("{lipid}\nstate = m~U~P\n")).unwrap();
        let input = fs::read_to_string(fixture)
            .unwrap()
            .replace(
                "A(a) + IL(m) <-> A(a!1).IL(m!1)",
                "A(a) + IL(m~U) -> A(a) + IL(m~P)",
            )
            .replace("offRatekb = 1000000000.0", "observeLabel = converted");
        fs::write(tmp.input(), input).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let mut sim =
            Simulation::with_coordinates(&model, 123, fixture.with_extension("txt")).unwrap();
        let dir = tmp.0.join("direct");
        sim.run_to_with_cpp(10, &dir).unwrap();
        assert_eq!(sim.association_count(), 0);
        assert_eq!(sim.surface_free(), Some(15000));
        assert!(sim.snapshot().starts_with("NERDSS-RS 54 "));
        let table = dir.join("copy_numbers_time.dat");
        let rows = fs::read_to_string(&table).unwrap();
        let mut rows = rows.lines();
        let header = rows.next().unwrap();
        assert_eq!(header, "Time (s),IL(m~U),IL(m~P),A(a)");
        let layout = model.xyz_layout(header).unwrap();
        for (step, converted) in [0u64, 1, 1, 1, 1, 2, 2, 2, 3, 3, 3].into_iter().enumerate() {
            let (time, values) = rows.next().unwrap().split_once(',').unwrap();
            assert_eq!(values, format!("{},{converted},1", 15000 - converted));
            let active = layout
                .population(step as u64, time, &[15000 - converted, converted, 1])
                .unwrap();
            assert_eq!(active.len(), 1);
            assert_eq!(active["A"], (1, 2));
        }
        assert!(rows.next().is_none());
        let frames = dir.join("trajectory.xyz");
        let read = std::process::Command::new(env!("CARGO_BIN_EXE_nerdss-data"))
            .args(["legacy-xyz", "--model"])
            .arg(tmp.input())
            .arg("--counts")
            .arg(&table)
            .arg(&frames)
            .output()
            .unwrap();
        assert!(
            read.status.success(),
            "{}",
            String::from_utf8_lossy(&read.stderr)
        );
        assert_eq!(read.stdout, fs::read(frames).unwrap());
        let saved = dir.join("restart.dat");
        let text = fs::read_to_string(&saved).unwrap();
        assert!(text.contains("implicitLipidStates = 14997 3\n"));
        assert!(text.contains("converted 3\n"));
        fs::write(&saved, text.replace("14997 3\n", "14997 2\n")).unwrap();
        assert!(Simulation::import_cpp(&model, saved, 123).is_err());
    }

    #[test]
    fn serial_capture_and_release_resume_on_both_surfaces() {
        for (name, case, fixtures, capacity) in [
            ("box", "implicit_lipid", "implicit", 3900),
            ("sphere", "sphere", "sphere", 15000),
            ("rod", "testAdd/sphere", "sphere_rod", 79000),
        ] {
            let tmp = Temp::case(case);
            let path = Path::new("tests/fixtures")
                .join(fixtures)
                .join(if name == "rod" {
                    "large-cycle"
                } else {
                    "cycle"
                });
            fs::copy(path.with_extension("inp"), tmp.input()).unwrap();
            let model = Model::load(tmp.input()).unwrap();
            let mut sim =
                Simulation::with_coordinates(&model, 123, path.with_extension("txt")).unwrap();
            let out = tmp.0.join("direct");
            sim.run_to_with_cpp(10, &out).unwrap();
            let terminal = tmp.0.join("terminal");
            sim.run_to_with_cpp(10, &terminal).unwrap();
            for i in 1..=10 {
                let checkpoints = out.join("RESTARTS");
                let mut resumed = Simulation::import_cpp_with_rng(
                    &model,
                    checkpoints.join(format!("restart{i}.dat")),
                    checkpoints.join(format!("rng_state{i}")),
                )
                .unwrap();
                for _ in i..10 {
                    resumed.step().unwrap();
                }
                let dest = tmp.0.join(format!("scheduled{i}"));
                resumed.run_to_with_cpp(10, &dest).unwrap();
                for file in ["rng_state", "final_coords.xyz", "copy_numbers_time.dat"] {
                    assert_eq!(
                        fs::read(dest.join(file)).unwrap(),
                        fs::read(terminal.join(file)).unwrap(),
                        "{name} {i} {file}"
                    );
                }
            }
            for i in [1, 2] {
                let pair = Path::new(SERIAL).join(format!("{name}-{i}"));
                let mut imported = Simulation::import_cpp_with_rng(
                    &model,
                    pair.with_extension("txt"),
                    pair.with_extension("bin"),
                )
                .unwrap();
                assert_eq!(imported.population(), 1);
                assert_eq!(imported.surface_bound(), 2 - i);
                assert_eq!(imported.surface_free(), Some(capacity - (2 - i)));
                let version = if name == "rod" { 22 } else { 8 };
                assert!(imported
                    .snapshot()
                    .starts_with(&format!("NERDSS-RS {version} ")));
                let dest = tmp.0.join(format!("imported{i}"));
                imported.run_to_with_cpp(10, &dest).unwrap();
                for file in ["rng_state", "final_coords.xyz"] {
                    assert_eq!(
                        fs::read(dest.join(file)).unwrap(),
                        fs::read(out.join(file)).unwrap(),
                        "{name} {i} {file}"
                    );
                }
            }
        }
    }

    #[test]
    fn reject_inconsistent_serial_surface_records() {
        let tmp = Temp::case("implicit_lipid");
        fs::copy("tests/fixtures/implicit/cycle.inp", tmp.input()).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let original = fs::read_to_string(Path::new(SERIAL).join("box-1.txt")).unwrap();
        let file = tmp.0.join("changed.dat");
        let reject = |s: &str| {
            fs::write(&file, s).unwrap();
            assert!(Simulation::import_cpp(&model, &file, 123).is_err());
        };
        for (old, new) in [
            ("implicitLipidStates = 3899", "implicitLipidStates = 3900"),
            ("membrane = 0 3900", "membrane = 0 4000"),
            ("1 0 1 1 3262", "0 0 1 1 3262"),
            ("\n1 0\n1 1\n1 0\n2\n", "\n1 1\n1 1\n1 0\n2\n"),
            ("3 1 1 0 \0 1", "3 1 1 0 \0 0"),
            ("173.590000", "174.590000"),
            ("-98.428806", "-98.438806"),
            ("-98.528806429151885", "-97.528806429151885"),
            ("1 0.363222", "1 1.363222"),
            ("0 0 0 0 0 0 0 1 20", "0 0 0 0 0 0 0 0 20"),
        ] {
            let bad = original.replacen(old, new, 1);
            assert_ne!(bad, original);
            reject(&bad);
        }
        reject(original.trim_end());
        reject(&format!("{original}garbage\n"));
    }

    fn compare(name: &str, sphere: bool) {
        let (base, template) = if sphere {
            ("tests/fixtures/sphere", "sphere")
        } else {
            ("tests/fixtures/implicit", "implicit_lipid")
        };
        let tmp = Temp::case(template);
        let file = Path::new(base).join(name);
        fs::copy(file.with_extension("inp"), tmp.input()).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        assert!(model.uses_implicit_surface());
        let capacity = match (sphere, matches!(name, "contact" | "cycle")) {
            (true, true) => 15000,
            (true, false) => 600,
            (false, true) => 3900,
            (false, false) => 500,
        };
        let copies = match (name, sphere) {
            ("population", true) => 500,
            ("population", false) => 200,
            _ => 1,
        };
        assert_eq!(model.sphere_radius(), sphere.then_some(100.));
        verify_trace(
            &tmp,
            &model,
            base,
            name,
            || {
                if matches!(name, "free" | "population") {
                    Simulation::new(&model, 123)
                } else {
                    Simulation::with_coordinates(&model, 123, file.with_extension("txt"))
                }
                .unwrap()
            },
            |sim, counts| {
                let (lipids, m, bound) = if sphere {
                    let [l, a, n]: [usize; 3] = counts.try_into().unwrap();
                    (l, a, n)
                } else {
                    let [l, b, m, n]: [usize; 4] = counts.try_into().unwrap();
                    assert_eq!(b, copies);
                    (l, m, n)
                };
                assert_eq!(lipids + bound, capacity);
                assert_eq!(m + bound, copies);
                assert_eq!(sim.surface_bound(), bound);
                assert_eq!(sim.surface_free(), Some(lipids));
                assert_eq!(sim.population(), copies);
                assert_eq!(sim.links().count(), 0);
                assert!(sim.snapshot().starts_with("NERDSS-RS 8 "));
            },
        );
        for (table, suffix) in [
            ("bound_pair_time.dat", "pairs"),
            ("event_counters_time.dat", "events"),
        ] {
            assert_eq!(
                fs::read_to_string(tmp.0.join("out").join(table)).unwrap(),
                fs::read_to_string(Path::new(base).join(format!("{name}-{suffix}.txt"))).unwrap()
            );
        }
    }
    #[test]
    fn plane_attachment_release_and_surface_motion() {
        for name in ["free", "near", "contact", "cycle"] {
            compare(name, false);
        }
    }
    #[test]
    #[ignore = "population on PBS"]
    fn implicit_population() {
        compare("population", false);
    }
    #[test]
    fn spherical_attachment_and_motion() {
        for name in ["free", "near", "contact", "cycle"] {
            compare(name, true);
        }
    }
    #[test]
    #[ignore = "population on PBS"]
    fn spherical_population() {
        compare("population", true);
    }
    #[test]
    #[ignore = "population on PBS"]
    fn original_implicit_continuation() {
        continuation("implicit_lipid");
    }
    #[test]
    #[ignore = "population on PBS"]
    fn original_sphere_continuation() {
        continuation("sphere");
    }
    pub(super) fn continuation(template: &str) {
        let tmp = Temp::case(template);
        let model = Model::load(tmp.input()).unwrap();
        let mut direct = Simulation::new(&model, 123).unwrap();
        let mut split = Simulation::new(&model, 123).unwrap();
        for _ in 0..10 {
            direct.step().unwrap();
        }
        for _ in 0..5 {
            split.step().unwrap();
        }
        let path = tmp.0.join("state");
        fs::write(&path, split.snapshot()).unwrap();
        let mut restored = Simulation::restore(&model, path).unwrap();
        for _ in 5..10 {
            restored.step().unwrap();
        }
        assert_eq!(direct.snapshot(), restored.snapshot());
    }
}

mod propagation {
    use super::*;
    const DIR: &str = "tests/fixtures/propagation";
    const FLAT: &str = "PropagationOnSphereTest/ParticleDiffusionOnFlatMembrane";
    const CURVED: &str = "PropagationOnSphereTest/SingleParticleBindingToImplicitLipid";
    #[test]
    fn equal_mobility_and_isotropic_rotation() {
        for (label, template, capacity, dense) in
            [("flat", FLAT, 6000, 90000), ("curved", CURVED, 600, 3200)]
        {
            for mode in ["free", "near", "population", "capture", "cycle"] {
                let name = format!("{label}-{mode}");
                let tmp = Temp::case(template);
                let file = Path::new(DIR).join(&name);
                fs::copy(file.with_extension("inp"), tmp.input()).unwrap();
                let model = Model::load(tmp.input()).unwrap();
                let sites = if matches!(mode, "capture" | "cycle") {
                    dense
                } else {
                    capacity
                };
                let n = if mode == "population" { 10 } else { 1 };
                verify_trace(
                    &tmp,
                    &model,
                    DIR,
                    &name,
                    || {
                        if matches!(mode, "free" | "population") {
                            Simulation::new(&model, 123)
                        } else {
                            Simulation::with_coordinates(&model, 123, file.with_extension("txt"))
                        }
                        .unwrap()
                    },
                    |sim, counts| {
                        let [available, free, bound]: [usize; 3] = counts.try_into().unwrap();
                        assert_eq!(available + bound, sites);
                        assert_eq!(free + bound, n);
                        assert_eq!(sim.surface_bound(), bound);
                        assert_eq!(sim.surface_free(), Some(available));
                        assert_eq!(sim.links().count(), 0);
                        assert!(sim.snapshot().starts_with("NERDSS-RS 8 "));
                    },
                );
                for (table, suffix) in [
                    ("bound_pair_time.dat", "pairs"),
                    ("event_counters_time.dat", "events"),
                ] {
                    assert_eq!(
                        fs::read_to_string(tmp.0.join("out").join(table)).unwrap(),
                        fs::read_to_string(Path::new(DIR).join(format!("{name}-{suffix}.txt")))
                            .unwrap()
                    );
                }
            }
            super::implicit::continuation(template);
        }
    }
    #[test]
    fn malformed_single_site_constraints() {
        for (file, from, to) in [
            ("short.inp", "M_PI, M_PI", "M_PI, 0"),
            ("A.mol", "0.01,0.01,0.01", "0.01,0.02,0.01"),
            ("IL.mol", "[2,2,0.0]", "[2,2,1.0]"),
            ("A.mol", "0.5000", "0.0000"),
        ] {
            let tmp = Temp::case(FLAT);
            tmp.replace(file, from, to);
            assert!(Model::load(tmp.input()).is_err(), "{file} {from}");
        }
    }
}

mod localization {
    use super::*;
    pub(super) const BASE: &str = "tests/fixtures/localization";
    fn template(label: &str) -> &'static str {
        match label {
            "implicit" => "mem_localization/SmallBox/FastDsol/IL",
            "large" => "mem_localization/LargeBox/IL",
            "fast" => "mem_localization/SmallBox/FastDsol",
            "macro" => "mem_localization/SmallBox/FastDsol/EL",
            "slow" => "mem_localization/SmallBox/SlowDsol",
            "equal" => "membrane_rev_localization/SmallBox/SlowDsol",
            _ => unreachable!(),
        }
    }
    fn compare(label: &str, mode: &str) {
        let name = format!("{label}-{mode}");
        let tmp = Temp::case(template(label));
        let file = Path::new(BASE).join(&name);
        fs::copy(file.with_extension("inp"), tmp.input()).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        assert!(model.uses_localization());
        let implicit = matches!(label, "implicit" | "large");
        assert_eq!(model.uses_implicit_surface(), implicit);
        let rods = match (label, mode) {
            ("large", "population") => 665,
            (_, "population") => 100,
            _ => 1,
        };
        let sites = match mode {
            "capture" | "escape" => 11900,
            "population" => 3755,
            _ if implicit => 3755,
            _ => 1,
        };
        verify_trace(
            &tmp,
            &model,
            BASE,
            &name,
            || {
                if matches!(mode, "free" | "population") {
                    Simulation::new(&model, 123)
                } else {
                    Simulation::with_coordinates(&model, 123, file.with_extension("txt"))
                }
                .unwrap()
            },
            |sim, counts| {
                let mut values: [usize; 8] = counts.try_into().unwrap();
                if implicit {
                    values[..5].rotate_left(1);
                }
                let [a, x, b, y, m, ab, am, bm] = values;
                assert_eq!([a + ab, x + am, b + ab, y + bm], [rods; 4]);
                assert_eq!(m + am + bm, sites);
                if implicit {
                    assert_eq!(sim.links().count(), ab);
                    assert_eq!(sim.population(), 2 * rods);
                    assert_eq!(sim.surface_bound(), am + bm);
                    assert_eq!(sim.surface_free(), Some(m));
                    assert!(sim.snapshot().starts_with("NERDSS-RS 10 "));
                } else {
                    assert_eq!(sim.links().count(), ab + am + bm);
                    assert_eq!(sim.population(), 2 * rods + sites);
                    assert!(sim.snapshot().starts_with("NERDSS-RS 9 "));
                }
            },
        );
        for (table, suffix) in [
            ("bound_pair_time.dat", "pairs"),
            ("event_counters_time.dat", "events"),
        ] {
            assert_eq!(
                fs::read_to_string(tmp.0.join("out").join(table)).unwrap(),
                fs::read_to_string(Path::new(BASE).join(format!("{name}-{suffix}.txt"))).unwrap()
            );
        }
    }
    #[test]
    fn independent_rods_share_lipids_but_have_their_own_motion() {
        let tmp = Temp::case(template("implicit"));
        let file = Path::new(BASE).join("implicit-capture.inp");
        let source = fs::read_to_string(file).unwrap();
        let (head, contacts) = source.split_once("### A+B").unwrap();
        let (_, captures) = contacts.split_once("### A+M").unwrap();
        fs::write(tmp.input(), format!("{head}\n{captures}")).unwrap();
        fs::copy(
            "../sample_inputs/VALIDATE_SUITE/implicit_lipid/B.mol",
            tmp.0.join("B.mol"),
        )
        .unwrap();
        let model = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let input = tmp.0.join("coords");
        let source = fs::read_to_string(Path::new(BASE).join("implicit-capture.txt")).unwrap();
        fs::write(
            &input,
            source.replace("  50.000   0.000", "  50.000-374.972"),
        )
        .unwrap();
        let mut sim = Simulation::with_coordinates(&model, 123, input).unwrap();
        let out = tmp.0.join("capture");
        sim.run_to_with_cpp(1, &out).unwrap();
        let table = fs::read_to_string(out.join("copy_numbers_time.dat")).unwrap();
        assert!(table
            .lines()
            .last()
            .unwrap()
            .ends_with(",11898,1,0,1,0,1,1"));
        let mut again = Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
        sim.step().unwrap();
        again.step().unwrap();
        assert_eq!(sim.snapshot(), again.snapshot());
    }

    #[test]
    fn one_rod_attaches_without_a_soluble_pair() {
        let tmp = Temp::case(template("fast"));
        let source = Path::new(BASE).join("fast-memcycle.inp");
        let text = fs::read_to_string(source).unwrap();
        let prefix = text.split_once("### A+B").unwrap().0.replace("B : 1", "");
        let contact = text
            .split_once("### A+M")
            .unwrap()
            .1
            .split_once("### B+M")
            .unwrap()
            .0;
        fs::write(tmp.input(), format!("{prefix}{contact}end reactions\n")).unwrap();
        let coordinates = fs::read_to_string(Path::new(BASE).join("fast-memcycle.txt")).unwrap();
        let mut rows = coordinates.lines();
        let a = rows.next().unwrap();
        let lipid = rows.next_back().unwrap().replace(" 3 ", " 2 ");
        let coords = tmp.0.join("coords");
        fs::write(&coords, format!("{a}\n{lipid}\n")).unwrap();
        let model = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut sim = Simulation::with_coordinates(&model, 123, coords).unwrap();
        let out = tmp.0.join("first");
        sim.run_to_with_cpp(1, &out).unwrap();
        assert_eq!(sim.population(), 2);
        assert_eq!(sim.association_count(), 1);
        let mut again = Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
        for _ in 1..10 {
            sim.step().unwrap();
            again.step().unwrap();
            assert_eq!(sim.snapshot(), again.snapshot());
        }
        assert_eq!(sim.association_count(), 5);
    }

    #[test]
    fn free_and_reactive_contacts() {
        for label in ["fast", "slow", "macro", "equal"] {
            compare(label, "free");
        }
        for mode in ["pair", "paircycle", "mem", "memcycle"] {
            compare("fast", mode);
            compare("equal", mode);
        }
    }
    #[test]
    #[ignore = "population on PBS"]
    fn explicit_population() {
        for label in ["fast", "slow", "macro", "equal"] {
            compare(label, "population");
        }
    }
    #[test]
    #[ignore = "population on PBS"]
    fn original_explicit_continuation() {
        for label in ["fast", "slow", "macro", "equal"] {
            super::implicit::continuation(template(label));
        }
    }
    #[test]
    fn implicit_contacts_and_repeated_release() {
        compare("large", "free");
        for mode in [
            "free",
            "pair",
            "paircycle",
            "mem",
            "memcycle",
            "capture",
            "escape",
        ] {
            compare("implicit", mode);
        }
    }
    #[test]
    #[ignore = "population on PBS"]
    fn implicit_population() {
        for label in ["implicit", "large"] {
            compare(label, "population");
        }
    }
    #[test]
    #[ignore = "population on PBS"]
    fn original_implicit_continuation() {
        for label in ["implicit", "large"] {
            super::implicit::continuation(template(label));
        }
    }
    #[test]
    fn reservoir_flags_and_pose_are_validated_even_after_rehashing() {
        let tmp = Temp::case(template("implicit"));
        let base = Path::new(BASE).join("implicit-capture");
        fs::copy(base.with_extension("inp"), tmp.input()).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let mut sim =
            Simulation::with_coordinates(&model, 123, base.with_extension("txt")).unwrap();
        sim.step().unwrap();
        let saved = sim.snapshot();
        let body = saved.split_once('\n').unwrap().1;
        let mut rows = body.lines().map(String::from).collect::<Vec<_>>();
        assert_eq!(rows[4], "10");
        let mut changed_pose = rows[2].split_whitespace().collect::<Vec<_>>();
        changed_pose[4] = "-375.9";
        let invalid = [
            (4, "1".into()),
            (4, "11".into()),
            (4, "01".into()),
            (4, "x0".into()),
            (2, changed_pose.join(" ")),
            (2, rows[2].replacen("0 1 ", "0 0 ", 1)),
        ];
        let path = tmp.0.join("invalid");
        for (row, value) in invalid {
            let original = std::mem::replace(&mut rows[row], value);
            let payload = rows.join("\n") + "\n";
            let sum = payload.bytes().fold(0xcbf29ce484222325u64, |h, b| {
                (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
            });
            fs::write(&path, format!("NERDSS-RS 10 {sum:016x}\n{payload}")).unwrap();
            assert!(Simulation::restore(&model, &path).is_err());
            rows[row] = original;
        }
    }
    #[test]
    fn invalid_surface_and_angles() {
        for (file, from, to) in [
            (
                "short.inp",
                "sigma = 1",
                "excludeVolumeBound = true\n    sigma = 1",
            ),
            ("M.mol", "0.0001", "-0.0001"),
            ("short.inp", "1.5707963", "1.3"),
            ("short.inp", "M_PI", "0"),
        ] {
            let tmp = Temp::case(template("fast"));
            tmp.replace(file, from, to);
            assert!(Model::load(tmp.input()).is_err());
        }
    }
}

mod add {
    use super::*;
    const DIR: &str = "tests/fixtures/add";

    fn prepare(case: &str) -> Temp {
        let tmp = Temp::case("testAdd/box");
        for (part, target) in [("before", tmp.input()), ("after", tmp.0.join("add.inp"))] {
            fs::copy(Path::new(DIR).join(format!("{case}-{part}.inp")), target).unwrap();
        }
        tmp
    }

    fn check_events(tmp: &Temp, name: &str) {
        for (file, suffix) in [
            ("bound_pair_time.dat", "pairs"),
            ("event_counters_time.dat", "events"),
        ] {
            assert_eq!(
                fs::read(tmp.0.join("out").join(file)).unwrap(),
                fs::read(Path::new(DIR).join(format!("{name}-{suffix}.txt"))).unwrap()
            );
        }
    }

    fn compare(case: &str) {
        let before = prepare(case);
        let base = Model::load(before.input()).unwrap();
        let name = format!("{case}-before");
        let rods = if case == "population" { 100 } else { 1 };
        let sites = if case == "occupied" { 11900 } else { 3755 };
        verify_trace(
            &before,
            &base,
            DIR,
            &name,
            || {
                if case == "occupied" {
                    Simulation::with_coordinates(
                        &base,
                        123,
                        Path::new(DIR).join(format!("{name}.txt")),
                    )
                } else {
                    Simulation::new(&base, 123)
                }
                .unwrap()
            },
            |sim, counts| {
                let [m, a, x, am]: [usize; 4] = counts.try_into().unwrap();
                assert_eq!([m + am, a, x + am], [sites, rods, rods]);
                assert_eq!(sim.surface_bound(), am);
            },
        );
        check_events(&before, &name);
        let path = before.0.join("out/restart.rsdat");
        let after = prepare(case);
        let model = Model::load_with_add(after.input(), after.0.join("add.inp"))
            .unwrap()
            .with_serial_add()
            .unwrap();
        let name = format!("{case}-after");
        check_added(&after, &model, &path, &name, rods, sites);
    }

    fn check_added(
        after: &Temp,
        model: &Model,
        path: &Path,
        name: &str,
        rods: usize,
        sites: usize,
    ) {
        verify_trace(
            after,
            model,
            DIR,
            name,
            || Simulation::restore(model, path).unwrap(),
            |sim, counts| {
                let [m, a, x, b, y, am, ab, bm]: [usize; 8] = counts.try_into().unwrap();
                assert_eq!([a + ab, x + am, b + ab, y + bm], [rods; 4]);
                assert_eq!(m + am + bm, sites);
                assert_eq!(sim.links().count(), ab);
                assert_eq!(sim.surface_bound(), am + bm);
                assert_eq!(sim.population(), 2 * rods);
                assert!(sim.snapshot().starts_with("NERDSS-RS 11 "));
            },
        );
        check_events(after, name);
    }

    fn sphere_add(mode: &str) {
        for (label, folder, r, normal, dense) in [
            ("small", "testAdd/sphere/1", 70., 3755, 3300),
            ("large", "testAdd/sphere", 341., 24839, 79000),
        ] {
            let tmp = Temp::case(folder);
            let key = format!("{label}-{mode}");
            let file = Path::new(super::sphere_rod::DIR).join(&key);
            fs::copy(file.with_extension("inp"), tmp.input()).unwrap();
            let rods = if mode == "population" { 100 } else { 1 };
            let sites = if mode == "capture" { dense } else { normal };
            let base = Model::load(tmp.input()).unwrap();
            let mut before = if mode == "capture" {
                Simulation::with_coordinates(&base, 123, file.with_extension("txt"))
            } else {
                Simulation::new(&base, 123)
            }
            .unwrap();
            for _ in 0..10 {
                before.step().unwrap();
            }
            let path = tmp.0.join("boundary");
            fs::write(&path, before.snapshot()).unwrap();
            let extra = tmp.0.join("add.inp");
            fs::copy(Path::new(DIR).join(format!("sphere-{rods}.inp")), &extra).unwrap();
            let native = Model::load_with_add(tmp.input(), &extra).unwrap();
            assert_eq!(native.sphere_radius(), Some(r));
            let mut sim = Simulation::restore(&native, &path).unwrap();
            assert_eq!(sim.surface_bound(), before.surface_bound());
            assert_eq!(sim.association_count(), before.association_count());
            let resume = tmp.0.join("native");
            for _ in 0..5 {
                sim.step().unwrap();
            }
            fs::write(&resume, sim.snapshot()).unwrap();
            let mut split = Simulation::restore(&native, &resume).unwrap();
            for _ in 0..5 {
                sim.step().unwrap();
                split.step().unwrap();
            }
            assert_eq!(sim.snapshot(), split.snapshot());
            let serial = native.with_serial_add().unwrap();
            assert!(Simulation::restore(&serial, resume).is_err());
            check_added(&tmp, &serial, &path, &format!("sphere-{key}"), rods, sites);
        }
    }
    #[test]
    fn sphere_add_free_and_occupied() {
        sphere_add("free");
        sphere_add("capture");
    }
    #[test]
    #[ignore = "population on PBS"]
    fn sphere_add_populations() {
        sphere_add("population");
    }

    #[test]
    fn free_and_occupied_serial_boundary() {
        compare("free");
        compare("occupied");
    }
    #[test]
    #[ignore = "population on PBS"]
    fn original_population() {
        compare("population");
        for folder in [
            "testAdd",
            "testAdd/box",
            "testAdd/box/1",
            "testAdd/sphere",
            "testAdd/sphere/1",
        ] {
            let root = Path::new("../sample_inputs").join(folder);
            let input = root.join("parms.inp");
            let tmp = Temp::new();
            let base = Model::load(&input).unwrap();
            let extended = Model::load_with_add(&input, root.join("add.inp")).unwrap();
            let mut sim = Simulation::new(&base, 123).unwrap();
            for _ in 0..5 {
                sim.step().unwrap();
            }
            let path = tmp.0.join("checkpoint");
            fs::write(&path, sim.snapshot()).unwrap();
            let mut full = Simulation::restore(&extended, &path).unwrap();
            assert_eq!(full.population(), 200);
            for _ in 0..3 {
                full.step().unwrap();
            }
            fs::write(&path, full.snapshot()).unwrap();
            let mut split = Simulation::restore(&extended, &path).unwrap();
            for _ in 0..3 {
                full.step().unwrap();
                split.step().unwrap();
            }
            assert_eq!(full.snapshot(), split.snapshot());
        }
    }

    #[test]
    fn native_cli_add_exact_resume_and_reject_mismatches() {
        let tmp = prepare("occupied");
        let coords = fs::read(Path::new(DIR).join("occupied-before.txt")).unwrap();
        fs::write(tmp.0.join("start.txt"), coords).unwrap();
        let run = |args: &[&str]| {
            let o = tmp
                .cmd()
                .args(["-f", "short.inp"])
                .args(args)
                .output()
                .unwrap();
            assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        };
        run(&["-a", "add.inp", "--check"]);
        run(&["-s", "123", "-c", "start.txt", "--out", "first"]);
        run(&[
            "-a",
            "add.inp",
            "-r",
            "first/restart.rsdat",
            "--out",
            "full",
        ]);
        run(&[
            "--add",
            "add.inp",
            "-r",
            "first/restart.rsdat",
            "--until",
            "15",
            "--out",
            "middle",
        ]);
        run(&[
            "-a",
            "add.inp",
            "-r",
            "middle/restart.rsdat",
            "--out",
            "last",
        ]);
        let checkpoint =
            |part: &str| fs::read_to_string(tmp.0.join(part).join("restart.rsdat")).unwrap();
        assert_eq!(checkpoint("full"), checkpoint("last"));
        let model = Model::load_with_add(tmp.input(), tmp.0.join("add.inp")).unwrap();
        let start = tmp.0.join("first/restart.rsdat");
        let mid = tmp.0.join("middle/restart.rsdat");
        assert!(Simulation::new(&model, 123).is_err());
        let sim = Simulation::restore(&model, &start).unwrap();
        assert_eq!(
            (
                sim.iteration(),
                sim.population(),
                sim.surface_bound(),
                sim.association_count()
            ),
            (10, 2, 1, 1)
        );
        let snapshot = sim.snapshot();
        assert_eq!(snapshot.lines().nth(3), checkpoint("first").lines().nth(3));
        let reference = model.with_serial_add().unwrap();
        assert!(Simulation::restore(&reference, &mid).is_err());
        let replay = Simulation::restore(&reference, &start).unwrap().snapshot();
        let field = |s: &str, row: usize, k: usize| {
            s.lines()
                .nth(row)
                .unwrap()
                .split_whitespace()
                .nth(k)
                .unwrap()
                .to_owned()
        };
        assert_ne!(field(&snapshot, 1, 3), field(&replay, 1, 3));
        assert_ne!(field(&snapshot, 4, 2), "0");
        assert_eq!(field(&replay, 4, 2), "0");
        for args in [
            vec!["-a", "add.inp"],
            vec!["-r", "middle/restart.rsdat"],
            vec!["--serial-add", "-r", "first/restart.rsdat"],
        ] {
            assert!(!tmp
                .cmd()
                .args(["-f", "short.inp"])
                .args(args)
                .output()
                .unwrap()
                .status
                .success());
        }
        tmp.replace("add.inp", "nItr = 21", "nItr = 22");
        let changed = Model::load_with_add(tmp.input(), tmp.0.join("add.inp")).unwrap();
        assert!(Simulation::restore(&changed, &mid).is_err());
        tmp.replace("add.inp", "nItr = 22", "nItr = 10");
        let early = Model::load_with_add(tmp.input(), tmp.0.join("add.inp")).unwrap();
        assert!(Simulation::restore(&early, &start).is_err());
        assert!(!tmp.0.join("DATA").exists());
    }

    #[test]
    fn incompatible_additions_are_rejected() {
        for (from, to) in [
            ("B : 1", "A : 1"),
            ("B : 1", "B : 0"),
            ("B : 1", "B : 1\nC : 1"),
            ("nItr = 21", "timeStep = 1\nnItr = 21"),
            ("B(b)", "B(m)"),
        ] {
            let tmp = prepare("free");
            tmp.replace("add.inp", from, to);
            assert!(Model::load_with_add(tmp.input(), tmp.0.join("add.inp")).is_err());
        }
    }
}

mod sphere_rod {
    use super::*;
    pub(super) const DIR: &str = "tests/fixtures/sphere_rod";
    #[test]
    fn spherical_carrier_checkpoint_and_legacy_replay() {
        let tmp = Temp::case("testAdd/sphere");
        let file = Path::new(DIR).join("large-cycle");
        fs::copy(file.with_extension("inp"), tmp.input()).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::with_coordinates(&model, 2, file.with_extension("txt")).unwrap();
        let path = tmp.0.join("carrier.rsdat");
        let snapshot = sim.snapshot();
        let (_, body) = snapshot.split_once('\n').unwrap();
        let lines = body.lines().collect::<Vec<_>>();
        let at = lines.len() - 2;
        let old = format!("{}\n", lines[..at].join("\n"));
        let write = |version, body: &str| {
            let sum = digest_bytes(body.as_bytes());
            fs::write(&path, format!("NERDSS-RS {version} {sum:016x}\n{body}")).unwrap();
        };
        // Recompute checksums so each failure exercises payload validation.
        for tail in [
            String::new(),
            format!("{}\n{}\n", lines[at], lines[at]),
            format!("{}\n{}\n", lines[at + 1], lines[at]),
            "0 0 0\n0 0 0.0001\n".into(),
            "100 0 0\n99.9999 0 0\n".into(),
            format!("{}\nNaN 0 0\n", lines[at]),
        ] {
            write(22, &format!("{old}{tail}"));
            assert!(Simulation::restore(&model, &path).is_err());
        }
        write(8, body);
        assert!(Simulation::restore(&model, &path).is_err());
        write(8, &old);
        let mut legacy = Simulation::restore(&model, &path).unwrap();
        assert_eq!(legacy.snapshot(), fs::read_to_string(&path).unwrap());
        let out = tmp.0.join("missing-carrier");
        assert!(legacy.run_to_with_cpp(1, &out).unwrap_err().contains("v22"));
        assert!(!out.exists());
        for _ in 0..10 {
            let state = sim.snapshot();
            fs::write(&path, &state).unwrap();
            let mut split = Simulation::restore(&model, &path).unwrap();
            assert_eq!(state, split.snapshot());
            sim.step().unwrap();
            split.step().unwrap();
            legacy.step().unwrap();
            assert_eq!(sim.snapshot(), split.snapshot());
            assert!(legacy.snapshot().starts_with("NERDSS-RS 8 "));
            assert_eq!(legacy.surface_bound(), sim.surface_bound());
        }
    }
    fn check(mode: &str) {
        for (label, template, radius, capacity, dense) in [
            ("small", "testAdd/sphere/1", 70., 3755, 3300),
            ("large", "testAdd/sphere", 341., 24839, 79000),
        ] {
            let name = format!("{label}-{mode}");
            let tmp = Temp::case(template);
            let file = Path::new(DIR).join(&name);
            fs::copy(file.with_extension("inp"), tmp.input()).unwrap();
            let model = Model::load(tmp.input()).unwrap();
            assert_eq!(model.sphere_radius(), Some(radius));
            let sites = if matches!(mode, "capture" | "cycle") {
                dense
            } else {
                capacity
            };
            let n = if mode == "population" { 100 } else { 1 };
            verify_trace(
                &tmp,
                &model,
                DIR,
                &name,
                || {
                    if matches!(mode, "free" | "population") {
                        Simulation::new(&model, 123)
                    } else {
                        Simulation::with_coordinates(&model, 123, file.with_extension("txt"))
                    }
                    .unwrap()
                },
                |sim, counts| {
                    let [available, other, free, bound]: [usize; 4] = counts.try_into().unwrap();
                    assert_eq!(available + bound, sites);
                    assert_eq!((other, free + bound), (n, n));
                    assert_eq!(sim.surface_bound(), bound);
                    assert_eq!(sim.surface_free(), Some(available));
                    assert_eq!(sim.links().count(), 0);
                    assert!(sim.snapshot().starts_with("NERDSS-RS 22 "));
                },
            );
            for (table, suffix) in [
                ("bound_pair_time.dat", "pairs"),
                ("event_counters_time.dat", "events"),
            ] {
                assert_eq!(
                    fs::read_to_string(tmp.0.join("out").join(table)).unwrap(),
                    fs::read_to_string(Path::new(DIR).join(format!("{name}-{suffix}.txt")))
                        .unwrap()
                );
            }
        }
    }
    #[test]
    #[ignore = "multi-seed 1000-step probes on PBS"]
    fn long_spherical_replay() {
        replay_rods("long.txt", [123, 1, 2, 3, 4, 5, 6, 7]);
    }

    #[test]
    #[ignore = "additional spherical seeds on PBS"]
    fn additional_spherical_replay() {
        replay_rods("holdout.txt", [8, 9, 10, 11, 12, 13, 14, 15]);
    }

    fn replay_rods(reference: &str, seeds: [u32; 8]) {
        let reference = fs::read_to_string(Path::new(DIR).join(reference)).unwrap();
        let mut rows = reference.lines();
        assert_eq!(
            rows.next(),
            Some("case seed events bound_steps occupancy_hash rng_hash")
        );
        for (label, template, capacity) in [
            ("small", "testAdd/sphere/1", 3300),
            ("large", "testAdd/sphere", 79000),
        ] {
            for mode in ["capture", "cycle"] {
                let name = format!("{label}-{mode}");
                let file = Path::new(DIR).join(&name);
                let tmp = Temp::case(template);
                let input = fs::read_to_string(file.with_extension("inp"))
                    .unwrap()
                    .replace("nItr = 11", "nItr = 1001")
                    .replace("checkPoint = 1", "RNGwrite = true\n    checkPoint = 500")
                    .replace("restartWrite = 10", "restartWrite = 500");
                fs::write(tmp.input(), input).unwrap();
                let model = Model::load(tmp.input()).unwrap();
                for seed in seeds {
                    let mut sim =
                        Simulation::with_coordinates(&model, seed, file.with_extension("txt"))
                            .unwrap();
                    let mut states = Vec::new();
                    let mut events = 0;
                    for i in 0..=1000 {
                        if i > 0 {
                            sim.step().unwrap();
                        }
                        if i == 333 {
                            let path = tmp.0.join("split.rsdat");
                            fs::write(&path, sim.snapshot()).unwrap();
                            sim = Simulation::restore(&model, path).unwrap();
                        }
                        let bound = sim.surface_bound();
                        assert!(bound <= 1);
                        assert_eq!(sim.surface_free(), Some(capacity - bound));
                        if bound == 1 && states.last() == Some(&0) {
                            events += 1;
                        }
                        assert_eq!(sim.association_count(), events, "{name} {seed} step {i}");
                        states.push(bound as u8);
                    }
                    let out = tmp.0.join(seed.to_string());
                    sim.run_to(1000, &out).unwrap();
                    let rng = fs::read(out.join("rng_state")).unwrap();
                    assert_eq!(rng.len(), 5000);
                    let total = states.iter().filter(|&&b| b == 1).count();
                    let row = format!(
                        "{name} {seed} {events} {total} {:016x} {:016x}",
                        digest_bytes(&states),
                        digest_bytes(&rng)
                    );
                    assert_eq!(rows.next(), Some(row.as_str()));
                }
            }
        }
        assert!(rows.next().is_none());
    }

    #[test]
    fn free_and_near() {
        check("free");
        check("near");
    }
    #[test]
    fn attachment_and_release() {
        check("capture");
        check("cycle");
    }
    #[test]
    #[ignore = "population regression runs under PBS"]
    fn population() {
        check("population");
        for template in ["testAdd/sphere/1", "testAdd/sphere"] {
            super::implicit::continuation(template);
        }
    }
    #[test]
    fn reject_unvalidated_mobility_and_shapes() {
        for (file, from, to) in [
            ("A.mol", "[0,0,0]", "[1,1,1]"),
            ("M.mol", "[0,0,0]", "[1,1,0]"),
            ("A.mol", "-0.1000", "-0.1200"),
        ] {
            let tmp = Temp::case("testAdd/sphere/1");
            tmp.replace(file, from, to);
            assert!(Model::load(tmp.input()).is_err());
        }
    }
}

mod free_sphere {
    use super::*;
    const DIR: &str = "tests/fixtures/free_sphere";

    fn prepare(name: &str) -> Temp {
        let tmp = Temp::case(if matches!(name, "source" | "removal") {
            "create_destroy"
        } else {
            "unimolecular_reverse"
        });
        fs::copy(Path::new(DIR).join(format!("{name}.inp")), tmp.input()).unwrap();
        tmp
    }

    #[test]
    fn guarded_serial_controls() {
        for name in ["free", "wall", "states", "source", "removal"] {
            let tmp = prepare(name);
            let model = Model::load(tmp.input()).unwrap();
            let radius = if matches!(name, "source" | "removal") {
                100.
            } else {
                25.
            };
            assert_eq!(model.sphere_radius(), Some(radius));
            assert!(!model.is_mixed() && !model.uses_implicit_surface());
            verify_trace(
                &tmp,
                &model,
                DIR,
                name,
                || {
                    if name == "wall" {
                        Simulation::with_coordinates(&model, 123, Path::new(DIR).join("wall.txt"))
                    } else {
                        Simulation::new(&model, 123)
                    }
                    .unwrap()
                },
                |sim, counts| {
                    assert_eq!(sim.population(), counts.iter().sum::<usize>());
                    if matches!(name, "source" | "removal") {
                        assert_eq!(counts[1], 1);
                    }
                    let version = if name == "removal" && sim.iteration() >= 5 {
                        12
                    } else {
                        2
                    };
                    assert!(sim.snapshot().starts_with(&format!("NERDSS-RS {version} ")));
                },
            );
            if name == "removal" {
                let text = fs::read_to_string(tmp.0.join("out/trajectory.xyz")).unwrap();
                let raw = fs::read_to_string(Path::new(DIR).join("removal-raw.txt")).unwrap();
                let mut hashes = raw.lines();
                let mut lines = text.split_inclusive('\n');
                for i in 0..=6 {
                    let rows = lines.next().unwrap().trim().parse::<usize>().unwrap();
                    let body = lines.by_ref().take(rows + 1).collect::<String>();
                    if i >= 5 {
                        let frame = format!("{}\n{body}", rows + 2);
                        let hash = digest_bytes(frame.as_bytes());
                        assert_eq!(hashes.next().unwrap(), format!("{i} {hash:016x}"));
                    }
                }
                assert_eq!(hashes.next(), None);
            }
        }
    }

    #[test]
    fn serial_checkpoint_and_equal_sized_box_are_distinct() {
        let tmp = prepare("states");
        let model = Model::load(tmp.input()).unwrap();
        let file = Path::new(DIR).join("restart5.txt");
        let mut resumed =
            Simulation::import_cpp_with_rng(&model, &file, Path::new(DIR).join("rng5.bin"))
                .unwrap();
        let mut full = Simulation::new(&model, 123).unwrap();
        full.run_to_with_cpp(5, tmp.0.join("export")).unwrap();
        let export = tmp.0.join("export/restart.dat");
        let mut roundtrip =
            Simulation::import_cpp_with_rng(&model, &export, tmp.0.join("export/rng_state"))
                .unwrap();
        assert_eq!(roundtrip.snapshot(), full.snapshot());
        for sim in [&mut full, &mut resumed, &mut roundtrip] {
            for _ in 5..10 {
                sim.step().unwrap();
            }
        }
        assert_eq!(roundtrip.snapshot(), full.snapshot());
        assert_eq!(resumed.snapshot(), full.snapshot());
        tmp.replace(
            "short.inp",
            "isSphere = true\n    sphereR = 25",
            "waterBox = [50,50,50]",
        );
        let cube = Model::load(tmp.input()).unwrap();
        assert!(Simulation::import_cpp(&cube, &file, 1).is_err());
        Simulation::new(&cube, 123)
            .unwrap()
            .run_to_with_cpp(5, tmp.0.join("cube"))
            .unwrap();
        assert!(Simulation::import_cpp(&model, tmp.0.join("cube/restart.dat"), 1).is_err());
    }

    #[test]
    fn corners_do_not_belong_to_the_sphere() {
        let tmp = prepare("wall");
        let model = Model::load(tmp.input()).unwrap();
        let path = tmp.0.join("start");
        fs::write(
            &path,
            "ATOM      1 COM    A     1      15.000  20.000   0.000\n",
        )
        .unwrap();
        let sim = Simulation::with_coordinates(&model, 123, &path).unwrap();
        fs::write(
            &path,
            "ATOM      1 COM    A     1      15.001  20.000   0.000\n",
        )
        .unwrap();
        assert!(Simulation::with_coordinates(&model, 123, &path).is_err());
        let snapshot = sim.snapshot();
        let body = snapshot
            .split_once('\n')
            .unwrap()
            .1
            .replace("\n0 0 15 20 ", "\n0 0 16 20 ");
        let hash = digest_bytes(body.as_bytes());
        fs::write(&path, format!("NERDSS-RS 2 {hash:016x}\n{body}")).unwrap();
        assert!(Simulation::restore(&model, &path)
            .err()
            .unwrap()
            .contains("outside sphere"));
        let tmp = Temp::case("pair");
        tmp.replace(
            "short.inp",
            "WaterBox = [939.993,939.993,939.993]",
            "isSphere = true\nsphereR = 1",
        );
        assert!(Model::load(tmp.input())
            .unwrap_err()
            .contains("spherical pair"));
    }

    #[test]
    #[ignore = "spherical placement and turnover statistics on PBS"]
    fn spherical_population_ensemble() {
        let tmp = prepare("removal");
        tmp.replace("short.inp", "nItr = 7", "nItr = 201");
        let model = Model::load(tmp.input()).unwrap();
        let seeds = 256;
        let mut total = 0.;
        let mut radial = 0.;
        for seed in 1..=seeds {
            let mut sim = Simulation::new(&model, seed).unwrap();
            // Initially there is one tracer, sampled uniformly in volume.
            radial += sim
                .snapshot()
                .lines()
                .nth(3)
                .unwrap()
                .split_whitespace()
                .skip(2)
                .take(3)
                .map(|s| (s.parse::<f64>().unwrap() / 100.).powi(2))
                .sum::<f64>();
            for _ in 0..200 {
                sim.step().unwrap();
            }
            total += (sim.population() - 1) as f64;
        }
        let n = f64::from(seeds);
        let survival = (-0.1_f64).exp();
        let mean =
            0.6022 * (4. * std::f64::consts::PI / 3.) * (1. - survival.powi(200)) / (1. - survival);
        println!(
            "sphere mean r²/R² {}, surviving population {}, expected {mean}",
            radial / n,
            total / n
        );
        assert!((radial / n - 0.6).abs() < 6. * ((3. / 7. - 0.36) / n).sqrt());
        assert!((total / n - mean).abs() < 6. * (mean / n).sqrt());
    }

    #[test]
    fn repeated_replacement_never_escapes_the_wall() {
        let tmp = prepare("source");
        tmp.replace("short.inp", "onRate3Dka = 0   # s-1", "onRate3Dka = 1e12");
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        let mut split = sim.clone();
        let file = tmp.0.join("resume");
        for _ in 0..10 {
            sim.step().unwrap();
            split.step().unwrap();
            fs::write(&file, split.snapshot()).unwrap();
            split = Simulation::restore(&model, &file).unwrap();
            assert_eq!(sim.snapshot(), split.snapshot());
            assert!(sim.population() < 12);
        }
    }
}

mod sphere_pair {
    use super::*;
    pub(super) const DIR: &str = "tests/fixtures/sphere_pair";

    #[test]
    fn serial_sphere_pair_restarts_cover_all_six_controls() {
        for name in ["random", "ordinary", "bound", "cycle", "edge", "many"] {
            let tmp = Temp::case("pair");
            let path = Path::new(DIR).join(name);
            fs::copy(path.with_extension("inp"), tmp.input()).unwrap();
            let mut model = Model::load(tmp.input()).unwrap();
            if name == "many" {
                model = model.with_serial_neighbors().unwrap();
            }
            let original = || {
                if name == "random" {
                    Simulation::new(&model, 123).unwrap()
                } else {
                    Simulation::with_coordinates(&model, 123, path.with_extension("txt")).unwrap()
                }
            };
            let mut control = original();
            let mut full = original();
            let serial = Path::new("tests/fixtures/serial_sphere_pairs").join(format!("{name}-3"));
            let read = || {
                Simulation::import_cpp_with_rng(
                    &model,
                    serial.with_extension("txt"),
                    serial.with_extension("bin"),
                )
                .unwrap()
            };
            let out = tmp.0.join("export");
            full.run_to_with_cpp(10, &out).unwrap();
            for step in 1..=10 {
                control.step().unwrap();
                let restored = Simulation::import_cpp_with_rng(
                    &model,
                    out.join(format!("RESTARTS/restart{step}.dat")),
                    out.join(format!("RESTARTS/rng_state{step}")),
                )
                .unwrap();
                assert_eq!(control.snapshot(), restored.snapshot(), "{name} {step}");
            }
            let mut control = original();
            for _ in 0..3 {
                control.step().unwrap();
            }
            verify_trace(&tmp, &model, DIR, name, read, |sim, _| {
                assert_eq!(control.iteration(), sim.iteration());
                assert_eq!(control.association_count(), sim.association_count());
                assert!(control.links().eq(sim.links()));
                assert!(control.snapshot().lines().skip(1).take(2).eq(sim
                    .snapshot()
                    .lines()
                    .skip(1)
                    .take(2)));
                if control.iteration() < 10 {
                    control.step().unwrap();
                }
            });
        }
    }

    #[test]
    fn serial_sphere_pair_rejects_cube_and_radial_escapes() {
        let tmp = Temp::case("pair");
        fs::copy(Path::new(DIR).join("edge.inp"), tmp.input()).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let case = Path::new("tests/fixtures/serial_sphere_pairs/edge-3.txt");
        let state = fs::read_to_string(case).unwrap();
        let xyz = state
            .split("#All Molecules and coordinates")
            .nth(1)
            .unwrap()
            .lines()
            .nth(4)
            .unwrap();
        let path = tmp.0.join("corrupt");
        // Keep the site and center together. Both lie inside the enclosing cube.
        assert_eq!(state.matches(xyz).count(), 2);
        fs::write(&path, state.replace(xyz, "20 20 0")).unwrap();
        assert!(Simulation::import_cpp(&model, &path, 1)
            .err()
            .unwrap()
            .contains("outside sphere"));
        fs::write(&path, state.replace("0 0 0 1 25.", "0 0 0 1 24.")).unwrap();
        assert!(Simulation::import_cpp(&model, &path, 1)
            .err()
            .unwrap()
            .contains("boundary geometry"));
        tmp.replace("short.inp", "isSphere = true", "waterBox = [50,50,50]");
        tmp.replace("short.inp", "sphereR = 25", "");
        let cube = Model::load(tmp.input()).unwrap();
        assert!(Simulation::import_cpp(&cube, case, 1)
            .err()
            .unwrap()
            .contains("boundary geometry"));
    }

    fn compare(name: &str) {
        let tmp = Temp::case("pair");
        let path = Path::new(DIR).join(name);
        fs::copy(path.with_extension("inp"), tmp.input()).unwrap();
        let mut model = Model::load(tmp.input()).unwrap();
        if name == "many" {
            model = model.with_serial_neighbors().unwrap();
        }
        assert_eq!(model.sphere_radius(), Some(25.));
        assert!(model.uses_dynamic_pairs() && !model.is_mixed());
        let copies = if name == "many" { 3 } else { 1 };
        verify_trace(
            &tmp,
            &model,
            DIR,
            name,
            || {
                if name == "random" {
                    Simulation::new(&model, 123)
                } else {
                    Simulation::with_coordinates(&model, 123, path.with_extension("txt"))
                }
                .unwrap()
            },
            |sim, counts| {
                let [a, b, joined]: [usize; 3] = counts.try_into().unwrap();
                assert_eq!((a + joined, b + joined), (copies, copies));
                assert_eq!(sim.links().count(), joined);
                assert_eq!(sim.complex_count(), 2 * copies - joined);
                assert!(sim.snapshot().starts_with("NERDSS-RS 4 "));
            },
        );
        for (file, label) in [
            ("bound_pair_time.dat", "pairs"),
            ("event_counters_time.dat", "events"),
        ] {
            assert_eq!(
                fs::read_to_string(tmp.0.join("out").join(file)).unwrap(),
                fs::read_to_string(Path::new(DIR).join(format!("{name}-{label}.txt"))).unwrap(),
                "{name}"
            );
        }
    }

    #[test]
    fn packed_points_restart_after_relocation() {
        let tmp = Temp::case("pair");
        fs::copy(Path::new(DIR).join("many.inp"), tmp.input()).unwrap();
        tmp.replace("short.inp", "sphereR = 25", "sphereR = 4");
        tmp.replace("short.inp", " : 3", " : 8");
        let model = Model::load(tmp.input()).unwrap();
        let path = tmp.0.join("save");
        let mut sim = Simulation::new(&model, 123).unwrap();
        for i in 0..=10 {
            if i != 0 {
                sim.step().unwrap();
            }
            assert_eq!(sim.population(), 16);
            let snapshot = sim.snapshot();
            fs::write(&path, &snapshot).unwrap();
            sim = Simulation::restore(&model, &path).unwrap();
            assert_eq!(sim.snapshot(), snapshot);
        }
    }

    #[test]
    fn serial_neighbor_comparison_changes_only_the_requested_run() {
        let tmp = Temp::case("pair");
        let path = Path::new(DIR).join("many");
        fs::copy(path.with_extension("inp"), tmp.input()).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let serial = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let start = path.with_extension("txt");
        let mut full = Simulation::with_coordinates(&model, 123, &start).unwrap();
        let mut restricted = Simulation::with_coordinates(&serial, 123, &start).unwrap();
        let restart = tmp.0.join("state");
        let cursor = |sim: &Simulation<'_>| {
            sim.snapshot()
                .lines()
                .nth(1)
                .unwrap()
                .split_whitespace()
                .nth(3)
                .unwrap()
                .parse::<usize>()
                .unwrap()
        };
        full.step().unwrap();
        restricted.step().unwrap();
        assert_eq!((cursor(&full), cursor(&restricted)), (52, 50));
        assert_eq!(full.links().count(), 3);
        fs::write(&restart, restricted.snapshot()).unwrap();
        assert!(Simulation::restore(&model, &restart).is_err());
        fs::write(&restart, full.snapshot()).unwrap();
        assert!(Simulation::restore(&serial, &restart).is_err());
        let mut split = Simulation::restore(&model, &restart).unwrap();
        for _ in 1..10 {
            full.step().unwrap();
            split.step().unwrap();
            assert_eq!(full.snapshot(), split.snapshot());
        }
    }

    #[test]
    fn release_precision_shift_cannot_leave_the_wall() {
        let tmp = Temp::case("pair");
        fs::copy(Path::new(DIR).join("cycle.inp"), tmp.input()).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let path = tmp.0.join("coords");
        // A is at the wall. Its usual x displacement would be outward.
        fs::write(&path,"ATOM      1 COM    A     1      15.000  20.000   0.000\nATOM      2 COM    R     2      13.000  20.000   0.000\n").unwrap();
        let mut sim = Simulation::with_coordinates(&model, 123, &path).unwrap();
        sim.step().unwrap();
        assert_eq!(sim.links().count(), 1);
        // Translate both ends together to keep the distance valid while
        // moving one end into the bounding cube outside the sphere.
        let saved = sim.snapshot();
        let body = saved
            .split_once('\n')
            .unwrap()
            .1
            .replace(" 15 20 0 ", " 16 20 0 ")
            .replace(" 13 20 0 ", " 14 20 0 ");
        let hash = digest_bytes(body.as_bytes());
        fs::write(&path, format!("NERDSS-RS 4 {hash:016x}\n{body}")).unwrap();
        assert!(Simulation::restore(&model, &path)
            .err()
            .unwrap()
            .contains("outside sphere"));
        sim.step().unwrap();
        assert_eq!(sim.links().count(), 0);
        let snapshot = sim.snapshot();
        assert!(snapshot.lines().nth(3).unwrap().starts_with("0 0 15 20 0 "));
        fs::write(&path, &snapshot).unwrap();
        assert_eq!(
            Simulation::restore(&model, &path).unwrap().snapshot(),
            snapshot
        );
    }

    #[test]
    #[ignore = "8192 spherical contact and release trials on PBS"]
    fn contact_statistics_at_wall() {
        let tmp = Temp::case("pair");
        fs::copy(Path::new(DIR).join("ordinary.inp"), tmp.input()).unwrap();
        tmp.replace(
            "short.inp",
            "offRatekb = 99.15",
            "offRatekb = 6931471.805599453",
        );
        let model = Model::load(tmp.input()).unwrap();
        let path = tmp.0.join("coords");
        fs::write(&path,"ATOM      1 COM    A     1      -1.000  24.975   0.000\nATOM      2 COM    R     2       1.000  24.975   0.000\n").unwrap();
        let mut bound = 0;
        let mut released = 0;
        for seed in 1..=8192 {
            let mut sim = Simulation::with_coordinates(&model, seed, &path).unwrap();
            sim.step().unwrap();
            if sim.links().count() == 1 {
                bound += 1;
                sim.step().unwrap();
                released += usize::from(sim.links().count() == 0);
            }
        }
        for (count, total, p) in [
            (bound, 8192, 0.36819736011401283_f64),
            (released, bound, 0.5),
        ] {
            let n = total as f64;
            println!("wall {count}/{total}, expected {p}");
            assert!((count as f64 / n - p).abs() < 6. * (p * (1. - p) / n).sqrt());
        }
    }

    #[test]
    fn survival_and_free_motion() {
        compare("random");
        compare("ordinary");
    }

    #[test]
    fn wall_and_bulk_dimers() {
        compare("bound");
        compare("edge");
    }

    #[test]
    fn repeated_release() {
        compare("cycle");
        compare("many");
    }
}

mod sphere_assembly {
    use super::*;
    const DIR: &str = "tests/fixtures/sphere_assembly";
    fn fixture(label: &str, mode: &str) -> Temp {
        let tmp = Temp::case(if label == "two" {
            "homoTrimer"
        } else {
            "clathrin"
        });
        let suffix = if mode == "cycle" { "-cycle" } else { "" };
        fs::copy(format!("{DIR}/{label}{suffix}.inp"), tmp.input()).unwrap();
        tmp
    }
    #[test]
    fn rotating_bulk_assembly_traces() {
        for label in ["two", "seven"] {
            for mode in ["free", "bound", "cycle", "wall", "bounce"] {
                let tmp = fixture(label, mode);
                let model = Model::load(tmp.input()).unwrap();
                let name = format!("{label}-{mode}");
                let coords = if mode == "cycle" { "bound" } else { mode };
                verify_trace(
                    &tmp,
                    &model,
                    DIR,
                    &name,
                    || {
                        if mode == "free" {
                            Simulation::new(&model, 123)
                        } else {
                            Simulation::with_coordinates(
                                &model,
                                123,
                                format!("{DIR}/{label}-{coords}.txt"),
                            )
                        }
                        .unwrap()
                    },
                    |sim, counts| {
                        let sites = if label == "two" { 2 } else { 7 };
                        let links = sim.links().count();
                        assert_eq!(links, counts[sites..].iter().sum::<usize>());
                        assert_eq!(counts[..sites].iter().sum::<usize>() + 2 * links, 2 * sites);
                        let version = if sites == 2 { 5 } else { 7 };
                        assert!(sim.snapshot().starts_with(&format!("NERDSS-RS {version} ")));
                    },
                );
                for (table, suffix) in [
                    ("bound_pair_time.dat", "pairs"),
                    ("event_counters_time.dat", "events"),
                    ("observables_time.dat", "observables"),
                ] {
                    if suffix == "observables" && label == "two" {
                        continue;
                    }
                    assert_eq!(
                        fs::read_to_string(tmp.0.join("out").join(table)).unwrap(),
                        fs::read_to_string(format!("{DIR}/{name}-{suffix}.txt")).unwrap(),
                        "{name} {table}"
                    );
                }
            }
        }
    }

    #[test]
    #[ignore = "long rigid reflections on PBS"]
    fn long_rigid_reflection_and_restart() {
        for label in ["two", "seven"] {
            let tmp = fixture(label, "bound");
            tmp.replace("short.inp", "nItr = 11", "nItr = 2049");
            let model = Model::load(tmp.input()).unwrap();
            let mut sim =
                Simulation::with_coordinates(&model, 123, format!("{DIR}/{label}-bounce.txt"))
                    .unwrap();
            let mut split: Option<Simulation<'_>> = None;
            let path = tmp.0.join("resume.rsdat");
            for step in 1..=2048 {
                sim.step().unwrap();
                assert_eq!(sim.links().count(), 1);
                if let Some(rest) = &mut split {
                    rest.step().unwrap();
                    assert_eq!(rest.snapshot(), sim.snapshot());
                }
                if step == 733 || step % 128 == 0 {
                    fs::write(&path, sim.snapshot()).unwrap();
                    let restored = Simulation::restore(&model, &path).unwrap();
                    assert_eq!(restored.snapshot(), sim.snapshot());
                    if step == 733 {
                        split = Some(restored);
                    }
                }
            }
        }
    }
}

const SERIAL_PAIRS: &str = "tests/fixtures/serial_pairs";

#[test]
fn serial_pair_checkpoints_continue_the_original_trace() {
    for (name, step) in [
        ("history", 3),
        ("dual", 1),
        ("partial", 3),
        ("partial", 5),
        ("self", 3),
        ("compete", 1),
        ("spectator", 3),
        ("reverse", 2),
    ] {
        let tmp = Temp::new();
        let case = Path::new(NETWORK).join(name);
        let model = Model::load(case.with_extension("inp")).unwrap();
        let checkpoint = Path::new(SERIAL_PAIRS).join(format!("{name}-{step}"));
        let start = || {
            Simulation::import_cpp_with_rng(
                &model,
                checkpoint.with_extension("txt"),
                checkpoint.with_extension("bin"),
            )
            .unwrap()
        };
        let mut control =
            Simulation::with_coordinates(&model, 123, case.with_extension("txt")).unwrap();
        for _ in 0..step {
            control.step().unwrap();
        }
        verify_trace(&tmp, &model, NETWORK, name, start, |sim, _| {
            let current = sim.iteration();
            assert_eq!(control.iteration(), current);
            assert_eq!(
                control.links().collect::<Vec<_>>(),
                sim.links().collect::<Vec<_>>(),
                "{name} at {current}"
            );
            assert_eq!(sim.association_origin(), 0);
            assert_eq!(sim.association_count(), control.association_count());
            let saved = sim.snapshot();
            let reference = control.snapshot();
            assert!(
                saved
                    .lines()
                    .skip(1)
                    .take(2)
                    .eq(reference.lines().skip(1).take(2)),
                "RNG or counters at {name} {current}"
            );
            if name == "history" && current == step {
                let values = saved.lines().skip(3 + sim.population()).collect::<Vec<_>>();
                assert_eq!(values.len(), 3);
                assert!(values[1].ends_with(" 0.9889822267275115"));
                assert!(values[2].ends_with(" 1.0580635151101176"));
            }
            if name == "partial" && current == 5 {
                assert!(saved.contains("\n1 0 5 0\n0 0 4 0\n"));
            }
            if current < model.last_iteration() {
                control.step().unwrap();
            }
        });
    }
}

#[test]
fn damaged_serial_pair_records_are_rejected() {
    let dir = Temp::new();
    let path = dir.0.join("invalid.dat");
    for (name, from, to, reason) in [
        (
            "dual-1",
            "2 1 2\n0\n1\n0 a",
            "2 1 1\n0\n1\n0 a",
            "partner mismatch",
        ),
        (
            "dual-1",
            "B(b!1).A(a!1)",
            "A(a!1).B(b!1)",
            "product mismatch",
        ),
        ("dual-1", "100000000.000", "100000001.000", "rate mismatch"),
        (
            "dual-1",
            "2 0 0\n1 2\n1 0",
            "3 0 0\n1 2\n1 0",
            "bond partner",
        ),
        (
            "dual-1",
            "2 0 2\n3 1 1 0",
            "2 0 3\n3 1 1 0",
            "membership mismatch",
        ),
        ("dual-1", "0 0 0 2 20", "0 0 0 1 20", "association counters"),
        (
            "dual-1",
            "2 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 ",
            "1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 ",
            "histogram",
        ),
        (
            "partial-5",
            "2\n 1 0\n2\n 2 3",
            "2\n 1 1\n2\n 2 3",
            "bond list",
        ),
        (
            "partial-5",
            "2\n 1 0\n2\n 2 3",
            "1\n 1\n2\n 2 3",
            "incomplete",
        ),
        (
            "history-3",
            "2 1 2\n2 0 0",
            "2 2 2\n2 0 0",
            "encounter partner",
        ),
        (
            "history-3",
            "2 1 2\n2 0 0",
            "2 1 2\n1 0",
            "encounter arrays",
        ),
        ("history-3", "0.99993266", "0.89993266", "survival"),
        (
            "history-3",
            "0.9889822",
            "-0.9889822",
            "weighted probability",
        ),
    ] {
        let (base, _) = name.split_once('-').unwrap();
        let model = Model::load(Path::new(NETWORK).join(format!("{base}.inp"))).unwrap();
        let original =
            fs::read_to_string(Path::new(SERIAL_PAIRS).join(format!("{name}.txt"))).unwrap();
        assert!(original.contains(from), "{name} {from}");
        fs::write(&path, original.replacen(from, to, 1)).unwrap();
        let error = Simulation::import_cpp(&model, &path, 7).err().unwrap();
        assert!(
            error.contains(reason),
            "{name}, wanted {reason}, got {error}"
        );
    }
}

#[test]
fn serial_pair_seed_replaces_only_the_stream_and_mismatched_models_fail() {
    let model = Model::load(Path::new(NETWORK).join("history.inp")).unwrap();
    let path = Path::new(SERIAL_PAIRS).join("history-3.txt");
    let a = Simulation::import_cpp(&model, &path, 17)
        .unwrap()
        .snapshot();
    let b = Simulation::import_cpp_with_rng(&model, &path, path.with_extension("bin"))
        .unwrap()
        .snapshot();
    assert_ne!(a.lines().nth(2), b.lines().nth(2));
    assert!(a.lines().skip(3).eq(b.lines().skip(3)));
    let tmp = Temp::case("clock_model");
    fs::copy("tests/fixtures/turnover/bound_parent.inp", tmp.input()).unwrap();
    let model = Model::load(tmp.input()).unwrap();
    assert!(Simulation::import_cpp(&model, &path, 17).is_err());
}

// Serial bond lists keep separate sampling orders for each product. Interleaving
// different products is not part of the format. Compare every other field and
// the public link set. Later steps test that sampling within a product is stable.
fn check_serial_point_state(control: &Simulation<'_>, other: &Simulation<'_>, name: &str) {
    let payload = |s: &Simulation<'_>| {
        let snapshot = s.snapshot();
        let mut rows = snapshot
            .lines()
            .skip(1)
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let first = 2 + s.population();
        rows[first..first + s.links().count()].sort();
        rows
    };
    let a = payload(control);
    let b = payload(other);
    assert_eq!(a.len(), b.len());
    for (k, (expected, got)) in a.iter().zip(&b).enumerate() {
        assert_eq!(expected, got, "{name} step {} row {k}", control.iteration());
    }
}

#[test]
fn serial_pair_export_resumes_every_numbered_and_final_file() {
    for name in [
        "history",
        "dual",
        "partial",
        "compete",
        "reverse",
        "self",
        "spectator",
    ] {
        let tmp = Temp::new();
        let case = Path::new(NETWORK).join(name);
        let model = Model::load(case.with_extension("inp")).unwrap();
        let start =
            || Simulation::with_coordinates(&model, 123, case.with_extension("txt")).unwrap();
        let mut full = start();
        let out = tmp.0.join("export");
        full.run_to_with_cpp(10, &out).unwrap();
        let mut control = start();
        for step in 1..=10 {
            control.step().unwrap();
            let mut sim = Simulation::import_cpp_with_rng(
                &model,
                out.join(format!("RESTARTS/restart{step}.dat")),
                out.join(format!("RESTARTS/rng_state{step}")),
            )
            .unwrap();
            check_serial_point_state(&control, &sim, name);
            for _ in step..10 {
                sim.step().unwrap();
            }
            check_serial_point_state(&full, &sim, name);
        }
        let final_state =
            Simulation::import_cpp_with_rng(&model, out.join("restart.dat"), out.join("rng_state"))
                .unwrap();
        check_serial_point_state(&full, &final_state, name);
        let saved = fs::read_to_string(out.join("restart.rsdat")).unwrap();
        assert_eq!(saved, full.snapshot());
    }
}

#[test]
fn serial_pair_export_needs_complete_history_and_supported_model() {
    let tmp = Temp::new();
    let out = tmp.0.join("out");
    let model = Model::load(Path::new(NETWORK).join("partial.inp")).unwrap();
    let mut old = Simulation::restore(&model, "tests/fixtures/events/partial-v3.txt").unwrap();
    assert!(old
        .run_to_with_cpp(4, &out)
        .unwrap_err()
        .contains("complete serial"));
    assert!(!out.exists());
    let tmp = Temp::case("clock_model");
    fs::copy("tests/fixtures/turnover/bound_parent.inp", tmp.input()).unwrap();
    let model = Model::load(tmp.input()).unwrap();
    let mut sim = Simulation::new(&model, 123).unwrap();
    sim.run_to_with_cpp(3, &out).unwrap();
    let other =
        Simulation::import_cpp_with_rng(&model, out.join("restart.dat"), out.join("rng_state"))
            .unwrap();
    assert!(sim.particle_ids().eq(other.particle_ids()));
}

#[test]
fn serial_rigid_overlap_masks_and_cancelled_pose_history() {
    const OVERLAP: &str = "tests/fixtures/overlap";
    for (template, stem, masks) in [
        (
            "homoTrimer",
            "sites/homoTrimer-contact",
            &["all", "A", "omitted"][..],
        ),
        (
            "hetTrimer",
            "trimers/intrinsic-contact",
            &["all", "A", "B", "AB", "C", "near", "nearC"][..],
        ),
    ] {
        for &mask in masks {
            let tmp = Temp::case(template);
            let base = Path::new("tests/fixtures").join(stem);
            fs::copy(base.with_extension("inp"), tmp.input()).unwrap();
            fs::copy(base.with_extension("txt"), tmp.0.join("start.txt")).unwrap();
            if mask.starts_with("near") {
                tmp.replace(
                    "start.txt",
                    "40.000  40.000  40.000",
                    "-1.700  -0.751  -1.352",
                );
            } else {
                tmp.replace("short.inp", "overlapSepLimit = 2.3", "overlapSepLimit = 10");
            }
            if mask == "omitted" {
                tmp.replace("A.mol", "checkOverlap = true", "");
            } else {
                for kind in mask.chars().filter(char::is_ascii_uppercase) {
                    tmp.replace(
                        &format!("{kind}.mol"),
                        "checkOverlap = true",
                        "checkOverlap = false",
                    );
                }
            }
            let model = Model::load(tmp.input()).unwrap();
            let label = match mask {
                "B" | "AB" | "omitted" => "A",
                "C" => "all",
                _ => mask,
            };
            let reference = format!("{template}-{label}");
            verify_trace(
                &tmp,
                &model,
                OVERLAP,
                &reference,
                || Simulation::with_coordinates(&model, 123, tmp.0.join("start.txt")).unwrap(),
                |sim, _| {
                    if sim.iteration() == 1 {
                        assert_eq!(
                            sim.links().count(),
                            usize::from(matches!(label, "A" | "nearC"))
                        );
                        if reference == "homoTrimer-all" {
                            // Even the contact past the rejected draw has a prior weight.
                            assert_eq!(
                                sim.snapshot()
                                    .lines()
                                    .nth(5)
                                    .unwrap()
                                    .split_whitespace()
                                    .last(),
                                Some("2")
                            );
                        }
                    }
                },
            );
            for (file, suffix) in [
                ("bound_pair_time.dat", "pairs"),
                ("event_counters_time.dat", "events"),
            ] {
                assert_eq!(
                    fs::read_to_string(tmp.0.join("out").join(file)).unwrap(),
                    fs::read_to_string(
                        Path::new(OVERLAP).join(format!("{reference}-{suffix}.txt"))
                    )
                    .unwrap(),
                    "{template} {mask} {file}"
                );
            }
        }
    }
}

mod mixed_body {
    use super::*;
    const BASE: &str = "tests/fixtures/mixed_body";
    const SOURCE: &str = "../sample_inputs/clathrin_invitro_invivo/curved_clathrin_solution";

    fn prepare(name: &str) -> Temp {
        let tmp = Temp::new();
        for file in ["ap2.mol", "clat.mol"] {
            fs::copy(Path::new(SOURCE).join(file), tmp.0.join(file)).unwrap();
        }
        fs::copy(Path::new(BASE).join(format!("{name}.inp")), tmp.input()).unwrap();
        tmp
    }

    fn compare(name: &str, disable_cluster: bool) {
        let tmp = prepare(if name == "seed11" { "cycle" } else { name });
        if disable_cluster {
            tmp.replace(
                "short.inp",
                "clusterOverlapCheck = true",
                "clusterOverlapCheck = false",
            );
        }
        let mut model = Model::load(tmp.input()).unwrap();
        if name == "population" {
            model = model.with_serial_neighbors().unwrap();
        }
        verify_trace(
            &tmp,
            &model,
            BASE,
            name,
            || {
                if name == "population" {
                    Simulation::new(&model, 123)
                } else {
                    Simulation::with_coordinates(
                        &model,
                        if name == "seed11" { 11 } else { 123 },
                        Path::new(BASE).join(format!("{name}.txt")),
                    )
                }
                .unwrap()
            },
            |sim, counts| {
                assert!(sim.snapshot().starts_with("NERDSS-RS 7 "));
                let (a, b) = if name == "population" {
                    (472, 192)
                } else {
                    (1, 1)
                };
                assert_eq!(sim.population(), a + b);
                assert_eq!(counts[0], a);
                assert_eq!(counts[1] + counts[9..12].iter().sum::<usize>(), a);
                assert_eq!(
                    counts[5..8].iter().sum::<usize>() + counts[9..12].iter().sum::<usize>(),
                    3 * b
                );
                assert_eq!(counts[9..].iter().sum::<usize>(), sim.links().count());
                if matches!(name, "cycle" | "seed11") {
                    assert_eq!(sim.links().count() as u64, sim.iteration() % 2);
                }
                if name == "seed11" && sim.iteration() == 9 {
                    assert_eq!(&counts[9..12], &[0, 0, 1]);
                }
            },
        );
        for (file, label) in [
            ("bound_pair_time.dat", "pairs"),
            ("event_counters_time.dat", "events"),
            ("observables_time.dat", "observables"),
        ] {
            assert_eq!(
                fs::read_to_string(tmp.0.join("out").join(file)).unwrap(),
                fs::read_to_string(Path::new(BASE).join(format!("{name}-{label}.txt"))).unwrap(),
                "{name} {file}"
            );
        }
    }

    #[test]
    fn soluble_contact_changes_only_the_declared_free_site() {
        let tmp = prepare("cycle");
        let molecule = tmp.0.join("clat.mol");
        let body = fs::read_to_string(&molecule).unwrap();
        fs::write(&molecule, format!("{body}\nstate = td1~U~P\n")).unwrap();
        let original = fs::read_to_string(tmp.input()).unwrap();
        let (header, _) = original.split_once("###unbound CLAT").unwrap();
        let text = header
            .replace(
                "ap2(b2clat) + clat(td1) <-> ap2(b2clat!1).clat(td1!1)",
                "ap2(b2clat) + clat(td1~U) -> ap2(b2clat) + clat(td1~P)",
            )
            .replacen("offRatekb = 1e9", "observeLabel = converted", 1);
        fs::write(tmp.input(), format!("{text}end reactions\n")).unwrap();
        let model = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut sim =
            Simulation::with_coordinates(&model, 123, Path::new(BASE).join("cycle.txt")).unwrap();
        sim.run_to(1, tmp.0.join("out")).unwrap();
        assert_eq!(
            sim.particle_states().nth(1).unwrap().1,
            &[0, 0, 0, 1, 0, 0, 0]
        );
        assert_eq!(sim.links().count(), 0);
        assert_eq!(sim.association_count(), 0);
        assert_eq!(sim.complex_count(), 2);
        let counts = fs::read_to_string(tmp.0.join("out/copy_numbers_time.dat")).unwrap();
        assert!(counts
            .lines()
            .last()
            .unwrap()
            .ends_with(",1,1,1,1,1,0,1,1,1,1,0,0"));
        let mut res = Simulation::restore(&model, tmp.0.join("out/restart.rsdat")).unwrap();
        sim.step().unwrap();
        res.step().unwrap();
        assert_eq!(res.snapshot(), sim.snapshot());
        // A contact cannot silently substitute a different catalyst site.
        tmp.replace(
            "short.inp",
            "-> ap2(b2clat) + clat(td1~P)",
            "-> ap2(m2muh) + clat(td1~P)",
        );
        assert!(Model::load(tmp.input()).is_err());
    }

    #[test]
    fn unequal_widths_preserve_pose_and_stream_across_rebinding() {
        for name in ["far", "near", "contact", "cycle"] {
            compare(name, false);
        }
        compare("contact", true);
    }

    #[test]
    fn repeated_capture_uses_swap_removal_order_after_restart() {
        compare("seed11", false);
    }

    #[test]
    #[ignore = "664-particle serial trace on PBS"]
    fn serial_population() {
        compare("population", false);
        let model = Model::load(Path::new(SOURCE).join("parms.inp")).unwrap();
        assert_eq!(model.last_iteration(), 499_999_999);
        let mut full = Simulation::new(&model, 123).unwrap();
        let tmp = Temp::new();
        full.run_to(4, tmp.0.join("first")).unwrap();
        let mut second = Simulation::restore(&model, tmp.0.join("first/restart.rsdat")).unwrap();
        for _ in 4..10 {
            second.step().unwrap();
            full.step().unwrap();
        }
        assert_eq!(full.snapshot(), second.snapshot());
    }

    #[test]
    fn compact_template_can_come_second_and_both_widths_are_checked() {
        let tmp = prepare("near");
        let text = fs::read_to_string(tmp.input()).unwrap();
        let mut rows = text.lines().collect::<Vec<_>>();
        let a = rows
            .iter()
            .position(|s| s.trim().starts_with("ap2 :"))
            .unwrap();
        rows.swap(a, a + 1);
        fs::write(tmp.input(), rows.join("\n")).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        sim.step().unwrap();
        let saved = sim.snapshot();
        let path = tmp.0.join("checkpoint");
        fs::write(&path, &saved).unwrap();
        assert_eq!(
            Simulation::restore(&model, &path).unwrap().snapshot(),
            saved
        );
        for i in [3, 4] {
            let mut rows = saved.lines().map(str::to_owned).collect::<Vec<_>>();
            let mut particle = rows[i].split_whitespace().collect::<Vec<_>>();
            particle[5] = "100";
            rows[i] = particle.join(" ");
            let body = rows[1..].join("\n") + "\n";
            fs::write(
                &path,
                format!("NERDSS-RS 7 {:016x}\n{body}", digest_bytes(body.as_bytes())),
            )
            .unwrap();
            let error = Simulation::restore(&model, &path).err().unwrap();
            assert!(error.contains("distorted"), "{error}");
        }
        tmp.replace(
            "short.inp",
            "ap2(b2clat) + clat(td1)",
            "ap2(td1) + clat(td1)",
        );
        assert!(Model::load(tmp.input()).is_err());
    }
}

#[test]
fn bound_volume_visits_and_releases() {
    const DIR: &str = "tests/fixtures/bound_volume";
    for stem in ["contact", "cycle", "third"] {
        for enabled in [false, true] {
            let name = format!("{stem}-{enabled}");
            let tmp = Temp::case("homoTrimer");
            let base = Path::new(DIR).join(&name);
            fs::copy(base.with_extension("inp"), tmp.input()).unwrap();
            let model = Model::load(tmp.input()).unwrap();
            verify_trace(
                &tmp,
                &model,
                DIR,
                &name,
                || Simulation::with_coordinates(&model, 123, base.with_extension("txt")).unwrap(),
                |sim, counts| {
                    let expected = if stem == "cycle" {
                        sim.iteration() % 2
                    } else {
                        sim.iteration().min(1)
                    };
                    assert_eq!(sim.links().count(), expected as usize);
                    assert_eq!(counts[2], expected as usize);
                },
            );
            assert!(fs::read(tmp.0.join("out/observables_time.dat"))
                .unwrap()
                .is_empty());
            for (file, table) in [
                ("bound_pair_time.dat", "pairs"),
                ("event_counters_time.dat", "events"),
            ] {
                assert_eq!(
                    fs::read_to_string(tmp.0.join("out").join(file)).unwrap(),
                    fs::read_to_string(Path::new(DIR).join(format!("{name}-{table}.txt"))).unwrap(),
                    "{name} {file}"
                );
            }
            tmp.replace(
                "short.inp",
                &format!("excludeVolumeBound = {enabled}"),
                "excludeVolumeBound = maybe",
            );
            assert!(Model::load(tmp.input()).is_err());
        }
    }
}

#[test]
fn initial_count_groups_match_serial_order_and_replay() {
    const DIR: &str = "tests/fixtures/count_groups";
    for groups in [
        "3(ser~P)6(ser~U)",
        "3(ser~P), 6(ser~U)",
        "3(ser~p), 6(ser~u)",
        "3(ser~P), 4(ser~U), 2(ser~U)",
        // Native default-state extension.
        "3(ser~P), 4(ser~U), 2",
    ] {
        let tmp = Temp::case("unimolecular_reverse");
        fs::copy(Path::new(DIR).join("groups.inp"), tmp.input()).unwrap();
        if groups != "3(ser~P)6(ser~U)" {
            tmp.replace("short.inp", "3(ser~P)6(ser~U)", groups);
        }
        let model = Model::load(tmp.input()).unwrap();
        verify_trace(
            &tmp,
            &model,
            DIR,
            "groups",
            || Simulation::new(&model, 123).unwrap(),
            |sim, values| {
                assert_eq!(values[0] + values[1], 9);
                if sim.iteration() == 0 {
                    assert_eq!(values, &[6, 3]);
                }
            },
        );
    }
}

mod state_pair {
    use super::*;
    const DIR: &str = "tests/fixtures/state_pair";

    fn prepare(name: &str) -> Temp {
        let tmp = Temp::case("unimolecular_reverse");
        fs::copy(Path::new(DIR).join(format!("{name}.inp")), tmp.input()).unwrap();
        tmp
    }

    #[test]
    fn distinct_states_select_one_endpoint_and_replay() {
        for name in ["left", "right", "cycle", "partial", "free", "chance"] {
            let tmp = prepare(name);
            let model = Model::load(tmp.input()).unwrap();
            verify_trace(
                &tmp,
                &model,
                DIR,
                name,
                || {
                    Simulation::with_coordinates(
                        &model,
                        123,
                        Path::new(DIR).join(format!("{name}.txt")),
                    )
                    .unwrap()
                },
                |sim, counts| {
                    assert_eq!(counts[0] + counts[1] + 2 * counts[2], 2);
                    assert_eq!(sim.links().count(), counts[2]);
                    let step = sim.iteration();
                    match name {
                        "left" | "right" if step >= 2 => assert_eq!(counts, &[0, 2, 0]),
                        "cycle" => assert_eq!(counts[2], (step % 2) as usize),
                        "free" if step >= 1 => assert_eq!(counts, &[0, 2, 0]),
                        "chance" => assert_eq!(counts[0], usize::from(step < 4)),
                        _ => (),
                    }
                },
            );
            for (file, label) in [
                ("bound_pair_time.dat", "pairs"),
                ("event_counters_time.dat", "events"),
            ] {
                assert_eq!(
                    fs::read_to_string(tmp.0.join("out").join(file)).unwrap(),
                    fs::read_to_string(Path::new(DIR).join(format!("{name}-{label}.txt"))).unwrap()
                );
            }
        }
    }

    #[test]
    fn two_labels_cannot_schedule_the_same_free_site_twice() {
        let tmp = prepare("left");
        tmp.replace("A.mol", "ser~U~P", "ser~U~P~Q");
        let input = fs::read_to_string(tmp.input()).unwrap();
        let second = input
            .split_once("start reactions")
            .unwrap()
            .1
            .replace("autoP", "other")
            .replace("ser~P", "ser~Q");
        tmp.replace("short.inp", "end reactions", &second);
        assert!(Model::load(tmp.input())
            .unwrap_err()
            .contains("ambiguous free state change"));
    }

    #[test]
    fn identical_states_cannot_select_a_unique_target() {
        let tmp = prepare("left");
        tmp.replace(
            "short.inp",
            "A(ser~P) + A(ser~U) <-> A(ser~P!1).A(ser~U!1)",
            "A(ser~U) + A(ser~U) <-> A(ser~U!1).A(ser~U!1)",
        );
        assert!(Model::load(tmp.input())
            .unwrap_err()
            .contains("distinct reactant"));
    }

    #[test]
    #[ignore = "original 117-particle serial trace on PBS"]
    fn original_grouped_population() {
        let tmp = Temp::new();
        let model = Model::load("../sample_inputs/auto_phos/autophos_D10.inp")
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut input = fs::read_to_string("../sample_inputs/auto_phos/autophos_D10.inp").unwrap();
        for (from, to) in [
            ("timeWrite = 500", "timeWrite = 1"),
            ("trajWrite = 100000", "trajWrite = 1"),
        ] {
            input = input.replace(from, to);
        }
        for file in ["A.mol", "Phos.mol"] {
            fs::copy(
                Path::new("../sample_inputs/auto_phos").join(file),
                tmp.0.join(file),
            )
            .unwrap();
        }
        fs::write(tmp.input(), input).unwrap();
        let observed = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        verify_trace(
            &tmp,
            &observed,
            DIR,
            "population",
            || Simulation::new(&observed, 123).unwrap(),
            |sim, counts| {
                assert_eq!(sim.population(), 117);
                assert_eq!(counts[0] + counts[1] + 2 * counts[3] + counts[4], 108);
                assert_eq!(counts[2] + counts[4], 9);
            },
        );
        let mut native = Simulation::new(&model, 123).unwrap();
        native.run_to(5, tmp.0.join("prefix")).unwrap();
        let mut resumed = Simulation::restore(&model, tmp.0.join("prefix/restart.rsdat")).unwrap();
        for _ in 5..10 {
            native.step().unwrap();
            resumed.step().unwrap();
        }
        assert_eq!(native.snapshot(), resumed.snapshot());
    }
}

mod surface_order {
    use super::*;
    const DIR: &str = "tests/fixtures/surface_order";
    const TEMPLATE: &str = "mem_localization/SmallBox/FastDsol/IL";

    fn prepare(mode: &str, mask: &str) -> Temp {
        let tmp = Temp::case(TEMPLATE);
        fs::copy(Path::new(DIR).join(format!("{mode}.inp")), tmp.input()).unwrap();
        tmp.replace(
            "short.inp",
            "start parameters",
            "start parameters\n    assocDissocWrite = true",
        );
        for name in ["A", "B"] {
            if mask.contains(name) {
                let path = tmp.0.join(format!("{name}.mol"));
                let text = fs::read_to_string(&path).unwrap();
                let mut rows: Vec<_> = text.lines().collect();
                let index = |site: &str| {
                    rows.iter()
                        .position(|s| s.split_whitespace().next() == Some(site))
                        .unwrap()
                };
                let pair = index(&name.to_lowercase());
                let anchor = index("m");
                rows.swap(pair, anchor);
                fs::write(path, rows.join("\n") + "\n").unwrap();
            }
        }
        tmp
    }

    #[test]
    fn reordered_roles_restore_and_log_the_declared_endpoint() {
        for mode in ["capture", "escape", "paircycle"] {
            let coords =
                Path::new("tests/fixtures/localization").join(format!("implicit-{mode}.txt"));
            for mask in ["none", "A", "B", "AB"] {
                let tmp = prepare(mode, mask);
                let model = Model::load(tmp.input()).unwrap();
                let name = format!("{mask}-{mode}");
                verify_trace(
                    &tmp,
                    &model,
                    DIR,
                    &name,
                    || Simulation::with_coordinates(&model, 123, &coords).unwrap(),
                    |sim, counts| {
                        assert!(sim.snapshot().starts_with("NERDSS-RS 10 "));
                        assert_eq!(sim.surface_bound(), counts[5] + counts[7]);
                        assert_eq!(sim.surface_free(), Some(counts[0]));
                        assert_eq!(sim.links().count(), counts[6]);
                    },
                );
                let changes = fs::read_to_string(tmp.0.join("out/assoc_dissoc_time.dat")).unwrap();
                let a = usize::from(mask.contains('A'));
                let b = usize::from(mask.contains('B'));
                let endpoints = if mode == "paircycle" {
                    format!("A,1,{a},B,2,{b}")
                } else {
                    format!("A,1,{},M,0,0", 1 - a)
                };
                assert!(!changes.is_empty());
                assert!(
                    changes.lines().all(|line| line.ends_with(&endpoints)),
                    "{name} {changes}"
                );
            }
        }
    }

    #[test]
    fn reject_missing_duplicate_and_shared_anchor_roles() {
        for (source, replacement) in [
            (
                "B(m) + M(m) <-> B(m!1).M(m!1)",
                "A(m) + M(m) <-> A(m!1).M(m!1)",
            ),
            (
                "A(m) + M(m) <-> A(m!1).M(m!1)",
                "A(a) + M(m) <-> A(a!1).M(m!1)",
            ),
            (
                "A(a) + B(b) <-> A(a!1).B(b!1)",
                "A(a) + B(m) <-> A(a!1).B(m!1)",
            ),
        ] {
            let tmp = prepare("escape", "A");
            tmp.replace("short.inp", source, replacement);
            assert!(Model::load(tmp.input()).is_err(), "{replacement}");
        }
    }
}

mod surface_body {
    use super::*;
    const DIR: &str = "tests/fixtures/surface_body";
    fn prepare(tag: &str, index: usize, mode: &str) -> Temp {
        let tmp = Temp::new();
        let base = Path::new(DIR);
        fs::copy(base.join("M.mol"), tmp.0.join("M.mol")).unwrap();
        fs::copy(base.join(format!("{tag}-{index}.mol")), tmp.0.join("A.mol")).unwrap();
        let input = if mode == "escape" {
            "escape.inp"
        } else {
            "capture.inp"
        };
        fs::copy(base.join(input), tmp.input()).unwrap();
        tmp
    }

    #[test]
    fn surface_pose_and_occupancy_restore_after_every_step() {
        for tag in ["fixed", "rotating"] {
            for index in [0, 2] {
                for mode in ["free", "capture", "escape", "wall"] {
                    let tmp = prepare(tag, index, mode);
                    let model = Model::load(tmp.input()).unwrap();
                    let name = format!("{tag}-{index}-{mode}");
                    verify_trace(
                        &tmp,
                        &model,
                        DIR,
                        &name,
                        || {
                            Simulation::with_coordinates(
                                &model,
                                123,
                                Path::new(DIR).join(format!("{mode}.txt")),
                            )
                            .unwrap()
                        },
                        |sim, counts| {
                            assert!(sim.snapshot().starts_with("NERDSS-RS 8 "));
                            assert_eq!(sim.surface_free(), Some(counts[0]));
                            assert_eq!(sim.surface_bound(), counts[5]);
                            assert_eq!(counts[1 + index] + counts[5], 1);
                            assert_eq!(counts[1..].iter().sum::<usize>(), 4);
                        },
                    );
                    for (file, table) in [
                        ("bound_pair_time.dat", "pairs"),
                        ("event_counters_time.dat", "events"),
                    ] {
                        assert_eq!(
                            fs::read_to_string(tmp.0.join("out").join(file)).unwrap(),
                            fs::read_to_string(Path::new(DIR).join(format!("{mode}-{table}.txt")))
                                .unwrap()
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn mirror_or_stretch_of_spectators_fails_even_with_valid_checksum() {
        for mode in ["free", "capture"] {
            let tmp = prepare("rotating", 0, mode);
            let model = Model::load(tmp.input()).unwrap();
            let mut sim = Simulation::with_coordinates(
                &model,
                123,
                Path::new(DIR).join(format!("{mode}.txt")),
            )
            .unwrap();
            sim.step().unwrap();
            let snapshot = sim.snapshot();
            let (_, body) = snapshot.split_once('\n').unwrap();
            for mirror in [true, false] {
                let mut lines = body.lines().map(str::to_owned).collect::<Vec<_>>();
                let mut row = lines[2]
                    .split_whitespace()
                    .map(str::to_owned)
                    .collect::<Vec<_>>();
                if mirror {
                    // Mirroring every offset keeps all pair distances.
                    for i in (5..17).step_by(3) {
                        row[i] = (-row[i].parse::<f64>().unwrap()).to_string();
                    }
                } else {
                    row[8] = (row[8].parse::<f64>().unwrap() + 0.01).to_string();
                }
                lines[2] = row.join(" ");
                let changed = lines.join("\n") + "\n";
                let checksum = digest_bytes(changed.as_bytes());
                let path = tmp.0.join("mutation.rsdat");
                fs::write(&path, format!("NERDSS-RS 8 {checksum:016x}\n{changed}")).unwrap();
                let err = Simulation::restore(&model, &path).err().unwrap();
                assert!(err.contains("distorted multi-site geometry"), "{err}");
            }
        }
    }

    #[test]
    fn inconsistent_anchor_or_body_is_rejected_before_motion() {
        for (from, to) in [
            ("m 0 0 -0.1", "m 0.01 0 -0.1"),
            ("m 0 0 -0.1", "m 0 0 0.1"),
            ("x 0.20 0 0", "x 0.20 0 -0.2"),
            ("x 0.20 0 0", "x 235 0 0"),
            ("Dr = [0,0,0]", "Dr = [0,0,0.1]"),
        ] {
            let tmp = prepare("fixed", 0, "capture");
            tmp.replace("A.mol", from, to);
            assert!(Model::load(tmp.input()).is_err(), "{to}");
        }
    }
}

mod surface_pair {
    use super::*;
    pub(super) const DIR: &str = "tests/fixtures/surface_pair";
    const EXAMPLE: &str = "../sample_inputs/clathrin_pioneer/ffl";

    fn prepare(case: &str) -> Temp {
        let tmp = Temp::new();
        for file in ["p.mol", "f.mol"] {
            fs::copy(Path::new(EXAMPLE).join(file), tmp.0.join(file)).unwrap();
        }
        fs::copy(Path::new(DIR).join(format!("{case}.inp")), tmp.input()).unwrap();
        tmp
    }

    const SERIAL: &str = "tests/fixtures/serial_implicit";

    fn dimer(name: &str) -> (Temp, Model, std::path::PathBuf) {
        let (tmp, dir) = if name == "implicit-capture" {
            let tmp = Temp::case("mem_localization/SmallBox/FastDsol/IL");
            fs::copy(
                Path::new(localization::BASE).join("implicit-capture.inp"),
                tmp.input(),
            )
            .unwrap();
            (tmp, localization::BASE)
        } else {
            (prepare(name), DIR)
        };
        let model = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        (tmp, model, Path::new(dir).join(format!("{name}.txt")))
    }

    #[test]
    fn serial_implicit_dimers_resume_at_capture_encounter_and_dissociation() {
        // C++ 8159fc9, seed 123. Preserve both the next frame and every
        // byte of the generator after one further update.
        for (name, bound, links) in [
            ("implicit-capture", 1, 0),
            ("capture", 1, 0),
            ("near", 0, 0),
            ("cycle", 0, 1),
        ] {
            let (tmp, model, coords) = dimer(name);
            let reference = |ext: &str| Path::new(SERIAL).join(format!("{name}-{ext}"));
            let mut stock =
                Simulation::import_cpp_with_rng(&model, reference("1.txt"), reference("1.bin"))
                    .unwrap();
            assert_eq!(
                (stock.surface_bound(), stock.links().count()),
                (bound, links)
            );
            // Only the two-site rod carries the absolute planar pose.
            let version = if name == "implicit-capture" {
                "41"
            } else {
                "10"
            };
            assert_eq!(
                stock.snapshot().split_whitespace().nth(1),
                Some(version),
                "{name}"
            );
            let saved = tmp.0.join("save");
            stock.run_to_with_cpp(1, &saved).unwrap();
            let native = Simulation::restore(&model, saved.join("restart.rsdat")).unwrap();
            assert_eq!(stock.snapshot(), native.snapshot());
            let exported = Simulation::import_cpp_with_rng(
                &model,
                saved.join("restart.dat"),
                saved.join("rng_state"),
            )
            .unwrap();
            let fresh = Simulation::with_coordinates(&model, 123, coords).unwrap();
            for (mode, mut sim) in [
                ("stock", stock),
                ("native", native),
                ("export", exported),
                ("fresh", fresh),
            ] {
                let out = tmp.0.join(mode);
                sim.run_to_with_cpp(2, &out).unwrap();
                let xyz = fs::read_to_string(out.join("final_coords.xyz")).unwrap();
                assert_eq!(
                    xyz.splitn(3, '\n').nth(2).unwrap(),
                    fs::read_to_string(reference("2.xyz.txt")).unwrap(),
                    "{name} {mode}"
                );
                assert!(
                    fs::read(out.join("rng_state")).unwrap()
                        == fs::read(reference("2.bin")).unwrap(),
                    "{name} {mode}"
                );
                assert_eq!(sim.links().count(), 0);
            }
        }
    }

    #[test]
    fn serial_implicit_dimers_preserve_short_arm_precision_before_a_planar_join() {
        let (tmp, model, coords) = dimer("planar");
        let mut sim = Simulation::with_coordinates(&model, 123, coords).unwrap();
        let save = tmp.0.join("attached");
        sim.run_to_with_cpp(1, &save).unwrap();
        assert_eq!((sim.surface_bound(), sim.links().count()), (2, 0));
        // Six-place XYZ hides the separation. The original reader can
        // reverse its rotation when both ff sites round to the same plane.
        let text = fs::read_to_string(save.join("restart.dat")).unwrap();
        let heights: Vec<f64> = text
            .split("\n2 1 1 0 \0 0\n")
            .skip(1)
            .map(|s| s.split_whitespace().nth(2).unwrap().parse().unwrap())
            .collect();
        assert_eq!(heights.len(), 2);
        let gap = (heights[0] - heights[1]).abs();
        assert!((1e-12..1e-8).contains(&gap), "planar separation {gap}");
        let mut restored = Simulation::import_cpp_with_rng(
            &model,
            save.join("restart.dat"),
            save.join("rng_state"),
        )
        .unwrap();
        let joined = tmp.0.join("joined");
        restored.run_to_with_cpp(2, &joined).unwrap();
        assert_eq!((restored.surface_bound(), restored.links().count()), (2, 1));
        let frame = fs::read_to_string(joined.join("final_coords.xyz")).unwrap();
        let first: Vec<_> = frame.lines().nth(2).unwrap().split_whitespace().collect();
        assert_eq!(first, ["f", "2.617167", "3.626011", "-498.000032"]);
    }

    #[test]
    fn serial_implicit_dimers_reject_inconsistent_carrier_bonds_and_history() {
        let reject = |name: &str, changes: &[(&str, &str)]| {
            let (tmp, model, _) = dimer(name);
            let original =
                fs::read_to_string(Path::new(SERIAL).join(format!("{name}-1.txt"))).unwrap();
            let file = tmp.0.join("bad.dat");
            for &(old, new) in changes {
                let bad = original.replacen(old, new, 1);
                assert_ne!(bad, original, "{old}");
                fs::write(&file, bad).unwrap();
                assert!(
                    Simulation::import_cpp(&model, &file, 123).is_err(),
                    "{name} accepted {new}"
                );
            }
        };
        reject(
            "implicit-capture",
            &[
                ("implicitLipidStates = 11899", "implicitLipidStates = 11900"),
                ("0 0 0 0 -1", "1 0 0 0 -1"),
                ("\n0 0 1\n1 0\n1 1\n", "\n0 0 2\n1 0\n1 1\n"),
                ("1 0.14411888", "1 1.14411888"),
                ("6 1 1 0 \0 1", "6 1 1 0 \0 0"),
                ("0 0 0 0 0 0 0 1 20", "0 0 0 0 0 0 0 0 20"),
            ],
        );
        reject(
            "cycle",
            &[
                ("1 ff f(ff!1)", "1 fp f(ff!1)"),
                ("\nff 1\nfp 0", "\nff 0\nfp 1"),
                ("\n2 1 1\n3 2 1 0", "\n2 2 1\n3 2 1 0"),
                ("\n1 2\n1 1\n1 1\n1 1.", "\n1 2\n1 999\n1 1\n1 1."),
                ("1 0.01111518", "1 0.91111518"),
                (
                    "12.50000000000000000000 12.5",
                    "11.50000000000000000000 12.5",
                ),
                (
                    "1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 ",
                    "0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 ",
                ),
            ],
        );
    }

    #[test]
    fn rigid_surface_pair_replays_serial_frames_and_tables() {
        for name in [
            "population",
            "far",
            "near",
            "contact",
            "cycle",
            "capture",
            "escape",
            "two",
            "crowded",
            "soluble",
            "planar",
        ] {
            let tmp = prepare(name);
            let model = Model::load(tmp.input()).unwrap();
            let population = if name == "population" { 13 } else { 2 };
            let model = if name == "population" {
                model.with_serial_neighbors().unwrap()
            } else {
                model
            };
            verify_trace(
                &tmp,
                &model,
                DIR,
                name,
                || {
                    if name == "population" {
                        Simulation::new(&model, 123)
                    } else {
                        Simulation::with_coordinates(
                            &model,
                            123,
                            Path::new(DIR).join(format!("{name}.txt")),
                        )
                    }
                    .unwrap()
                },
                |sim, counts| {
                    assert!(sim.snapshot().starts_with("NERDSS-RS 10 "));
                    assert_eq!(sim.surface_free(), Some(counts[0]));
                    assert_eq!(sim.surface_bound(), counts[5]);
                    assert_eq!(sim.links().count(), counts[6]);
                    assert_eq!(counts[0] + counts[5], 10000);
                    assert_eq!(counts[1] + counts[5], population);
                    assert_eq!(counts[2] + 2 * counts[6], population);
                    assert_eq!(counts[3..5], [population; 2]);
                },
            );
            for (file, table) in [
                ("bound_pair_time.dat", "pairs"),
                ("event_counters_time.dat", "events"),
                ("observables_time.dat", "observables"),
            ] {
                assert_eq!(
                    fs::read_to_string(tmp.0.join("out").join(file)).unwrap(),
                    fs::read_to_string(Path::new(DIR).join(format!("{name}-{table}.txt"))).unwrap(),
                    "{name} {table}"
                );
            }
        }
    }
    #[test]
    fn two_anchored_bodies_join_and_resume_at_each_step() {
        let tmp = prepare("crowded");
        tmp.replace("short.inp", "onRate3Dka = 100000000", "onRate3Dka = 30000");
        let coords = tmp.0.join("planar.txt");
        let text = fs::read_to_string(Path::new(DIR).join("crowded.txt")).unwrap();
        assert!(text.contains("-4.989"));
        fs::write(&coords, text.replace("-4.989", "-7.009")).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::with_coordinates(&model, 123, &coords).unwrap();
        let mut split = Simulation::with_coordinates(&model, 123, &coords).unwrap();
        let checkpoint = tmp.0.join("split.rsdat");
        for step in 1..=10 {
            sim.step().unwrap();
            split.step().unwrap();
            assert_eq!(sim.surface_bound(), 2);
            assert_eq!(sim.surface_free(), Some(9998));
            assert_eq!(sim.links().count(), usize::from(step >= 2));
            assert_eq!(sim.association_count(), if step >= 2 { 3 } else { 2 });
            fs::write(&checkpoint, split.snapshot()).unwrap();
            split = Simulation::restore(&model, &checkpoint).unwrap();
            assert_eq!(sim.snapshot(), split.snapshot());
        }
    }
    #[test]
    fn extra_or_missing_products_still_use_the_surface_validator() {
        for duplicate in [false, true] {
            let tmp = prepare("far");
            edit_rules(&tmp, |rows| {
                if duplicate {
                    rows.push(rows[0].clone());
                } else {
                    rows.pop();
                }
            });
            let error = Model::load(tmp.input()).unwrap_err();
            assert!(
                error.contains("duplicate surface product")
                    || error.contains("anchor and a symmetric pair"),
                "{error}"
            );
        }
    }

    #[test]
    fn reversed_products_and_shared_observable_survive_a_split() {
        for name in ["cycle", "escape"] {
            let tmp = prepare(name);
            let src = fs::read_to_string(tmp.input()).unwrap();
            let (head, rules) = src.split_once("start reactions\n").unwrap();
            let (first, second) = rules.split_once("    #### FCHo1/2 -").unwrap();
            let (_, second) = second.split_once('\n').unwrap();
            let second = second.split_once("end reactions").unwrap().0;
            let reordered = format!("{head}start reactions\n{second}{first}end reactions\n");
            fs::write(
                tmp.input(),
                reordered.replace("observeLabel = fp", "observeLabel = ff"),
            )
            .unwrap();
            let model = Model::load(tmp.input()).unwrap();
            let mut sim = Simulation::with_coordinates(
                &model,
                123,
                Path::new(DIR).join(format!("{name}.txt")),
            )
            .unwrap();
            let first = tmp.0.join("first");
            sim.run_to(5, &first).unwrap();
            let rest = tmp.0.join("rest");
            let mut split = Simulation::restore(&model, first.join("restart.rsdat")).unwrap();
            split.run_to(10, &rest).unwrap();
            for (dir, start) in [(&first, 0), (&rest, 5)] {
                let obs = fs::read_to_string(dir.join("observables_time.dat")).unwrap();
                let counts = fs::read_to_string(dir.join("copy_numbers_time.dat")).unwrap();
                assert_eq!(obs.lines().next(), Some("Time (s),ff"));
                assert!(counts
                    .lines()
                    .next()
                    .unwrap()
                    .ends_with("f(ff!1).f(ff!1),f(fl!1).p(head!1)"));
                assert_eq!(obs.lines().count(), 7);
                assert_eq!(counts.lines().count(), 7);
                for (j, (line, copy)) in obs.lines().skip(1).zip(counts.lines().skip(1)).enumerate()
                {
                    let bound = (start + j) % 2;
                    assert_eq!(line, format!("{},{bound}", copy.split(',').next().unwrap()));
                    let expected = if name == "cycle" {
                        format!(",{bound},0")
                    } else {
                        format!(",0,{bound}")
                    };
                    assert!(copy.ends_with(&expected));
                }
            }
        }
    }

    #[test]
    fn rotated_link_with_intact_sites_and_valid_checksum_is_rejected() {
        let tmp = prepare("contact");
        let model = Model::load(tmp.input()).unwrap();
        let mut sim =
            Simulation::with_coordinates(&model, 123, Path::new(DIR).join("contact.txt")).unwrap();
        sim.step().unwrap();
        assert_eq!(sim.links().count(), 1);
        let snapshot = sim.snapshot();
        let (_, body) = snapshot.split_once('\n').unwrap();
        let mut lines = body.lines().map(str::to_owned).collect::<Vec<_>>();
        let mut row = lines[2]
            .split_whitespace()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        // Turn one entire body through pi around the z axis at the bond endpoint.
        for axis in 0..2 {
            let center = row[2 + axis].parse::<f64>().unwrap();
            let leg = row[8 + axis].parse::<f64>().unwrap();
            row[2 + axis] = (center + 2. * leg).to_string();
            for i in (5 + axis..17).step_by(3) {
                row[i] = (-row[i].parse::<f64>().unwrap()).to_string();
            }
        }
        lines[2] = row.join(" ");
        let changed = lines.join("\n") + "\n";
        let checksum = digest_bytes(changed.as_bytes());
        let file = tmp.0.join("bad.rsdat");
        fs::write(&file, format!("NERDSS-RS 10 {checksum:016x}\n{changed}")).unwrap();
        let err = Simulation::restore(&model, file).err().unwrap();
        assert!(err.contains("invalid surface dimer orientation"), "{err}");
    }
    #[test]
    fn both_original_inputs_resume_in_default_neighbor_mode() {
        for base in [EXAMPLE, "../sample_inputs/clathrin_pioneer"] {
            let model = Model::load(Path::new(base).join("parmsffl.inp")).unwrap();
            assert!(model.uses_localization() && model.uses_implicit_surface());
            let mut full = Simulation::new(&model, 123).unwrap();
            let tmp = Temp::new();
            for _ in 0..5 {
                full.step().unwrap();
            }
            let path = tmp.0.join("mid");
            fs::write(&path, full.snapshot()).unwrap();
            let mut split = Simulation::restore(&model, &path).unwrap();
            for _ in 5..10 {
                full.step().unwrap();
                split.step().unwrap();
            }
            assert_eq!(full.snapshot(), split.snapshot());
        }
    }

    #[test]
    fn reject_unsupported_surface_topologies_and_motion() {
        for (file, old, new) in [
            ("f.mol", "0.5,0.5,0.5", "0.5,0.5,0.1"),
            ("f.mol", "-0.0001", "0.0001"),
            ("f.mol", "5.0000    0.0000", "5.0000    1.0000"),
            ("p.mol", "0, 0, 0.01", "0.01, 0, 0.01"),
            ("model", "f(ff)", "f(fl)"),
            ("model", "M_PI,M_PI,nan,nan,0", "M_PI,M_PI,nan,nan,M_PI"),
            ("model", "700,700,1000", "15,700,1000"),
            (
                "model",
                "f(ff) + f(ff) <-> f(ff!1).f(ff!1)",
                "f(ff) + f(fk) <-> f(ff!1).f(fk!1)",
            ),
        ] {
            let tmp = prepare("near");
            let path = if file == "model" {
                tmp.input()
            } else {
                tmp.0.join(file)
            };
            let src = fs::read_to_string(&path).unwrap();
            assert!(src.contains(old));
            fs::write(path, src.replace(old, new)).unwrap();
            assert!(Model::load(tmp.input()).is_err(), "{file} {new}");
        }
    }
}

mod serial_network {
    use super::*;
    const DIR: &str = "tests/fixtures/serial_network";

    fn fixture(name: &str, step: u64, ext: &str) -> std::path::PathBuf {
        Path::new(DIR).join(format!("{name}-{step}.{ext}"))
    }
    fn model(name: &str) -> Model {
        if name.starts_with("arm") || matches!(name, "join12" | "cycle11") {
            let tmp = adapter::prepare(name);
            return Model::load(tmp.input())
                .unwrap()
                .with_serial_neighbors()
                .unwrap();
        }
        let (base, templates) = if name == "shared" {
            (axial_surface::DIR, "fela")
        } else {
            (surface_network::DIR, "fel")
        };
        Model::load_with_template_dir(
            Path::new(base).join(format!("{name}.inp")),
            Path::new("../sample_inputs/clathrin_pioneer").join(templates),
        )
        .unwrap()
        .with_serial_neighbors()
        .unwrap()
    }

    #[test]
    fn stock_frames_survive_capture_loop_and_indirect_contacts() {
        // Unmodified serial C++ 8159fc9, PBS 312062 and 312072.
        for (name, step, free, bonds, joins) in [
            ("carry", 5, 6000, 1, 1),
            ("carry", 6, 5999, 1, 2),
            ("chain", 3, 10000, 4, 3),
            ("near", 1, 10000, 0, 0),
            ("shared", 1, 9998, 0, 2),
        ] {
            check_restart(name, step, free, bonds, joins, |run| {
                if name == "carry" {
                    assert_eq!(run.surface_bound(), 1);
                    assert_eq!(run.surface_free(), Some(5999));
                    assert_eq!(run.links().count(), 1);
                }
            });
        }
    }

    #[test]
    fn serial_adapter_capture_gating_release_and_shared_labels() {
        // Original C++ 8159fc9, PBS 312097. Each row checks the links
        // just before and after the next update, including the gated case.
        for (name, step, anchors, before, after) in [
            ("arm1held_2", 1, 1, 0, 1),
            ("arm1held_2", 2, 1, 1, 1),
            ("arm1gated_2", 1, 0, 0, 0),
            ("arm1break_2", 2, 1, 1, 0),
            ("arm2held_3", 1, 1, 0, 1),
            ("arm3held_1", 1, 1, 0, 1),
            ("join12", 1, 0, 1, 1),
            ("cycle11", 1, 0, 1, 0),
        ] {
            check_restart(
                name,
                step,
                10000 - anchors,
                before,
                (anchors + before) as u64,
                |run| {
                    assert_eq!(run.surface_bound(), anchors, "{name}");
                    assert_eq!(run.links().count(), after, "{name}");
                },
            );
        }
    }

    fn check_restart(
        name: &str,
        step: u64,
        free: usize,
        bonds: usize,
        joins: u64,
        check_next: impl Fn(&Simulation<'_>),
    ) {
        let tmp = Temp::new();
        let model = model(name);
        let mut stock = Simulation::import_cpp_with_rng(
            &model,
            fixture(name, step, "txt"),
            fixture(name, step, "bin"),
        )
        .unwrap();
        assert!(stock.snapshot().starts_with("NERDSS-RS 14 "));
        assert_eq!(stock.surface_free(), Some(free));
        assert_eq!(stock.links().count(), bonds);
        assert_eq!(stock.association_count(), joins);
        let save = tmp.0.join("save");
        stock.run_to_with_cpp(step, &save).unwrap();
        let native = Simulation::restore(&model, save.join("restart.rsdat")).unwrap();
        assert_eq!(stock.snapshot(), native.snapshot());
        let converted = Simulation::import_cpp_with_rng(
            &model,
            save.join("restart.dat"),
            save.join("rng_state"),
        )
        .unwrap();
        // Compare the per-product order, including the two distinct
        // sampling lists of the four-link ring.
        let text = fs::read_to_string(save.join("restart.dat")).unwrap();
        let reference = fs::read_to_string(fixture(name, step, "txt")).unwrap();
        let tail = |s: &str| {
            s.split_once("#Observables")
                .unwrap()
                .1
                .split_whitespace()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        assert_eq!(tail(&text), tail(&reference));
        for (label, mut run) in [("stock", stock), ("native", native), ("serial", converted)] {
            let out = tmp.0.join(label);
            run.run_to_with_cpp(step + 1, &out).unwrap();
            let xyz = fs::read_to_string(out.join("final_coords.xyz")).unwrap();
            assert_eq!(
                xyz.splitn(3, '\n').nth(2).unwrap(),
                fs::read_to_string(fixture(name, step + 1, "xyz.txt")).unwrap(),
                "{name} {step} {label}"
            );
            assert!(
                fs::read(out.join("rng_state")).unwrap()
                    == fs::read(fixture(name, step + 1, "bin")).unwrap(),
                "{name} {step} {label}"
            );
            check_next(&run);
        }
    }

    #[test]
    fn serial_adapter_keeps_disabled_width_without_allocating_a_table() {
        for width in [73, 2147483648u64] {
            let tmp = adapter::prepare("far");
            tmp.replace(
                "clat.mol",
                "transitionMatrixSize = 50",
                &format!("transitionMatrixSize = {width}"),
            );
            let model = Model::load(tmp.input()).unwrap();
            let mut run = Simulation::new(&model, 123).unwrap();
            let dir = tmp.0.join("save");
            let result = run.run_to_with_cpp(1, &dir);
            if width > i32::MAX as u64 {
                assert!(result.unwrap_err().contains("C++ int range"));
                assert!(!dir.exists());
                continue;
            }
            result.unwrap();
            let text = fs::read_to_string(dir.join("restart.dat")).unwrap();
            assert!(text.contains("0 0 0 0 1 0 73 0 0 0 -1"));
            // Disabled tables still have time and section headers.
            let headers = fs::read_to_string(dir.join("transition_matrix_time.dat")).unwrap();
            assert!(headers.starts_with("time: 0\n"));
            let rows: Vec<_> = headers.lines().collect();
            for block in rows.chunks(3) {
                assert!(block[0].starts_with("time: "));
                assert_eq!(
                    &block[1..],
                    [
                        "transition matrix for each mol type: ",
                        "lifetime for each mol type: "
                    ]
                );
            }
            Simulation::import_cpp_with_rng(&model, dir.join("restart.dat"), dir.join("rng_state"))
                .unwrap();
        }
    }

    #[test]
    fn serial_adapter_rejects_wrong_width_gate_order_and_occupancy() {
        let tmp = Temp::new();
        let file = tmp.0.join("bad.dat");
        let model = model("arm1held_2");
        let source = fs::read_to_string(fixture("arm1held_2", 2, "txt")).unwrap();
        for (from, to) in [
            ("0 0 0 0 1 0 50 0 0 0 -1", "0 0 0 0 1 0 500 0 0 0 -1"),
            ("1 m2muh 1 0   1", "1 m2muh 1 0   0"),
            (
                "2 td1 8 3   0
2 td2 9 4   0",
                "2 td2 9 4   0
2 td1 8 3   0",
            ),
            ("2 td3 10 5   1", "2 td3 10 5   0"),
            (
                "ap2Mem 1
leg 0",
                "ap2Mem 0
leg 1",
            ),
            (
                "
1
 1
0

0
",
                "
0

1
 1
0
",
            ),
        ] {
            let bad = source.replacen(from, to, 1);
            assert!(bad != source, "missing {from}");
            fs::write(&file, bad).unwrap();
            assert!(
                Simulation::import_cpp(&model, &file, 2).is_err(),
                "accepted {to}"
            );
        }
    }

    #[test]
    fn reject_bad_conditions_carrier_bins_and_sampling_lists() {
        let reject = |name: &str, step: u64, mutations: &[(&str, &str)]| {
            let tmp = Temp::new();
            let file = tmp.0.join("bad.dat");
            let model = model(name);
            let source = fs::read_to_string(fixture(name, step, "txt")).unwrap();
            for &(from, to) in mutations {
                let bad = source.replacen(from, to, 1);
                assert_ne!(bad, source, "missing {from}");
                fs::write(&file, bad).unwrap();
                assert!(
                    Simulation::import_cpp(&model, &file, 123).is_err(),
                    "accepted {to}"
                );
            }
        };
        reject(
            "carry",
            6,
            &[
                ("2 cc 5 0 \0 1", "2 cc 4 0 \0 1"),
                ("2 ee 9 4 \0 0", "2 ee 9 4 \0 1"),
                ("2 eh 6 1 \0 0", "2 eh 6 4 \0 0"),
                ("implicitLipidStates = 5999", "implicitLipidStates = 5998"),
                ("0.47999999999999998224 0.47", "0.50000000000000000000 0.47"),
                ("ef 1\nff 0", "ef 0\nff 1"),
                ("\n1 0 1\n0\n62.", "\n2 0 1\n0\n62."),
                ("\n1 3 4\n", "\n1 3 3\n"),
                (
                    "0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 ",
                    "0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 ",
                ),
                (
                    "0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 ",
                    "0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 ",
                ),
            ],
        );
        reject(
            "chain",
            3,
            &[
                ("1 0 0 0 0 0 0 3 20", "0 0 0 0 0 0 0 3 20"),
                ("\n 2 4\n2\n 2 5", "\n 2 5\n2\n 2 4"),
                ("\n 2 4\n2\n 2 5", "\n 2 2\n2\n 2 5"),
                ("ee 2\nef 0", "ee 1\nef 1"),
            ],
        );
    }
}

mod surface_network {
    use super::*;
    pub(super) const DIR: &str = "tests/fixtures/surface_network";
    const EXAMPLE: &str = "../sample_inputs/clathrin_pioneer";

    fn prepare(name: &str) -> Temp {
        let tmp = Temp::new();
        let base = Path::new(EXAMPLE);
        let templates = if name == "alternate" {
            base.to_path_buf()
        } else {
            base.join("fel")
        };
        for file in ["p.mol", "f.mol", "e.mol"] {
            fs::copy(templates.join(file), tmp.0.join(file)).unwrap();
        }
        fs::copy(Path::new(DIR).join(format!("{name}.inp")), tmp.input()).unwrap();
        tmp
    }
    fn start<'a>(model: &'a Model, name: &str) -> Simulation<'a> {
        if matches!(name, "population" | "alternate") {
            Simulation::new(model, 123)
        } else {
            Simulation::with_coordinates(model, 123, Path::new(DIR).join(format!("{name}.txt")))
        }
        .unwrap()
    }
    #[test]
    fn serial_mixed_surface_and_loop_replay() {
        for name in [
            "population",
            "alternate",
            "far",
            "near",
            "near_self",
            "self_bound",
            "self_cycle",
            "cross_bound",
            "cross_cycle",
            "capture",
            "loop",
            "indirect20",
            "indirect30",
            "indirect40",
            "carry",
            "separate",
            "gated",
            "closure",
            "chain",
        ] {
            let tmp = prepare(name);
            let full = matches!(name, "population" | "alternate");
            let model = Model::load(tmp.input()).unwrap();
            let model = if full {
                model.with_serial_neighbors().unwrap()
            } else {
                model
            };
            let (first, second) = match name {
                "population" | "alternate" => (13, 28),
                "separate" | "gated" | "closure" | "chain" => (1, 4),
                _ => (1, 2),
            };
            verify_trace(
                &tmp,
                &model,
                DIR,
                name,
                || start(&model, name),
                |sim, counts| {
                    assert!(sim.snapshot().starts_with("NERDSS-RS 14 "));
                    let &[free, a, b, c, d, e, f, g, h, j, fp, ff, ee, tt, ef] = counts else {
                        panic!("incorrect columns")
                    };
                    assert_eq!(sim.surface_free(), Some(free));
                    assert_eq!(sim.surface_bound(), fp);
                    assert_eq!(free + fp, if name == "carry" { 6000 } else { 10000 });
                    assert_eq!([a + fp, b + 2 * ff, c, d + ef], [first; 4]);
                    assert_eq!([e + 2 * ee, f + tt, g + ef, h, j + tt], [second; 5]);
                    assert_eq!(sim.links().count(), ff + ee + tt + ef);
                    if matches!(name, "closure" | "chain") && sim.iteration() >= 3 {
                        assert_eq!(
                            (
                                sim.complex_count(),
                                sim.links().count(),
                                sim.association_count()
                            ),
                            (2, 4, 3)
                        );
                    }
                },
            );
            for (file, table) in [
                ("bound_pair_time.dat", "pairs"),
                ("event_counters_time.dat", "events"),
                ("observables_time.dat", "observables"),
            ] {
                assert_eq!(
                    fs::read_to_string(tmp.0.join("out").join(file)).unwrap(),
                    fs::read_to_string(Path::new(DIR).join(format!("{name}-{table}.txt"))).unwrap(),
                    "{name} {table}"
                );
            }
        }
    }
    #[test]
    fn invalid_indirect_anchor_and_counter_layout() {
        let tmp = prepare("carry");
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = start(&model, "carry");
        for _ in 0..6 {
            sim.step().unwrap();
        }
        let original = sim.snapshot();
        let (_, body) = original.split_once('\n').unwrap();
        let path = tmp.0.join("invalid");
        let mut lines = body.lines().map(String::from).collect::<Vec<_>>();
        assert_eq!(lines[6], "100");
        assert_eq!(lines[7].split_whitespace().count(), 65);
        let mut wrong = lines[7].split_whitespace().collect::<Vec<_>>();
        wrong.swap(21, 1);
        for (row, value) in [
            (7, wrong.join(" ")),
            (6, "010".to_string()),
            (6, "001".to_string()),
        ] {
            let old = std::mem::replace(&mut lines[row], value);
            let changed = lines.join("\n") + "\n";
            let sum = digest_bytes(changed.as_bytes());
            fs::write(&path, format!("NERDSS-RS 14 {sum:016x}\n{changed}")).unwrap();
            assert!(Simulation::restore(&model, &path).is_err());
            lines[row] = old;
        }
        fs::write(&path, original.replacen("NERDSS-RS 14", "NERDSS-RS 10", 1)).unwrap();
        assert!(Simulation::restore(&model, &path).is_err());
    }
    #[test]
    fn reject_ambiguous_default_and_reused_sites() {
        let tmp = prepare("far");
        let model = fs::read_to_string(tmp.input()).unwrap();
        for (from, to) in [
            ("onRate3Dka = 0\n", "onRate3Dka = 1\n"),
            ("eh,cc!*,ee", "eh,cc!*,ea"),
            ("f(fu", "f(fl"),
            ("e(ef", "e(ee"),
            (
                "offRatekb = 0.1\n\n    #### EH - uHD",
                "offRatekb = 0.2\n\n    #### EH - uHD",
            ),
        ] {
            let invalid = model.replace(from, to);
            assert_ne!(invalid, model);
            fs::write(tmp.input(), invalid).unwrap();
            assert!(Model::load(tmp.input()).is_err(), "{from}");
        }
    }
}

mod axial_surface {
    use super::*;
    pub(super) const DIR: &str = "tests/fixtures/axial_surface";

    fn prepare(name: &str) -> Temp {
        let tmp = Temp::new();
        let templates = Path::new("../sample_inputs/clathrin_pioneer/fela");
        for file in ["p.mol", "f.mol", "e.mol", "ap2.mol"] {
            fs::copy(templates.join(file), tmp.0.join(file)).unwrap();
        }
        fs::copy(Path::new(DIR).join(format!("{name}.inp")), tmp.input()).unwrap();
        tmp
    }

    fn check(name: &str) {
        let tmp = prepare(name);
        let model = Model::load(tmp.input()).unwrap();
        let full = name == "population";
        let model = if full {
            model.with_serial_neighbors().unwrap()
        } else {
            model
        };
        let (first, second, third) = if full { (13, 28, 59) } else { (1, 1, 1) };
        let capacity = match name.chars().last() {
            Some('4') => 4000,
            Some('2') => 6000,
            _ => 10000,
        };
        verify_trace(
            &tmp,
            &model,
            DIR,
            name,
            || {
                if full {
                    Simulation::new(&model, 123)
                } else {
                    Simulation::with_coordinates(
                        &model,
                        123,
                        Path::new(DIR).join(format!("{name}.txt")),
                    )
                }
                .unwrap()
            },
            |sim, counts| {
                assert!(sim.snapshot().starts_with("NERDSS-RS 14 "));
                let &[free, a, b, c, d, e, f, g, h, j, u, v, w, fp, ff, ee, tt, ef, ap, ae] =
                    counts
                else {
                    panic!("incorrect columns")
                };
                assert_eq!(sim.surface_free(), Some(free));
                assert_eq!(sim.surface_bound(), fp + ap);
                assert_eq!(free + fp + ap, capacity);
                assert_eq!([a + fp, b + 2 * ff, c, d + ef], [first; 4]);
                assert_eq!([e + 2 * ee, f + tt, g + ef, h + ae, j + tt], [second; 5]);
                assert_eq!([u + ap, v, w + ae], [third; 3]);
                assert_eq!(sim.links().count(), ff + ee + tt + ef + ae);
            },
        );
        for (file, table) in [
            ("bound_pair_time.dat", "pairs"),
            ("event_counters_time.dat", "events"),
            ("observables_time.dat", "observables"),
        ] {
            assert_eq!(
                fs::read_to_string(tmp.0.join("out").join(file)).unwrap(),
                fs::read_to_string(Path::new(DIR).join(format!("{name}-{table}.txt"))).unwrap(),
                "{name} {table}"
            );
        }
    }
    #[test]
    fn axial_capture_release_and_population() {
        for name in [
            "population",
            "far",
            "near",
            "anchor_bound",
            "anchor_cycle",
            "bridge_bound",
            "bridge_cycle",
            "escape",
            "shared",
            "shared_escape",
        ] {
            check(name);
        }
    }
    #[test]
    fn transfer_from_solution_across_directions_and_time_steps() {
        for dt in [1, 2, 4] {
            check(&format!("carry{dt}"));
            for axis in 0..5 {
                check(&format!("probe{axis}_{dt}"));
            }
        }
    }
    #[test]
    fn invalid_roll_anchor_and_axial_offsets() {
        let tmp = prepare("far");
        let source = fs::read_to_string(tmp.input()).unwrap();
        let (prefix, link) = source.split_once("ap2(ae) +").unwrap();
        for (old, new) in [("norm1 = [0,0,1]", "norm1 = [1,0,0]"), ("e(ea", "e(ef")] {
            let invalid = link.replace(old, new);
            assert_ne!(link, invalid);
            fs::write(tmp.input(), format!("{prefix}ap2(ae) +{invalid}")).unwrap();
            assert!(Model::load(tmp.input()).is_err());
        }
        fs::write(tmp.input(), source).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let sim =
            Simulation::with_coordinates(&model, 123, Path::new(DIR).join("far.txt")).unwrap();
        let original = sim.snapshot();
        let (_, body) = original.split_once('\n').unwrap();
        let particle = body.lines().nth(4).unwrap();
        for site in [0, 1, 2] {
            let mut row = particle
                .split_whitespace()
                .map(String::from)
                .collect::<Vec<_>>();
            assert_eq!(row[1], "3");
            for value in &mut row[5 + 3 * site..8 + 3 * site] {
                *value = (-value.parse::<f64>().unwrap()).to_string();
            }
            let changed = body.replacen(particle, &row.join(" "), 1);
            let checksum = digest_bytes(changed.as_bytes());
            let path = tmp.0.join("flipped");
            fs::write(&path, format!("NERDSS-RS 14 {checksum:016x}\n{changed}")).unwrap();
            assert!(Simulation::restore(&model, &path).is_err());
        }
    }
}

mod legacy_counts {
    use super::*;
    use nerdss_rs::Document;
    const DIR: &str = "tests/fixtures/legacy_counts";
    const SRC: &str = "../sample_inputs/clathrin_coat/cooperative_flat_clat.dir";
    fn prepare(variant: &str) -> Temp {
        let tmp = Temp::new();
        fs::copy(Path::new(SRC).join("clat.mol"), tmp.0.join("clat.mol")).unwrap();
        fs::copy(
            Path::new(SRC).join(format!("parms_kd100_{variant}.inp")),
            tmp.input(),
        )
        .unwrap();
        tmp
    }
    #[test]
    fn historical_inputs_replay_modern_serial_traces() {
        for (tag, variant) in [("ten", "10x"), ("flat", "coop_none")] {
            for mode in ["population", "near", "same", "distinct", "cycle"] {
                let tmp = prepare(variant);
                let name = format!("{tag}_{mode}");
                let copies = if mode == "population" { 100 } else { 2 };
                for (old, new) in [
                    ("start parameters", "start parameters\n    checkPoint = 1"),
                    ("nItr = 500000000", "nItr = 11"),
                    ("timeWrite = 10000", "timeWrite = 1"),
                    ("trajWrite = 10000", "trajWrite = 1"),
                    ("restartWrite = 50000", "restartWrite = 10"),
                ] {
                    tmp.replace("short.inp", old, new);
                }
                if matches!(mode, "same" | "distinct" | "cycle") {
                    let input = fs::read_to_string(tmp.input()).unwrap();
                    let changed = input
                        .lines()
                        .map(|line| {
                            if line.trim_start().starts_with("onRate =") {
                                "    onRate = 1e7"
                            } else {
                                line
                            }
                        })
                        .collect::<Vec<_>>()
                        .join("\n");
                    fs::write(tmp.input(), changed).unwrap();
                    tmp.replace(
                        "short.inp",
                        "offRate = 1.00022",
                        if mode == "cycle" {
                            "offRate = 1e9"
                        } else {
                            "offRate = 0"
                        },
                    );
                }
                let model = Model::load_legacy(tmp.input(), "clat", copies).unwrap();
                verify_trace(
                    &tmp,
                    &model,
                    DIR,
                    &name,
                    || {
                        if mode == "population" {
                            Simulation::new(&model, 123)
                        } else {
                            let sites = if mode == "distinct" {
                                "distinct"
                            } else {
                                "same"
                            };
                            Simulation::with_coordinates(
                                &model,
                                123,
                                format!("tests/fixtures/branches/coop-{sites}.txt"),
                            )
                        }
                        .unwrap()
                    },
                    |sim, counts| {
                        let &[a, b, c, aa, bb, cc, ab, ac, bc] = counts else {
                            panic!("invalid products")
                        };
                        assert_eq!(
                            [
                                a + 2 * aa + ab + ac,
                                b + 2 * bb + ab + bc,
                                c + 2 * cc + ac + bc
                            ],
                            [copies; 3]
                        );
                        assert_eq!(sim.links().count(), aa + bb + cc + ab + ac + bc);
                    },
                );
                for (file, label) in [
                    ("bound_pair_time.dat", "pairs"),
                    ("observables_time.dat", "observables"),
                    ("event_counters_time.dat", "events"),
                ] {
                    assert_eq!(
                        fs::read(tmp.0.join("out").join(file)).unwrap(),
                        fs::read(format!("{DIR}/{name}-{label}.txt")).unwrap()
                    );
                }
            }
        }
    }
    #[test]
    fn explicit_count_and_exact_legacy_identity() {
        let tmp = prepare("10x");
        let text = fs::read_to_string(tmp.input()).unwrap();
        assert!(Document::parse(&text).is_err());
        assert!(Model::load(tmp.input()).is_err());
        let (name, doc) = Document::parse_legacy(&text).unwrap();
        assert_eq!(
            (name.as_str(), doc.molecule_count(), doc.reaction_count()),
            ("clat", 1, 45)
        );
        for (key, count) in [("CLAT", 100), ("clat", 0), ("other", 3)] {
            assert!(Model::load_legacy(tmp.input(), key, count).is_err());
        }
        let model = Model::load_legacy(tmp.input(), "clat", 3).unwrap();
        assert_eq!(model.last_iteration(), 499999999);
        let sim = Simulation::new(&model, 123).unwrap();
        let path = tmp.0.join("restart");
        fs::write(&path, sim.snapshot()).unwrap();
        let changed = Model::load_legacy(tmp.input(), "clat", 4).unwrap();
        assert!(Simulation::restore(&changed, &path).is_err());
        for (old, new) in [
            ("    clat\n", "    clat : 3\n"),
            ("    clat\n", "    c lat\n"),
            ("    clat\n", "    clat\n    other\n"),
            ("onRate =", "onRate3Dka ="),
            ("offRate =", "offRatekb ="),
            ("onRate =", "onRate3Dka = 1\n onRate ="),
            ("onRate =", "onRate3DMacro = 1\n onRate ="),
            ("<->", "->"),
        ] {
            assert!(
                Document::parse_legacy(&text.replacen(old, new, 1)).is_err(),
                "{new}"
            );
        }
    }
    #[test]
    fn legacy_cli_check_schedule_and_native_resume() {
        let tmp = prepare("coop_none");
        let exec = |args: &[&str]| {
            tmp.cmd()
                .args(["-f", "short.inp"])
                .args(args)
                .output()
                .unwrap()
        };
        let inspect = exec(&["--inspect"]);
        assert!(inspect.status.success());
        assert!(String::from_utf8(inspect.stdout)
            .unwrap()
            .contains("--legacy-copies clat=N"));
        for args in [
            &["--check"][..],
            &["--legacy-copies", "clat", "--check"],
            &["--legacy-copies", "clat=2.5", "--check"],
            &[
                "--legacy-copies",
                "clat=3",
                "--legacy-copies",
                "clat=3",
                "--check",
            ],
        ] {
            assert!(!exec(args).status.success());
        }
        let run = |args: &[&str]| {
            let mut flags = vec!["--legacy-copies", "clat=3"];
            flags.extend(args);
            let result = exec(&flags);
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
        };
        run(&["--check"]);
        run(&["--until", "2", "--out", "start"]);
        fs::write(
            tmp.0.join("schedule"),
            "start parameters\n nItr = 6\n timeWrite = 1\nend parameters\n",
        )
        .unwrap();
        run(&[
            "-r",
            "start/restart.rsdat",
            "-a",
            "schedule",
            "--out",
            "rest",
        ]);
        run(&["--until", "5", "--out", "full"]);
        assert_eq!(
            fs::read(tmp.0.join("rest/restart.rsdat")).unwrap(),
            fs::read(tmp.0.join("full/restart.rsdat")).unwrap()
        );
    }
}

// Both v14 models have one active four-bin table on the last template.
fn check_serial_table(tmp: &Temp, dir: &str, name: &str, step: u64) {
    fn serial_fixture(dir: &str, name: &str, step: u64, ext: &str) -> std::path::PathBuf {
        Path::new(dir).join(format!("{name}-{step}.{ext}"))
    }

    fn table(path: impl AsRef<Path>) -> Vec<String> {
        // Four lifetime rows, a separator, four matrix rows, then a separator.
        let text = fs::read_to_string(path).unwrap();
        let rows: Vec<_> = text.split_once("#Reactions").unwrap().0.lines().collect();
        rows[rows.len() - 10..]
            .iter()
            .map(|s| s.trim().to_owned())
            .collect()
    }

    let model = Model::load(tmp.input())
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let input = serial_fixture(dir, name, step, "txt");
    let mut stock =
        Simulation::import_cpp_with_rng(&model, &input, serial_fixture(dir, name, step, "bin"))
            .unwrap();
    assert!(stock.snapshot().starts_with("NERDSS-RS 14 "));
    let save = tmp.0.join("save");
    stock.run_to_with_cpp(step, &save).unwrap();
    let text = save.join("restart.dat");
    assert_eq!(table(&text), table(&input));
    let native = Simulation::restore(&model, save.join("restart.rsdat")).unwrap();
    assert_eq!(native.snapshot(), stock.snapshot());
    let converted = Simulation::import_cpp_with_rng(&model, text, save.join("rng_state")).unwrap();
    for (mode, mut run) in [("direct", stock), ("native", native), ("round", converted)] {
        let out = tmp.0.join(mode);
        run.run_to_with_cpp(step + 1, &out).unwrap();
        assert_eq!(
            table(out.join("restart.dat")),
            table(serial_fixture(dir, name, step + 1, "txt"))
        );
        let xyz = fs::read_to_string(out.join("final_coords.xyz")).unwrap();
        assert_eq!(
            xyz.splitn(3, '\n').nth(2).unwrap(),
            fs::read_to_string(serial_fixture(dir, name, step + 1, "xyz.txt")).unwrap(),
            "{name} {mode}"
        );
        assert!(
            fs::read(out.join("rng_state")).unwrap()
                == fs::read(serial_fixture(dir, name, step + 1, "bin")).unwrap(),
            "{name} {mode}"
        );
    }
}

mod slab {
    use super::*;
    pub(super) const DIR: &str = "tests/fixtures/slab";

    pub(super) fn check_redraw(frame: &[&str], raw: &str, hash: &str) {
        assert_eq!(hash, "69768ecfa9009a41");
        let separation = |rows: &[&str]| {
            let d = |i: usize| {
                rows[i]
                    .split_whitespace()
                    .skip(1)
                    .map(|v| v.parse::<f64>().unwrap())
            };
            d(62)
                .zip(d(104))
                .map(|(a, b)| (a - b).powi(2))
                .sum::<f64>()
                .sqrt()
        };
        assert!((2.390..2.391).contains(&separation(frame)));
        // Restore exactly the two serial poses to check the entire C++ frame.
        let text = include_str!("fixtures/slab/overlap.xyz");
        let blocks = text.split_inclusive('\n').collect::<Vec<_>>();
        let mut original = frame.to_vec();
        original[58..65].copy_from_slice(&blocks[..7]);
        original[100..107].copy_from_slice(&blocks[7..]);
        assert!((0.857..0.858).contains(&separation(&original)));
        assert_eq!(
            format!("{:016x}", digest_bytes(original.concat().as_bytes())),
            raw
        );
    }

    fn prepare(name: &str) -> Temp {
        let tmp = Temp::new();
        let full = name.starts_with("kd");
        let folder = Path::new("../sample_inputs/secretion_catalyzed_assembly/membrane")
            .join(if full { name } else { "kd1" });
        for file in ["l.mol", "s.mol"] {
            fs::copy(folder.join(file), tmp.0.join(file)).unwrap();
        }
        fs::copy(Path::new(DIR).join(format!("{name}.inp")), tmp.input()).unwrap();
        if !full {
            tmp.replace(
                "s.mol",
                "transitionMatrixSize = 500",
                "transitionMatrixSize = 4",
            );
        }
        tmp
    }

    fn check(name: &str) {
        let tmp = prepare(name);
        let model = Model::load(tmp.input()).unwrap();
        let full = name.starts_with("kd");
        let model = if full {
            model.with_serial_neighbors().unwrap()
        } else {
            model
        };
        let n = if full { 200 } else { 2 };
        let seed = name
            .strip_prefix("surface")
            .map_or(123, |s| s.parse().unwrap());
        verify_trace(
            &tmp,
            &model,
            DIR,
            name,
            || {
                if full {
                    Simulation::new(&model, seed)
                } else {
                    Simulation::with_coordinates(
                        &model,
                        seed,
                        Path::new(DIR).join(format!("{name}.txt")),
                    )
                }
                .unwrap()
            },
            |sim, counts| {
                assert!(sim.snapshot().starts_with("NERDSS-RS 14 "));
                let &[free, a, b, c, d, m, tip, am, aa, bb, cc, dd, nn] = counts else {
                    panic!("incorrect columns")
                };
                assert_eq!(free + am, 5000);
                assert_eq!(sim.surface_free(), Some(free));
                assert_eq!(sim.surface_bound(), am);
                assert_eq!(
                    [a + 2 * aa, b + 2 * bb, c + 2 * cc, d + 2 * dd, m + am, tip],
                    [n; 6]
                );
                assert_eq!(nn, 0);
                assert_eq!(sim.links().count(), aa + bb + cc + dd);
            },
        );
        for (file, table) in [
            ("bound_pair_time.dat", "pairs"),
            ("event_counters_time.dat", "events"),
        ] {
            assert_eq!(
                fs::read(tmp.0.join("out").join(file)).unwrap(),
                fs::read(Path::new(DIR).join(format!("{name}-{table}.txt"))).unwrap(),
                "{name} {table}"
            );
        }
    }

    #[test]
    fn serial_slab_links_release_capture_and_attached_motion() {
        for name in ["a_bound", "d_cycle", "surface3", "surface4"] {
            super::check_serial_table(&prepare(name), "tests/fixtures/serial_slab", name, 1);
        }
    }

    #[test]
    fn serial_slab_rejects_misplaced_anchor_and_counts() {
        let tmp = prepare("surface4");
        let model = Model::load(tmp.input()).unwrap();
        let source = include_str!("fixtures/serial_slab/surface4-1.txt");
        let file = tmp.0.join("bad.dat");
        fs::write(&file, source).unwrap();
        let stock = Simulation::import_cpp(&model, &file, 123).unwrap();
        assert_eq!(
            (stock.surface_free(), stock.surface_bound()),
            (Some(4999), 1)
        );
        for (from, to) in [
            ("2 0 5\n1 7", "2 5 0\n1 7"),
            ("implicitLipidStates = 4999", "implicitLipidStates = 5000"),
            ("7 4 1 0 \0 1", "7 5 1 0 \0 1"),
            ("7 4 1 0 \0 1", "8 4 1 0 \0 1"),
            ("1 0 1\n0\n50.028", "0 0 1\n0\n50.028"),
            ("0 0 0 0 1 1 4 0 0 0 -1", "0 0 0 0 1 1 5 0 0 0 -1"),
            ("0 0 0 0 0 0 0 1 20", "0 0 0 0 0 0 0 0 20"),
        ] {
            let bad = source.replacen(from, to, 1);
            assert!(bad != source, "missing {from}");
            fs::write(&file, bad).unwrap();
            assert!(
                Simulation::import_cpp(&model, &file, 123).is_err(),
                "accepted {to}"
            );
        }
    }

    #[test]
    fn axial_roll_wall_and_pair_cycles() {
        for name in ["far", "wall", "capture"] {
            check(name);
        }
        for seed in 1..=8 {
            check(&format!("surface{seed}"));
        }
        for site in ['a', 'b', 'c', 'd'] {
            for mode in ["bound", "cycle"] {
                check(&format!("{site}_{mode}"));
            }
        }
    }

    #[test]
    #[ignore = "PBS only, full populations and 500-bin transition tables"]
    fn thin_box_populations() {
        for name in ["kd1", "kd10", "kd100", "kd500"] {
            check(name);
        }
    }

    #[test]
    fn reject_unsupported_axis_rates_and_clearance() {
        for (file, from, to) in [
            ("short.inp", "[0, 0, nan, nan, pi]", "[0, 0, nan, nan, 0]"),
            (
                "short.inp",
                "[0, 0, nan, nan, pi]",
                "[pi, pi, nan, nan, pi]",
            ),
            ("short.inp", "offRateMacro = 0", "offRateMacro = 1"),
            ("short.inp", "onRate3DMacro = 0", "onRate3DMacro = 1"),
            ("s.mol", "-10.0   0.0", "-10.0   1.0"),
            ("s.mol", "-7.5", "-10.1"),
            ("l.mol", "4.0", "0.1"),
            ("l.mol", "4.0", "20.0"),
        ] {
            let tmp = prepare("far");
            tmp.replace(file, from, to);
            assert!(Model::load(tmp.input()).is_err(), "{file} {to}");
        }
    }
}

mod adapter {
    use super::*;
    const DIR: &str = "tests/fixtures/adapter";

    pub(super) fn prepare(name: &str) -> Temp {
        line_edit_case(
            DIR,
            name,
            "../sample_inputs/clathrin_pioneer/ap2cla/parms.inp",
            &["pip2.mol", "ap2.mol", "clat.mol"],
        )
    }

    fn check(name: &str, seed: u32) {
        let tmp = prepare(name);
        let model = Model::load(tmp.input()).unwrap();
        let full = name == "population";
        let model = if full {
            model.with_serial_neighbors().unwrap()
        } else {
            model
        };
        let (adapters, partners) = if full {
            (18, 6)
        } else if name == "triple" || name.starts_with("join") || name.starts_with("cycle") {
            (1, 2)
        } else {
            (1, 1)
        };
        verify_trace(
            &tmp,
            &model,
            DIR,
            name,
            || {
                if full {
                    Simulation::new(&model, seed)
                } else {
                    Simulation::with_coordinates(&model, seed, tmp.0.join("coords"))
                }
                .unwrap()
            },
            |sim, counts| {
                let &[free, anchor, bridge, x, y, a, b, c, d, e, f, center, bound, ad, ae, af, ab, ac, bc, aa, bb, cc, excluded] =
                    counts
                else {
                    panic!("wrong columns")
                };
                assert_eq!(sim.surface_free(), Some(free));
                assert_eq!(sim.surface_bound(), bound);
                assert_eq!(free + bound, 10000);
                assert_eq!([anchor + bound, bridge + ad + ae + af, x, y], [adapters; 4]);
                assert_eq!(
                    [
                        a + ab + ac + 2 * aa,
                        b + ab + bc + 2 * bb,
                        c + ac + bc + 2 * cc,
                        d + ad,
                        e + ae,
                        f + af,
                        center
                    ],
                    [partners; 7]
                );
                assert_eq!(excluded, 0);
                assert_eq!(
                    sim.links().count(),
                    ad + ae + af + ab + ac + bc + aa + bb + cc
                );
            },
        );
        assert_eq!(
            fs::read_to_string(tmp.0.join("out/observables_time.dat")).unwrap(),
            fs::read_to_string(tmp.0.join("obs")).unwrap(),
            "{name}"
        );
    }

    #[test]
    fn adapter_occupancy_replay() {
        for case in [
            "far",
            "population",
            "wall",
            "capture",
            "escape",
            "later",
            "triple",
        ] {
            check(case, 123);
        }
        for seed in [1, 2, 3, 4, 5, 6, 7, 8, 123] {
            check(&format!("seed{seed}"), seed);
        }
    }
    #[test]
    fn each_conditional_pair_replays_both_directions() {
        for (i, seed) in [2, 3, 1].into_iter().enumerate() {
            for op in ["held", "break", "gated"] {
                check(&format!("arm{}{op}_{seed}", i + 1), seed);
            }
        }
        for pair in [11, 12, 13, 22, 23, 33] {
            for op in ["join", "cycle"] {
                check(&format!("{op}{pair}"), 123);
            }
        }
    }

    #[test]
    fn invalid_auxiliary_conditions_are_rejected() {
        for (from, to) in [
            ("m2muh!*", "a2eps!*"),
            ("td1,td2,td3", "td1,td2"),
            ("clat(cd1,td2!*)", "clat(cd1,td1!*)"),
            ("onRate3Dka = 0\n", "onRate3Dka = 1\n"),
        ] {
            let tmp = prepare("far");
            tmp.replace("short.inp", from, to);
            assert!(Model::load(tmp.input()).is_err(), "{from}");
        }
    }
}

fn check_rounded_frame(dir: &str, name: &str, step: usize, frame: &[&str], raw: &str) {
    let width = frame.len();
    let data = fs::read_to_string(Path::new(dir).join(format!("{name}.round"))).unwrap();
    let mut restored = frame.to_vec();
    for line in data.split_inclusive('\n') {
        let (row, rest) = line.split_once(' ').unwrap();
        let row = row.parse::<usize>().unwrap();
        if row / width != step {
            continue;
        }
        let (axes, expected) = rest.split_once(' ').unwrap();
        let index = row % width;
        let mut actual: Vec<_> = frame[index].split_whitespace().collect();
        let original: Vec<_> = expected.split_whitespace().collect();
        for axis in axes.chars() {
            let i = axis.to_digit(10).unwrap() as usize;
            assert!((1..=3).contains(&i));
            assert!(
                (actual[i].parse::<f64>().unwrap() - original[i].parse::<f64>().unwrap()).abs()
                    <= 1.01e-6
            );
            actual[i] = original[i];
        }
        assert_eq!(actual, original);
        restored[index] = expected;
    }
    assert_eq!(
        format!("{:016x}", digest_bytes(restored.concat().as_bytes())),
        raw
    );
}

mod cross {
    use super::*;
    pub(super) const DIR: &str = "tests/fixtures/cross";
    const SOURCE: &str = "../sample_inputs/clathrin_pioneer/test/parmscross.inp";
    fn prepare(name: &str) -> Temp {
        let tmp = line_edit_case(
            DIR,
            name,
            SOURCE,
            &["p.mol", "f.mol", "e.mol", "ap2.mol", "clat.mol"],
        );
        if name != "population" {
            tmp.replace(
                "clat.mol",
                "transitionMatrixSize = 500",
                "transitionMatrixSize = 4",
            );
        }
        tmp
    }
    #[test]
    fn serial_cross_import_preserves_conditional_rates_and_transition_state() {
        for (name, step) in [
            ("leg1held", 1),
            ("join12", 1),
            ("cycle13", 2),
            ("bridge_join", 1),
        ] {
            let tmp = prepare(name);
            super::check_serial_table(&tmp, "tests/fixtures/serial_cross", name, step);
        }
    }

    #[test]
    fn serial_cross_rejects_collapsed_rates_bad_tables_clocks_and_products() {
        let tmp = prepare("join12");
        let model = Model::load(tmp.input()).unwrap();
        // At step 2 the last transition is still step 1. A clock of
        // 2 fits the simulation horizon but contradicts the table.
        let original = "tests/fixtures/serial_cross/join12-2.txt";
        Simulation::import_cpp(&model, original, 123).unwrap();
        let source = fs::read_to_string(original).unwrap();
        let file = tmp.0.join("bad.dat");
        for (from, to) in [
            (
                "0\n0\n0\n\n 1 0 0 0\n",
                "0\n0\n1 0.00000300000000000000\n\n 1 0 0 0\n",
            ),
            // The tt reverse fallback must keep its own converted rate.
            (
                "1.00000000000000000000\n2\n0\n0\n9 4\n",
                "1.00026539928086877218\n2\n0\n0\n9 4\n",
            ),
            ("0 0 0 0 1 1 4 0 0 0 -1", "0 0 0 0 1 1 5 0 0 0 -1"),
            (
                "2 0.00000300000000000000 0.00000300000000000000",
                "2 0.00000300000000000000 0.00000350000000000000",
            ),
            (" 1 0 0 0\n 2 0 0 0\n", " 1 0 0 0\n 2 0 0\n"),
            (" 1 0 0 0\n 2 0 0 0\n", " 1 0 0 1\n 2 0 0 0\n"),
            (
                "5 0 0 0 0 1\n0\n#Observables",
                "5 0 0 0 0 2\n0\n#Observables",
            ),
            ("30 0 4 0 \0 1", "31 0 4 0 \0 1"),
            ("leg 1\ntt 0", "leg 0\ntt 1"),
        ] {
            let bad = source.replacen(from, to, 1);
            assert!(bad != source, "missing {from}");
            fs::write(&file, bad).unwrap();
            assert!(
                Simulation::import_cpp(&model, &file, 123).is_err(),
                "accepted {to}"
            );
        }
    }

    fn check(name: &str) {
        let tmp = prepare(name);
        let model = Model::load(tmp.input()).unwrap();
        let full = name == "population";
        let model = if full {
            model.with_serial_neighbors().unwrap()
        } else {
            model
        };
        let double = name == "double"
            || ["join", "cycle", "near"]
                .iter()
                .any(|prefix| name.starts_with(prefix));
        let (nf, ne, na, nc) = if full {
            (13, 28, 59, 192)
        } else {
            (1, 1, 1, 1 + usize::from(double))
        };
        let seed = name
            .strip_prefix("seed")
            .map_or(123, |v| v.parse().unwrap());
        verify_trace(
            &tmp,
            &model,
            DIR,
            name,
            || {
                if full {
                    Simulation::new(&model, seed)
                } else {
                    Simulation::with_coordinates(&model, seed, tmp.0.join("coords"))
                }
                .unwrap()
            },
            |sim, counts| {
                let &[free, fl, ff, fk, fu, cc, eh, ef, ea, ee, m, arm, ae, a, b, c, x, y, z, center, fp, f_f, e_e, tt, e_f, ap, a_e, ax, ay, az, ab, ac, bc, aa, bb, dd, excluded] =
                    counts
                else {
                    panic!("unexpected columns")
                };
                assert_eq!(sim.surface_bound(), fp + ap);
                assert_eq!(sim.surface_free(), Some(free));
                assert_eq!(free + fp + ap, 10000);
                assert_eq!([fl + fp, ff + 2 * f_f, fk, fu + e_f], [nf; 4]);
                assert_eq!(
                    [cc + 2 * e_e, eh + tt, ef + e_f, ea + a_e, ee + tt],
                    [ne; 5]
                );
                assert_eq!([m + ap, arm + ax + ay + az, ae + a_e], [na; 3]);
                assert_eq!(
                    [
                        a + ab + ac + 2 * aa,
                        b + ab + bc + 2 * bb,
                        c + ac + bc + 2 * dd,
                        x + ax,
                        y + ay,
                        z + az,
                        center
                    ],
                    [nc; 7]
                );
                assert_eq!(excluded, 0);
                assert_eq!(
                    sim.links().count(),
                    counts[20..].iter().sum::<usize>() - fp - ap
                );
            },
        );
        assert_eq!(
            fs::read_to_string(tmp.0.join("out/observables_time.dat")).unwrap(),
            fs::read_to_string(tmp.0.join("obs")).unwrap(),
            "{name}"
        );
    }
    #[test]
    fn shared_surface_and_indirect_partners() {
        for case in [
            "far",
            "wall",
            "anchor",
            "escape",
            "shared",
            "release",
            "bridge_join",
            "bridge_cycle",
            "indirect_join",
            "indirect_cycle",
            "double",
            "seed1",
            "seed2",
            "seed3",
            "seed4",
            "seed123",
        ] {
            check(case)
        }
    }
    #[test]
    fn partner_cycles_and_axial_contacts() {
        for pair in [12, 13, 22, 33] {
            for op in ["near", "join", "cycle"] {
                check(&format!("{op}{pair}"));
            }
        }
        for i in 1..=3 {
            for op in ["held", "break"] {
                check(&format!("leg{i}{op}"));
            }
        }
    }
    #[test]
    #[ignore = "PBS only, 292 particles with 500 transition bins"]
    fn five_type_population() {
        check("population")
    }
    #[test]
    #[ignore = "PBS only, compare two ten-step 292-particle runs"]
    fn explicit_directory_reproduces_the_colocated_control() {
        let parent = "../sample_inputs/clathrin_pioneer/parmscross.inp";
        assert_eq!(fs::read(parent).unwrap(), fs::read(SOURCE).unwrap());
        let folder = Path::new(SOURCE).parent().unwrap();
        Model::load_with_template_dir(parent, folder).unwrap();
        let tmp = prepare("population");
        let control = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let separate = Temp::new();
        fs::copy(tmp.input(), separate.input()).unwrap();
        let model = Model::load_with_template_dir(separate.input(), folder)
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut a = Simulation::new(&control, 123).unwrap();
        let mut b = Simulation::new(&model, 123).unwrap();
        for step in 1..=10 {
            a.step().unwrap();
            b.step().unwrap();
            assert_eq!(a.snapshot(), b.snapshot());
            if step == 4 {
                let file = tmp.0.join("save");
                fs::write(&file, a.snapshot()).unwrap();
                b = Simulation::restore(&model, file).unwrap();
            }
        }
    }
    #[test]
    fn diagnose_missing_site_and_inconsistent_rates() {
        let err = Model::load("../sample_inputs/clathrin_pioneer/parmscross.inp")
            .err()
            .unwrap();
        assert!(
            err.contains("reaction line 110: unknown site ap2(ae)"),
            "{err}"
        );
        let close = prepare("far");
        let text = fs::read_to_string(close.input()).unwrap();
        let changed = text.replacen("offRateMacro = 0.03", "offRateMacro = 0.03001", 1);
        assert_ne!(text, changed);
        fs::write(close.input(), changed).unwrap();
        Model::load(close.input()).unwrap();
        for (from, to) in [
            ("onRate3DMacro = 1.818", "onRate3DMacro = 20"),
            ("offRateMacro = 0.03", "offRateMacro = 0.031"),
            ("ap2(b2clat,m2muh!*)", "ap2(ae,m2muh!*)"),
        ] {
            let tmp = prepare("far");
            let text = fs::read_to_string(tmp.input()).unwrap();
            assert!(text.contains(from));
            fs::write(tmp.input(), text.replacen(from, to, 1)).unwrap();
            assert!(Model::load(tmp.input()).is_err(), "{from}");
        }
    }
}

mod cluster {
    use super::*;
    pub(super) const DIR: &str = "tests/fixtures/cluster";
    const FOLDER: &str = "../sample_inputs/clathrin_invitro_invivo/invivo";

    fn prepare(name: &str) -> Temp {
        let file = if name == "macro" {
            "parmsMacroRate.inp"
        } else {
            "parms.inp"
        };
        let tmp = line_edit_case(
            DIR,
            name,
            &format!("{FOLDER}/{file}"),
            &["pip2.mol", "ap2.mol", "clat.mol"],
        );
        if !matches!(name, "macro" | "intrinsic") {
            tmp.replace(
                "clat.mol",
                "transitionMatrixSize = 500",
                "transitionMatrixSize = 4",
            );
        }
        tmp
    }

    fn check(name: &str) {
        let tmp = prepare(name);
        let model = Model::load(tmp.input()).unwrap();
        let full = matches!(name, "macro" | "intrinsic");
        let model = if full || name.starts_with("prefix") {
            model.with_serial_neighbors().unwrap()
        } else {
            model
        };
        let (na, nc) = if full {
            (59, 192)
        } else {
            (1, 1 + usize::from(name.starts_with("prefix")))
        };
        let seed = if name.starts_with("prefix") { 5 } else { 123 };
        verify_trace(
            &tmp,
            &model,
            DIR,
            name,
            || {
                if full {
                    Simulation::new(&model, seed)
                } else {
                    Simulation::with_coordinates(&model, seed, tmp.0.join("coords"))
                }
                .unwrap()
            },
            |sim, counts| {
                let &[free, anchor, arm, a, b, c, x, y, z, center, bound, ax, ay, az, ab, ac, bc, aa, bb, cc, excluded] =
                    counts
                else {
                    panic!("wrong columns")
                };
                assert_eq!(sim.surface_bound(), bound);
                assert_eq!(sim.surface_free(), Some(free));
                assert_eq!(free + bound, 10000);
                assert_eq!([anchor + bound, arm + ax + ay + az], [na; 2]);
                assert_eq!(
                    [
                        a + ab + ac + 2 * aa,
                        b + ab + bc + 2 * bb,
                        c + ac + bc + 2 * cc,
                        x + ax,
                        y + ay,
                        z + az,
                        center
                    ],
                    [nc; 7]
                );
                assert_eq!(excluded, 0);
                assert_eq!(
                    sim.links().count(),
                    ax + ay + az + ab + ac + bc + aa + bb + cc
                );
            },
        );
        assert_eq!(
            fs::read_to_string(tmp.0.join("out/observables_time.dat")).unwrap(),
            fs::read_to_string(tmp.0.join("obs")).unwrap(),
            "{name}"
        );
    }

    #[test]
    fn two_body_retries_and_conditional_links() {
        for name in ["far", "wall", "capture", "escape", "miss", "held", "cycle"] {
            check(name)
        }
        for i in 1..=3 {
            for flag in [true, false] {
                check(&format!("retry{i}_{flag}"));
            }
        }
    }
    #[test]
    fn ordered_cluster_prefix() {
        for flag in [true, false] {
            check(&format!("prefix_{flag}"));
        }
    }
    #[test]
    #[ignore = "PBS only, 251 particles with 500 transition bins"]
    fn collinear_populations() {
        check("macro");
        check("intrinsic");
    }

    #[test]
    fn native_sweep_counts_unique_contacts_and_resumes() {
        let tmp = prepare("prefix_true");
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::with_coordinates(&model, 5, tmp.0.join("coords")).unwrap();
        sim.step().unwrap();
        sim.step().unwrap();
        let state = sim.snapshot();
        // 16 physical contacts take one full step. The diagnostic build
        // instead counts 32 visits and reaches cursor 540 via substeps.
        assert_eq!(
            state.lines().nth(1).unwrap().split_whitespace().nth(3),
            Some("266")
        );
        let file = tmp.0.join("state");
        fs::write(&file, state).unwrap();
        let mut restored = Simulation::restore(&model, &file).unwrap();
        for _ in 2..10 {
            sim.step().unwrap();
            restored.step().unwrap();
            assert_eq!(restored.snapshot(), sim.snapshot());
        }
    }

    #[test]
    fn cluster_flag_is_part_of_checkpoint_identity() {
        let tmp = prepare("retry1_true");
        let m = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::with_coordinates(&m, 123, tmp.0.join("coords")).unwrap();
        sim.step().unwrap();
        let state = tmp.0.join("state");
        fs::write(&state, sim.snapshot()).unwrap();
        tmp.replace(
            "short.inp",
            "clusterOverlapCheck = true",
            "clusterOverlapCheck = false",
        );
        let simple = Model::load(tmp.input()).unwrap();
        assert!(Simulation::restore(&simple, state).is_err());
    }
}

mod binders {
    use super::*;
    pub(super) const DIR: &str = "tests/fixtures/binders";
    const VARIANTS: [(&str, &str, usize); 3] = [
        ("base", "ap2clafcho", 0),
        ("one", "ap2clafchoeps", 3),
        ("four", "ap2clafchoeps4site", 6),
    ];
    fn prepare(name: &str, dir: &str, linear: usize) -> Temp {
        let files = ["pip2.mol", "fcho.mol", "ap2.mol", "clat.mol", "eps.mol"];
        line_edit_case(
            DIR,
            name,
            &format!("../sample_inputs/clathrin_pioneer/{dir}/parms.inp"),
            &files[..4 + usize::from(linear != 0)],
        )
    }

    #[test]
    fn dual_binder_exchange_uses_its_own_site_order() {
        let tmp = prepare("one_far", "ap2clafchoeps", 3);
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::with_coordinates(&model, 123, tmp.0.join("coords")).unwrap();
        let out = tmp.0.join("dual");
        sim.run_to_with_cpp(1, &out).unwrap();
        let mut resumed =
            Simulation::import_cpp_with_rng(&model, out.join("restart.dat"), out.join("rng_state"))
                .unwrap();
        assert_eq!(
            sim.links().collect::<Vec<_>>(),
            resumed.links().collect::<Vec<_>>()
        );
        // Serial text stores absolute sites. Reconstructing local offsets
        // can change low bits, so compare the RNG and public outputs.
        let direct = tmp.0.join("direct");
        let reload = tmp.0.join("reload");
        sim.run_to_with_cpp(2, &direct).unwrap();
        resumed.run_to_with_cpp(2, &reload).unwrap();
        for file in [
            "rng_state",
            "final_coords.xyz",
            "bound_pair_time.dat",
            "copy_numbers_time.dat",
        ] {
            assert_eq!(
                fs::read(direct.join(file)).unwrap(),
                fs::read(reload.join(file)).unwrap(),
                "{file}"
            );
        }
    }

    fn check((tag, dir, n): (&str, &str, usize), case: &str) {
        let name = format!("{tag}_{case}");
        let tmp = prepare(&name, dir, n);
        let full = case == "population";
        let model = Model::load(tmp.input()).unwrap();
        let model = if full {
            model.with_serial_neighbors().unwrap()
        } else {
            model
        };
        let (ne, nf, na, nc) = match (full, n) {
            (true, 0) => (0, 20, 20, 1),
            (true, _) => (28, 13, 59, 192),
            (false, _) => (
                1 + usize::from(case.starts_with("eps_")),
                1 + usize::from(case.starts_with("fcho_")),
                1,
                1,
            ),
        };
        verify_trace(
            &tmp,
            &model,
            DIR,
            &name,
            || {
                if full {
                    Simulation::new(&model, 123)
                } else {
                    Simulation::with_coordinates(&model, 123, tmp.0.join("coords"))
                }
                .unwrap()
            },
            |sim, counts| {
                let (free, products) = counts.split_at(16 + n);
                let &[fl, fu, fb, ff, m, arm, ae, af, a, b, c, x, y, z, center] = &free[1 + n..]
                else {
                    panic!("unexpected free sites")
                };
                let &[fp, ap, pair, bridge] = &products[..4] else {
                    unreachable!()
                };
                let (eps, legs) = products[4..].split_at(n);
                let &[ax, ay, az, ab, ac, bc, aa, bb, cc, excluded] = legs else {
                    panic!("unexpected products")
                };
                let (attached, other) = if n > 0 {
                    assert_eq!(free[1] + 2 * eps[0], ne);
                    for i in 1..n {
                        assert_eq!(free[i + 1] + eps[i], ne);
                    }
                    (eps[1..n - 1].iter().sum::<usize>(), eps[n - 1])
                } else {
                    (0, 0)
                };
                assert_eq!(sim.surface_bound(), fp + ap);
                assert_eq!(sim.surface_free(), Some(free[0]));
                assert_eq!(free[0] + fp + ap, 10000);
                assert_eq!([fl + fp, fu + other, fb + bridge, ff + 2 * pair], [nf; 4]);
                assert_eq!(
                    [m + ap, arm + ax + ay + az, ae + attached, af + bridge],
                    [na; 4]
                );
                assert_eq!(
                    [
                        a + ab + ac + 2 * aa,
                        b + ab + bc + 2 * bb,
                        c + ac + bc + 2 * cc,
                        x + ax,
                        y + ay,
                        z + az,
                        center
                    ],
                    [nc; 7]
                );
                assert_eq!(excluded, 0);
                assert_eq!(sim.links().count(), products[2..].iter().sum::<usize>());
            },
        );
        assert_eq!(
            fs::read_to_string(tmp.0.join("out/observables_time.dat")).unwrap(),
            fs::read_to_string(tmp.0.join("obs")).unwrap(),
            "{name}"
        );
    }

    #[test]
    fn capture_escape_and_bridge() {
        for v in VARIANTS {
            for case in [
                "far",
                "wall",
                "capture",
                "escape",
                "bridge_held",
                "bridge_cycle",
            ] {
                check(v, case);
            }
        }
    }
    #[test]
    fn symmetric_contacts() {
        for v in VARIANTS {
            for mode in ["far", "held", "cycle"] {
                check(v, &format!("fcho_{mode}"));
                if v.2 != 0 {
                    check(v, &format!("eps_{mode}"));
                }
            }
        }
    }
    #[test]
    fn competing_sites_and_polar_roll() {
        for v in &VARIANTS[1..] {
            for mode in ["held", "cycle"] {
                check(*v, &format!("pole_{mode}"));
                for i in 1..=v.2 - 2 {
                    check(*v, &format!("choice{i}_{mode}"));
                }
            }
        }
    }
    #[test]
    #[ignore = "PBS"]
    fn serial_population_placement() {
        for v in VARIANTS {
            check(v, "population");
        }
    }
    #[test]
    fn reject_reused_sites_and_bent_partner() {
        let (_, dir, n) = VARIANTS[2];
        let tmp = prepare("four_far", dir, n);
        let text = fs::read_to_string(tmp.input()).unwrap();
        for (from, to) in [
            ("fcho(f2f", "fcho(l2apa"),
            ("eps(d21apa", "eps(d22apa"),
            ("ap2(a2eps", "ap2(a2fcho"),
        ] {
            let changed = text.replace(from, to);
            assert_ne!(changed, text);
            fs::write(tmp.input(), changed).unwrap();
            assert!(Model::load(tmp.input()).is_err(), "{from}");
        }
        fs::write(tmp.input(), text).unwrap();
        tmp.replace("eps.mol", "-14.0000   0.0000", "-14.0000   0.1000");
        assert!(Model::load(tmp.input()).is_err());
    }
}

mod multi_anchor {
    use super::*;
    const DIR: &str = "tests/fixtures/multi_anchor";
    fn prepare(name: &str) -> Temp {
        let file = match name.split_once('_').unwrap().0 {
            "legacy" => "#pucadyil#/parms.inp",
            "small" => "pucadyil/parms_pucadyil_ka3d.inp",
            "cluster" => "clathrin_invitro_invivo/invitro/parms.inp",
            _ => unreachable!(),
        };
        line_edit_case(
            DIR,
            name,
            &format!("../sample_inputs/{file}"),
            &["IL.mol", "clat.mol"],
        )
    }
    fn check(tag: &str, case: &str, seed: u32) {
        let name = format!("{tag}_{case}");
        let tmp = prepare(&name);
        let model = Model::load(tmp.input()).unwrap();
        let capacity = if tag == "small" { 7000 } else { 9000 };
        verify_trace(
            &tmp,
            &model,
            DIR,
            &name,
            || {
                if matches!(case, "random" | "growth") {
                    Simulation::new(&model, seed)
                } else {
                    Simulation::with_coordinates(&model, seed, tmp.0.join("coords"))
                }
                .unwrap()
            },
            |sim, counts| {
                let &[free, a, b, c, x, y, z, center, ax, ay, az, ab, ac, bc, aa, bb, cc, excluded] =
                    counts
                else {
                    panic!("unexpected columns")
                };
                assert_eq!(free + ax + ay + az, capacity);
                assert_eq!(sim.surface_bound(), ax + ay + az);
                assert_eq!(sim.surface_free(), Some(free));
                assert_eq!(
                    [
                        a + ab + ac + 2 * aa,
                        b + ab + bc + 2 * bb,
                        c + ac + bc + 2 * cc,
                        x + ax,
                        y + ay,
                        z + az,
                        center
                    ],
                    [sim.population(); 7]
                );
                assert_eq!(excluded, 0);
                assert_eq!(sim.links().count(), ab + ac + bc + aa + bb + cc);
            },
        );
        assert_eq!(
            fs::read_to_string(tmp.0.join("out/observables_time.dat")).unwrap(),
            fs::read_to_string(tmp.0.join("obs")).unwrap(),
            "{name}"
        );
    }
    fn serial_model(name: &str) -> Temp {
        let tmp = match name {
            "small_partial1" => prepare("small_held1"),
            "legacy_partial4" | "legacy_partial9" | "legacy_held10" => prepare("legacy_held1"),
            _ => prepare(name),
        };
        if name.contains("partial") && !name.starts_with("cluster_") {
            let mut text = fs::read_to_string(tmp.input()).unwrap();
            let key = "offRatekb = 0";
            let sites: Vec<_> = text.match_indices(key).take(3).map(|(i, _)| i).collect();
            for i in [sites[2], sites[0]] {
                text.replace_range(i..i + key.len(), "offRatekb = 500000");
            }
            fs::write(tmp.input(), text).unwrap();
        }
        tmp
    }

    fn serial_step(name: &str, n: u64, from: &str, to: &str) {
        let tmp = serial_model(name);
        let model = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let file = |step, ext| {
            let dir = if name.starts_with("cluster_") {
                "serial_cluster"
            } else {
                "serial_anchor"
            };
            Path::new("tests/fixtures")
                .join(dir)
                .join(format!("{name}-{step}.{ext}"))
        };
        let mut stock =
            Simulation::import_cpp_with_rng(&model, file(n, "txt"), file(n, "bin")).unwrap();
        let capacity = if name.starts_with("small") {
            7000
        } else {
            9000
        };
        let check = |sim: &Simulation<'_>, sites: &str| {
            let count = sites.split_whitespace().count() - 1;
            assert_eq!(sim.surface_bound(), count);
            assert_eq!(sim.surface_free(), Some(capacity - count));
            let native = sim.snapshot();
            assert!(native.starts_with("NERDSS-RS 15 "));
            assert_eq!(native.lines().nth(4), Some(sites));
        };
        check(&stock, from);
        let save = tmp.0.join("save");
        stock.run_to_with_cpp(n, &save).unwrap();
        let native = Simulation::restore(&model, save.join("restart.rsdat")).unwrap();
        assert_eq!(stock.snapshot(), native.snapshot());
        let exported = Simulation::import_cpp_with_rng(
            &model,
            save.join("restart.dat"),
            save.join("rng_state"),
        )
        .unwrap();
        check(&exported, from);
        for (mode, mut run) in [("direct", stock), ("native", native), ("round", exported)] {
            let out = tmp.0.join(mode);
            run.run_to_with_cpp(n + 1, &out).unwrap();
            check(&run, to);
            let xyz = fs::read_to_string(out.join("final_coords.xyz")).unwrap();
            assert_eq!(
                xyz.splitn(3, '\n').nth(2).unwrap(),
                fs::read_to_string(file(n + 1, "xyz.txt")).unwrap(),
                "{name} {mode}"
            );
            assert!(
                fs::read(out.join("rng_state")).unwrap() == fs::read(file(n + 1, "bin")).unwrap(),
                "{name} {mode}"
            );
            let reloaded = Simulation::import_cpp_with_rng(
                &model,
                out.join("restart.dat"),
                out.join("rng_state"),
            )
            .unwrap();
            check(&reloaded, to);
        }
    }

    #[test]
    fn observed_body_edits_exclude_the_implicit_carrier() {
        let (n, counts) = observed_body_run(&prepare("cluster_growth"), ["net", "net"], 15);
        assert!(n > 1);
        assert_eq!(counts, [0, n as i64]);
    }

    #[test]
    fn serial_anchor_capture_and_last_release() {
        serial_step("legacy_held1", 1, "0", "1 5");
        serial_step("small_escape2", 1, "1 3", "0");
        // The unrounded template mobility would miss this release.
        serial_step("small_partial1", 4, "1 5", "0");
    }

    #[test]
    #[ignore = "PBS planar quadrature"]
    fn serial_anchor_triple_and_partial_release() {
        serial_step("legacy_held10", 4, "2 3 5", "3 3 5 4");
        serial_step("legacy_partial9", 8, "3 4 5 3", "2 4 5");
        serial_step("legacy_partial4", 8, "2 4 3", "1 4");
        serial_step("cluster_held10", 4, "2 3 5", "3 3 5 4");
        serial_step("cluster_partial4", 8, "2 4 3", "1 4");
    }

    #[test]
    fn serial_anchor_rejects_invalid_occupancy_history_and_population_rules() {
        let tmp = serial_model("legacy_partial9");
        let model = Model::load(tmp.input()).unwrap();
        let src = include_str!("fixtures/serial_anchor/legacy_partial9-8.txt");
        let bad = tmp.0.join("bad.dat");
        fs::write(&bad, src).unwrap();
        Simulation::import_cpp(&model, &bad, 1).unwrap();
        for (a, b) in [
            ("2 0 4\n1 8", "2 4 0\n1 8"),
            ("3 4 5 3\n3 0 0 0", "3 4 5 4\n3 0 0 0"),
            ("3 4 5 3\n3 0 0 0", "3 4 5 3\n3 0 0 1"),
            ("0 0 2\n7 6 1 0", "0 0 1\n7 6 1 0"),
            ("3 0 1\n0\n2.754", "2 0 1\n0\n2.754"),
            ("0 0 3 0 0\n2.754", "0 0 1 0 0\n2.754"),
            ("1 0\n1 3\n1 0\n1 1.", "1 0\n1 2\n1 0\n1 1."),
            ("implicitLipidStates = 8997", "implicitLipidStates = 8998"),
            ("0\n#Reactions", "1 1\n#Reactions"),
            (
                "0.00000104000000000000\n0\n21 1",
                "0.00000105000000000000\n0\n21 1",
            ),
            ("21 1\n4 0", "20 1\n4 0"),
            ("1 clat 7\n1\ncd1 1 0", "1 clat 6\n1\ncd1 1 0"),
        ] {
            let changed = src.replacen(a, b, 1);
            assert!(changed != src, "missing {a}");
            fs::write(&bad, changed).unwrap();
            assert!(
                Simulation::import_cpp(&model, &bad, 1).is_err(),
                "accepted {b}"
            );
        }
    }

    #[test]
    fn serial_anchor_cluster_flag_must_match_model() {
        serial_step("cluster_escape2", 1, "1 3", "0");
        for (name, folder, flag) in [
            ("cluster_escape2", "serial_cluster", 1),
            ("legacy_held1", "serial_anchor", 0),
        ] {
            let tmp = prepare(name);
            let model = Model::load(tmp.input()).unwrap();
            let file = format!("tests/fixtures/{folder}/{name}-1.txt");
            Simulation::import_cpp(&model, &file, 123).unwrap();
            let src = fs::read_to_string(file).unwrap();
            let key = format!("clusterOverlapCheck = {flag}");
            assert!(src.contains(&key));
            for bad in [1 - flag, 2] {
                let path = tmp.0.join("bad.dat");
                fs::write(
                    &path,
                    src.replace(&key, &format!("clusterOverlapCheck = {bad}")),
                )
                .unwrap();
                assert!(Simulation::import_cpp(&model, path, 123).is_err());
            }
        }
    }

    #[test]
    fn serial_anchor_growth_matches_live_counts_and_ids() {
        let tmp = prepare("cluster_growth");
        let model = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let dir = Path::new("tests/fixtures/serial_cluster");
        let src = dir.join("cluster_growth-2.txt");
        let mut run =
            Simulation::import_cpp_with_rng(&model, &src, dir.join("cluster_growth-2.bin"))
                .unwrap();
        assert_eq!(
            run.particle_ids().map(|id| id.0).collect::<Vec<_>>(),
            [0, 1, 2]
        );
        let out = tmp.0.join("grown");
        run.run_to_with_cpp(3, &out).unwrap();
        assert_eq!(
            run.particle_ids().map(|id| id.0).collect::<Vec<_>>(),
            [0, 1, 2, 3, 4]
        );
        assert_eq!(
            fs::read(out.join("rng_state")).unwrap(),
            fs::read(dir.join("cluster_growth-3.bin")).unwrap()
        );
        let xyz = fs::read_to_string(out.join("final_coords.xyz")).unwrap();
        assert_eq!(
            xyz.splitn(3, '\n').nth(2).unwrap(),
            fs::read_to_string(dir.join("cluster_growth-3.xyz.txt")).unwrap()
        );
        let mut native = Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
        assert_eq!(run.snapshot(), native.snapshot());
        let mut reloaded =
            Simulation::import_cpp_with_rng(&model, out.join("restart.dat"), out.join("rng_state"))
                .unwrap();
        let mut reference = Simulation::import_cpp_with_rng(
            &model,
            dir.join("cluster_growth-3.txt"),
            dir.join("cluster_growth-3.bin"),
        )
        .unwrap();
        // Text stores absolute site positions. Reconstructing offsets
        // loses low bits, so compare printed trajectories and the full RNG.
        let expected = tmp.0.join("original");
        reference.run_to_with_cpp(10, &expected).unwrap();
        for (tag, sim) in [
            ("direct", &mut run),
            ("native", &mut native),
            ("converted", &mut reloaded),
        ] {
            let path = tmp.0.join(tag);
            sim.run_to_with_cpp(10, &path).unwrap();
            for name in ["trajectory.xyz", "rng_state", "copy_numbers_time.dat"] {
                assert_eq!(
                    fs::read(path.join(name)).unwrap(),
                    fs::read(expected.join(name)).unwrap()
                );
            }
            assert!(sim.particle_ids().map(|id| id.0).eq(0..7));
        }
        assert_eq!(native.snapshot(), run.snapshot());
        assert_eq!(run.population(), 7);
        let data = fs::read_to_string(src).unwrap();
        let bad = tmp.0.join("invalid");
        for (key, wrong) in [
            ("numComplexs = 1\n", "numComplexs = 3\n"),
            ("numTotalUnits = 24\n", "numTotalUnits = 25\n"),
            ("numTotalUnits = 24\n", "numTotalUnits = 0\n"),
            ("numTotalUnits = 24\n", "numTotalUnits = 2147483648\n"),
            ("2 1 3\n8 0 0", "2 1 1\n8 0 0"),
            ("3 1 2 3\n#Reactions", "3 1 3 2\n#Reactions"),
            ("\n2 0 2 1 ", "\n1 0 2 1 "),
            ("\n2 0 2 1 ", "\n2 1 2 1 "),
        ] {
            assert!(data.contains(key), "{key}");
            fs::write(&bad, data.replacen(key, wrong, 1)).unwrap();
            assert!(
                Simulation::import_cpp(&model, &bad, 123).is_err(),
                "{wrong}"
            );
        }
    }

    #[test]
    fn serial_anchor_simultaneous_capture_creation_and_deletion() {
        let root = Path::new("tests/fixtures/anchor_turnover");
        let model = Model::load_with_template_dir(
            root.join("model.inp"),
            "../sample_inputs/clathrin_invitro_invivo/invitro",
        )
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
        for (seed, step, capture, born, removed) in [
            (4, 3587, 647, 649, 648),
            (12, 3238, 609, 611, 608),
            (16, 3948, 704, 707, 705),
            (23, 948, 168, 170, 169),
        ] {
            let file = |when: &str| root.join(format!("{seed}-{step}-{when}.rsdat"));
            let mut sim = Simulation::restore(&model, file("before")).unwrap();
            assert_eq!(sim.iteration(), step - 1);
            if seed == 4 {
                let (a, b) = sim.links().next().unwrap();
                assert_eq!((a.particle.0, b.particle.0), (67, 269));
            }
            let mut ids: Vec<_> = sim.particle_ids().map(|id| id.0).collect();
            assert!(ids.contains(&capture) && ids.contains(&removed));
            let occupied = sim.surface_bound();
            sim.step().unwrap();
            ids.retain(|&id| id != removed);
            ids.push(born);
            assert!(sim.particle_ids().map(|id| id.0).eq(ids));
            assert!(sim.surface_bound() > occupied);
            assert_eq!(sim.snapshot(), fs::read_to_string(file("after")).unwrap());
            let reread = Simulation::restore(&model, file("after")).unwrap();
            assert_eq!(sim.snapshot(), reread.snapshot());
        }
    }

    #[test]
    fn reversible_turnover_preserves_trimer_and_releases_last_anchor() {
        let root = Path::new("tests/fixtures/reversible");
        for (case, lost, born, anchors) in [
            ("trimer-18-6975", &[1253][..], 1257, [42, 42]),
            ("release_edit-17-7571", &[1361, 1362][..], 1364, [1, 0]),
        ] {
            let m = Model::load_with_template_dir(
                root.join(format!("{case}.inp")),
                "../sample_inputs/clathrin_invitro_invivo/invitro",
            )
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
            let file = |side: &str| root.join(format!("{case}-{side}.rsdat"));
            let mut sim = Simulation::restore(&m, file("before")).unwrap();
            let old: Vec<_> = sim.particle_ids().map(|p| p.0).collect();
            let edges: Vec<_> = sim.links().collect();
            assert_eq!(edges.len(), if born == 1257 { 2 } else { 0 });
            assert_eq!(sim.surface_bound(), anchors[0]);
            assert_eq!(sim.multi_anchor_endpoints().count(), anchors[0]);
            assert_eq!(
                sim.particle_surface_counts().map(|(_, n)| n).sum::<usize>(),
                anchors[0]
            );
            sim.step().unwrap();
            assert!(lost.iter().all(|id| old.contains(id)));
            assert!(sim
                .particle_ids()
                .map(|p| p.0)
                .eq(old.into_iter().filter(|p| !lost.contains(p)).chain([born])));
            assert!(sim.links().eq(edges));
            if born == 1257 {
                let group = sim.complex_id(nerdss_rs::ParticleId(0)).unwrap();
                for id in [71, 718] {
                    assert_eq!(sim.complex_id(nerdss_rs::ParticleId(id)), Some(group));
                }
            }
            assert_eq!(sim.surface_bound(), anchors[1]);
            assert_eq!(sim.surface_free(), Some(9000 - anchors[1]));
            assert_eq!(sim.snapshot(), fs::read_to_string(file("after")).unwrap());
            let mut resumed = Simulation::restore(&m, file("after")).unwrap();
            for _ in 0..3 {
                sim.step().unwrap();
                resumed.step().unwrap();
                assert_eq!(sim.snapshot(), resumed.snapshot());
            }
        }
    }

    #[test]
    fn serial_anchor_same_count_after_retirement_requires_native_ids() {
        let tmp = prepare("cluster_growth");
        tmp.replace("short.inp", "13.0   #/s", "1e10   #/s");
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        let first = sim.particle_ids().next().unwrap();
        for _ in 0..9 {
            sim.step().unwrap();
            if sim.population() == 1 {
                break;
            }
        }
        assert_eq!(sim.population(), 1);
        let replacement = sim.particle_ids().next().unwrap();
        assert!(replacement > first);
        assert!(sim.complex_id(first).is_none());
        let path = tmp.0.join("native");
        fs::write(&path, sim.snapshot()).unwrap();
        let mut resumed = Simulation::restore(&model, &path).unwrap();
        assert_eq!(resumed.snapshot(), sim.snapshot());
        let out = tmp.0.join("invalid");
        assert!(resumed
            .run_to_with_cpp(10, &out)
            .unwrap_err()
            .contains("retirement"));
        assert!(!out.exists());
        sim.step().unwrap();
        resumed.step().unwrap();
        assert_eq!(sim.snapshot(), resumed.snapshot());
        assert!(resumed.particle_ids().all(|id| id > replacement));
    }

    #[test]
    fn serial_anchor_refuses_empty_population() {
        let tmp = prepare("legacy_random");
        let text = fs::read_to_string(tmp.input()).unwrap();
        let (prefix, _) = text.rsplit_once("onRate3Dka = ").unwrap();
        fs::write(
            tmp.input(),
            format!("{prefix}onRate3Dka = 1e10\nend reactions\n"),
        )
        .unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        sim.step().unwrap();
        assert_eq!(sim.population(), 0);
        let out = tmp.0.join("bad");
        assert!(sim.run_to_with_cpp(2, &out).is_err());
        assert!(!out.exists());
    }

    #[test]
    fn original_random_wall_and_far() {
        for tag in ["legacy", "small", "cluster"] {
            for case in ["random", "wall", "far"] {
                check(tag, case, 123);
            }
        }
    }
    #[test]
    fn growth_and_variable_width_frames() {
        check("cluster", "growth", 123);
    }
    #[test]
    #[ignore = "planar quadrature on PBS"]
    fn captures_and_last_release() {
        for tag in ["legacy", "small", "cluster"] {
            for op in ["held", "escape"] {
                for seed in [123, 1, 2, 3] {
                    check(tag, &format!("{op}{seed}"), seed);
                }
            }
        }
    }
    #[test]
    #[ignore = "planar quadrature on PBS"]
    fn second_third_and_partial_release() {
        for seed in 4..=11 {
            check("cluster", &format!("held{seed}"), seed);
        }
        for seed in 1..=4 {
            check("cluster", &format!("partial{seed}"), seed);
        }
    }
    #[test]
    fn remove_last_free_body_and_restore() {
        let tmp = prepare("cluster_random");
        let text = fs::read_to_string(tmp.input()).unwrap();
        let (prefix, _) = text.rsplit_once("onRate3Dka = ").unwrap();
        fs::write(
            tmp.input(),
            format!("{prefix}onRate3Dka = 1e10\nend reactions\n"),
        )
        .unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        sim.step().unwrap();
        assert_eq!(sim.population(), 0);
        let save = tmp.0.join("empty");
        fs::write(&save, sim.snapshot()).unwrap();
        let mut other = Simulation::restore(&model, &save).unwrap();
        other.step().unwrap();
        sim.step().unwrap();
        assert_eq!(other.snapshot(), sim.snapshot());
    }

    #[test]
    fn changing_population_keeps_ids_through_compaction() {
        let tmp = prepare("cluster_growth");
        tmp.replace("short.inp", "13.0   #/s", "500000   #/s");
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        let mut previous = std::collections::BTreeSet::new();
        let mut gone = std::collections::BTreeSet::new();
        let path = tmp.0.join("save");
        for _ in 0..10 {
            sim.step().unwrap();
            let live = sim
                .particle_ids()
                .collect::<std::collections::BTreeSet<_>>();
            gone.extend(previous.difference(&live).copied());
            assert!(live.is_disjoint(&gone));
            previous = live;
            fs::write(&path, sim.snapshot()).unwrap();
            let restored = Simulation::restore(&model, &path).unwrap();
            assert_eq!(restored.snapshot(), sim.snapshot());
            sim = restored;
        }
        assert!(gone.len() > 1);
    }

    #[test]
    #[ignore = "planar quadrature on PBS"]
    fn corrupted_occupancy_even_with_valid_checksum() {
        let tmp = prepare("cluster_held10");
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::with_coordinates(&model, 10, tmp.0.join("coords")).unwrap();
        for _ in 0..10 {
            sim.step().unwrap();
        }
        let save = sim.snapshot();
        assert!(save.starts_with("NERDSS-RS 15 "));
        let (_, body) = save.split_once('\n').unwrap();
        let sites = body.lines().nth(3).unwrap();
        assert_eq!(sites, "3 3 5 4");
        let path = tmp.0.join("bad");
        for wrong in ["3 3 5 5", "3 3 5 0", "4 3 5 4 1", "3 3 5 99"] {
            let data = body.replace(&format!("\n{sites}\n"), &format!("\n{wrong}\n"));
            let hash = digest_bytes(data.as_bytes());
            fs::write(&path, format!("NERDSS-RS 15 {hash:016x}\n{data}")).unwrap();
            assert!(Simulation::restore(&model, &path).is_err(), "{wrong}");
        }
        fs::write(&path, save.replacen("NERDSS-RS 15", "NERDSS-RS 14", 1)).unwrap();
        assert!(Simulation::restore(&model, &path).is_err());
    }

    #[test]
    fn population_rows_can_precede_or_interrupt_binding_rules() {
        compare_reordered_population(&prepare("cluster_growth"), |rows| {
            let removal = rows.pop().unwrap();
            let creation = rows.pop().unwrap();
            rows.insert(0, creation);
            rows.insert(3, removal);
        });
    }

    #[test]
    fn missing_or_duplicate_population_rows_fail_after_geometry_validation() {
        for duplicate in [false, true] {
            let tmp = prepare("cluster_random");
            edit_rules(&tmp, |rows| {
                if duplicate {
                    rows.push(rows.last().unwrap().clone());
                } else {
                    rows.pop();
                }
            });
            let error = Model::load(tmp.input()).unwrap_err();
            assert!(
                error.contains("free rigid body") || error.contains("free body source"),
                "{error}"
            );
        }
    }

    #[test]
    fn reject_incomplete_source_and_nonplanar_targets() {
        let tmp = prepare("cluster_wall");
        let text = fs::read_to_string(tmp.input()).unwrap();
        for (from, to) in [
            ("0 -> clat(cd1,cd2,cd3", "0 -> clat(cd1,cd2"),
            ("2.466852", "2.467852"),
            ("IL(b2clat) + clat(td2)", "IL(b2clat) + clat(td1)"),
        ] {
            let invalid = text.replacen(from, to, 1);
            assert_ne!(invalid, text);
            fs::write(tmp.input(), invalid).unwrap();
            assert!(Model::load(tmp.input()).is_err());
        }
        fs::write(tmp.input(), text).unwrap();
        tmp.replace(
            "clat.mol",
            "-3.7500    0.0000   -3.0000",
            "-3.7500    0.0000   -2.0000",
        );
        assert!(Model::load(tmp.input()).is_err());
    }
}

mod explicit_plane {
    use super::*;
    const DIR: &str = "tests/fixtures/explicit_plane";
    pub(super) fn prepare(name: &str) -> Temp {
        let input = if name.starts_with("large_") {
            "parms.inp"
        } else {
            "parms_clath_ap_pip.inp"
        };
        line_edit_case(
            DIR,
            name,
            &format!("../sample_inputs/clathrin_coat/flat_clat-ap2-pip2.dir/{input}"),
            &["pip2.mol", "ap2.mol", "clat.mol"],
        )
    }
    #[test]
    fn crowded_plane_falls_back_to_directed_partner_checks() {
        // The 12 head sites surround the projected m2muh site. PBS 316603
        // reaches the hundredth redraw naturally on the first time step.
        let tmp = prepare("large_plane_held");
        let mol = tmp.0.join("ap2.mol");
        let slow = fs::read_to_string(&mol)
            .unwrap()
            .replace("[25.0,25.0,25.0]", "[0.01,0.01,0.01]")
            .replace("[0.5,0.5,0.5]", "[0.0005,0.0005,0.0005]");
        fs::write(mol, slow).unwrap();
        let input = fs::read_to_string(tmp.input())
            .unwrap()
            .replace(
                "start parameters",
                "start parameters\n    clusterOverlapCheck = true",
            )
            .replace("pip2 : 1", "pip2 : 12")
            .replace("onRate3Dka = 10000000", "onRate3Dka = 0.0001");
        fs::write(tmp.input(), input).unwrap();
        let model = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let coords = Path::new(DIR).join("crowded.txt");
        let mut sim = Simulation::with_coordinates(&model, 123, coords).unwrap();
        let out = tmp.0.join("sweep");
        sim.run_to(1, &out).unwrap();
        let trace = fs::read_to_string(out.join("trajectory.xyz")).unwrap();
        assert_eq!(
            trace.lines().skip(36).collect::<Vec<_>>(),
            include_str!("fixtures/explicit_plane/crowded-step1.txt")
                .lines()
                .collect::<Vec<_>>()
        );
    }
    fn check(case: &str) {
        for tag in ["large", "small"] {
            let name = format!("{tag}_{case}");
            let tmp = prepare(&name);
            let model = Model::load(tmp.input()).unwrap();
            let n = if case.starts_with("pair") || case == "double" {
                2
            } else {
                1
            };
            verify_trace(
                &tmp,
                &model,
                DIR,
                &name,
                || {
                    if case == "random" {
                        Simulation::new(&model, 123)
                    } else {
                        Simulation::with_coordinates(&model, 123, tmp.0.join("coords"))
                    }
                    .unwrap()
                },
                |sim, counts| {
                    let &[head, bottom, top, a, b, c, x, y, z, anchor, ax, ay, az, ab, ac, bc, aa, bb, cc] =
                        counts
                    else {
                        panic!("unexpected columns")
                    };
                    assert_eq!([head + anchor, bottom + anchor, top + ax + ay + az], [1; 3]);
                    assert_eq!(
                        [
                            a + ab + ac + 2 * aa,
                            b + ab + bc + 2 * bb,
                            c + ac + bc + 2 * cc,
                            x + ax,
                            y + ay,
                            z + az
                        ],
                        [n; 6]
                    );
                    assert_eq!(sim.links().count(), counts[9..].iter().sum::<usize>());
                    assert_eq!(sim.population(), 2 + n);
                    assert_eq!(sim.surface_free(), None);
                    assert!(sim.snapshot().starts_with("NERDSS-RS 16 "));
                },
            );
            assert_eq!(
                fs::read_to_string(tmp.0.join("out/observables_time.dat")).unwrap(),
                fs::read_to_string(tmp.0.join("obs")).unwrap(),
                "{name}"
            );
        }
    }
    #[test]
    fn explicit_cluster_exchange_and_splits() {
        for name in [
            "small_chain_held",
            "large_plane_cycle",
            "small_survive",
            "large_double",
        ] {
            let tmp = prepare(name);
            tmp.replace(
                "short.inp",
                "start parameters",
                "start parameters\n    clusterOverlapCheck = true",
            );
            for serial in [false, true] {
                let base = Model::load(tmp.input()).unwrap();
                let model = if serial {
                    base.with_serial_neighbors().unwrap()
                } else {
                    base
                };
                let mut sim =
                    Simulation::with_coordinates(&model, 123, tmp.0.join("coords")).unwrap();
                let out = tmp.0.join(format!("prefix-{serial}"));
                sim.run_to_with_cpp(3, &out).unwrap();
                let mut native = Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
                let mut imported = Simulation::import_cpp_with_rng(
                    &model,
                    out.join("restart.dat"),
                    out.join("rng_state"),
                )
                .unwrap();
                let direct = out.join("direct");
                let back = out.join("back");
                sim.run_to_with_cpp(10, &direct).unwrap();
                imported.run_to_with_cpp(10, &back).unwrap();
                for _ in 3..10 {
                    native.step().unwrap();
                }
                assert_eq!(sim.snapshot(), native.snapshot(), "{name} {serial}");
                for file in ["rng_state", "copy_numbers_time.dat", "final_coords.xyz"] {
                    assert_eq!(
                        fs::read(direct.join(file)).unwrap(),
                        fs::read(back.join(file)).unwrap(),
                        "{name} {serial} {file}"
                    );
                }
            }
        }
    }

    #[test]
    fn serial_explicit_plane_preserves_prior_bulk_survival() {
        for (name, bonds) in [
            ("small_chain_held", 2),
            ("small_survive", 1),
            ("large_chain_cycle", 2),
            ("large_plane_cycle", 0),
            ("small_pair12_held", 1),
        ] {
            let tmp = prepare(name);
            let model = Model::load(tmp.input())
                .unwrap()
                .with_serial_neighbors()
                .unwrap();
            let file = |ext: &str| {
                Path::new("tests/fixtures/serial_explicit").join(format!("{name}{ext}"))
            };
            let mut run =
                Simulation::import_cpp_with_rng(&model, file(".txt"), file("-1.bin")).unwrap();
            assert_eq!(run.links().count(), 1);
            let save = tmp.0.join("save");
            run.run_to_with_cpp(1, &save).unwrap();
            let native = Simulation::restore(&model, save.join("restart.rsdat")).unwrap();
            assert!(native.snapshot().starts_with("NERDSS-RS 16 "));
            assert_eq!(run.snapshot(), native.snapshot());
            let converted = Simulation::import_cpp_with_rng(
                &model,
                save.join("restart.dat"),
                save.join("rng_state"),
            )
            .unwrap();
            for (mode, mut sim) in [
                ("direct", run),
                ("native", native),
                ("converted", converted),
            ] {
                let out = tmp.0.join(mode);
                sim.run_to_with_cpp(2, &out).unwrap();
                assert_eq!(sim.links().count(), bonds, "{name} {mode}");
                let xyz = fs::read_to_string(out.join("final_coords.xyz")).unwrap();
                assert_eq!(
                    xyz.splitn(3, '\n').nth(2).unwrap(),
                    fs::read_to_string(file(".xyz.txt")).unwrap(),
                    "{name} {mode}"
                );
                assert_eq!(
                    fs::read(out.join("rng_state")).unwrap(),
                    fs::read(file("-2.bin")).unwrap()
                );
                let headers = fs::read_to_string(out.join("transition_matrix_time.dat")).unwrap();
                assert_eq!(headers.matches("time: ").count(), 2);
            }
        }
    }

    #[test]
    fn serial_explicit_plane_checks_real_point_and_history() {
        let tmp = prepare("small_chain_held");
        let model = Model::load(tmp.input()).unwrap();
        let src = include_str!("fixtures/serial_explicit/small_chain_held.txt");
        let path = tmp.0.join("bad.dat");
        fs::write(&path, src).unwrap();
        Simulation::import_cpp(&model, &path, 123).unwrap();
        for (old, bad) in [
            ("numLipids = 1", "numLipids = 0"),
            ("membrane = -1 0", "membrane = 0 0"),
            ("implicitLipidStates = \n", "implicitLipidStates = 1\n"),
            ("1 0 1 0 0 0 500", "1 1 1 0 0 0 500"),
            (
                "0.00010000000000000000 1 0 0 0 0",
                "0.00010000000000000000 0 0 0 0 0",
            ),
            ("0 0 1\n0\n-3.335", "1 0 1\n0\n-3.335"),
            ("0 0 1\n0\n-3.335", "0 0 0\n0\n-3.335"),
            ("0.95999999999999996447", "0.5"),
            ("0.99972432812214995224", "0.8"),
            ("0.00674876826359194215", "0.5"),
        ] {
            assert!(src.contains(old), "{old}");
            fs::write(&path, src.replacen(old, bad, 1)).unwrap();
            assert!(Simulation::import_cpp(&model, &path, 123).is_err(), "{bad}");
        }
    }

    #[test]
    fn placements_and_survival_at_changed_mobility() {
        for case in [
            "random",
            "wall",
            "far",
            "double",
            "survive",
            "chain_held",
            "chain_cycle",
        ] {
            check(case);
        }
    }
    #[test]
    fn planar_and_soluble_encounters() {
        for op in ["plane", "arm1", "arm2", "arm3", "pair11", "pair12"] {
            for mode in ["held", "cycle"] {
                check(&format!("{op}_{mode}"));
            }
        }
    }
    #[test]
    fn reject_bad_targets_and_checkpoint_mobility() {
        let tmp = prepare("small_survive");
        let text = fs::read_to_string(tmp.input()).unwrap();
        for (a, b) in [
            ("1.5708", "1.7"),
            ("ap2(b2clat", "ap2(m2muh"),
            ("clat(td1", "clat(cd1"),
        ] {
            let changed = text.replace(a, b);
            assert_ne!(changed, text);
            fs::write(tmp.input(), changed).unwrap();
            assert!(Model::load(tmp.input()).is_err());
        }
        fs::write(tmp.input(), text).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::with_coordinates(&model, 123, tmp.0.join("coords")).unwrap();
        sim.step().unwrap();
        let save = sim.snapshot();
        let (_, payload) = save.split_once('\n').unwrap();
        let mut lines = payload.lines().map(str::to_string).collect::<Vec<_>>();
        let mut columns = lines.last().unwrap().split_whitespace().collect::<Vec<_>>();
        assert_eq!(columns.len(), 7);
        assert!(columns[4].parse::<f64>().unwrap() > 40.);
        columns[4] = "40";
        let last = columns.join(" ");
        *lines.last_mut().unwrap() = last;
        let bad = lines.join("\n") + "\n";
        let hash = digest_bytes(bad.as_bytes());
        let path = tmp.0.join("corrupt");
        fs::write(&path, format!("NERDSS-RS 16 {hash:016x}\n{bad}")).unwrap();
        assert!(Simulation::restore(&model, &path).is_err());
    }
}

mod compartment {
    use super::*;
    const DIR: &str = "tests/fixtures/compartment";
    const SOURCE: &str = "../sample_inputs/compartment/clath_compartment.inp";
    fn prepare(case: &str) -> Temp {
        let tmp = line_edit_case(DIR, case, SOURCE, &["clat.mol", "clatComp.mol"]);
        let original = fs::read_to_string(tmp.0.join("clatComp.mol")).unwrap();
        fs::write(tmp.0.join("inr.mol"), original.replace("clatComp", "inr")).unwrap();
        tmp
    }
    fn check(case: &str) {
        let tmp = prepare(case);
        let model = Model::load(tmp.input()).unwrap();
        let n = if case == "population" {
            100
        } else if case.starts_with("pair") || case == "double" {
            2
        } else {
            1
        };
        verify_trace(
            &tmp,
            &model,
            DIR,
            case,
            || {
                if n == 2 || case.ends_with(|c: char| c.is_ascii_digit()) {
                    Simulation::with_coordinates(&model, 123, tmp.0.join("coords"))
                } else {
                    Simulation::new(&model, 123)
                }
                .unwrap()
            },
            |s, counts| {
                assert_eq!(s.population(), n);
                let links = usize::from(
                    (case.ends_with("held") && s.iteration() > 0)
                        || (case.ends_with("cycle") && s.iteration() % 2 == 1),
                );
                assert_eq!(s.links().count(), links);
                assert_eq!(counts.len(), 21);
                assert_eq!(counts[14..].iter().sum::<usize>(), links);
                let mut free = [n; 7];
                for (a, b) in s.links() {
                    free[a.site] -= 1;
                    free[b.site] -= 1;
                }
                for i in 0..7 {
                    assert_eq!(counts[i] + counts[i + 7], free[i]);
                }
            },
        );
        assert_eq!(
            fs::read(tmp.0.join("obs")).unwrap(),
            fs::read(tmp.0.join("out/observables_time.dat")).unwrap()
        );
    }
    #[test]
    fn serial_singletons() {
        for case in [
            "inside", "outside", "inside0", "inside1", "inside2", "inside3", "outside0",
            "outside1", "outside2",
        ] {
            check(case)
        }
    }
    fn competing_groups() -> Temp {
        let tmp = prepare("pair1_held");
        let input = fs::read_to_string(tmp.input())
            .unwrap()
            .replace("clat : 0", "clat : 3")
            .replace("inr : 2", "inr : 3");
        let (header, inside) = input
            .split_once("    ### Clathrin reactions inside")
            .unwrap();
        let rules = inside
            .split_once('\n')
            .unwrap()
            .1
            .split_once("end reactions")
            .unwrap()
            .0;
        fs::write(
            tmp.input(),
            format!(
                "{header}{}{rules}end reactions\n",
                rules.replace("inr(", "clat(")
            ),
        )
        .unwrap();
        tmp
    }

    fn competition_step(seed: u32, coordinates: &str) -> String {
        let tmp = competing_groups();
        let model = Model::load(tmp.input()).unwrap();
        let mut sim =
            Simulation::with_coordinates(&model, seed, Path::new(DIR).join(coordinates)).unwrap();
        sim.step().unwrap();
        assert_eq!(sim.links().count(), 2);
        sim.snapshot()
    }

    fn entry_with_competition() -> Temp {
        let tmp = competing_groups();
        let input = fs::read_to_string(tmp.input())
            .unwrap()
            .replace("compartmentSiteRho = 0.02", "compartmentSiteRho = 0.09")
            .replacen("onRate3Dka = 0.0", "onRate3Dka = 10000000", 1)
            .replacen("offRatekb = 50.0", "offRatekb = 0", 1);
        fs::write(tmp.input(), input).unwrap();
        tmp
    }

    #[test]
    fn compartment_reflects_an_interior_join_before_testing_the_third_partner() {
        let tmp = entry_with_competition();
        let model = Model::load(tmp.input()).unwrap();
        let mut sim =
            Simulation::with_coordinates(&model, 1, Path::new(DIR).join("inner_join.txt")).unwrap();
        sim.step().unwrap();
        assert_eq!(sim.links().count(), 1);
        // 342342, stock held-1-1.05-enter-1 at step 1.
        let expected = [
            [389.200904, -1.323417, 2.277103],
            [387.209377, 14.162089, 5.774665],
            [362.313357, 6.905250, 1.264076],
        ];
        for ((id, center), reference) in sim.particle_centers().skip(3).zip(expected) {
            for (x, y) in center.into_iter().zip(reference) {
                assert!((x - y).abs() < 0.00000051, "{id:?} {x} vs {y}");
            }
        }
    }

    #[test]
    fn interior_span_is_resolved_after_selecting_the_join() {
        let tmp = entry_with_competition();
        let model = Model::load(tmp.input()).unwrap();
        // Stock 342528 and 342710, held entry with 3 nm clearance
        // (17 and 123) or 1 nm (832). Seeds 17 and 832 require the
        // second visitor's pose. Seed 123 tests the final translation.
        for (seed, file, expected) in [
            (
                17,
                "inner-17-1.05.txt",
                [
                    [363.617233, -1.792469, -0.388014],
                    [375.005820, -9.314117, -8.738157],
                    [380.363392, -8.462131, -5.287986],
                ],
            ),
            (
                123,
                "inner-123-2.0.txt",
                [
                    [348.669018, -3.635364, -1.052233],
                    [371.771158, 0.741962, -14.160718],
                    [357.177525, 6.955665, -9.504181],
                ],
            ),
            (
                832,
                "inner-832-1.05.txt",
                [
                    [347.552736, -0.637560, 0.731036],
                    [359.747140, -6.662137, -7.695172],
                    [370.663482, -12.804277, -8.389795],
                ],
            ),
        ] {
            let mut sim =
                Simulation::with_coordinates(&model, seed, Path::new(DIR).join(file)).unwrap();
            sim.step().unwrap();
            let pairs: Vec<_> = sim.links().map(|(a, b)| (a.site, b.site)).collect();
            assert_eq!(pairs, [(1, 1)], "seed {seed}");
            assert_eq!(sim.population(), 6);
            for ((id, center), reference) in sim.particle_centers().skip(3).zip(expected) {
                for (x, y) in center.into_iter().zip(reference) {
                    assert!((x - y).abs() < 0.00000051, "{seed} {id:?} {x} vs {y}");
                }
            }
        }
    }

    #[test]
    fn compartment_capture_checks_third_party_sites() {
        let state = competition_step(17, "third_party.txt");
        let first = state
            .lines()
            .nth(3)
            .unwrap()
            .split_whitespace()
            .nth(2)
            .unwrap();
        assert!(
            (first.parse::<f64>().unwrap() - 443.659473).abs() < 0.00000051,
            "{first}"
        );
    }

    #[test]
    fn compartment_capture_preserves_nearly_collinear_theta() {
        let state = competition_step(1, "collinear.txt");
        let first = state
            .lines()
            .nth(6)
            .unwrap()
            .split_whitespace()
            .nth(2)
            .unwrap();
        assert!(
            (first.parse::<f64>().unwrap() + 1.770193).abs() < 0.00000051,
            "{first}"
        );
    }

    #[test]
    fn compartment_losing_partner_retries_after_capture() {
        let state = competition_step(1, "competition.txt");
        // Serial step 1, held-1-1.05. The first proposal of particle 2
        // clashes with the newly occupied exterior site.
        let center = state
            .lines()
            .nth(5)
            .unwrap()
            .split_whitespace()
            .skip(2)
            .take(3);
        for (actual, expected) in center.zip([433.647767, 3.539438, -4.631836]) {
            assert!(
                (actual.parse::<f64>().unwrap() - expected).abs() < 0.00000051,
                "{actual} vs {expected}"
            );
        }
        assert_eq!(
            state.lines().nth(1).unwrap().split_whitespace().nth(3),
            Some("151")
        );
    }
    #[test]
    fn serial_interior_pairs() {
        for case in [
            "double",
            "pair1_held",
            "pair1_cycle",
            "pair2_held",
            "pair2_cycle",
        ] {
            check(case)
        }
    }
    #[test]
    #[ignore = "full serial population and checkpoint comparison on PBS"]
    fn serial_compartment_population() {
        check("population")
    }

    #[test]
    fn closed_exterior_and_wrong_side() {
        let tmp = prepare("outside3");
        let model = Model::load(tmp.input()).unwrap();
        let coords = tmp.0.join("coords");
        let mut sim = Simulation::with_coordinates(&model, 123, &coords).unwrap();
        sim.run_to(10, tmp.0.join("out")).unwrap();
        let xyz = fs::read_to_string(tmp.0.join("out/trajectory.xyz")).unwrap();
        let mut centers = xyz.lines().skip(2).step_by(10);
        assert_eq!(centers.clone().count(), 11);
        assert!(centers.all(|row| row
            .split_whitespace()
            .skip(1)
            .map(|x| x.parse::<f64>().unwrap().powi(2))
            .sum::<f64>()
            >= 400. * 400.));
        fs::write(
            &coords,
            fs::read_to_string(&coords)
                .unwrap()
                .replace("402.000", "399.000"),
        )
        .unwrap();
        assert!(Simulation::with_coordinates(&model, 123, &coords).is_err());
    }
    #[test]
    fn compartment_serial_archives_resume_and_reexport() {
        let root = Path::new("tests/fixtures/serial_compartment");
        for case in ["inside", "outside", "pair1_held", "pair2_cycle"] {
            let tmp = prepare(case);
            let m = Model::load(tmp.input())
                .unwrap()
                .with_serial_neighbors()
                .unwrap();
            let text = root.join(format!("{case}.txt"));
            let rng = root.join(format!("{case}-1.bin"));
            let mut sim = Simulation::import_cpp_with_rng(&m, &text, &rng).unwrap();
            assert_eq!(sim.iteration(), 1);
            if case == "pair1_held" {
                assert_eq!(sim.links().count(), 1);
            }
            let dir = tmp.0.join("save");
            sim.run_to_with_cpp(1, &dir).unwrap();
            let mut round =
                Simulation::import_cpp_with_rng(&m, dir.join("restart.dat"), dir.join("rng_state"))
                    .unwrap();
            let mut native = Simulation::restore(&m, dir.join("restart.rsdat")).unwrap();
            let next = tmp.0.join("next");
            sim.run_to_with_cpp(2, &next).unwrap();
            assert_eq!(
                fs::read(next.join("rng_state")).unwrap(),
                fs::read(root.join(format!("{case}-2.bin"))).unwrap()
            );
            native.step().unwrap();
            round.step().unwrap();
            assert_eq!(native.snapshot(), sim.snapshot());
            assert_eq!(round.snapshot(), sim.snapshot());
        }
    }

    #[test]
    fn compartment_swap_expires_verified_contacts_from_the_other_side() {
        let tmp = entry_with_competition();
        let input = fs::read_to_string(tmp.input()).unwrap().replacen(
            "offRatekb = 0",
            "offRatekb = 10000000",
            1,
        );
        fs::write(tmp.input(), input).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let root = Path::new("tests/fixtures/serial_compartment");
        // 342999, held-123-1.05-swap-3. Bodies 3 and 4 bound and
        // still list pre-transfer encounters with the departed body 5.
        let file = root.join("swap.txt");
        let mut imported =
            Simulation::import_cpp_with_rng(&model, &file, root.join("swap-1.bin")).unwrap();
        assert_eq!(imported.iteration(), 1);
        assert_eq!(imported.links().count(), 1);
        let saved = tmp.0.join("step1");
        imported.run_to_with_cpp(1, &saved).unwrap();
        let mut native = Simulation::restore(&model, saved.join("restart.rsdat")).unwrap();
        let mut back = Simulation::import_cpp_with_rng(
            &model,
            saved.join("restart.dat"),
            saved.join("rng_state"),
        )
        .unwrap();
        let out = tmp.0.join("step2");
        imported.run_to_with_cpp(2, &out).unwrap();
        native.step().unwrap();
        back.step().unwrap();
        assert_eq!(native.snapshot(), imported.snapshot());
        assert_eq!(back.snapshot(), imported.snapshot());
        assert_eq!(
            fs::read(out.join("rng_state")).unwrap(),
            fs::read(root.join("swap-2.bin")).unwrap()
        );

        // The old encounter is consumed only after checking its survival.
        let raw = fs::read_to_string(&file).unwrap();
        let bad = raw.replacen("1 0.51267573995162818434", "1 0.25", 1);
        assert_ne!(bad, raw);
        let modified = tmp.0.join("bad-swap.dat");
        fs::write(&modified, bad).unwrap();
        assert!(Simulation::import_cpp(&model, modified, 123)
            .is_err_and(|err| err.contains("invalid assembly encounter survival")));
    }

    #[test]
    fn compartment_tx1_checks_selected_site_and_transport_fields() {
        let tmp = prepare("inside");
        let m = Model::load(tmp.input()).unwrap();
        let mut sim =
            Simulation::import_cpp(&m, "tests/fixtures/serial_compartment/inside.txt", 123)
                .unwrap();
        let folder = tmp.0.join("tx1");
        sim.run_to_with_cpp(1, &folder).unwrap();
        let path = folder.join("restart.dat");
        let original = fs::read_to_string(&path).unwrap();
        let line = original.lines().find(|r| r.contains(" TX1 ")).unwrap();
        let (geometry, fields) = line.split_once(" TX1 ").unwrap();
        assert!(Simulation::import_cpp(&m, &path, 123).is_ok());
        for (index, value) in [
            (0, "2"),
            (1, "0.5"),
            (2, "3"),
            (3, "cd2"),
            (4, "cd2"),
            (5, "1.2"),
            (6, "cd2"),
            (7, "cd2"),
            (8, "1.2"),
        ] {
            let mut values: Vec<_> = fields.split_whitespace().collect();
            values[index] = value;
            fs::write(
                &path,
                original.replace(line, &format!("{geometry} TX1 {}", values.join(" "))),
            )
            .unwrap();
            assert!(Simulation::import_cpp(&m, &path, 123).is_err(), "{index}");
        }
    }

    #[test]
    fn compartment_serial_rejects_mismatched_geometry_and_transmission() {
        let tmp = prepare("inside");
        let m = Model::load(tmp.input()).unwrap();
        let src = fs::read_to_string("tests/fixtures/serial_compartment/inside.txt").unwrap();
        let path = tmp.0.join("bad.dat");
        for (old, new) in [
            ("400.00000000000000000000", "401.00000000000000000000"),
            ("0.00000000000000474282", "0.00000000000000474283"),
            ("0.00000000000000474282", "NaN"),
            ("500 1 0 1 0", "500 0 1 1 0"),
            ("16 7 7 0 2 21", "16 7 7 0 1 21"),
            (
                "50.00000000000000000000\n1\n0\n#All Molecules",
                "51.0\n1\n0\n#All Molecules",
            ),
        ] {
            assert!(src.contains(old), "{old}");
            fs::write(&path, src.replacen(old, new, 1)).unwrap();
            assert!(Simulation::import_cpp(&m, &path, 123).is_err(), "{old}");
        }
    }

    fn spectator_transfer(origin: &str, x: f64) -> Temp {
        let tmp = prepare("pair1_held");
        for name in ["clat", "inr"] {
            let path = tmp.0.join(format!("{name}.mol"));
            fs::write(
                &path,
                fs::read_to_string(&path).unwrap() + "\nstate = td1~U~P\nstate = td2~B~A\n",
            )
            .unwrap();
        }
        let (on, off) = if origin == "clat" {
            (10000000, 0)
        } else {
            (0, 10000000)
        };
        let input = fs::read_to_string(tmp.input())
            .unwrap()
            .replace("inr : 2", "inr : 0")
            .replace(
                &format!("{origin} : 0"),
                &format!("{origin} : 1(td1~P,td2~A)"),
            )
            .replace("compartmentSiteRho = 0.02", "compartmentSiteRho = 0.09")
            .replacen("onRate3Dka = 0.0", &format!("onRate3Dka = {on}"), 1)
            .replacen("offRatekb = 50.0", &format!("offRatekb = {off}"), 1);
        fs::write(tmp.input(), input).unwrap();
        let coords = tmp.0.join("coords");
        fs::write(
            &coords,
            format!("ATOM      1 COM  {origin:<4}    1    {x:8.3}   0.000   0.000\n"),
        )
        .unwrap();
        tmp
    }

    #[test]
    fn compartment_without_site_products_keeps_both_transfer_directions() {
        for (origin, x, crossing, destination) in [("clat", -405., 2, "1"), ("inr", -399., 1, "0")]
        {
            let tmp = spectator_transfer(origin, x);
            let raw = fs::read_to_string(tmp.input()).unwrap();
            let (header, _) = raw
                .split_once("### Clathrin reactions inside compartment")
                .unwrap();
            let only = header.replace("overlapSepLimit = 7.0", "") + "end reactions\n";
            fs::write(tmp.input(), &only).unwrap();
            let model = Model::load(tmp.input()).unwrap();
            let mut sim = Simulation::with_coordinates(&model, 832, tmp.0.join("coords")).unwrap();
            let dir = tmp.0.join("transfer");
            sim.run_to_with_cpp(crossing, &dir).unwrap();
            let snapshot = sim.snapshot();
            assert!(snapshot.starts_with("NERDSS-RS 17 "));
            assert_eq!(
                snapshot.lines().nth(3).unwrap().split_whitespace().nth(1),
                Some(destination)
            );
            assert_eq!(sim.links().count(), 0);
            let text = fs::read_to_string(dir.join("restart.dat")).unwrap();
            assert!(text.contains(" TX1 ") && text.contains("rMaxLimit = 40\n"));
            let mut native = Simulation::restore(&model, dir.join("restart.rsdat")).unwrap();
            let mut serial = Simulation::import_cpp_with_rng(
                &model,
                dir.join("restart.dat"),
                dir.join("rng_state"),
            )
            .unwrap();
            for _ in crossing..10 {
                assert_eq!(sim.snapshot(), native.snapshot());
                assert_eq!(sim.snapshot(), serial.snapshot());
                sim.step().unwrap();
                native.step().unwrap();
                serial.step().unwrap();
            }
            assert_eq!(sim.snapshot(), native.snapshot());
            assert_eq!(sim.snapshot(), serial.snapshot());
        }
    }

    #[test]
    fn compartment_transfer_order_preserves_other_site_rules() {
        let tmp = prepare("pair1_held");
        let raw = fs::read_to_string(tmp.input()).unwrap();
        let (header, rules) = raw.split_once("start reactions").unwrap();
        let (transfer, products) = rules
            .split_once("### Clathrin reactions inside compartment ###")
            .unwrap();
        let products = products.split_once("end reactions").unwrap().0;
        let run = |text: &str, slot: usize| {
            fs::write(tmp.input(), text).unwrap();
            let model = Model::load(tmp.input()).unwrap();
            let mut sim = Simulation::with_coordinates(&model, 123, tmp.0.join("coords")).unwrap();
            let out = tmp.0.join(format!("order-{slot}"));
            sim.run_to_with_cpp(0, &out).unwrap();
            let path = out.join("restart.dat");
            let file = fs::read_to_string(&path).unwrap();
            for i in 0..7 {
                let abs = 2 * i + 2 * usize::from(i >= slot);
                assert!(file.contains(&format!("\n{abs} {i} nonspecified\n")));
            }
            for direction in 0..2 {
                assert!(file.contains(&format!("\n{} 0\n7 0\n", 2 * slot + direction)));
            }
            let mut restored =
                Simulation::import_cpp_with_rng(&model, path, out.join("rng_state")).unwrap();
            // Absolute serial positions acquire rounding when the reader
            // subtracts the center to recover each relative offset.
            let direct = out.join("direct");
            let imported = out.join("imported");
            sim.run_to_with_cpp(1, &direct).unwrap();
            restored.run_to_with_cpp(1, &imported).unwrap();
            assert_eq!(restored.links().count(), 1);
            for name in ["final_coords.xyz", "rng_state", "copy_numbers_time.dat"] {
                assert_eq!(
                    fs::read(direct.join(name)).unwrap(),
                    fs::read(imported.join(name)).unwrap()
                );
            }
            (1..5)
                .map(|_| {
                    sim.step().unwrap();
                    assert_eq!(sim.links().count(), 1);
                    sim.snapshot()
                        .lines()
                        .skip(2)
                        .collect::<Vec<_>>()
                        .join("\n")
                })
                .collect::<Vec<_>>()
        };
        let reordered = format!("{header}start reactions{products}{transfer}end reactions\n");
        let at = products.find("    inr(cd3) + inr(cd3)").unwrap();
        let middle = format!(
            "{header}start reactions{}{transfer}{}end reactions\n",
            &products[..at],
            &products[at..]
        );
        let expected = run(&raw, 0);
        assert_eq!(expected, run(&reordered, 7));
        assert_eq!(expected, run(&middle, 2));
        for extra in [String::new(), transfer.repeat(2)] {
            fs::write(
                tmp.input(),
                format!("{header}start reactions{products}{extra}end reactions\n"),
            )
            .unwrap();
            assert!(Model::load(tmp.input())
                .unwrap_err()
                .contains("compartment transfer"));
        }
    }

    #[test]
    fn interleaved_switches_preserve_serial_forward_reverse_and_transfer_ids() {
        let tmp = spectator_transfer("clat", -405.);
        let text = fs::read_to_string(tmp.input()).unwrap();
        let (head, rules) = text.split_once("start reactions").unwrap();
        let (transfer, products) = rules
            .split_once("### Clathrin reactions inside compartment ###")
            .unwrap();
        let split = products.find("    inr(cd3) + inr(cd3)").unwrap();
        let left = &products[..split];
        let right = &products[split..];
        let td1 = "inr(td1~U) -> inr(td1~P)\n    rate = 1e10\n";
        let td2 = "inr(td2~B) -> inr(td2~A)\n    rate = 1e10\n";
        for (i, (a, b)) in [(td1, td2), (td2, td1)].into_iter().enumerate() {
            fs::write(
                tmp.input(),
                format!("{head}start reactions\n{a}{left}{transfer}\n{b}{right}"),
            )
            .unwrap();
            let m = Model::load(tmp.input()).unwrap();
            let mut direct = Simulation::with_coordinates(&m, 832, tmp.0.join("coords")).unwrap();
            let dir = tmp.0.join(format!("ordered-{i}"));
            direct.run_to_with_cpp(2, &dir).unwrap();
            let file = dir.join("restart.dat");
            let raw = fs::read_to_string(&file).unwrap();
            let (templates, body) = raw.split_once("#Reactions").unwrap();
            assert!(templates.contains("\n1 0 -1\n"));
            assert!(templates.contains("\n1 3 -1\n"));
            for (abs, rel) in [(0, 0), (7, 3)] {
                assert!(body.contains(&format!("\n{abs} {rel} nonspecified\n0 0 0 1\n")));
            }
            for abs in [5, 6] {
                assert!(body.contains(&format!("\n{abs} 0\n7 0\n")));
            }
            for (rev, (abs, rel)) in [(1, 1), (3, 2), (8, 4), (10, 5), (12, 6), (14, 7), (16, 8)]
                .into_iter()
                .enumerate()
            {
                assert!(body.contains(&format!("\n{abs} {rel} nonspecified\n1 ")));
                let start = format!("\n{} {rev}\n1 ", abs + 1);
                let record = body.split_once(&start).unwrap().1;
                assert_eq!(record.lines().nth(2).unwrap(), rel.to_string());
            }
            let mut resumed =
                Simulation::import_cpp_with_rng(&m, &file, dir.join("rng_state")).unwrap();
            for (s, name) in [(&mut direct, "full"), (&mut resumed, "resume")] {
                s.run_to_with_cpp(6, dir.join(name)).unwrap();
            }
            for name in ["copy_numbers_time.dat", "rng_state", "final_coords.xyz"] {
                assert_eq!(
                    fs::read(dir.join("full").join(name)).unwrap(),
                    fs::read(dir.join("resume").join(name)).unwrap()
                );
            }
            fs::write(&file, raw.replace("8 4 nonspecified", "8 3 nonspecified")).unwrap();
            assert!(Simulation::import_cpp(&m, &file, 1).is_err());
        }
    }

    #[test]
    fn destination_switch_follows_both_transfer_directions_in_the_serial_order() {
        for (origin, destination, x, crossing) in
            [("clat", "inr", -405., 2), ("inr", "clat", -399., 1)]
        {
            let tmp = spectator_transfer(origin, x);
            let text = fs::read_to_string(tmp.input()).unwrap();
            let change = format!(
                "{destination}(td1~U) -> {destination}(td1~P)\n    rate = 1e10\nend reactions"
            );
            fs::write(tmp.input(), text.replace("end reactions", &change)).unwrap();
            let model = Model::load(tmp.input()).unwrap();
            let mut sim = Simulation::with_coordinates(&model, 832, tmp.0.join("coords")).unwrap();
            let dir = tmp.0.join("destination");
            sim.run_to_with_cpp(crossing, &dir).unwrap();
            let restart = dir.join("restart.dat");
            let raw = fs::read_to_string(&restart).unwrap();
            assert!(raw.contains("\n16 7 nonspecified\n0 0 0 1\n"));
            let mut other =
                Simulation::import_cpp_with_rng(&model, &restart, dir.join("rng_state")).unwrap();
            for run in [&mut sim, &mut other] {
                let state = |run: &Simulation| {
                    run.snapshot()
                        .lines()
                        .nth(3)
                        .unwrap()
                        .split_whitespace()
                        .rev()
                        .nth(3)
                        .unwrap()
                        .parse::<usize>()
                        .unwrap()
                };
                assert_eq!(state(run), 0);
                run.step().unwrap();
                assert_eq!(state(run), 1);
            }
        }
    }

    #[test]
    fn observed_destination_switches_resume_between_the_two_changes() {
        for (origin, dest, x, crossing) in [("clat", "inr", -405., 2), ("inr", "clat", -399., 1)] {
            let tmp = spectator_transfer(origin, x);
            let input = fs::read_to_string(tmp.input()).unwrap();
            for (first, second, want) in [
                ("one", "two", ["0,1,0", "0,1,1"]),
                ("total", "total", ["0,1", "0,2"]),
                ("leg", "leg", ["1", "2"]),
            ] {
                // Declare the second site first. Site order still decides
                // which counter is already present at the cut.
                let changes=format!("{dest}(td2~B) -> {dest}(td2~A)\n    rate = 1e10\n    observeLabel = {second}\n{dest}(td1~U) -> {dest}(td1~P)\n    rate = 1e10\n    observeLabel = {first}\nend reactions");
                fs::write(tmp.input(), input.replace("end reactions", &changes)).unwrap();
                let model = Model::load(tmp.input()).unwrap();
                let mut direct =
                    Simulation::with_coordinates(&model, 832, tmp.0.join("coords")).unwrap();
                let cut = tmp.0.join(first);
                direct.run_to_with_cpp(crossing + 1, &cut).unwrap();
                assert!(direct.snapshot().starts_with("NERDSS-RS 44 "));
                let mut local = Simulation::restore(&model, cut.join("restart.rsdat")).unwrap();
                let mut foreign = Simulation::import_cpp_with_rng(
                    &model,
                    cut.join("restart.dat"),
                    cut.join("rng_state"),
                )
                .unwrap();
                for (a, tag) in [
                    (&mut direct, "direct"),
                    (&mut local, "native"),
                    (&mut foreign, "import"),
                ] {
                    let dir = cut.join(tag);
                    a.run_to_with_cpp(crossing + 2, &dir).unwrap();
                    let values = fs::read_to_string(dir.join("observables_time.dat")).unwrap();
                    let counts = values
                        .lines()
                        .skip(1)
                        .map(|row| row.split_once(',').unwrap().1)
                        .collect::<Vec<_>>();
                    assert_eq!(counts, want);
                }
                assert_eq!(direct.snapshot(), local.snapshot());
            }
        }
    }

    #[test]
    fn compartment_reinitializes_spectators_only_at_transmission() {
        for (origin, start, x, crossing) in [("clat", 0, -405., 2), ("inr", 1, -399., 1)] {
            let tmp = spectator_transfer(origin, x);
            let coords = tmp.0.join("coords");
            let model = Model::load(tmp.input()).unwrap();
            let mut sim = Simulation::with_coordinates(&model, 832, &coords).unwrap();
            for i in 0..=3 {
                let dir = tmp.0.join(format!("frame-{i}"));
                sim.run_to_with_cpp(i, &dir).unwrap();
                let state = sim.snapshot();
                let row = state
                    .lines()
                    .nth(3)
                    .unwrap()
                    .split_whitespace()
                    .collect::<Vec<_>>();
                assert_eq!(
                    row[1].parse::<usize>().unwrap(),
                    start ^ usize::from(i >= crossing)
                );
                let expected = if i < crossing { ["1", "1"] } else { ["0", "0"] };
                assert_eq!(row[row.len() - 4..row.len() - 2], expected);
                let serial = dir.join("restart.dat");
                let text = fs::read_to_string(&serial).unwrap();
                assert!(text.contains("td2 5 4\n") && text.contains("td2 14 4\n"));
                let copy = Simulation::import_cpp_with_rng(&model, &serial, dir.join("rng_state"))
                    .unwrap();
                let imported = copy.snapshot();
                let other = imported
                    .lines()
                    .nth(3)
                    .unwrap()
                    .split_whitespace()
                    .collect::<Vec<_>>();
                assert_eq!(other[1], row[1]);
                assert_eq!(other[other.len() - 7..], row[row.len() - 7..]);
                let live = start ^ usize::from(i >= crossing);
                let alternate = usize::from(i < crossing);
                let base = 9 * live + 3;
                let species = base + alternate;
                let label = if alternate == 1 { "P" } else { "U" };
                let key = format!("\n{species} 3 {live} {alternate} {label} 0\n");
                assert!(text.contains(&key));
                let legacy = dir.join("legacy");
                let load = |species: usize, index: usize, label: &str| {
                    let row = format!("\n{species} 3 {live} {index} {label} 0\n");
                    fs::write(&legacy, text.replacen(&key, &row, 1)).unwrap();
                    Simulation::import_cpp_with_rng(&model, &legacy, dir.join("rng_state"))
                };
                if i >= crossing {
                    assert_eq!(load(base, 0, "\0").unwrap().snapshot(), imported);
                } else {
                    assert!(load(base, 0, "\0").is_err());
                }
                assert!(load(base + 1, 1, "\0").is_err());
                assert!(load(base + 1, 0, "\0").is_err());
                assert!(load(base, 0, "P").is_err());
                assert_eq!(
                    Simulation::restore(&model, dir.join("restart.rsdat"))
                        .unwrap()
                        .snapshot(),
                    state
                );
            }
        }
    }

    #[test]
    fn transfer_and_restore_both_directions() {
        for (case, from) in [("outside3", 0), ("inside3", 1)] {
            let tmp = prepare(case);
            let input = fs::read_to_string(tmp.input())
                .unwrap()
                .replace("onRate3Dka = 0.0 #units", "onRate3Dka = 500 #units")
                .replace("offRatekb = 50.0", "offRatekb = 500")
                .replace("compartmentSiteRho = 0.02", "compartmentSiteRho = 0.05");
            fs::write(tmp.input(), input).unwrap();
            let model = Model::load(tmp.input()).unwrap();
            let mut transferred = false;
            let path = tmp.0.join("restart");
            for seed in 1..=128 {
                let mut sim =
                    Simulation::with_coordinates(&model, seed, tmp.0.join("coords")).unwrap();
                sim.step().unwrap();
                let snapshot = sim.snapshot();
                assert!(snapshot.starts_with("NERDSS-RS 17 "));
                let row = snapshot
                    .lines()
                    .nth(3)
                    .unwrap()
                    .split_whitespace()
                    .collect::<Vec<_>>();
                assert_eq!(row[0], "0");
                if row[1] == from.to_string() {
                    continue;
                }
                assert_eq!(row[1], (1 - from).to_string());
                assert_eq!(
                    row[2].parse::<f64>().unwrap(),
                    if from == 0 { 398. } else { 402. }
                );
                let (_, body) = snapshot.split_once('\n').unwrap();
                let original = row.join(" ");
                let forged = body.replace(&original, &format!("0 {from} {}", row[2..].join(" ")));
                let hash = digest_bytes(forged.as_bytes());
                fs::write(&path, format!("NERDSS-RS 17 {hash:016x}\n{forged}")).unwrap();
                assert!(Simulation::restore(&model, &path)
                    .err()
                    .unwrap()
                    .contains("wrong compartment side"));
                fs::write(&path, snapshot.replace("NERDSS-RS 17 ", "NERDSS-RS 7 ")).unwrap();
                assert!(Simulation::restore(&model, &path).is_err());
                fs::write(&path, &snapshot).unwrap();
                let mut resumed = Simulation::restore(&model, &path).unwrap();
                assert_eq!(resumed.snapshot(), snapshot);
                let dir = tmp.0.join("transferred");
                sim.run_to_with_cpp(1, &dir).unwrap();
                let mut converted = Simulation::import_cpp_with_rng(
                    &model,
                    dir.join("restart.dat"),
                    dir.join("rng_state"),
                )
                .unwrap();
                assert_eq!(converted.snapshot(), snapshot);
                // C++ retains the pre-transfer lists for these templates.
                // Swap both lists, then try a mixture of the two conventions.
                let text = fs::read_to_string(dir.join("restart.dat")).unwrap();
                let mut lines: Vec<_> = text.lines().collect();
                let pool =
                    |prefix: &str| lines.iter().position(|s| s.starts_with(prefix)).unwrap() - 1;
                let a = pool(if from == 0 { "1 clatComp" } else { "1 inr" });
                let b = pool("#Reactions");
                assert_ne!(lines[a], lines[b]);
                lines.swap(a, b);
                let file = dir.join("serial.txt");
                fs::write(&file, lines.join("\n") + "\n").unwrap();
                let original_lists =
                    Simulation::import_cpp_with_rng(&model, &file, dir.join("rng_state")).unwrap();
                assert_eq!(original_lists.snapshot(), snapshot);
                lines[a] = lines[b];
                fs::write(&file, lines.join("\n") + "\n").unwrap();
                assert!(
                    Simulation::import_cpp_with_rng(&model, &file, dir.join("rng_state"))
                        .err()
                        .unwrap()
                        .contains("sampling list")
                );
                for _ in 0..9 {
                    converted.step().unwrap();
                    sim.step().unwrap();
                    resumed.step().unwrap();
                    assert_eq!(sim.snapshot(), resumed.snapshot());
                    assert_eq!(sim.snapshot(), converted.snapshot());
                }
                transferred = true;
                break;
            }
            assert!(transferred, "no {case} transfer");
        }
    }
    #[test]
    fn exterior_pairs_bind_and_recover_on_their_own_side() {
        let tmp = prepare("pair1_held");
        let text = fs::read_to_string(tmp.input()).unwrap();
        let (header, rules) = text
            .split_once("    ### Clathrin reactions inside")
            .unwrap();
        let header = header
            .replace("clat : 0", "clat : 2")
            .replace("inr : 2", "inr : 0");
        let rules = rules
            .split_once("end reactions")
            .unwrap()
            .0
            .split_once('\n')
            .unwrap()
            .1;
        let exterior = rules.replace("inr(", "clat(");
        let coords = tmp.0.join("coords");
        fs::write(&coords, "ATOM      1 COM  clat    1     440.000   0.000   0.000\nATOM      2 COM  clat    2     440.808  10.119  11.698\n").unwrap();
        for (index, other) in ["", rules].into_iter().enumerate() {
            fs::write(
                tmp.input(),
                format!("{header}{exterior}{other}end reactions\n"),
            )
            .unwrap();
            let model = Model::load(tmp.input()).unwrap();
            let mut sim = Simulation::with_coordinates(&model, 123, &coords).unwrap();
            let out = tmp.0.join(index.to_string());
            sim.run_to_with_cpp(1, &out).unwrap();
            assert_eq!(sim.links().count(), 1);
            let mut native = Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
            let mut serial = Simulation::import_cpp_with_rng(
                &model,
                out.join("restart.dat"),
                out.join("rng_state"),
            )
            .unwrap();
            for _ in 1..10 {
                sim.step().unwrap();
                native.step().unwrap();
                serial.step().unwrap();
                assert_eq!(sim.links().count(), 1);
                assert_eq!(serial.links().count(), 1);
                assert_eq!(sim.snapshot(), native.snapshot());
            }
        }
    }

    #[test]
    fn reject_inconsistent_boundary_and_templates() {
        let tmp = prepare("inside");
        let original = fs::read_to_string(tmp.input()).unwrap();
        for (from, to) in [
            ("hasCompartment = true", "hasCompartment = false"),
            ("compartmentR = 400", "compartmentR = 500"),
            ("compartmentR = 400", "compartmentR = 1"),
            ("compartmentSiteRho = 0.02", "compartmentSiteRho = -1"),
            (
                "<-> clatComp(cd1) + compartment()",
                "<-> clatComp(missing) + compartment()",
            ),
            ("offRatekb = 50.0", "unsupported = 1\n    offRatekb = 50.0"),
            (
                "clatComp(cd1) + clatComp(cd1) <-> clatComp(cd1!1).clatComp(cd1!1)",
                "clat(cd1) + clatComp(cd1) <-> clat(cd1!1).clatComp(cd1!1)",
            ),
        ] {
            assert!(original.contains(from), "{from}");
            fs::write(tmp.input(), original.replace(from, to)).unwrap();
            assert!(Model::load(tmp.input()).is_err(), "{to}");
        }
        // A transfer can select a different site on the destination.
        fs::write(
            tmp.input(),
            original.replace(
                "<-> clatComp(cd1) + compartment()",
                "<-> clatComp(cd2) + compartment()",
            ),
        )
        .unwrap();
        Model::load(tmp.input()).unwrap();
        fs::write(tmp.input(), original).unwrap();
        let path = tmp.0.join("clat.mol");
        let mol = fs::read_to_string(&path).unwrap();
        for (a, b) in [("13.0", "14.0"), ("6.3965140", "6.4965140")] {
            assert!(mol.contains(a));
            fs::write(&path, mol.replace(a, b)).unwrap();
            Model::load(tmp.input()).unwrap();
        }
        for (a, b) in [
            ("outsideCompartment", "insideCompartment"),
            ("13.0", "-1.0"),
            ("6.3965140", "401.0"),
        ] {
            fs::write(&path, mol.replace(a, b)).unwrap();
            assert!(Model::load(tmp.input()).is_err(), "{b}");
        }
    }
}

mod mapped {
    use super::*;
    const DIR: &str = "tests/fixtures/mapped";
    const R50: &str = "../sample_inputs/RefinedGagSphere/R50";
    const PLANE: &str = "../sample_inputs/clathrin_pioneer";

    fn prepare(plane: bool) -> (Temp, &'static str, std::path::PathBuf) {
        let tmp = Temp::new();
        let (source, name, mol) = if plane {
            for file in ["ap2.mol", "clat.mol"] {
                fs::copy(Path::new(PLANE).join(file), tmp.0.join(file)).unwrap();
            }
            (
                Path::new(PLANE).join("parms.inp"),
                "pip2",
                Path::new(PLANE).join("macro/pip2.mol"),
            )
        } else {
            (
                Path::new(R50).join("parm_R50.inp"),
                "A",
                Path::new(R50).join("A_R50.mol"),
            )
        };
        let mut text = String::new();
        for line in fs::read_to_string(source).unwrap().lines() {
            let key = line.split_whitespace().next().unwrap_or("");
            let value = match key {
                "nItr" => 11,
                "timeWrite" | "trajWrite" | "checkPoint" => 1,
                "restartWrite" => 10,
                _ => {
                    text.push_str(line);
                    text.push('\n');
                    continue;
                }
            };
            text.push_str(&format!("    {key} = {value}\n"));
        }
        fs::write(
            tmp.input(),
            text.replace("A:2000", "A:2")
                .replace("ap2 : 59", "ap2 : 1")
                .replace("clat : 192", "clat : 1"),
        )
        .unwrap();
        (tmp, name, mol)
    }

    #[test]
    fn explicit_file_matches_conventional_serial_lookup() {
        for plane in [false, true] {
            for wall in [false, true] {
                let (tmp, name, file) = prepare(plane);
                assert!(Model::load(tmp.input()).is_err());
                let model = Model::load_with_template(tmp.input(), name, &file).unwrap();
                let label = if plane { "plane" } else { "radius" };
                let case = format!("{label}_{}", if wall { "wall" } else { "random" });
                let coords = if plane {
                    "ATOM      1 COM  ap2     1       0.000   0.000-497.000\nATOM      2 COM  clat    2     100.000   0.000   0.000\n"
                } else {
                    "ATOM      1 COM  A       1       0.000   0.000   0.000\nATOM      2 COM  A       2     200.000   0.000   0.000\n"
                };
                fs::write(tmp.0.join("coords"), coords).unwrap();
                verify_trace(
                    &tmp,
                    &model,
                    DIR,
                    &case,
                    || {
                        if wall {
                            Simulation::with_coordinates(&model, 123, tmp.0.join("coords")).unwrap()
                        } else {
                            Simulation::new(&model, 123).unwrap()
                        }
                    },
                    |s, _| assert_eq!(s.population(), 2),
                );
                fs::copy(&file, tmp.0.join(format!("{name}.mol"))).unwrap();
                assert!(Model::load_with_template(tmp.input(), name, file).is_err());
                let conventional = Model::load(tmp.input()).unwrap();
                let a = Simulation::new(&model, 123).unwrap();
                let path = tmp.0.join("saved");
                fs::write(&path, a.snapshot()).unwrap();
                assert_eq!(
                    Simulation::restore(&conventional, &path)
                        .unwrap()
                        .snapshot(),
                    a.snapshot()
                );
            }
        }
    }
    #[test]
    fn file_contents_and_declared_name_are_checked() {
        let (tmp, name, mol) = prepare(false);
        let original = Model::load_with_template(tmp.input(), name, &mol).unwrap();
        let saved = tmp.0.join("save");
        fs::write(&saved, Simulation::new(&original, 1).unwrap().snapshot()).unwrap();
        let text = fs::read_to_string(&mol).unwrap();
        let other = tmp.0.join("alternate.mol");
        fs::write(&other, format!("{text}\n# changed\n")).unwrap();
        let model = Model::load_with_template(tmp.input(), name, &other).unwrap();
        assert!(Simulation::restore(&model, &saved).is_err());
        fs::write(&other, text.replace("= A", "= B")).unwrap();
        assert!(Model::load_with_template(tmp.input(), name, &other).is_err());
        assert!(Model::load_with_template(tmp.input(), "B", &mol).is_err());
        assert!(Model::load_with_template(tmp.input(), name, "missing.mol").is_err());
        let parent = Path::new(PLANE);
        let input = parent.join("parmsMacroRate.inp");
        let mapping = parent.join("macro/pip2.mol");
        // Reproduce the pre-#529 layout without mutating the checked-out inputs.
        let (legacy, _, _) = prepare(true);
        for name in ["parms.inp", "parmsMacroRate.inp"] {
            fs::copy(parent.join(name), legacy.input()).unwrap();
            assert!(Model::load(legacy.input())
                .unwrap_err()
                .contains("pip2.mol"));
        }
        let mapped = Model::load_with_template(legacy.input(), "pip2", &mapping).unwrap_err();
        assert!(mapped.contains("reaction line 184: inconsistent release rates"));
        assert_eq!(Model::load(&input).unwrap_err(), mapped);
        assert!(Model::load_with_template(input, "pip2", mapping)
            .unwrap_err()
            .contains("pip2.mol already exists"));
    }
    #[test]
    fn cli_uses_working_directory_and_rejects_ambiguous_mapping() {
        let (tmp, _, file) = prepare(false);
        fs::copy(file, tmp.0.join("mapped.mol")).unwrap();
        let run = |args: &[&str]| {
            tmp.cmd()
                .args(["-f", "short.inp", "--check", "--template"])
                .args(args)
                .output()
                .unwrap()
        };
        assert!(run(&["A=mapped.mol"]).status.success());
        for args in [
            &["A"][..],
            &["A="],
            &["=mapped.mol"],
            &["B=mapped.mol"],
            &["A=mapped.mol", "--template", "A=mapped.mol"],
            &["A=mapped.mol", "--legacy-copies", "A=3"],
        ] {
            assert!(!run(args).status.success());
        }
        assert!(!tmp.0.join("DATA").exists());
    }
}

mod template_directory {
    use super::*;

    #[test]
    fn incomplete_or_changed_directory_does_not_reuse_siblings() {
        let tmp = Temp::case("pair");
        let dir = tmp.0.join("selected");
        fs::create_dir(&dir).unwrap();
        let load = || Model::load_with_template_dir(tmp.input(), &dir);
        fs::copy(tmp.0.join("A.mol"), dir.join("A.mol")).unwrap();
        assert!(load().unwrap_err().contains("selected/R.mol"));
        fs::copy(tmp.0.join("R.mol"), dir.join("R.mol")).unwrap();
        let original = Model::load(tmp.input()).unwrap();
        let expected = Simulation::new(&original, 123).unwrap().snapshot();
        let saved = tmp.0.join("save");
        fs::write(&saved, &expected).unwrap();
        assert_eq!(
            Simulation::restore(&load().unwrap(), &saved)
                .unwrap()
                .snapshot(),
            expected
        );
        let file = dir.join("A.mol");
        let text = fs::read_to_string(&file).unwrap();
        fs::write(&file, format!("{text}\n# changed\n")).unwrap();
        assert!(Simulation::restore(&load().unwrap(), &saved).is_err());
        fs::write(&file, text.replace("= A", "= B")).unwrap();
        assert!(load().is_err());
        assert!(Model::load_with_template_dir(tmp.input(), tmp.input()).is_err());
        assert!(Model::load_with_template_dir(tmp.input(), "").is_err());
    }

    #[test]
    fn cli_selects_only_one_resolution_mode() {
        let tmp = Temp::case("pair");
        let run = |args: &[&str]| {
            tmp.cmd()
                .args(["-f", "short.inp"])
                .args(args)
                .output()
                .unwrap()
                .status
                .success()
        };
        assert!(run(&["--check", "--template-dir", "."]));
        for args in [
            &["--template-dir"][..],
            &["--template-dir", "missing"],
            &["--template-dir", ".", "--inspect"],
            &["--template-dir", ".", "--template-dir", "."],
            &["--template-dir", ".", "--template", "A=A.mol"],
            &["--legacy-copies", "A=1", "--template-dir", "."],
        ] {
            assert!(!run(args), "{args:?}");
        }
        assert!(!tmp.0.join("DATA").exists());
    }
}

mod bulk_population {
    use super::*;
    fn mixed_body_input(rules: &str, sphere: bool, active: Option<(&str, &str)>) -> Temp {
        let tmp = Temp::case("hetTrimer");
        let mut text = include_str!("fixtures/trimers/shared-cycle.inp")
            .replace("end reactions", &format!("{rules}\nend reactions"));
        if sphere {
            text = text.replace(
                "WaterBox = [321.47, 321.47, 321.47]",
                "isSphere = true\n    sphereR = 160",
            );
        }
        for name in ["A", "B", "C"] {
            let path = tmp.0.join(format!("{name}.mol"));
            let mut mol = fs::read_to_string(&path)
                .unwrap()
                .replace("countTransition = true", "countTransition = false");
            if let Some((_, site)) = active.filter(|(target, _)| *target == name) {
                mol += &format!("\nstate = {site}~U~P\n");
                text = text.replace(&format!("{name} : 1"), &format!("{name} : 1({site}~U)"));
            }
            fs::write(path, mol).unwrap();
        }
        fs::write(tmp.input(), text).unwrap();
        tmp
    }

    fn source_join(
        target: &str,
        sphere: bool,
        seed: u32,
        cut: u64,
        links: &[(u64, u64)],
        counters: &str,
    ) {
        let (pattern, sites) = match target {
            "A" => ("A(x,a2,a1)", "x 0.15 0.1 0.05"),
            "B" => ("B(y,x,b2,b1)", "x 0.15 0.1 0.05\ny -0.1 0.2 -0.2"),
            "C" => (
                "C(z,y,x,c2,c1)",
                "x 0.15 0.1 0.05\ny -0.1 0.2 -0.2\nz 0.3 0.3 0.3",
            ),
            _ => unreachable!(),
        };
        let rate = if sphere {
            211.4313425332386
        } else {
            186.77989700340856
        };
        let tmp = mixed_body_input(
            &format!("0 -> {pattern}\n    rate = {rate}\n    observeLabel = added"),
            sphere,
            None,
        );
        if sphere {
            tmp.replace("short.inp", "sphereR = 160", "sphereR = 25");
        } else {
            tmp.replace("short.inp", "321.47", "42");
        }
        tmp.replace(
            &format!("{target}.mol"),
            "# bonds",
            &format!("{sites}\n\n# bonds"),
        );
        let model = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut sim =
            Simulation::with_coordinates(&model, seed, "tests/fixtures/trimers/shared-both.txt")
                .unwrap();
        let out = tmp.0.join("before");
        sim.run_to(cut, &out).unwrap();
        let mut restored = Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
        exchange(&mut sim, &model, &tmp.0.join("export"));
        let step = tmp.0.join("join");
        sim.run_to(cut + 1, &step).unwrap();
        restored.step().unwrap();
        assert_eq!(sim.snapshot(), restored.snapshot());
        let mut actual = sim
            .links()
            .map(|(x, y)| {
                let (a, b) = (x.particle.0, y.particle.0);
                (a.min(b), a.max(b))
            })
            .collect::<Vec<_>>();
        actual.sort_unstable();
        assert_eq!(actual, links);
        let pairs = fs::read_to_string(step.join("bound_pair_time.dat")).unwrap();
        let last = pairs
            .lines()
            .last()
            .unwrap()
            .split_whitespace()
            .skip(1)
            .collect::<Vec<_>>();
        assert_eq!(last.join(" "), counters);
        sim.step().unwrap();
        assert_eq!(sim.links().count(), 0);
    }

    #[test]
    fn growing_sphere_tests_external_sites_before_committing_a_pair() {
        source_join("A", true, 17, 4, &[(0, 2), (1, 8)], "1 1 0 0 1 0 0 0 0 4");
    }

    #[test]
    fn growing_sphere_reflects_both_soluble_partners_together() {
        source_join("B", true, 17, 6, &[(0, 14)], "1 0 0 0 0 0 0 0 0 1");
    }

    #[test]
    fn growing_box_preserves_the_join_after_wall_reflection() {
        source_join("A", false, 2, 5, &[(2, 15)], "0 1 0 0 1 0 0 0 0 1");
        source_join("C", false, 2, 6, &[(0, 13)], "0 1 0 0 0 0 0 0 0 1");
        source_join("C", false, 5, 8, &[(0, 20)], "0 1 0 0 0 0 0 0 0 1");
    }

    #[test]
    fn mixed_body_edits_leave_other_templates_intact_after_restart() {
        for sphere in [false, true] {
            for (kind, pattern) in ["A(a2,a1)", "B(b1,b2)", "C(c2,c1)"].into_iter().enumerate() {
                for (create, remove) in [(true, false), (false, true), (true, true)] {
                    let mut rules = String::new();
                    if create {
                        rules += &format!("0 -> {pattern}\n rate = 0.2\n observeLabel = net\n");
                    }
                    if remove {
                        rules += &format!("{pattern} -> 0\n rate = 1e12\n observeLabel = net\n");
                    }
                    let tmp = mixed_body_input(&rules, sphere, None);
                    let model = Model::load(tmp.input())
                        .unwrap()
                        .with_serial_neighbors()
                        .unwrap();
                    let mut run = Simulation::with_coordinates(
                        &model,
                        123,
                        "tests/fixtures/trimers/shared-both.txt",
                    )
                    .unwrap();
                    let mut peak = 0;
                    let mut issued = 3;
                    for step in 1..=10 {
                        run.step().unwrap();
                        let ids = run.particle_ids().map(|id| id.0).collect::<Vec<_>>();
                        for fixed in 0..3 {
                            assert_eq!(ids.contains(&fixed), !remove || fixed != kind as u64);
                        }
                        for &id in &ids {
                            if id >= issued {
                                assert_eq!(id, issued);
                                issued += 1;
                            }
                        }
                        peak = peak.max(run.population());
                        if matches!(step, 2 | 6) {
                            let out = tmp.0.join(format!("cut-{step}"));
                            run.run_to(step, &out).unwrap();
                            let obs = fs::read_to_string(out.join("observables_time.dat")).unwrap();
                            let net = obs.lines().last().unwrap().split(',').nth(1).unwrap();
                            assert_eq!(net.parse::<usize>().unwrap(), ids.len() - 2);
                            let mut restored =
                                Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
                            assert_eq!(restored.snapshot(), run.snapshot());
                            exchange(&mut restored, &model, &out.join("serial"));
                            run = restored;
                        }
                    }
                    assert_eq!(issued > 3, create, "{sphere} {pattern} {create} {remove}");
                    if create && !remove {
                        assert!(peak > 3);
                    } else if !create {
                        assert_eq!(peak, 2);
                    }
                }
            }
        }
    }

    #[test]
    fn mixed_body_selective_loss_respects_site_and_template() {
        let tmp = mixed_body_input(
            "0 -> B(b2,b1~P)\n rate = 0.3\n observeLabel = added\nB(b1~P,b2) -> 0\n rate = 1e12\n observeLabel = lost",
            false, Some(("B","b1")),
        );
        let model = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut run =
            Simulation::with_coordinates(&model, 123, "tests/fixtures/trimers/shared-both.txt")
                .unwrap();
        let mut previous = Vec::new();
        let mut births = 0;
        for step in 1..=10 {
            run.step().unwrap();
            let mut newborn = Vec::new();
            assert!(run.particle_ids().take(3).map(|id| id.0).eq(0..3));
            for (id, states) in run.particle_states().skip(3) {
                assert_eq!(states, [1, 0]);
                assert!(!previous.contains(&id));
                newborn.push(id);
            }
            births += newborn.len();
            previous = newborn;
            if step == 4 {
                exchange(&mut run, &model, &tmp.0.join("serial"));
            }
        }
        assert!(births > 5);
    }

    #[test]
    fn separate_body_source_and_sink_keep_ids_states_and_counts() {
        let patterns = ["A(a2,a1)", "B(b1,b2)", "C(c2,c1)"];
        for sphere in [false, true] {
            for (source, birth) in patterns.iter().enumerate() {
                let birth = birth.replace('(', "(x~P,");
                for (sink, remove) in patterns.iter().enumerate().filter(|(k, _)| *k != source) {
                    let add = format!("0 -> {birth}\n rate = 0.33\n observeLabel = added");
                    let loss = format!("{remove} -> 0\n rate = 1e12\n observeLabel = lost");
                    let rules = if source < sink {
                        format!("{loss}\n{add}")
                    } else {
                        format!("{add}\n{loss}")
                    };
                    let name = &birth[..1];
                    let tmp = mixed_body_input(&rules, sphere, Some((name, "x")));
                    let path = tmp.0.join(format!("{name}.mol"));
                    let mol = fs::read_to_string(&path)
                        .unwrap()
                        .replace("# bonds", "x 0.15 0.1 0.05\n\n# bonds");
                    fs::write(path, mol).unwrap();
                    let model = Model::load(tmp.input())
                        .unwrap()
                        .with_serial_neighbors()
                        .unwrap();
                    let mut run = Simulation::with_coordinates(
                        &model,
                        123,
                        "tests/fixtures/trimers/shared-both.txt",
                    )
                    .unwrap();
                    let mut prior = 2;
                    for step in [1, 4, 7] {
                        let out = tmp.0.join(format!("stage-{step}"));
                        run.run_to(step, &out).unwrap();
                        assert!(run.population() >= prior);
                        prior = run.population();
                        let expected = (0..(prior + 1) as u64).filter(|&id| id != sink as u64);
                        assert!(run.particle_ids().map(|id| id.0).eq(expected));
                        for (id, state) in run.particle_states() {
                            if id.0 >= 3 {
                                assert_eq!(state, [0, 0, 1]);
                            } else {
                                assert_eq!(state.len(), if id.0 == source as u64 { 3 } else { 2 });
                                assert!(state.iter().all(|&s| s == 0));
                            }
                        }
                        let obs = fs::read_to_string(out.join("observables_time.dat")).unwrap();
                        let values = obs
                            .lines()
                            .last()
                            .unwrap()
                            .split(',')
                            .skip(1)
                            .map(|s| s.parse::<usize>().unwrap())
                            .collect::<Vec<_>>();
                        assert_eq!(values, [prior - 1, 0]);
                        let mut resumed =
                            Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
                        assert_eq!(resumed.snapshot(), run.snapshot());
                        exchange(&mut resumed, &model, &out.join("serial"));
                        run = resumed;
                    }
                    assert!(prior > 3);
                }
            }
        }
    }

    #[test]
    fn separate_body_removal_does_not_sample_the_new_source() {
        let tmp = mixed_body_input(
            "B(b2,b1~P) -> 0\n rate = 1e12\n observeLabel = net\n0 -> C(c2,c1)\n rate = 0.33\n observeLabel = net",
            false, Some(("B","b1")));
        let model = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut run =
            Simulation::with_coordinates(&model, 123, "tests/fixtures/trimers/shared-both.txt")
                .unwrap();
        let out = tmp.0.join("saved");
        run.run_to(5, &out).unwrap();
        assert!(run.population() > 3);
        assert!(run
            .particle_ids()
            .map(|id| id.0)
            .eq(0..run.population() as u64));
        let label = fs::read_to_string(out.join("observables_time.dat")).unwrap();
        let net = label.lines().last().unwrap().split(',').nth(1).unwrap();
        assert_eq!(net.parse::<usize>().unwrap(), run.population() - 2);
        let mut restored = Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
        exchange(&mut restored, &model, &out.join("serial"));
    }

    #[test]
    fn several_body_sinks_keep_their_own_states_and_sampling_order() {
        for sphere in [false, true] {
            for reverse in [false, true] {
                let mut edits = [
                    "A(a2,a1) -> 0\n rate = 1e12\n observeLabel = net",
                    "B(b1~P,b2) -> 0\n rate = 1e12\n observeLabel = net",
                    "0 -> B(b2,b1~P)\n rate = 0.33\n observeLabel = net",
                    "C(c1,c2) -> 0\n rate = 1e12\n observeLabel = net",
                ];
                if reverse {
                    edits.reverse();
                }
                let tmp = mixed_body_input(&edits.join("\n"), sphere, Some(("B", "b1")));
                let model = Model::load(tmp.input())
                    .unwrap()
                    .with_serial_neighbors()
                    .unwrap();
                let mut run = Simulation::with_coordinates(
                    &model,
                    123,
                    "tests/fixtures/trimers/shared-both.txt",
                )
                .unwrap();
                exchange(&mut run, &model, &tmp.0.join("begin"));
                let mut newest = 2;
                for step in 1..=7 {
                    let out = tmp.0.join(format!("step-{step}"));
                    run.run_to(step, &out).unwrap();
                    let mut states = run.particle_states();
                    let (id, original) = states.next().unwrap();
                    assert_eq!(id.0, 1);
                    assert_eq!(original, [0, 0]);
                    for (id, state) in states {
                        assert!(id.0 > newest);
                        newest = id.0;
                        assert_eq!(state, [1, 0]);
                    }
                    let obs = fs::read_to_string(out.join("observables_time.dat")).unwrap();
                    let net = obs.lines().last().unwrap().split(',').nth(1).unwrap();
                    // Only the first declaration initializes a shared label.
                    // Each of the three types starts with one member.
                    assert_eq!(net.parse::<i64>().unwrap(), run.population() as i64 - 2);
                    let mut resumed =
                        Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
                    assert_eq!(resumed.snapshot(), run.snapshot());
                    exchange(&mut resumed, &model, &out.join("serial"));
                    run = resumed;
                }
                assert!(newest > 4);
            }
        }
    }

    #[test]
    fn several_body_sinks_without_birth_keep_fixed_ids_and_allow_empty_runs() {
        for (tail, expected) in [
            ("", vec![2]),
            ("\nC(c1,c2) -> 0\n rate = 0", vec![2]),
            ("\nC(c1,c2) -> 0\n rate = 1e12", vec![]),
        ] {
            let rules =
                format!("B(b1,b2) -> NULL\n rate = 1e12\nA(a2,a1) -> 0\n rate = 1e12{tail}");
            let tmp = mixed_body_input(&rules, false, None);
            let model = Model::load(tmp.input())
                .unwrap()
                .with_serial_neighbors()
                .unwrap();
            let mut run =
                Simulation::with_coordinates(&model, 17, "tests/fixtures/trimers/shared-both.txt")
                    .unwrap();
            let out = tmp.0.join("stage");
            run.run_to(3, &out).unwrap();
            assert!(run.particle_ids().map(|id| id.0).eq(expected));
            let mut resumed = Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
            assert_eq!(run.snapshot(), resumed.snapshot());
            exchange(&mut resumed, &model, &out.join("serial"));
        }
    }

    #[test]
    fn two_sinks_and_an_independent_wide_source_keep_new_ids() {
        let tmp = mixed_body_input(
            "A(a2,a1) -> 0\n rate = 1e12\n observeLabel = lostA\n0 -> C(x~P,c2,c1)\n rate = 0.33\n observeLabel = netC\nB(b2,b1) -> 0\n rate = 1e12\n observeLabel = lostB",
            true, Some(("C","x")));
        let path = tmp.0.join("C.mol");
        let mol = fs::read_to_string(&path)
            .unwrap()
            .replace("# bonds", "x 0.15 0.1 0.05\n\n# bonds");
        fs::write(path, mol).unwrap();
        let model = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut run =
            Simulation::with_coordinates(&model, 832, "tests/fixtures/trimers/shared-both.txt")
                .unwrap();
        for step in [1, 3, 7] {
            let out = tmp.0.join(format!("stage-{step}"));
            run.run_to(step, &out).unwrap();
            assert!(run
                .particle_ids()
                .map(|id| id.0)
                .eq(2..2 + run.population() as u64));
            assert!(run.particle_states().skip(1).all(|(_, s)| s == [0, 0, 1]));
            let counts = fs::read_to_string(out.join("observables_time.dat")).unwrap();
            let expected = [0, 0, run.population()];
            assert!(counts
                .lines()
                .last()
                .unwrap()
                .split(',')
                .skip(1)
                .map(|n| n.parse::<usize>().unwrap())
                .eq(expected));
            exchange(&mut run, &model, &out.join("serial"));
        }
        assert!(run.population() > 1);
    }

    fn multi_run(input: &Temp, seed: u32, steps: u64, mut check: impl FnMut(&Simulation, &[i64])) {
        let model = Model::load(input.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut run =
            Simulation::with_coordinates(&model, seed, "tests/fixtures/trimers/shared-both.txt")
                .unwrap();
        exchange(&mut run, &model, &input.0.join("initial"));
        for step in 1..=steps {
            let out = input.0.join(format!("step-{step}"));
            run.run_to(step, &out).unwrap();
            let obs = fs::read_to_string(out.join("observables_time.dat")).unwrap();
            let values = obs
                .lines()
                .last()
                .unwrap()
                .split(',')
                .skip(1)
                .map(|x| x.parse::<i64>().unwrap())
                .collect::<Vec<_>>();
            check(&run, &values);
            let mut other = Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
            assert_eq!(run.snapshot(), other.snapshot());
            exchange(&mut other, &model, &out.join("serial"));
            run = other;
        }
    }

    #[test]
    fn two_body_sources_keep_independent_states_widths_and_order() {
        for sphere in [false, true] {
            for reverse in [false, true] {
                let mut edits = [
                    "0 -> A(a2,x~P,a1)\n rate = 0.43\n observeLabel = countA",
                    "C(c2,c1) -> 0\n rate = 1e12",
                    "NULL -> B(b1,b2)\n rate = 0.61\n observeLabel = countB",
                ];
                if reverse {
                    edits.reverse();
                }
                let tmp = mixed_body_input(&edits.join("\n"), sphere, Some(("A", "x")));
                let path = tmp.0.join("A.mol");
                let mol = fs::read_to_string(&path)
                    .unwrap()
                    .replace("# bonds", "x 0.15 0.1 0.05\n\n# bonds");
                fs::write(path, mol).unwrap();
                let mut next = 3;
                let mut counts = [1i64, 1];
                multi_run(&tmp, 123, 5, |run, observed| {
                    let mut sources = vec![];
                    for (id, state) in run.particle_states().filter(|(id, _)| id.0 >= next) {
                        let kind = match state {
                            [0, 0, 1] => 0,
                            [0, 0] => 1,
                            _ => panic!("unexpected newborn {id:?} {state:?}"),
                        };
                        counts[kind] += 1;
                        sources.push(kind);
                    }
                    if reverse {
                        sources.reverse();
                    }
                    assert!(sources.is_sorted());
                    next += sources.len() as u64;
                    assert!(run
                        .particle_ids()
                        .map(|id| id.0)
                        .eq((0..next).filter(|&id| id != 2)));
                    assert_eq!(observed, counts);
                });
                assert!(counts.into_iter().all(|n| n > 1));
            }
        }
    }

    #[test]
    fn three_sources_with_losses_preserve_one_signed_counter() {
        let edits = ["A(a1,a2)", "C(c2,c1)", "B(b2,b1)"].into_iter()
            .map(|body|format!("{body} -> 0\n rate = 1e12\n observeLabel = net\n0 -> {body}\n rate = 0.36\n observeLabel = net"))
            .collect::<Vec<_>>().join("\n");
        let tmp = mixed_body_input(&edits, false, None);
        let mut next = 3;
        multi_run(&tmp, 17, 6, |run, observed| {
            let end = next + run.population() as u64;
            assert!(run.particle_ids().map(|id| id.0).eq(next..end));
            next = end;
            assert_eq!(observed, [run.population() as i64 - 2]);
        });
        assert!(next > 10);
    }

    #[test]
    fn inactive_rigid_source_does_not_redirect_births() {
        let tmp = mixed_body_input(
            "0 -> B(b2,b1~P)\n rate = 0\n observeLabel = countB\n0 -> A(a1,a2)\n rate = 0.5\n observeLabel = countA",
            false,Some(("B","b1")));
        multi_run(&tmp, 832, 5, |run, observed| {
            assert!(run.particle_states().all(|(_, state)| state == [0, 0]));
            assert_eq!(observed, [run.population() as i64 - 2, 1]);
            if run.iteration() == 5 {
                assert!(run.population() > 3);
            }
        });
    }

    #[test]
    fn mixed_population_does_not_redirect_another_templates_edits() {
        for rule in [
            "B(b2,b1) -> 0\n rate = 0.3\n B(b1,b2) -> 0\n rate = 1e12",
            "0 -> B(b2,b1)\n rate = 0.3\n 0 -> B(b1,b2)\n rate = 0.3",
            "0 -> B(a1,a2)\n rate = 0.3",
            "B(b1) -> 0\n rate = 1e6",
        ] {
            let tmp = mixed_body_input(rule, false, None);
            assert!(Model::load(tmp.input()).is_err(), "{rule}");
        }
    }

    fn stateless_two_site(rules: &str, sphere: bool) -> Temp {
        let tmp = Temp::new();
        fs::copy(
            "../sample_inputs/VALIDATE_SUITE/homoTrimer/A.mol",
            tmp.0.join("A.mol"),
        )
        .unwrap();
        let mut input = fs::read_to_string("tests/fixtures/sites/homoTrimer-cycle.inp")
            .unwrap()
            .replace("end reactions", &format!("{rules}\nend reactions"));
        if sphere {
            input = input.replace(
                "WaterBox = [321.47, 321.47, 321.47]",
                "isSphere = true\n    sphereR = 160",
            );
        }
        fs::write(tmp.input(), input).unwrap();
        tmp
    }

    #[test]
    fn stateless_two_site_turnover_preserves_native_and_serial_continuations() {
        for sphere in [false, true] {
            for sites in ["c,q", "q,c"] {
                for (create, remove) in [(true, false), (false, true), (true, true)] {
                    let mut rules = String::new();
                    if create {
                        rules += &format!("0 -> A({sites})\n rate = 0.2\n observeLabel = copies\n");
                    }
                    if remove {
                        rules += &format!("A({sites}) -> 0\n rate = 1e6\n observeLabel = copies\n");
                    }
                    let tmp = stateless_two_site(&rules, sphere);
                    let model = Model::load(tmp.input())
                        .unwrap()
                        .with_serial_neighbors()
                        .unwrap();
                    let mut run = Simulation::with_coordinates(
                        &model,
                        123,
                        "tests/fixtures/sites/homoTrimer-cycle.txt",
                    )
                    .unwrap();
                    run.run_to(2, tmp.0.join("start")).unwrap();
                    let saved = tmp.0.join("start/restart.rsdat");
                    let mut recovered = Simulation::restore(&model, &saved).unwrap();
                    assert_eq!(recovered.snapshot(), run.snapshot());
                    exchange(&mut run, &model, &tmp.0.join("export"));
                    for _ in 2..model.last_iteration() {
                        run.step().unwrap();
                        recovered.step().unwrap();
                        assert_eq!(run.snapshot(), recovered.snapshot());
                    }
                    if create && !remove {
                        assert!(run.population() > 2);
                    } else if remove && !create {
                        assert!(run.population() <= 2);
                    }
                }
            }
        }
    }

    #[test]
    fn reverse_contact_survives_a_two_site_join_with_births() {
        // The old encounter belongs to the pre-join mobile pair, even though
        // the two remaining free sites are now on the same dimer (#320).
        for (sphere, seed, free, distance) in [
            (false, 2, 0, 1.3027023806514222),
            (false, 83, 1, 1.120015577799933),
            (false, 123, 1, 0.922179910906847),
            (true, 7, 0, 1.4159525318970816),
            (true, 17, 0, 2.066117653754201),
            (true, 123, 0, 0.7315582810975767),
        ] {
            let (before, after, volume) = if sphere {
                (
                    "sphereR = 160",
                    "sphereR = 60",
                    4. * std::f64::consts::PI * 60_f64.powi(3) / 3.,
                )
            } else {
                ("[321.47, 321.47, 321.47]", "[96, 96, 96]", 96_f64.powi(3))
            };
            let rate = 2.5 / (0.6022 * volume * 3e-7);
            let tmp = stateless_two_site(&format!("0 -> A(c,q)\n rate = {rate}"), sphere);
            let input = fs::read_to_string(tmp.input()).unwrap();
            assert!(input.contains(before));
            fs::write(tmp.input(), input.replace(before, after)).unwrap();
            let model = Model::load(tmp.input())
                .unwrap()
                .with_serial_neighbors()
                .unwrap();
            let mut run = Simulation::with_coordinates(
                &model,
                seed,
                "tests/fixtures/sites/homoTrimer-cycle.txt",
            )
            .unwrap();
            run.step().unwrap();
            assert_eq!(run.links().count(), 1);
            let saved = run.snapshot();
            let prefix = format!("0 {free} 1 {} ", 1 - free);
            let record = saved.lines().find_map(|s| s.strip_prefix(&prefix)).unwrap();
            let values: Vec<_> = record
                .split_whitespace()
                .map(|v| v.parse::<f64>().unwrap())
                .collect();
            assert_eq!(values.len(), 3);
            assert!((values[0] - 40.71141889820825).abs() < 1e-11);
            assert!((values[1] - distance).abs() < 1e-11);
            assert_eq!(values[2], 1.);
            let cut = tmp.0.join("join.rsdat");
            fs::write(&cut, &saved).unwrap();
            let mut restored = Simulation::restore(&model, &cut).unwrap();
            assert_eq!(restored.snapshot(), saved);
            exchange(&mut run, &model, &tmp.0.join("joined"));
            run.step().unwrap();
            restored.step().unwrap();
            assert_eq!(restored.snapshot(), run.snapshot());
        }
    }

    #[test]
    fn stateless_two_site_birth_follows_release() {
        let tmp = stateless_two_site("0 -> A(q,c)\n rate = 0.2", false);
        let model = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut run =
            Simulation::with_coordinates(&model, 832, "tests/fixtures/sites/homoTrimer-cycle.txt")
                .unwrap();
        run.step().unwrap();
        assert_eq!((run.population(), run.links().count()), (3, 1));
        run.step().unwrap();
        // C++ 316507 draws the dimer release before the three births.
        assert_eq!((run.population(), run.links().count()), (6, 0));
    }

    #[test]
    fn stateless_two_site_removal_uses_the_released_monomer_order() {
        let tmp = stateless_two_site("A(c,q) -> 0\n rate = 2e5", false);
        let model = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut run =
            Simulation::with_coordinates(&model, 123, "tests/fixtures/sites/homoTrimer-cycle.txt")
                .unwrap();
        run.run_to(6, tmp.0.join("before")).unwrap();
        assert_eq!((run.population(), run.links().count()), (2, 0));
        let mut resumed = Simulation::restore(&model, tmp.0.join("before/restart.rsdat")).unwrap();
        for sim in [&mut run, &mut resumed] {
            for _ in 6..10 {
                sim.step().unwrap();
            }
        }
        assert_eq!(run.snapshot(), resumed.snapshot());
        assert_eq!(run.population(), 1);
        run.run_to(10, tmp.0.join("end")).unwrap();
        let xyz = fs::read_to_string(tmp.0.join("end/final_coords.xyz")).unwrap();
        assert_eq!(
            xyz.lines()
                .nth(2)
                .unwrap()
                .split_whitespace()
                .collect::<Vec<_>>(),
            ["A", "-1.698798", "6.228740", "4.310384"],
        );
    }

    #[test]
    fn stateless_two_site_population_requires_complete_distinct_free_sites() {
        for bad in ["c", "q", "c,c", "q,q", "c,x", "c!1,q", "c~U,q", "c,q,x"] {
            for expression in [format!("0 -> A({bad})"), format!("A({bad}) -> 0")] {
                let tmp = stateless_two_site(&format!("{expression}\n rate = 0.2"), false);
                assert!(Model::load(tmp.input()).is_err(), "{expression}");
            }
        }
        let tmp = stateless_two_site("A(q,c) -> 0\n rate = 1e12", false);
        let model = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut run =
            Simulation::with_coordinates(&model, 17, "tests/fixtures/sites/homoTrimer-cycle.txt")
                .unwrap();
        run.step().unwrap();
        assert_eq!(run.population(), 0);
        exchange(&mut run, &model, &tmp.0.join("empty"));
    }

    const DIR: &str = "tests/fixtures/bulk_population";
    const BOTH: &str = "../sample_inputs/gag_coat/solution/parms.inp";
    const BIRTH: &str = "../sample_inputs/RefinedGagSphere/R65/parm_R65.inp";
    fn prepare(case: &str) -> Temp {
        if case.starts_with("both_") {
            line_edit_case(DIR, case, BOTH, &["gag.mol"])
        } else {
            line_edit_case(DIR, case, BIRTH, &["A_R65.mol"])
        }
    }
    #[test]
    fn observed_body_edits_count_freely_moving_bodies() {
        let (n, counts) = observed_body_run(&prepare("both_growth"), ["net", "net"], 18);
        assert!(n > 2);
        assert_eq!(counts, [n as i64]);
    }

    #[test]
    fn serial_bound_release_and_recapture() {
        let tmp = prepare("both_cycle");
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::with_coordinates(&model, 123, tmp.0.join("coords")).unwrap();
        for t in 1..=5 {
            sim.step().unwrap();
            exchange(&mut sim, &model, &tmp.0.join(t.to_string()));
        }
    }
    fn exchange(sim: &mut Simulation, model: &Model, out: &std::path::Path) {
        sim.run_to_with_cpp(sim.iteration(), out).unwrap();
        let mut other =
            Simulation::import_cpp_with_rng(model, out.join("restart.dat"), out.join("rng_state"))
                .unwrap();
        assert!(sim.particle_ids().eq(other.particle_ids()));
        assert!(sim.links().eq(other.links()));
        let end = (sim.iteration() + 1).min(model.last_iteration());
        sim.clone()
            .run_to_with_cpp(end, out.join("direct"))
            .unwrap();
        other.run_to_with_cpp(end, out.join("resumed")).unwrap();
        for file in ["final_coords.xyz", "rng_state"] {
            assert!(
                fs::read(out.join("direct").join(file)).unwrap()
                    == fs::read(out.join("resumed").join(file)).unwrap(),
                "{file}"
            );
        }
        let file = out.join("restart.dat");
        let raw = fs::read_to_string(&file).unwrap();
        assert!(raw.contains(" RX1 "));
        fs::write(&file, raw.replace(" RX1 ", " RX1 1")).unwrap();
        assert!(Simulation::import_cpp_with_rng(model, file, out.join("rng_state")).is_err());
    }
    #[test]
    fn serial_pre_binding_growth() {
        let tmp = prepare("both_growth");
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        let out = tmp.0.join("growing");
        sim.run_to_with_cpp(10, &out).unwrap();
        assert_eq!(sim.population(), 3);
        let resumed =
            Simulation::import_cpp_with_rng(&model, out.join("restart.dat"), out.join("rng_state"))
                .unwrap();
        assert_eq!(sim.population(), resumed.population());
        assert_eq!(
            sim.particle_ids().collect::<Vec<_>>(),
            resumed.particle_ids().collect::<Vec<_>>()
        );
    }

    #[test]
    fn serial_turnover_and_binding() {
        for tag in ["both", "birth"] {
            for case in ["random", "far", "growth", "held", "cycle"] {
                let name = format!("{tag}_{case}");
                let tmp = prepare(&name);
                let model = if tag == "birth" {
                    Model::load_with_template(tmp.input(), "A", tmp.0.join("A_R65.mol"))
                } else {
                    Model::load(tmp.input())
                }
                .unwrap();
                let width = if tag == "birth" { 7 } else { 5 };
                verify_trace(
                    &tmp,
                    &model,
                    DIR,
                    &name,
                    || {
                        match case {
                            "random" | "growth" => Simulation::new(&model, 123),
                            _ => Simulation::with_coordinates(&model, 123, tmp.0.join("coords")),
                        }
                        .unwrap()
                    },
                    |sim, counts| {
                        let n = sim.population();
                        let mut free = vec![n; width];
                        for (a, b) in sim.links() {
                            free[a.site] -= 1;
                            free[b.site] -= 1;
                        }
                        assert_eq!(&counts[..width], free);
                        assert_eq!(counts[width..].iter().sum::<usize>(), sim.links().count());
                        if sim.iteration() == 10 && case == "growth" {
                            assert_eq!(n, if tag == "birth" { 12 } else { 3 });
                        }
                    },
                );
            }
        }
    }

    #[test]
    fn remove_free_particles_and_restore_with_id_gaps() {
        for (n, rate) in [(1, "1e12"), (12, "500000")] {
            let tmp = prepare("both_random");
            tmp.replace("short.inp", "gag : 1", &format!("gag : {n}"));
            tmp.replace("short.inp", "0.000033", "0");
            tmp.replace(
                "short.inp",
                "onRate3Dka = 1\n",
                &format!("onRate3Dka = {rate}\n"),
            );
            let model = Model::load(tmp.input()).unwrap();
            let mut sim = Simulation::new(&model, 123).unwrap();
            let path = tmp.0.join("state");
            let mut gap = false;
            for _ in 0..10 {
                sim.step().unwrap();
                gap |= sim
                    .particle_ids()
                    .enumerate()
                    .any(|(i, id)| i as u64 != id.0);
                let snapshot = sim.snapshot();
                assert!(snapshot.starts_with("NERDSS-RS 18 "));
                fs::write(&path, snapshot.replace("NERDSS-RS 18 ", "NERDSS-RS 7 ")).unwrap();
                assert!(Simulation::restore(&model, &path).is_err());
                fs::write(&path, &snapshot).unwrap();
                sim = Simulation::restore(&model, &path).unwrap();
                assert_eq!(sim.snapshot(), snapshot);
            }
            if n == 1 {
                assert_eq!(sim.population(), 0);
            } else {
                assert!(gap && (1..12).contains(&sim.population()));
            }
            exchange(&mut sim, &model, &tmp.0.join("retired"));
        }
    }

    #[test]
    fn released_pairs_require_valid_endpoints_and_release_distance() {
        let tmp = prepare("both_cycle");
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::with_coordinates(&model, 123, tmp.0.join("coords")).unwrap();
        sim.step().unwrap();
        sim.step().unwrap();
        assert_eq!(sim.links().count(), 0);
        let snapshot = sim.snapshot();
        let (_, body) = snapshot.split_once('\n').unwrap();
        let marker = "\n1\n0 0 1 0\n";
        assert!(body.contains(marker));
        exchange(&mut sim, &model, &tmp.0.join("released"));
        let path = tmp.0.join("damaged");
        for line in [
            "0",
            "1\n0 0 0 0",
            "1\n0 0 4 0",
            "1\n0 4 1 3",
            "2\n0 0 1 0\n0 0 1 0",
        ] {
            let data = body.replacen(marker, &format!("\n{line}\n"), 1);
            let hash = digest_bytes(data.as_bytes());
            fs::write(&path, format!("NERDSS-RS 18 {hash:016x}\n{data}")).unwrap();
            assert!(Simulation::restore(&model, &path).is_err(), "{line}");
        }
    }
    #[test]
    fn serial_retirement_to_zero_and_repopulation() {
        let tmp = prepare("both_random");
        tmp.replace("short.inp", "0.000033 #M/s", "0.005 #M/s");
        tmp.replace("short.inp", "onRate3Dka = 1\n", "onRate3Dka = 5000000\n");
        let model = Model::load(tmp.input()).unwrap();
        for seed in 1..=32 {
            let mut sim = Simulation::new(&model, seed).unwrap();
            for _ in 1..model.last_iteration() {
                sim.step().unwrap();
                if sim.population() != 0 {
                    continue;
                }
                let mut probe = sim.clone();
                probe.step().unwrap();
                if probe.population() > 0 {
                    let out = tmp.0.join("empty");
                    exchange(&mut sim, &model, &out);
                    let text = fs::read_to_string(out.join("restart.dat")).unwrap();
                    let stripped = text
                        .lines()
                        .map(|l| l.split(" RX1 ").next().unwrap())
                        .collect::<Vec<_>>()
                        .join("\n");
                    fs::write(out.join("untagged"), stripped).unwrap();
                    assert!(Simulation::import_cpp(&model, out.join("untagged"), seed).is_err());
                    return;
                }
            }
        }
        panic!("no repopulation");
    }

    #[test]
    fn initial_empty_population_and_strict_patterns() {
        let tmp = prepare("both_growth");
        tmp.replace("short.inp", "gag : 2", "gag : 0");
        tmp.replace("short.inp", "0.005 #M/s", "0.05 #M/s");
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        assert_eq!(sim.population(), 0);
        exchange(&mut sim, &model, &tmp.0.join("empty_initial"));
        for _ in 0..10 {
            sim.step().unwrap();
        }
        assert!(sim.population() > 0);
        let text = fs::read_to_string(tmp.input()).unwrap();
        let pattern = "0 -> gag(homo,mem,rna,het1,het2)";
        for bad in ["0 -> gag(homo,mem,rna,het1)", "0 -> gag(homo,mem,rna,het1,het1)", "0 -> gag(homo,mem,rna,het1,het2)\n    onRate3Dka = 0\n    0 -> gag(homo,mem,rna,het1,het2)"]{
            fs::write(tmp.input(),text.replace(pattern,bad)).unwrap();
            assert!(Model::load(tmp.input()).is_err(),"{bad}");
        }
    }
}

mod fallback {
    use super::*;
    const DIR: &str = "tests/fixtures/fallback";
    const MODEL: &str = "../sample_inputs/clathrin_pioneer/parmsMacroRate.inp";
    const TEMPLATE: &str = "../sample_inputs/clathrin_pioneer/macro/pip2.mol";
    fn prepare(name: &str) -> Temp {
        line_edit_case(DIR, name, MODEL, &["ap2.mol", "clat.mol"])
    }
    fn check(case: &str, seed: u32) {
        let tmp = prepare(case);
        let model = Model::load_with_template(tmp.input(), "pip2", TEMPLATE).unwrap();
        verify_trace(
            &tmp,
            &model,
            DIR,
            case,
            || {
                if case == "random" {
                    Simulation::new(&model, seed).unwrap()
                } else {
                    Simulation::with_coordinates(&model, seed, tmp.0.join("coords")).unwrap()
                }
            },
            |s, counts| {
                assert_eq!(counts[0] + counts[12], 10000);
                assert_eq!(counts[1] + counts[12], 1);
                assert_eq!(counts[2] + counts[13..16].iter().sum::<usize>(), 1);
                let joined = matches!(case, "active2_3" | "matched2_3") && s.iteration() >= 2;
                assert_eq!(s.links().count(), usize::from(joined));
                if joined {
                    assert_eq!(counts[14], 1);
                }
            },
        );
        assert_eq!(
            fs::read(tmp.0.join("obs")).unwrap(),
            fs::read(tmp.0.join("out/observables_time.dat")).unwrap()
        );
    }
    #[test]
    fn geometry_of_first_active_rule_survives_inactive_default() {
        check("random", 123);
        for (arm, seed) in [(1, 2), (2, 3), (3, 1)] {
            for mode in ["active", "matched", "gated"] {
                check(&format!("{mode}{arm}_{seed}"), seed);
            }
        }
    }
    #[test]
    fn reject_active_conflict_and_changed_capture_radius() {
        let tmp = prepare("active2_3");
        let text = fs::read_to_string(tmp.input()).unwrap();
        let (start, end) = text
            .split_once("##only binds to clathrin if it is on the membrane, unbinds always!")
            .unwrap();
        for (from, to) in [
            ("onRate3Dka = 0\n", "onRate3Dka = 1\n"),
            ("sigma = 1.0", "sigma = 2.0"),
        ] {
            assert!(end.contains(from));
            fs::write(tmp.input(), format!("{start}{}", end.replacen(from, to, 1))).unwrap();
            assert!(Model::load_with_template(tmp.input(), "pip2", TEMPLATE).is_err());
        }
    }
}

mod state_plane {
    use super::*;
    const DIR: &str = "tests/fixtures/state_plane";
    pub(super) fn prepare(case: &str) -> Temp {
        line_edit_case(
            DIR,
            case,
            "../sample_inputs/enzyme/parms_clat_enzyme.inp",
            &["pip2.mol", "ap2.mol", "clat.mol", "syn.mol"],
        )
    }
    fn check(case: &str) {
        let tmp = prepare(case);
        let model = Model::load(tmp.input()).unwrap();
        let [m, a, b, c] = if case == "population" {
            [6000, 300, 100, 10]
        } else {
            [1; 4]
        };
        verify_trace(
            &tmp,
            &model,
            DIR,
            case,
            || {
                if matches!(case, "random" | "population") {
                    Simulation::new(&model, 123).unwrap()
                } else {
                    Simulation::with_coordinates(&model, 123, tmp.0.join("coords")).unwrap()
                }
            },
            |s, r| {
                assert_eq!(r.len(), 24);
                assert_eq!(s.population(), m + a + b + c);
                assert_eq!(s.links().count(), r[13..].iter().sum::<usize>());
                assert_eq!(r[0] + r[1] + r[13], m);
                assert_eq!(
                    [
                        r[2] + r[13],
                        r[3] + r[14..17].iter().sum::<usize>(),
                        r[4] + r[23]
                    ],
                    [a; 3]
                );
                for i in 0..3 {
                    assert_eq!(r[8 + i] + r[14 + i], b);
                }
                assert_eq!(
                    [
                        r[5] + r[17] + r[18] + 2 * r[20],
                        r[6] + r[17] + r[19] + 2 * r[21],
                        r[7] + r[18] + r[19] + 2 * r[22]
                    ],
                    [b; 3]
                );
                assert_eq!([r[11] + r[23], r[12]], [c; 2]);
                if case == "switch" {
                    assert_eq!(r[1], usize::from(s.iteration() > 0));
                    assert_eq!(s.association_count(), 0);
                }
            },
        );
        assert_eq!(
            fs::read(tmp.0.join("obs")).unwrap(),
            fs::read(tmp.0.join("out/observables_time.dat")).unwrap()
        );
    }
    #[test]
    fn explicit_encounters_and_state_changes() {
        for case in [
            "random", "far", "switch", "plane", "release", "ordinary", "survive", "side", "arm1",
            "arm2", "arm3",
        ] {
            check(case);
        }
    }
    #[test]
    #[ignore = "6410 particle serial comparison on PBS"]
    fn original_population() {
        check("population");
    }
    #[test]
    fn changed_state_cannot_keep_or_create_a_bond() {
        let tmp = prepare("plane");
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::with_coordinates(&model, 123, tmp.0.join("coords")).unwrap();
        for step in 0..=1 {
            if step > 0 {
                sim.step().unwrap();
                assert_eq!(sim.links().count(), 1);
            }
            let snapshot = sim.snapshot();
            assert!(snapshot.starts_with("NERDSS-RS 19 "));
            let path = tmp.0.join("invalid");
            fs::write(&path, snapshot.replace("NERDSS-RS 19 ", "NERDSS-RS 16 ")).unwrap();
            assert!(Simulation::restore(&model, &path).is_err());
            let (_, body) = snapshot.split_once('\n').unwrap();
            let first = body.lines().nth(2).unwrap();
            let prefix = first.strip_suffix(" 0").unwrap();
            for state in [1, 2] {
                let data = body.replacen(first, &format!("{prefix} {state}"), 1);
                let hash = digest_bytes(data.as_bytes());
                fs::write(&path, format!("NERDSS-RS 19 {hash:016x}\n{data}")).unwrap();
                assert!(Simulation::restore(&model, &path).is_err());
            }
        }
    }
    #[test]
    fn switch_and_adapter_do_not_require_scaffold_reactions() {
        for case in ["plane", "switch"] {
            let tmp = prepare(case);
            let original = fs::read_to_string(tmp.input()).unwrap();
            let (head, rest) = original.split_once("#### AP2 - CLAT").unwrap();
            let tail = rest.split_once("### SYN - PIP2 ###").unwrap().1;
            let mut input = format!("{head}\n{tail}");
            let path = tmp.0.join("coords");
            if case == "plane" {
                input = input.replace("clat : 1", "");
                let coords = fs::read_to_string(&path).unwrap();
                let rows = coords
                    .lines()
                    .filter(|s| !s.contains("clat"))
                    .map(|s| s.replace(" 4 ", " 3 "))
                    .collect::<Vec<_>>();
                fs::write(&path, format!("{}\n", rows.join("\n"))).unwrap();
            }
            fs::write(tmp.input(), input).unwrap();
            let m = Model::load(tmp.input())
                .unwrap()
                .with_serial_neighbors()
                .unwrap();
            let mut sim = Simulation::with_coordinates(&m, 123, path).unwrap();
            let out = tmp.0.join("first");
            sim.run_to_with_cpp(1, &out).unwrap();
            let bound = case == "plane";
            assert_eq!(sim.links().count(), usize::from(bound));
            let obs = fs::read_to_string(out.join("observables_time.dat")).unwrap();
            assert_eq!(
                obs.lines().last().unwrap().split_once(',').unwrap().1,
                if bound { "1,0" } else { "0,1" }
            );
            let mut restored = Simulation::restore(&m, out.join("restart.rsdat")).unwrap();
            for _ in 1..10 {
                sim.step().unwrap();
                restored.step().unwrap();
                assert_eq!(sim.snapshot(), restored.snapshot());
            }
        }
    }

    #[test]
    fn incomplete_plane_still_checks_explicit_product_roles() {
        let tmp = prepare("random");
        edit_rules(&tmp, |rows| {
            rows.pop();
        });
        let err = Model::load(tmp.input()).unwrap_err();
        assert!(
            err.contains("missing fourth-type bond")
                || err.contains("switch and bond")
                || err.contains("incomplete explicit"),
            "{err}"
        );
    }

    #[test]
    fn reject_ambiguous_conversion() {
        let tmp = prepare("random");
        let original = fs::read_to_string(tmp.input()).unwrap();
        for (from, to) in [
            ("pip2 : 1", "pip2 : 1(head~Z)"),
            ("pip2(head~U) + ap2", "pip2(head~P) + ap2"),
            ("syn(pi) + pip2(head~P)", "syn(ap) + pip2(head~P)"),
            ("head~P)", "head~U)"),
            (
                "syn(ap) + ap2(sy) <-> syn(ap!1)",
                "syn(pi) + ap2(sy) <-> syn(pi!1)",
            ),
        ] {
            assert!(original.contains(from));
            fs::write(tmp.input(), original.replace(from, to)).unwrap();
            assert!(Model::load(tmp.input()).is_err(), "{to}");
        }
    }
}

mod two_sources {
    use super::*;
    const DIR: &str = "tests/fixtures/two_sources";
    fn prepare(case: &str) -> Temp {
        line_edit_case(
            DIR,
            case,
            "../sample_inputs/gagLatticeRemodeling/1-initialAssemblyInSolution/parm.inp",
            &["IL.mol", "gag.mol", "pol.mol"],
        )
    }
    #[test]
    fn observed_body_sources_are_counted_per_explicit_type() {
        let independent = observed_body_run(&prepare("both"), ["first", "second"], 20);
        assert_eq!(independent, (12, vec![4, 8]));
        // The first declaration contributes one original copy. Each
        // source contributes its own subsequent creations.
        let shared = observed_body_run(&prepare("both"), ["net", "net"], 20);
        assert_eq!(shared, (12, vec![11]));
    }

    #[test]
    fn standalone_two_sources_use_the_population_after_birth() {
        let tmp = prepare("both");
        let model = Model::load(tmp.input()).unwrap();
        let mut direct = Simulation::new(&model, 123).unwrap();
        let cut = tmp.0.join("cut");
        direct.run_to_with_cpp(2, &cut).unwrap();
        assert_eq!(direct.population(), 3);
        let saved = cut.join("restart.dat");
        let archive = Model::from_cpp_restart(&saved, &[] as &[&Path]).unwrap();
        let mut resumed =
            Simulation::import_cpp_with_rng(&archive, &saved, cut.join("rng_state")).unwrap();
        for _ in 2..10 {
            assert!(direct.particle_ids().eq(resumed.particle_ids()));
            assert_eq!(direct.links().count(), resumed.links().count());
            direct.step().unwrap();
            resumed.step().unwrap();
        }
        assert_eq!(resumed.population(), 12);
        let output = tmp.0.join("full");
        let replay = tmp.0.join("replay");
        direct.run_to_with_cpp(10, &output).unwrap();
        resumed.run_to_with_cpp(10, &replay).unwrap();
        for name in ["rng_state", "copy_numbers_time.dat", "final_coords.xyz"] {
            assert_eq!(
                fs::read(output.join(name)).unwrap(),
                fs::read(replay.join(name)).unwrap(),
                "{name}"
            );
        }
    }

    #[test]
    fn ordered_births_and_cross_type_pairs() {
        for case in [
            "random", "far", "wall", "first", "second", "both", "equal", "distinct",
        ] {
            let tmp = prepare(case);
            let model = Model::load(tmp.input()).unwrap();
            verify_trace(
                &tmp,
                &model,
                DIR,
                case,
                || {
                    if matches!(case, "far" | "wall" | "equal" | "distinct") {
                        Simulation::with_coordinates(&model, 123, tmp.0.join("coords")).unwrap()
                    } else {
                        Simulation::new(&model, 123).unwrap()
                    }
                },
                |sim, r| {
                    assert_eq!(r.len(), 23);
                    assert_eq!(r[0], 4000);
                    assert_eq!(&r[11..13], &[0, 0]);
                    assert_eq!(r[1] + r[6], sim.population());
                    assert!(sim
                        .particle_ids()
                        .enumerate()
                        .all(|(i, id)| id.0 == i as u64));
                    assert_eq!(r[13..].iter().sum::<usize>(), sim.links().count());
                    if sim.iteration() == 10 {
                        let expected = match case {
                            "first" => [3, 1],
                            "second" => [1, 3],
                            "both" => [4, 8],
                            _ => [1, 1],
                        };
                        assert_eq!([r[1], r[6]], expected);
                        assert_eq!(r[15], usize::from(case == "equal"));
                        assert_eq!(r[19], usize::from(case == "distinct"));
                    }
                },
            );
        }
    }
    #[test]
    fn interleaved_sources_preserve_draw_order() {
        compare_reordered_population(&prepare("both"), |rows| {
            let second = rows.remove(1);
            rows.insert(4, second);
        });
    }

    #[test]
    fn reject_incompatible_source_or_surface() {
        let tmp = prepare("random");
        let original = fs::read_to_string(tmp.input()).unwrap();
        for (from, to) in [
            ("onRate3Dka  = 0  #", "onRate3Dka  = 1  #"),
            ("0 -> pol(", "0 -> gag("),
            ("0 -> gag(mem,", "0 -> gag("),
            ("0.00006", "0.00006\n    offRatekb = 0.1"),
            ("IL:4000", "IL:-1"),
        ] {
            assert!(original.contains(from));
            fs::write(tmp.input(), original.replacen(from, to, 1)).unwrap();
            assert!(Model::load(tmp.input()).is_err(), "{to}");
        }
    }
    #[test]
    fn snapshots_require_original_types_and_active_sources() {
        let tmp = prepare("first");
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        for _ in 0..10 {
            sim.step().unwrap();
        }
        let snapshot = sim.snapshot();
        assert!(snapshot.starts_with("NERDSS-RS 20 "));
        let path = tmp.0.join("invalid");
        fs::write(&path, snapshot.replace("NERDSS-RS 20 ", "NERDSS-RS 14 ")).unwrap();
        assert!(Simulation::restore(&model, &path).is_err());
        let (_, body) = snapshot.split_once('\n').unwrap();
        for id in [0, 2] {
            let row = body.lines().nth(2 + id).unwrap();
            let rest = row.strip_prefix(&format!("{id} 1 ")).unwrap();
            let data = body.replacen(row, &format!("{id} 2 {rest}"), 1);
            let hash = digest_bytes(data.as_bytes());
            fs::write(&path, format!("NERDSS-RS 20 {hash:016x}\n{data}")).unwrap();
            assert!(Simulation::restore(&model, &path).is_err());
        }
    }
}

mod rotate_sphere {
    use super::*;
    const DIR: &str = "tests/fixtures/rotate_sphere";

    #[test]
    fn serial_external_carrier_has_physical_radius_and_inward_site() {
        let tmp = prepare("random");
        let model = Model::load(tmp.input()).unwrap();
        let out = tmp.0.join("carrier");
        let mut sim = Simulation::new(&model, 123).unwrap();
        sim.run_to_with_cpp(1, &out).unwrap();
        let file = out.join("restart.dat");
        let data = fs::read_to_string(&file).unwrap();
        let (header, body) = data.split_once("#All Molecules and coordinates").unwrap();
        let trial = |r: f64, site: f64| {
            let replaced = body
                .replace("-70.00000000000000000000", &format!("{r}"))
                .replace("-69.50000000000000000000", &format!("{site}"));
            assert_ne!(replaced, body);
            fs::write(
                &file,
                format!("{header}#All Molecules and coordinates{replaced}"),
            )
            .unwrap();
            Simulation::import_cpp(&model, &file, 123).is_ok()
        };
        assert!(trial(-71.5, -71.));
        assert!(!trial(-71.5, -72.));
        assert!(!trial(-72.5, -72.));
        assert!(!trial(-71.5, -70.9));
    }
    fn prepare(case: &str) -> Temp {
        line_edit_case(
            DIR,
            case,
            "../sample_inputs/gagsphere/parms.inp",
            &["IL.mol", "gag.mol"],
        )
    }
    fn check(case: &str) {
        let tmp = prepare(case);
        let mut model = Model::load(tmp.input()).unwrap();
        let population = matches!(case, "population" | "release");
        if population {
            model = model.with_serial_neighbors().unwrap();
        }
        verify_trace(
            &tmp,
            &model,
            DIR,
            case,
            || {
                if case == "random" || population {
                    Simulation::new(&model, 123).unwrap()
                } else {
                    Simulation::with_coordinates(&model, 123, tmp.0.join("coords")).unwrap()
                }
            },
            |sim, r| {
                let n = sim.population();
                let step = sim.iteration();
                assert_eq!(r.len(), 10);
                assert_eq!(
                    r[6],
                    usize::from(
                        (case == "population" && step >= 6) || (case == "release" && step == 6)
                    )
                );
                assert_eq!(sim.surface_bound(), r[6]);
                assert_eq!(sim.surface_free(), Some(r[0]));
                assert_eq!(r[0] + r[6], 500);
                assert_eq!(
                    [
                        r[1] + 2 * r[7],
                        r[2] + r[6],
                        r[3] + 2 * r[9],
                        r[4] + r[8],
                        r[5] + r[8]
                    ],
                    [n; 5]
                );
                assert_eq!(r[7], usize::from(case == "equal" && step > 0));
                assert_eq!(r[8], usize::from(case == "distinct" && step > 0));
                assert_eq!(sim.links().count(), r[7] + r[8]);
            },
        );
    }
    #[test]
    fn wall_rotation_and_two_body_contacts() {
        for case in [
            "random", "origin", "wall", "pole", "far", "equal", "distinct",
        ] {
            check(case);
        }
    }
    #[test]
    #[ignore = "200 rotating bodies with full restart checks on PBS"]
    fn capture_release_and_transport() {
        for case in ["population", "release"] {
            check(case);
        }
    }
    #[test]
    fn sphere_cluster_exchange_and_splits() {
        for name in ["wall", "pole", "equal", "distinct"] {
            let tmp = prepare(name);
            tmp.replace(
                "short.inp",
                "start parameters",
                "start parameters\n    clusterOverlapCheck = true",
            );
            let model = Model::load(tmp.input())
                .unwrap()
                .with_serial_neighbors()
                .unwrap();
            let mut sim = Simulation::with_coordinates(&model, 123, tmp.0.join("coords")).unwrap();
            let prefix = tmp.0.join("prefix");
            sim.run_to_with_cpp(3, &prefix).unwrap();
            let mut native = Simulation::restore(&model, prefix.join("restart.rsdat")).unwrap();
            let mut serial = Simulation::import_cpp_with_rng(
                &model,
                prefix.join("restart.dat"),
                prefix.join("rng_state"),
            )
            .unwrap();
            for _ in 3..10 {
                native.step().unwrap();
            }
            let direct = tmp.0.join("direct");
            let back = tmp.0.join("back");
            sim.run_to_with_cpp(10, &direct).unwrap();
            serial.run_to_with_cpp(10, &back).unwrap();
            assert_eq!(sim.snapshot(), native.snapshot(), "{name}");
            for file in ["rng_state", "copy_numbers_time.dat", "final_coords.xyz"] {
                assert_eq!(
                    fs::read(direct.join(file)).unwrap(),
                    fs::read(back.join(file)).unwrap(),
                    "{name} {file}"
                );
            }
        }
    }

    #[test]
    fn require_spherical_carrier_and_complete_site_rules() {
        let tmp = prepare("random");
        let original = fs::read_to_string(tmp.input()).unwrap();
        for (from, to) in [
            ("isSphere = true", "isSphere = false"),
            ("sphereR = 70", "sphereR = 3"),
            ("implicitLipid = true", "implicitLipid = false"),
            ("M_PI, M_PI, nan", "0, M_PI, nan"),
            ("gag(rna", "gag(homo"),
        ] {
            assert!(original.contains(from));
            fs::write(tmp.input(), original.replace(from, to)).unwrap();
            assert!(Model::load(tmp.input()).is_err(), "{to}");
        }
    }
    #[test]
    fn reject_box_header_and_distorted_pose() {
        let tmp = prepare("random");
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        sim.step().unwrap();
        let snapshot = sim.snapshot();
        assert!(snapshot.starts_with("NERDSS-RS 21 "));
        let path = tmp.0.join("invalid");
        fs::write(&path, snapshot.replace("NERDSS-RS 21 ", "NERDSS-RS 14 ")).unwrap();
        assert!(Simulation::restore(&model, &path).is_err());
        let (_, body) = snapshot.split_once('\n').unwrap();
        let row = body.lines().nth(2).unwrap();
        let mut cols = row.split_whitespace().collect::<Vec<_>>();
        cols[9] = "0.25";
        let data = body.replacen(row, &cols.join(" "), 1);
        let hash = digest_bytes(data.as_bytes());
        fs::write(&path, format!("NERDSS-RS 21 {hash:016x}\n{data}")).unwrap();
        assert!(Simulation::restore(&model, &path).is_err());
    }
}

mod flat_free {
    use super::*;
    const DIR: &str = "tests/fixtures/flat_free";
    #[test]
    fn every_serial_frame_and_native_restart() {
        for name in ["free", "states", "wall"] {
            let tmp = Temp::new();
            let model = Model::load(Path::new(DIR).join(format!("{name}.inp"))).unwrap();
            assert!(model.is_planar() && !model.uses_dynamic_pairs());
            verify_trace(
                &tmp,
                &model,
                DIR,
                name,
                || {
                    if name == "wall" {
                        Simulation::with_coordinates(&model, 123, Path::new(DIR).join("wall.txt"))
                    } else {
                        Simulation::new(&model, 123)
                    }
                    .unwrap()
                },
                |s, counts| assert_eq!(s.population(), counts.iter().sum::<usize>()),
            );
        }
    }

    #[test]
    fn rejects_invalid_heights_and_offsets() {
        let tmp = Temp::new();
        let root = Path::new(DIR);
        let model = Model::load(root.join("wall.inp")).unwrap();
        let coords = fs::read_to_string(root.join("wall.txt")).unwrap();
        let invalid = tmp.0.join("bad.txt");
        fs::write(&invalid, coords.replace("-10.000", " -9.000")).unwrap();
        assert!(Simulation::with_coordinates(&model, 123, &invalid).is_err());
        let sim = Simulation::with_coordinates(&model, 123, root.join("wall.txt")).unwrap();
        let snap = sim.snapshot();
        let body = snap.split_once('\n').unwrap().1;
        for replacement in [" -9 0 0 0 ", " -10 1 0 0 "] {
            let broken = body.replace(" -10 0 0 0 ", replacement);
            assert_ne!(broken, body);
            fs::write(
                &invalid,
                format!(
                    "NERDSS-RS 2 {:016x}\n{broken}",
                    digest_bytes(broken.as_bytes())
                ),
            )
            .unwrap();
            let error = Simulation::restore(&model, &invalid).err().unwrap();
            assert!(error.contains("lower membrane plane"), "{error}");
        }
    }

    #[test]
    fn independent_plane_rejects_fixed_links() {
        let base = Path::new("tests/fixtures/flat_many");
        let m = Model::load(base.join("states.inp")).unwrap();
        let mut sim = Simulation::new(&m, 123).unwrap();
        let before = sim.snapshot();
        let err = sim
            .replace_links([(
                nerdss_rs::Endpoint::new(4, 0),
                nerdss_rs::Endpoint::new(5, 0),
            )])
            .unwrap_err();
        assert!(err.contains("independent planar"));
        assert_eq!(before, sim.snapshot());
    }

    #[test]
    fn mixed_free_particles_keep_distinct_constraints_during_continuation() {
        let tmp = Temp::new();
        let base = Path::new("tests/fixtures/flat_many");
        for name in ["A.mol", "C.mol"] {
            fs::copy(base.join(name), tmp.0.join(name)).unwrap();
        }
        fs::copy("tests/fixtures/point_types/B.mol", tmp.0.join("B.mol")).unwrap();
        let m = Model::load_with_template_dir(base.join("states.inp"), &tmp.0).unwrap();
        assert!(m.is_mixed() && !m.is_planar() && !m.uses_dynamic_pairs());
        let mut direct = Simulation::new(&m, 123).unwrap();
        let out = tmp.0.join("full");
        direct.run_to_with_cpp(10, &out).unwrap();
        let raw = base.join("mixed-5.txt");
        let mut cpp = Simulation::import_cpp_with_rng(&m, &raw, base.join("mixed-5.bin")).unwrap();
        let file = tmp.0.join("split");
        fs::write(&file, cpp.snapshot()).unwrap();
        let mut native = Simulation::restore(&m, &file).unwrap();
        for i in 5..=10 {
            let archive = out.join("RESTARTS");
            let from_export = Simulation::import_cpp_with_rng(
                &m,
                archive.join(format!("restart{i}.dat")),
                archive.join(format!("rng_state{i}")),
            )
            .unwrap();
            assert_eq!(from_export.snapshot(), native.snapshot());
            assert_eq!(cpp.snapshot(), native.snapshot());
            if i < 10 {
                cpp.step().unwrap();
                native.step().unwrap();
            }
        }
        assert_eq!(native.snapshot(), direct.snapshot());
        let frames = fs::read_to_string(out.join("trajectory.xyz")).unwrap();
        for row in frames
            .lines()
            .filter(|line| line.split_whitespace().count() == 4)
        {
            let values: Vec<_> = row.split_whitespace().collect();
            let z = values[3].parse::<f64>().unwrap();
            assert_eq!(z == -100., values[0] != "B");
        }
        let text = fs::read_to_string(raw).unwrap();
        let (before, groups) = text.split_once("#All Complexes").unwrap();
        for (a, b) in [
            ("\n0 0 1\n0\n", "\n0 0 0\n0\n"),
            ("\n0 0 0\n0\n", "\n0 0 1\n0\n"),
        ] {
            let changed = groups.replacen(a, b, 1);
            assert_ne!(changed, groups);
            fs::write(&file, format!("{before}#All Complexes{changed}")).unwrap();
            assert!(Simulation::import_cpp(&m, &file, 1)
                .err()
                .unwrap()
                .contains("surface mismatch"));
        }
        for (a, b) in [
            ("numLipids = 9", "numLipids = 12"),
            ("\n1 4\n3 0 1 0", "\n1 4\n3 1 0 0"),
            ("\n1 4\n3 0 1 0", "\n1 5\n3 0 1 0"),
        ] {
            let damage = text.replacen(a, b, 1);
            assert_ne!(damage, text);
            fs::write(&file, damage).unwrap();
            assert!(Simulation::import_cpp(&m, &file, 1).is_err());
        }
        let input = fs::read_to_string(base.join("states.inp")).unwrap();
        fs::write(
            tmp.input(),
            input.replace(
                "start reactions",
                "start reactions\n    NULL -> B(x)\n    rate = 0.001",
            ),
        )
        .unwrap();
        assert!(Model::load(tmp.input())
            .unwrap_err()
            .contains("fixed population"));
    }

    #[test]
    fn three_planar_types_keep_distinct_counts_mobilities_and_states() {
        let dir = Temp::new();
        let base = Path::new("tests/fixtures/flat_many");
        let model = Model::load(base.join("states.inp")).unwrap();
        assert!(model.is_planar() && !model.uses_dynamic_pairs());
        let full = dir.0.join("full");
        let mut original = Simulation::new(&model, 123).unwrap();
        original.run_to_with_cpp(10, &full).unwrap();
        let mut cpp = Simulation::import_cpp_with_rng(
            &model,
            base.join("states-5.txt"),
            base.join("states-5.bin"),
        )
        .unwrap();
        let archive = full.join("RESTARTS");
        let first = dir.0.join("first");
        Simulation::new(&model, 123)
            .unwrap()
            .run_to(5, &first)
            .unwrap();
        let mut native = Simulation::restore(&model, first.join("restart.rsdat")).unwrap();
        for step in 5..=10 {
            let exported = Simulation::import_cpp_with_rng(
                &model,
                archive.join(format!("restart{step}.dat")),
                archive.join(format!("rng_state{step}")),
            )
            .unwrap();
            assert_eq!(native.snapshot(), cpp.snapshot());
            assert_eq!(native.snapshot(), exported.snapshot());
            if step < 10 {
                cpp.step().unwrap();
                native.step().unwrap();
            }
        }
        assert_eq!(cpp.snapshot(), original.snapshot());

        // Change B to A while keeping the total population and a valid checksum.
        let file = dir.0.join("bad");
        let snap = native.snapshot();
        let body = snap.split_once('\n').unwrap().1;
        let altered = body.replacen("\n4 1 ", "\n4 0 ", 1);
        assert_ne!(altered, body);
        fs::write(
            &file,
            format!(
                "NERDSS-RS 2 {:016x}\n{altered}",
                digest_bytes(altered.as_bytes())
            ),
        )
        .unwrap();
        assert!(Simulation::restore(&model, &file)
            .err()
            .unwrap()
            .contains("planar population"));
        let raw = fs::read_to_string(base.join("states-5.txt")).unwrap();
        let (prefix, groups) = raw.split_once("#All Complexes").unwrap();
        let wrong = groups.replacen(
            "8.00000000000000000000 8.00000000000000000000 0.00000000000000000000",
            "5 5 0",
            1,
        );
        assert_ne!(wrong, groups);
        fs::write(&file, format!("{prefix}#All Complexes{wrong}")).unwrap();
        assert!(Simulation::import_cpp(&model, &file, 1)
            .err()
            .unwrap()
            .contains("mobility"));
        fs::write(&file, raw.replacen("\n3 4 3 5\n", "\n3 5 2 5\n", 1)).unwrap();
        assert!(Simulation::import_cpp(&model, &file, 1)
            .err()
            .unwrap()
            .contains("planar population"));
    }

    #[test]
    fn import_original_and_replay_every_serial_checkpoint() {
        let tmp = Temp::new();
        let root = Path::new(DIR);
        let model = Model::load(root.join("states.inp")).unwrap();
        let original = root.join("states-5.txt");
        let gsl = root.join("states-5.bin");
        let mut imported = Simulation::import_cpp_with_rng(&model, &original, &gsl).unwrap();
        let mut native = Simulation::new(&model, 123).unwrap();
        for _ in 0..5 {
            native.step().unwrap();
        }
        assert_eq!(imported.snapshot(), native.snapshot());
        let output = tmp.0.join("out");
        Simulation::new(&model, 123)
            .unwrap()
            .run_to_with_cpp(10, &output)
            .unwrap();
        for step in 5..=10 {
            let archive = output.join("RESTARTS");
            let decoded = Simulation::import_cpp_with_rng(
                &model,
                archive.join(format!("restart{step}.dat")),
                archive.join(format!("rng_state{step}")),
            )
            .unwrap();
            assert_eq!(decoded.snapshot(), native.snapshot());
            assert_eq!(imported.snapshot(), native.snapshot());
            if step < 10 {
                imported.step().unwrap();
                native.step().unwrap();
            }
        }
        let text = fs::read_to_string(original).unwrap();
        let (before, groups) = text.split_once("#All Complexes").unwrap();
        let edited = tmp.0.join("edited");
        for (new_x, ok) in [("7.893511001744398", true), ("7.8935111", false)] {
            let changed = groups.replacen("7.89351100174439679336", new_x, 1);
            assert_ne!(groups, changed);
            fs::write(&edited, format!("{before}#All Complexes{changed}")).unwrap();
            assert_eq!(
                Simulation::import_cpp_with_rng(&model, &edited, &gsl).is_ok(),
                ok
            );
        }
        for (a, b) in [
            ("numLipids = 12", "numLipids = 11"),
            ("implicitLipidsParams = 0 1", "implicitLipidsParams = 0 0"),
            ("1 0 0 1 0 0 500", "0 0 0 1 0 0 500"),
            (
                "0.00010000000000000000 1 0 0 0 0",
                "0.00010000000000000000 0 0 0 0 0",
            ),
            ("\n0 0 1\n0\n", "\n0 0 0\n0\n"),
            ("-10.00000000000000000000", "-9.00000000000000000000"),
        ] {
            assert!(text.contains(a), "{a}");
            let file = tmp.0.join("tampered");
            fs::write(&file, text.replace(a, b)).unwrap();
            assert!(
                Simulation::import_cpp_with_rng(&model, &file, &gsl).is_err(),
                "{a}"
            );
        }
    }

    #[test]
    fn rejects_incompatible_mobility_offset_and_sources() {
        let tmp = Temp::new();
        let root = Path::new(DIR);
        let text = fs::read_to_string(root.join("states.inp")).unwrap();
        let mol = fs::read_to_string(root.join("A.mol")).unwrap();
        fs::write(tmp.input(), &text).unwrap();
        for (before, after) in [
            ("[20.0,20.0,0.0]", "[20,21,0]"),
            ("[0,0,0]", "[0,0,1]"),
            ("ser       0.0000    0.0000    0.0000", "ser 0 0 1"),
        ] {
            assert!(mol.contains(before));
            fs::write(tmp.0.join("A.mol"), mol.replace(before, after)).unwrap();
            assert!(Model::load(tmp.input()).is_err());
        }
        fs::write(tmp.0.join("A.mol"), mol).unwrap();
        fs::write(
            tmp.input(),
            text.replace(
                "start reactions",
                "start reactions\n    0 -> A(ser~U)\n    rate = 1",
            ),
        )
        .unwrap();
        assert!(Model::load(tmp.input()).is_err());
    }
}

#[test]
fn coupled_state_changes_round_trip_all_numbered_serial_restarts() {
    for name in ["convert", "return", "mixed", "many", "survive", "original"] {
        let tmp = case(name);
        let m = Model::load(tmp.input()).unwrap();
        let out = tmp.0.join("full");
        let mut expected = start(&m, name);
        expected.run_to_with_cpp(10, &out).unwrap();
        for i in 1..=10 {
            let mut split = Simulation::import_cpp_with_rng(
                &m,
                out.join(format!("RESTARTS/restart{i}.dat")),
                out.join(format!("RESTARTS/rng_state{i}")),
            )
            .unwrap();
            while split.iteration() < 10 {
                split.step().unwrap();
            }
            check_serial_point_state(&expected, &split, name);
        }
    }
}

#[test]
fn reject_corrupt_coupled_transition_indices_labels_rates_and_probability() {
    let dir = case("many");
    let m = Model::load(dir.input()).unwrap();
    let out = dir.0.join("full");
    start(&m, "many").run_to_with_cpp(1, &out).unwrap();
    let text = fs::read_to_string(out.join("restart.dat")).unwrap();
    let bad = dir.0.join("bad.dat");
    for (key, replacement) in [
        ("1 1 -1\n", "1 0 -1\n"),
        ("1 2 1 0 autoP ", "1 2 1 0 other "),
        ("1 2 1 0 autoP ", "1 3 1 0 autoP "),
        ("1 2 1 0 autoP ", "1 2 0 0 autoP "),
        ("1 2 1 0 autoP ", "1 2 1 1 autoP "),
        ("5.00000000000000000000e-1", "0.51"),
        ("2 1 autoP\n", "2 1 other\n"),
        ("\n0.00000000000000000000e0\n", "\n100\n"),
    ] {
        for (pos, _) in text.match_indices(key) {
            let mut changed = text.clone();
            changed.replace_range(pos..pos + key.len(), replacement);
            fs::write(&bad, changed).unwrap();
            assert!(
                Simulation::import_cpp(&m, &bad, 1).is_err(),
                "{key} at {pos}"
            );
        }
        assert!(text.contains(key), "{key}");
    }
}

#[test]
fn two_site_states_select_products_and_guard_binding() {
    let tmp = Temp::case("homoTrimer");
    let mol = tmp.0.join("A.mol");
    fs::write(
        &mol,
        fs::read_to_string(&mol).unwrap() + "\nstate = c~U~P\nstate = q~U~P\n",
    )
    .unwrap();
    let base = Path::new("tests/fixtures/sites/homoTrimer-cycle.inp");
    let source = fs::read_to_string(base).unwrap();
    let (head, reactions) = source.split_once("start reactions").unwrap();
    let rule = reactions.split_once("end reactions").unwrap().0;
    let make = |state: &str, guard: &str| {
        rule.replace("A(c)", &format!("A(c~{state},q~{guard})"))
            .replace("A(c!1)", &format!("A(c~{state}!1,q~{guard})"))
            .replace("A(q)", "A(q~U)")
            .replace("A(q!1)", "A(q~U!1)")
    };
    for (state, guard, winner) in [("U", "U", Some(0)), ("P", "U", Some(1)), ("P", "P", None)] {
        let header = head.replace("A : 2", &format!("A : 2(c~{state},q~U)"));
        let text = format!(
            "{header}start reactions\n{}\n{}\nend reactions\n",
            make("U", guard),
            make("P", guard)
        );
        fs::write(tmp.input(), &text).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let mut sim =
            Simulation::with_coordinates(&model, 123, base.with_extension("txt")).unwrap();
        let out = tmp.0.join(format!("{state}-{guard}"));
        sim.run_to(1, &out).unwrap();
        let counts = fs::read_to_string(out.join("copy_numbers_time.dat")).unwrap();
        let row: Vec<_> = counts.lines().last().unwrap().split(',').collect();
        assert_eq!(row.len(), 7);
        for i in 0..2 {
            assert_eq!(row[5 + i], if winner == Some(i) { "1" } else { "0" });
        }
        assert_eq!(sim.links().count(), usize::from(winner.is_some()));
        let mut restored = Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
        for _ in 0..5 {
            restored.step().unwrap();
            sim.step().unwrap();
            assert_eq!(restored.snapshot(), sim.snapshot());
        }
        fs::write(tmp.input(), text.replace("c~P", "c")).unwrap();
        assert!(Model::load(tmp.input()).is_err());
    }
}

#[test]
fn two_site_catalytic_release_switches_only_the_reacting_endpoint() {
    let tmp = Temp::case("homoTrimer");
    let mol = tmp.0.join("A.mol");
    fs::write(
        &mol,
        fs::read_to_string(&mol).unwrap() + "\nstate = c~U~P\nstate = q~U~P\n",
    )
    .unwrap();
    let base = Path::new("tests/fixtures/sites/homoTrimer-cycle.inp");
    let source = fs::read_to_string(base)
        .unwrap()
        .replace(
            "A(c) + A(q) <-> A(c!1).A(q!1)",
            "A(c~U) + A(q~U) <-> A(c~U!1).A(q~U!1)",
        )
        .replace(
            "offRatekb = 1000000000.0",
            "offRatekb = 0\n    kcat = 1e10\n    coupledRxnLabel = activate",
        );
    for site in ["c", "q"] {
        let rule = format!(
            "A({site}~U) -> A({site}~P)\n    rate = 0\n    rxnLabel = activate\nend reactions"
        );
        let input = source.replace("end reactions", &rule);
        fs::write(tmp.input(), &input).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let mut sim =
            Simulation::with_coordinates(&model, 123, base.with_extension("txt")).unwrap();
        sim.step().unwrap();
        let (a, b) = sim.links().next().unwrap();
        let target = if site == "c" { 0 } else { 1 };
        let switched = if a.site == target { a } else { b };
        let path = tmp.0.join("bound");
        fs::write(&path, sim.snapshot()).unwrap();
        let mut copy = Simulation::restore(&model, &path).unwrap();
        let dir = tmp.0.join(site);
        sim.run_to_with_cpp(1, &dir).unwrap();
        let mut exchanged =
            Simulation::import_cpp_with_rng(&model, dir.join("restart.dat"), dir.join("rng_state"))
                .unwrap();
        let archive = fs::read_to_string(dir.join("restart.dat")).unwrap();
        let marker = "0 -1 0 1.1 1.0\n-1.0";
        assert!(archive.contains(marker));
        let alternate = dir.join("fixed.dat");
        fs::write(
            &alternate,
            archive.replace(
                marker,
                "0 -1 0 1.10000000000000008882 1.00000000000000000000\n-1.00000000000000000000",
            ),
        )
        .unwrap();
        assert_eq!(
            Simulation::import_cpp_with_rng(&model, &alternate, dir.join("rng_state"))
                .unwrap()
                .snapshot(),
            exchanged.snapshot()
        );
        fs::write(&alternate, archive.replace(marker, "0 -1 0 1.1 1.01\n-1.0")).unwrap();
        assert!(
            Simulation::import_cpp_with_rng(&model, &alternate, dir.join("rng_state")).is_err()
        );
        exchanged.step().unwrap();
        assert_eq!(exchanged.links().count(), 0);
        sim.step().unwrap();
        copy.step().unwrap();
        assert_eq!(sim.snapshot(), copy.snapshot());
        assert_eq!(sim.links().count(), 0);
        for (i, line) in sim.snapshot().lines().skip(3).take(2).enumerate() {
            let row: Vec<_> = line.split_whitespace().collect();
            for j in 0..2 {
                assert_eq!(
                    row[row.len() - 2 + j],
                    if switched.particle.0 == i as u64 && target == j {
                        "1"
                    } else {
                        "0"
                    }
                );
            }
        }
        fs::write(
            tmp.input(),
            input.replace("rxnLabel = activate", "rxnLabel = missing"),
        )
        .unwrap();
        assert!(Model::load(tmp.input()).is_err());
    }
}

#[test]
fn free_switch_does_not_cancel_another_members_rigid_proposal() {
    let tmp = Temp::case("homoTrimer");
    let mol = tmp.0.join("A.mol");
    fs::write(
        &mol,
        fs::read_to_string(&mol).unwrap() + "\nstate = c~U~P\nstate = q~U~P\n",
    )
    .unwrap();
    let base = Path::new("tests/fixtures/sites/homoTrimer-cycle.inp");
    let source = fs::read_to_string(base)
        .unwrap()
        .replace(
            "A(c) + A(q) <-> A(c!1).A(q!1)",
            "A(c~U) + A(q~U) <-> A(c~U!1).A(q~U!1)",
        )
        .replace("offRatekb = 1000000000.0", "offRatekb = 0")
        .replace("A : 2", "A : 2(c~U,q~U)");
    for site in ["c", "q"] {
        fs::write(
            tmp.input(),
            source.replace(
                "end reactions",
                &format!("A({site}~U) -> A({site}~P)\n    rate = 1e6\nend reactions"),
            ),
        )
        .unwrap();
        let model = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut sim =
            Simulation::with_coordinates(&model, 123, base.with_extension("txt")).unwrap();
        let dir = tmp.0.join(site);
        sim.run_to(5, &dir).unwrap();
        assert_eq!(sim.links().count(), 1);
        let xyz = fs::read_to_string(dir.join("trajectory.xyz")).unwrap();
        // PBS 316506, both orientations change on the fifth step.
        assert_eq!(
            xyz.lines()
                .nth(42)
                .unwrap()
                .split_whitespace()
                .collect::<Vec<_>>(),
            ["A", "-5.717403", "1.428742", "-1.093144"]
        );
    }
}

#[test]
fn two_site_sources_and_state_selective_free_removal() {
    let tmp = Temp::case("homoTrimer");
    let file = tmp.0.join("A.mol");
    fs::write(
        &file,
        fs::read_to_string(&file).unwrap() + "\nstate = c~U~P\nstate = q~U~P\n",
    )
    .unwrap();
    let base = fs::read_to_string("tests/fixtures/sites/homoTrimer-cycle.inp")
        .unwrap()
        .replace("A : 2", "A : 2(c~U,q~U)")
        .replace("A(c)", "A(c~U)")
        .replace("A(c!1)", "A(c~U!1)")
        .replace("A(q)", "A(q~U)")
        .replace("A(q!1)", "A(q~U!1)");
    for (changes,empty) in [
        ("A(q~U,c~P) -> 0\n rate = 1e10\n A(c~U) -> A(c~P)\n rate = 1e10",true),
        ("0 -> A(q~U,c~P)\n rate = 0.45\n A(c~U,q~U) -> 0\n rate = 1e10\n A(q~U) -> A(q~P)\n rate = 1e6",false),
    ]{
        fs::write(tmp.input(),base.replace("end reactions",&format!("{changes}\nend reactions"))).unwrap();
        let model=Model::load(tmp.input()).unwrap();
        let mut sim=Simulation::new(&model,123).unwrap();
        for step in 1..=10{
            sim.step().unwrap();
            let snapshot=sim.snapshot();
            fs::write(tmp.0.join("saved"),&snapshot).unwrap();
            let mut copy=Simulation::restore(&model,tmp.0.join("saved")).unwrap();
            assert_eq!(copy.snapshot(),snapshot);
            if step<10{
                let mut expected=sim.clone();
                expected.step().unwrap();
                copy.step().unwrap();
                assert_eq!(copy.snapshot(),expected.snapshot());
            }
            if empty{assert_eq!(sim.population(),if step==1{2}else{0});}
            else{assert!(sim.particle_ids().all(|id|id.0>=2));}
        }
        if !empty{assert!(sim.population()>2);}
    }
    for invalid in ["0 -> A(c~U)", "A(c~P,c~P) -> 0", "0 -> A(c~R,q~U)"] {
        fs::write(
            tmp.input(),
            base.replace(
                "end reactions",
                &format!("{invalid}\nrate=1\nend reactions"),
            ),
        )
        .unwrap();
        assert!(Model::load(tmp.input()).is_err());
    }
}

#[test]
fn dimer_release_orders_the_two_site_removal_pool() {
    let tmp = Temp::case("homoTrimer");
    let mol = tmp.0.join("A.mol");
    fs::write(
        &mol,
        fs::read_to_string(&mol).unwrap() + "\nstate = c~U~P\nstate = q~U~P\n",
    )
    .unwrap();
    let input = fs::read_to_string("tests/fixtures/sites/homoTrimer-cycle.inp")
        .unwrap()
        .replace("A : 2", "A : 2(c~U,q~U)")
        .replace("A(c)", "A(c~U)")
        .replace("A(c!1)", "A(c~U!1)")
        .replace("A(q)", "A(q~U)")
        .replace("A(q!1)", "A(q~U!1)")
        .replace(
            "end reactions",
            "A(c~U) -> A(c~P)\n rate = 0\n A(c~U,q~U) -> 0\n rate = 2e5\nend reactions",
        );
    fs::write(tmp.input(), input).unwrap();
    let model = Model::load(tmp.input())
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let mut run =
        Simulation::with_coordinates(&model, 832, "tests/fixtures/sites/homoTrimer-cycle.txt")
            .unwrap();
    run.step().unwrap();
    assert_eq!(run.complex_count(), 1);
    run.step().unwrap();
    let snapshot = run.snapshot();
    assert!(snapshot.starts_with("NERDSS-RS 24 "));
    assert!(snapshot.ends_with("2\n1\n0\n"));
    let exchange = tmp.0.join("ordered");
    run.clone().run_to_with_cpp(2, &exchange).unwrap();
    let mut serial = Simulation::import_cpp_with_rng(
        &model,
        exchange.join("restart.dat"),
        exchange.join("rng_state"),
    )
    .unwrap();
    assert!(serial.snapshot().ends_with("2\n1\n0\n"));
    fs::write(tmp.0.join("saved"), snapshot).unwrap();
    let mut resumed = Simulation::restore(&model, tmp.0.join("saved")).unwrap();
    for _ in 2..10 {
        run.step().unwrap();
        resumed.step().unwrap();
        serial.step().unwrap();
        let (a, b) = (serial.snapshot(), run.snapshot());
        // Serial restart stores absolute site coordinates. Recovering an
        // offset by subtraction can change its final decimal places.
        assert!(a.lines().skip(1).take(2).eq(b.lines().skip(1).take(2)));
        assert!(a.lines().skip(4).eq(b.lines().skip(4)));
        assert_eq!(serial.population(), 1);
        assert!(serial.particle_ids().eq(run.particle_ids()));
        let particle = |s: &str| {
            s.lines()
                .nth(3)
                .unwrap()
                .split_whitespace()
                .map(|t| t.parse::<f64>().unwrap())
                .collect::<Vec<_>>()
        };
        let (x, y) = (particle(&a), particle(&b));
        assert_eq!(x.len(), y.len());
        assert!(x.iter().zip(y).all(|(x, y)| (x - y).abs() < 1e-12));
        assert_eq!(resumed.snapshot(), run.snapshot());
    }
    let (_, center) = run.particle_centers().next().unwrap();
    assert_eq!(run.population(), 1);
    assert!((center[0] + 3.772534).abs() < 0.000001);

    // Seed 123 releases the initial bond before sampling births on step 2.
    let source = fs::read_to_string(tmp.input())
        .unwrap()
        .replace("A(c~U,q~U) -> 0", "0 -> A(c~U,q~U)")
        .replace("rate = 2e5", "rate = 0.2");
    fs::write(tmp.input(), source).unwrap();
    let model = Model::load(tmp.input())
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let mut sim =
        Simulation::with_coordinates(&model, 123, "tests/fixtures/sites/homoTrimer-cycle.txt")
            .unwrap();
    sim.step().unwrap();
    assert_eq!((sim.population(), sim.complex_count()), (4, 3));
    sim.step().unwrap();
    assert_eq!((sim.population(), sim.complex_count()), (4, 4));
}

#[test]
fn shared_state_labels_count_repeated_transitions_across_both_restarts() {
    let tmp = Temp::case("homoTrimer");
    fs::copy("tests/fixtures/site_switch/A.mol", tmp.0.join("A.mol")).unwrap();
    let input = fs::read_to_string("tests/fixtures/site_switch/order.inp")
        .unwrap()
        .replace(
            "A(y~U) -> A(y~P)",
            "A(x~U) -> A(x~P)\n    observeLabel = visits",
        )
        .replace(
            "A(x~U) -> A(x~P)\n    rate",
            "A(x~P) -> A(x~U)\n    observeLabel = visits\n    rate",
        );
    fs::write(tmp.input(), input).unwrap();
    let model = Model::load(tmp.input()).unwrap();
    let run = |end, name: &str| {
        let mut s = Simulation::new(&model, 17).unwrap();
        s.run_to_with_cpp(end, tmp.0.join(name)).unwrap();
        s
    };
    let full = run(10, "full");
    run(3, "first");
    let dir = tmp.0.join("first");
    let mut native = Simulation::restore(&model, dir.join("restart.rsdat")).unwrap();
    assert!(native.snapshot().starts_with("NERDSS-RS 25 "));
    let mut imported =
        Simulation::import_cpp_with_rng(&model, dir.join("restart.dat"), dir.join("rng_state"))
            .unwrap();
    for (s, name) in [(&mut native, "native"), (&mut imported, "import")] {
        s.run_to_with_cpp(10, tmp.0.join(name)).unwrap();
        let table = fs::read_to_string(tmp.0.join(name).join("observables_time.dat")).unwrap();
        assert_eq!(table.lines().next(), Some("Time (s),visits"));
        assert!(table
            .lines()
            .skip(1)
            .map(|r| r.split(',').nth(1).unwrap().parse::<usize>().unwrap())
            .eq(3..=10));
    }
    assert_eq!(native.snapshot(), full.snapshot());
}
