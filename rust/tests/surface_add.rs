mod common;
use common::Temp;
use nerdss_rs::{Model, Simulation};
use std::{fs, path::PathBuf};

fn prepare(sphere: bool) -> (Temp, Vec<PathBuf>) {
    let (folder, source) = if sphere {
        ("testAdd/sphere/1", "sphere_rod/small-capture")
    } else {
        ("testAdd/box", "add/occupied-before")
    };
    let tmp = Temp::case(folder);
    let base = PathBuf::from("tests/fixtures").join(source);
    fs::copy(base.with_extension("inp"), tmp.input()).unwrap();
    fs::copy(base.with_extension("txt"), tmp.0.join("start.txt")).unwrap();
    let template = fs::read_to_string(tmp.0.join("B.mol")).unwrap();
    let file = include_str!("fixtures/add/occupied-after.inp");
    let mut paths = vec![];
    for (i, name) in ["B", "C", "D"].iter().enumerate() {
        fs::write(
            tmp.0.join(format!("{name}.mol")),
            template.replace("Name    = B", &format!("Name    = {name}")),
        )
        .unwrap();
        let mut extra = file
            .replace("nItr = 21", &format!("nItr = {}", 21 + 10 * i))
            .replace("B : 1", &format!("{name} : {}", i + 1))
            .replace("B(", &format!("{name}("));
        if i == 1 {
            extra = extra.replace("A(a", "B(b");
        }
        if i == 2 {
            let pair = extra
                .split_once("### A+B")
                .unwrap()
                .1
                .split_once("### B+M")
                .unwrap()
                .0;
            extra = extra.replace("### B+M", &format!("{}### B+M", pair.replace("A(a", "C(b")));
        }
        let path = tmp.0.join(format!("{name}.inp"));
        fs::write(&path, extra).unwrap();
        paths.push(path);
    }
    (tmp, paths)
}

fn start(tmp: &Temp) -> PathBuf {
    let base = Model::load(tmp.input()).unwrap();
    let mut sim = Simulation::with_coordinates(&base, 123, tmp.0.join("start.txt")).unwrap();
    advance(&mut sim, 10);
    assert_eq!((sim.population(), sim.surface_bound()), (1, 1));
    let path = tmp.0.join("parent");
    fs::write(&path, sim.snapshot()).unwrap();
    path
}

fn advance(sim: &mut Simulation<'_>, to: u64) {
    while sim.iteration() < to {
        sim.step().unwrap();
    }
}

fn prefix(tmp: &Temp, additions: &[PathBuf], serial: bool, cells: bool) -> Model {
    let mut model = Model::load_with_additions(tmp.input(), additions).unwrap();
    if serial {
        model = model.with_serial_add().unwrap();
    }
    if cells {
        model = model.with_serial_neighbors().unwrap();
    }
    model
}

#[test]
fn box_and_sphere_restore_every_occupied_prefix_once() {
    for sphere in [false, true] {
        let (tmp, additions) = prepare(sphere);
        let path = start(&tmp);
        for serial in [false, true] {
            for cells in [false, true] {
                let all = prefix(&tmp, &additions, serial, cells);
                let mut direct = Simulation::restore(&all, &path).unwrap();
                assert_eq!(direct.iteration(), 10);
                assert_eq!(
                    (
                        direct.population(),
                        direct.surface_bound(),
                        direct.association_count()
                    ),
                    (7, 1, 1)
                );
                let expected = direct.snapshot();
                assert!(expected.starts_with("NERDSS-RS 11 "));
                advance(&mut direct, 14);
                for n in 1..=3 {
                    let model = prefix(&tmp, &additions[..n], serial, cells);
                    let partial = Simulation::restore(&model, &path).unwrap();
                    assert_eq!(partial.population(), [2, 4, 7][n - 1]);
                    let restart = tmp.0.join("prefix");
                    fs::write(&restart, partial.snapshot()).unwrap();
                    let mut restored = Simulation::restore(&all, &restart).unwrap();
                    assert_eq!(restored.snapshot(), expected);
                    advance(&mut restored, 14);
                    assert_eq!(restored.snapshot(), direct.snapshot());
                    let changed = prefix(&tmp, &additions, !serial, cells);
                    assert!(Simulation::restore(&changed, &restart).is_err());
                }
            }
        }
    }
}

#[test]
fn staggered_surface_additions_preserve_pose_history_and_schedule() {
    for sphere in [false, true] {
        let (tmp, additions) = prepare(sphere);
        let path = start(&tmp);
        tmp.replace("C.inp", "nItr = 31", "timeWrite = 2");
        tmp.replace("D.inp", "nItr = 41", "nItr = 41\n    trajWrite = 3");
        for serial in [false, true] {
            let mut previous = fs::read_to_string(&path).unwrap();
            for (i, end) in [13, 15, 21].into_iter().enumerate() {
                let model = prefix(&tmp, &additions[..=i], serial, true);
                assert_eq!(model.last_iteration(), [20, 20, 40][i]);
                let file = tmp.0.join("staggered");
                fs::write(&file, &previous).unwrap();
                let mut restored = Simulation::restore(&model, &file).unwrap();
                let old = [1, 2, 4][i];
                let now = restored.snapshot();
                assert!(previous
                    .lines()
                    .skip(3)
                    .take(old)
                    .eq(now.lines().skip(3).take(old)));
                assert_eq!(restored.surface_bound(), 1);
                assert_eq!(restored.association_count(), 1);
                advance(&mut restored, end - 1);
                fs::write(&file, restored.snapshot()).unwrap();
                let mut split = Simulation::restore(&model, &file).unwrap();
                restored.step().unwrap();
                split.step().unwrap();
                assert_eq!(restored.snapshot(), split.snapshot());
                previous = split.snapshot();
            }
        }
    }
}

fn merge(tmp: &Temp, additions: &[PathBuf]) {
    let mut combined = fs::read_to_string(tmp.input()).unwrap();
    for path in additions {
        let text = fs::read_to_string(path).unwrap();
        for block in ["molecules", "reactions"] {
            let end = format!("end {block}");
            let body = text
                .split_once(&format!("start {block}"))
                .unwrap()
                .1
                .split_once(&end)
                .unwrap()
                .0;
            combined = combined.replace(&end, &format!("{body}{end}"));
        }
    }
    fs::write(tmp.input(), combined).unwrap();
}

const CLOSE: &str = "ATOM      1 COM    A     1       0.000   0.000   0.000\nATOM      2 COM    B     2       1.250   0.000   0.000\n";

#[test]
fn fresh_multi_rod_parent_can_add_another_competitor() {
    for sphere in [false, true] {
        let (tmp, additions) = prepare(sphere);
        merge(&tmp, &additions[..2]);
        let model = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        advance(&mut sim, 3);
        let base = sim.snapshot();
        assert!(base.starts_with("NERDSS-RS 10 "));
        let file = tmp.0.join("combined");
        fs::write(&file, &base).unwrap();
        let full = prefix(&tmp, &additions[2..], false, true);
        let mut restored = Simulation::restore(&full, &file).unwrap();
        assert_eq!((sim.population(), restored.population()), (4, 7));
        assert!(base
            .lines()
            .skip(3)
            .take(4)
            .eq(restored.snapshot().lines().skip(3).take(4)));
        advance(&mut restored, 6);
        fs::write(&file, restored.snapshot()).unwrap();
        assert_eq!(
            Simulation::restore(&full, file).unwrap().snapshot(),
            restored.snapshot()
        );
    }
}

#[test]
fn reject_missing_anchor_incompatible_rod_and_wrong_prefix() {
    let (tmp, additions) = prepare(false);
    let parent = start(&tmp);
    let first = prefix(&tmp, &additions[..1], false, false);
    let file = tmp.0.join("single");
    fs::write(
        &file,
        Simulation::restore(&first, parent).unwrap().snapshot(),
    )
    .unwrap();
    assert!(Model::load_with_additions(tmp.input(), &additions[1..]).is_err());
    assert!(Model::load_with_additions(tmp.input(), &[&additions[0], &additions[0]]).is_err());
    tmp.replace("B.inp", "nItr = 21", "nItr = 22");
    assert!(Simulation::restore(&prefix(&tmp, &additions, false, false), file).is_err());
    tmp.replace("C.inp", "C(m", "C(b");
    assert!(Model::load_with_additions(tmp.input(), &additions).is_err());
    tmp.replace("C.inp", "C(b) + M(m) <-> C(b!1)", "C(m) + M(m) <-> C(m!1)");
    assert!(Model::load_with_additions(tmp.input(), &additions).is_ok());
    tmp.replace("C.mol", "-0.1000", "-0.2000");
    assert!(Model::load_with_additions(tmp.input(), &additions).is_err());
}

#[test]
fn cli_repeated_surface_flags_conserve_both_tips_and_reservoir() {
    let (tmp, _) = prepare(false);
    start(&tmp);
    let out = tmp
        .cmd()
        .args([
            "-f",
            "short.inp",
            "-r",
            "parent",
            "-a",
            "B.inp",
            "--add",
            "C.inp",
            "-a",
            "D.inp",
            "--until",
            "15",
            "--out",
            "expanded",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let data = fs::read_to_string(tmp.0.join("expanded/copy_numbers_time.dat")).unwrap();
    for row in data.lines().skip(1) {
        let fields: Vec<usize> = row
            .split(',')
            .skip(1)
            .map(|s| s.trim().parse().unwrap())
            .collect();
        let [m, a, am, b, bm, c, cm, d, dm, ma, ab, mb, bc, mc, ad, cd, md]: [usize; 17] =
            fields.try_into().unwrap();
        assert_eq!(m + ma + mb + mc + md, 11900);
        assert_eq!(
            [
                a + ab + ad,
                am + ma,
                b + ab + bc,
                bm + mb,
                c + bc + cd,
                cm + mc,
                d + ad + cd,
                dm + md
            ],
            [1, 1, 1, 1, 2, 2, 3, 3]
        );
    }
    assert!(data.lines().count() >= 6);
}

#[test]
fn new_competitors_preserve_an_existing_soluble_pair() {
    let (tmp, additions) = prepare(false);
    merge(&tmp, &additions[..1]);
    fs::write(tmp.0.join("pair.txt"), CLOSE).unwrap();
    for (dir, args) in [
        ("pair", vec!["-s", "123", "-c", "pair.txt"]),
        (
            "expanded",
            vec!["-r", "pair/restart.rsdat", "-a", "C.inp", "-a", "D.inp"],
        ),
    ] {
        let out = tmp
            .cmd()
            .args([
                "-f",
                "short.inp",
                "--debug-force-assoc",
                "--until",
                "1",
                "--out",
                dir,
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let data = fs::read_to_string(tmp.0.join(dir).join("copy_numbers_time.dat")).unwrap();
        let mut rows = data.lines();
        let ab = rows
            .next()
            .unwrap()
            .split(',')
            .position(|s| s == "A(a!1).B(b!1)")
            .unwrap();
        assert_eq!(
            rows.next_back().unwrap().split(',').nth(ab),
            Some("1"),
            "{data}"
        );
    }
}

// Serial files store absolute site coordinates. Subtraction on import
// can perturb a short arm by a few units in the last decimal places.
fn compare_serial(actual: &str, expected: &str, population: usize) {
    let lines: Vec<_> = actual.lines().collect();
    assert_eq!(lines.len(), expected.lines().count());
    assert_eq!(lines[0].split_whitespace().nth(1), Some("11"));
    for (i, (a, b)) in lines.into_iter().zip(expected.lines()).enumerate().skip(1) {
        if (3..3 + population).contains(&i) {
            assert_eq!(a.split_whitespace().count(), b.split_whitespace().count());
            for (j, (x, y)) in a.split_whitespace().zip(b.split_whitespace()).enumerate() {
                if j < 2 {
                    assert_eq!(x, y);
                } else {
                    assert!(
                        (x.parse::<f64>().unwrap() - y.parse::<f64>().unwrap()).abs() < 1e-10,
                        "{x} {y}"
                    );
                }
            }
        } else {
            assert_eq!(a, b);
        }
    }
}

#[test]
fn serial_surface_prefixes_retain_addition_step_and_mode() {
    for sphere in [false, true] {
        let (tmp, additions) = prepare(sphere);
        let parent = start(&tmp);
        let base = Model::load(tmp.input()).unwrap();
        let mut before = Simulation::restore(&base, &parent).unwrap();
        let initial = tmp.0.join("serial-parent");
        before.run_to_with_cpp(10, &initial).unwrap();
        for serial in [false, true] {
            let all = prefix(&tmp, &additions, serial, true);
            let import = |label: &std::path::Path| {
                Simulation::import_cpp_with_rng(
                    &all,
                    label.join("restart.dat"),
                    label.join("rng_state"),
                )
                .unwrap()
            };
            let mut direct = Simulation::restore(&all, &parent).unwrap();
            let mut initial_after = import(&initial);
            advance(&mut direct, 17);
            advance(&mut initial_after, 17);
            let expected = direct.snapshot();
            compare_serial(&initial_after.snapshot(), &expected, 7);
            for i in 1..=3 {
                let model = prefix(&tmp, &additions[..i], serial, true);
                let dir = tmp.0.join(format!("prefix-{serial}-{i}"));
                let mut sim = Simulation::restore(&model, &parent).unwrap();
                sim.run_to_with_cpp(10, &dir).unwrap();
                let mut expanded = import(&dir);
                advance(&mut expanded, 17);
                compare_serial(&expanded.snapshot(), &expected, 7);
                let path = dir.join("restart.dat");
                let original = fs::read_to_string(&path).unwrap();
                let tag = original
                    .lines()
                    .find_map(|s| s.split_once(" SA1 "))
                    .unwrap()
                    .1;
                assert_eq!(tag.split_whitespace().nth(1), Some("10"));
                for replace in [
                    String::new(),
                    " SA1 0 10".into(),
                    format!(" SA1 {} 11", tag.split_whitespace().next().unwrap()),
                ] {
                    fs::write(&path, original.replace(&format!(" SA1 {tag}"), &replace)).unwrap();
                    assert!(Simulation::import_cpp(&all, &path, 1).is_err());
                }
            }
        }
    }
}

#[test]
fn spherical_dummy_can_retain_its_pre_projection_center_after_capture() {
    let (tmp, _) = prepare(true);
    let data = PathBuf::from("tests/fixtures/surface_add");
    fs::copy(data.join("held.inp"), tmp.input()).unwrap();
    let model = Model::load(tmp.input())
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let original = data.join("held3.bin");
    let mut imported =
        Simulation::import_cpp_with_rng(&model, &original, data.join("rng3.bin")).unwrap();
    assert_eq!(imported.surface_bound(), 1);
    let mut fresh = Simulation::new(&model, 17).unwrap();
    for (name, sim) in [("original", &mut imported), ("fresh", &mut fresh)] {
        sim.run_to(10, tmp.0.join(name)).unwrap();
    }
    for name in ["rng_state", "final_coords.xyz"] {
        assert_eq!(
            fs::read(tmp.0.join("original").join(name)).unwrap(),
            fs::read(tmp.0.join("fresh").join(name)).unwrap()
        );
    }
    let text = fs::read_to_string(original).unwrap();
    let center = "24.20442485032419810409 -61.07153244445427020537 21.10450932072356522440";
    assert_eq!(text.matches(center).count(), 1);
    for wrong in [
        "24.21 -61.07153244445427020537 21.10450932072356522440",
        "0 0 0",
        "12.102212425162099 -30.535766222227135 10.552254660361783",
    ] {
        let path = tmp.0.join("invalid");
        fs::write(&path, text.replace(center, wrong)).unwrap();
        assert!(Simulation::import_cpp(&model, path, 17).is_err());
    }
}

const AB: &str = "A(a) + B(b) <-> A(a!1).B(b!1)";
const AM: &str = "A(m) + M(m) <-> A(m!1).M(m!1)";

fn rate_file(tmp: &Temp, name: &str, expression: &str, on: &str, off: &str) -> PathBuf {
    let file = tmp.0.join(name);
    fs::write(&file,format!("start reactions\n    {expression}\n    onRate3Dka = {on}\n    offRatekb = {off}\nend reactions\n")).unwrap();
    file
}

#[test]
fn changing_an_occupied_anchor_preserves_height_then_releases_once() {
    for sphere in [false, true] {
        let (tmp, additions) = prepare(sphere);
        let parent = start(&tmp);
        let stop = rate_file(&tmp, "stop", AM, "0", "0");
        let release = rate_file(&tmp, "release", AM, "0", "1e12");
        let reopen = rate_file(&tmp, "reopen", AM, "1e7", "0");
        let files = [
            &additions[0],
            &stop,
            &additions[1],
            &release,
            &additions[2],
            &reopen,
        ];
        for serial in [false, true] {
            let paths = files.iter().map(|&p| p.clone()).collect::<Vec<_>>();
            let held = prefix(&tmp, &paths[..2], serial, true);
            let mut sim = Simulation::restore(&held, &parent).unwrap();
            assert_eq!((sim.population(), sim.surface_bound()), (2, 1));
            let middle = tmp.0.join(format!("middle-{serial}"));
            sim.run_to_with_cpp(12, &middle).unwrap();
            assert_eq!((sim.surface_bound(), sim.association_count()), (1, 1));
            let extended = prefix(&tmp, &paths[..4], serial, true);
            let mut pending = Simulation::restore(&extended, middle.join("restart.rsdat")).unwrap();
            let mut imported = Simulation::import_cpp_with_rng(
                &extended,
                middle.join("restart.dat"),
                middle.join("rng_state"),
            )
            .unwrap();
            assert_eq!((pending.population(), pending.surface_bound()), (4, 1));
            let queued = tmp.0.join("queued");
            fs::write(&queued, pending.snapshot()).unwrap();
            let mut split = Simulation::restore(&extended, queued).unwrap();
            pending.step().unwrap();
            imported.step().unwrap();
            split.step().unwrap();
            assert_eq!(pending.surface_bound(), 0);
            assert_eq!(pending.snapshot(), split.snapshot());
            compare_serial(&imported.snapshot(), &pending.snapshot(), 4);
            let next = tmp.0.join("next");
            fs::write(&next, pending.snapshot()).unwrap();
            let final_model = prefix(&tmp, &paths, serial, true);
            let mut restored = Simulation::restore(&final_model, next).unwrap();
            assert_eq!((restored.population(), restored.surface_bound()), (7, 0));
            advance(&mut restored, 16);
        }
    }
}

#[test]
fn surface_contact_carries_its_old_kernel_across_an_edit_and_addition() {
    let (tmp, additions) = prepare(true);
    merge(&tmp, &additions[..1]);
    let coords = tmp.0.join("close");
    fs::write(&coords, CLOSE).unwrap();
    let original = prefix(&tmp, &[], false, true);
    let mut initial = Simulation::with_coordinates(&original, 123, coords).unwrap();
    let first = tmp.0.join("first");
    initial.run_to_with_cpp(1, &first).unwrap();
    assert_eq!(initial.links().count(), 0);
    let change = rate_file(&tmp, "new.inp", AB, "100", "2");
    let stop = rate_file(&tmp, "off.inp", AB, "0", "0");
    let again = rate_file(&tmp, "again.inp", AB, "10", "1");
    for (name, edit, version) in [("keep", change, "40"), ("stop", stop, "10")] {
        let list = [
            edit,
            additions[1].clone(),
            again.clone(),
            additions[2].clone(),
        ];
        let one = prefix(&tmp, &list[..1], false, true);
        assert!(Model::load_with_additions(tmp.input(), &list[..1])
            .unwrap()
            .with_serial_add()
            .is_err());
        let mut updated = Simulation::restore(&one, first.join("restart.rsdat")).unwrap();
        assert_eq!(updated.snapshot().split_whitespace().nth(1), Some(version));
        let out = tmp.0.join(name);
        updated.run_to_with_cpp(1, &out).unwrap();
        let full = prefix(&tmp, &list, false, true);
        let mut direct = Simulation::restore(&full, first.join("restart.rsdat")).unwrap();
        let mut cut = Simulation::restore(&full, out.join("restart.rsdat")).unwrap();
        let mut serial =
            Simulation::import_cpp_with_rng(&full, out.join("restart.dat"), out.join("rng_state"))
                .unwrap();
        let mut from_base = Simulation::import_cpp_with_rng(
            &full,
            first.join("restart.dat"),
            first.join("rng_state"),
        )
        .unwrap();
        assert_eq!(direct.snapshot(), cut.snapshot());
        assert_eq!(
            direct.snapshot().split_whitespace().nth(1),
            Some(if version == "40" { "40" } else { "11" })
        );
        let all = tmp.0.join(format!("{name}-all"));
        cut.run_to_with_cpp(1, &all).unwrap();
        let mut pending = Simulation::restore(&full, all.join("restart.rsdat")).unwrap();
        let mut roundtrip =
            Simulation::import_cpp_with_rng(&full, all.join("restart.dat"), all.join("rng_state"))
                .unwrap();
        for sim in [
            &mut direct,
            &mut cut,
            &mut serial,
            &mut from_base,
            &mut pending,
            &mut roundtrip,
        ] {
            advance(sim, 6);
        }
        assert_eq!(direct.snapshot(), pending.snapshot());
        assert_eq!(direct.snapshot(), cut.snapshot());
        for sim in [serial, from_base, roundtrip] {
            compare_serial(&sim.snapshot(), &direct.snapshot(), 7);
        }
    }
}
