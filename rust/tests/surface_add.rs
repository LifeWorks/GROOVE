#[path = "surface_add/batch.rs"]
mod batch;
#[path = "surface_add/capacity.rs"]
mod capacity;
mod common;
#[path = "surface_add/single.rs"]
mod single;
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
                assert!(expected.starts_with(if cells {
                    "NERDSS-RS 41 "
                } else {
                    "NERDSS-RS 11 "
                }));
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
    merge_into(&tmp.input(), additions);
}

fn merge_into(destination: &std::path::Path, additions: &[PathBuf]) {
    let mut combined = fs::read_to_string(destination).unwrap();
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
    fs::write(destination, combined).unwrap();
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
        assert!(base.starts_with("NERDSS-RS 41 "));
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
    batch::combine(&tmp, &additions[1..]);
    for (dir, args) in [
        ("pair", vec!["-s", "123", "-c", "pair.txt"]),
        (
            "batched",
            vec!["-r", "pair/restart.rsdat", "-a", "batch.inp"],
        ),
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
    assert_eq!(
        lines[0].split_whitespace().nth(1),
        expected.split_whitespace().nth(1)
    );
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
fn add_an_independent_soluble_pair_to_three_resident_rods() {
    let (tmp, mut files) = prepare(false);
    let parent = start(&tmp);
    files.truncate(2);
    let base = prefix(&tmp, &files, false, true);
    let mut initial = Simulation::restore(&base, parent).unwrap();
    let before = tmp.0.join("before");
    initial.run_to_with_cpp(10, &before).unwrap();
    assert_eq!((initial.population(), initial.surface_bound()), (4, 1));
    let pair = include_str!("fixtures/add/occupied-after.inp")
        .split_once("### A+B")
        .unwrap()
        .1
        .split_once("### B+M")
        .unwrap()
        .0
        .replace("B(", "C(");
    let ac = tmp.0.join("ac.inp");
    fs::write(&ac, format!("start reactions\n{pair}end reactions\n")).unwrap();
    files.push(ac.clone());
    let edited = prefix(&tmp, &files, false, true);
    let mut immediate = Simulation::restore(&edited, before.join("restart.rsdat")).unwrap();
    assert!(immediate.typed_centers().eq(initial.typed_centers()));
    assert!(immediate.links().eq(initial.links()));
    assert_eq!(immediate.surface_bound(), initial.surface_bound());
    assert_eq!(immediate.surface_free(), initial.surface_free());
    let cut = tmp.0.join("after");
    immediate.run_to_with_cpp(10, &cut).unwrap();
    assert_eq!(
        fs::read(before.join("rng_state")).unwrap(),
        fs::read(cut.join("rng_state")).unwrap()
    );
    let restore = Simulation::restore(&edited, cut.join("restart.rsdat")).unwrap();
    assert!(restore.snapshot() == immediate.snapshot());
    let stop = rate_file(&tmp, "stop", "A(a) + C(b) <-> A(a!1).C(b!1)", "0", "0");
    files.push(stop);
    let model = prefix(&tmp, &files, false, true);
    let mut direct = Simulation::restore(&model, before.join("restart.rsdat")).unwrap();
    advance(&mut direct, 14);
    for path in [&before, &cut] {
        let mut native = Simulation::restore(&model, path.join("restart.rsdat")).unwrap();
        let mut serial = Simulation::import_cpp_with_rng(
            &model,
            path.join("restart.dat"),
            path.join("rng_state"),
        )
        .unwrap();
        advance(&mut native, 14);
        advance(&mut serial, 14);
        assert!(native.snapshot() == direct.snapshot());
        compare_serial(&serial.snapshot(), &direct.snapshot(), 4);
    }
    files.push(ac);
    assert!(Model::load_with_additions(tmp.input(), &files).is_err());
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

fn spherical_neighbors() -> Temp {
    let (tmp, additions) = prepare(true);
    merge(&tmp, &additions[..1]);
    tmp.replace("short.inp", "onRate3DMacro = 2.0", "onRate3Dka = 1e7");
    tmp.replace("short.inp", "offRateMacro = 1.0", "offRatekb = 0");
    let path = tmp.0.join("start.txt");
    let first = fs::read_to_string(&path).unwrap();
    fs::write(
        path,
        format!(
            "{}\nATOM      2 COM    B     2      41.340  55.120   2.100\n",
            first.trim_end()
        ),
    )
    .unwrap();
    tmp
}

#[test]
fn implicit_cluster_switch_and_resume_use_the_same_surface_policy() {
    for sphere in [false, true] {
        let tmp = if sphere {
            spherical_neighbors()
        } else {
            let (tmp, additions) = prepare(false);
            merge(&tmp, &additions[..1]);
            tmp.replace("short.inp", "onRate3DMacro = 2.0", "onRate3Dka = 1e7");
            tmp.replace("short.inp", "offRateMacro = 1.0", "offRatekb = 0");
            tmp.replace(
                "start.txt",
                "-374.972",
                "-374.972\nATOM      2 COM    B     2       1.429   0.057-374.972",
            );
            tmp
        };
        let disabled = prefix(&tmp, &[], false, true);
        tmp.replace(
            "short.inp",
            "start parameters",
            "start parameters\n clusterOverlapCheck = true",
        );
        for cells in [false, true] {
            let model = prefix(&tmp, &[], false, cells);
            let mut sim =
                Simulation::with_coordinates(&model, 832, tmp.0.join("start.txt")).unwrap();
            let dir = tmp.0.join(format!("cluster-{cells}"));
            sim.run_to_with_cpp(3, &dir).unwrap();
            assert_eq!(sim.surface_bound(), 2);
            let mut restored = Simulation::restore(&model, dir.join("restart.rsdat")).unwrap();
            let mut imported = Simulation::import_cpp_with_rng(
                &model,
                dir.join("restart.dat"),
                dir.join("rng_state"),
            )
            .unwrap();
            let direct = dir.join("direct");
            let returned = dir.join("returned");
            sim.run_to_with_cpp(10, &direct).unwrap();
            imported.run_to_with_cpp(10, &returned).unwrap();
            advance(&mut restored, 10);
            assert_eq!(sim.snapshot(), restored.snapshot());
            // Serial absolute coordinates round the inferred leg offsets
            // and the next encounter distance. Check all observable frames.
            for file in [
                "copy_numbers_time.dat",
                "trajectory.xyz",
                "final_coords.xyz",
                "rng_state",
            ] {
                assert_eq!(
                    fs::read(direct.join(file)).unwrap(),
                    fs::read(returned.join(file)).unwrap()
                );
            }
            assert!(Simulation::restore(&disabled, dir.join("restart.rsdat")).is_err());
            assert!(Simulation::import_cpp_with_rng(
                &disabled,
                dir.join("restart.dat"),
                dir.join("rng_state")
            )
            .is_err());
        }
    }
}

fn spherical_ring(n: usize) -> Temp {
    let tmp = spherical_neighbors();
    tmp.replace(
        "short.inp",
        "start parameters",
        "start parameters\n clusterOverlapCheck = true",
    );
    tmp.replace("short.inp", "B : 1", &format!("B : {n}"));
    tmp.replace("short.inp", "M : 3300", "M : 3800");
    tmp.replace("short.inp", "onRate3DMacro = 0.05", "onRate3Dka = 0");
    tmp.replace("short.inp", "offRateMacro = 1 #", "offRatekb = 0 #");
    fs::copy(
        format!("tests/fixtures/surface_add/ring{n}.txt"),
        tmp.0.join("start.txt"),
    )
    .unwrap();
    tmp
}

#[test]
fn spherical_cluster_keeps_pair_count_and_soluble_draw_order() {
    // PBS 317622. #186 has all rods attached at step 2. #188 still
    // has two soluble rods which participate in the cluster retries.
    for (n, seed, bound, cursors) in [
        (16, 61, [16, 17, 17, 17], [302, 542, 213, 570]),
        (20, 99, [18, 19, 20, 20], [387, 215, 434, 412]),
    ] {
        let tmp = spherical_ring(n);
        let model = prefix(&tmp, &[], false, true);
        let mut sim = Simulation::with_coordinates(&model, seed, tmp.0.join("start.txt")).unwrap();
        for (k, step) in [1, 2, 3, 10].into_iter().enumerate() {
            let out = tmp.0.join(step.to_string());
            sim.run_to_with_cpp(step, &out).unwrap();
            assert_eq!(sim.surface_bound(), bound[k]);
            assert_eq!(sim.links().count(), 0);
            let state = fs::read(out.join("rng_state")).unwrap();
            assert_eq!(
                u32::from_le_bytes(state[4992..4996].try_into().unwrap()),
                cursors[k]
            );
        }
        let mut restored = Simulation::restore(&model, tmp.0.join("1/restart.rsdat")).unwrap();
        advance(&mut restored, 10);
        assert_eq!(restored.snapshot(), sim.snapshot());
    }
}

#[test]
fn surface_density_and_substep_threshold_use_the_selected_policy() {
    // PBS 317624. The equator case has a draw between the initial
    // and depleted probabilities. The polar rings have exactly 30
    // and 31 distinct contacts on the first mobile step.
    for (n, seed, native, serial) in [(29, 61, 81, 340), (30, 23, 198, 198), (31, 23, 305, 201)] {
        let tmp = spherical_ring(n);
        tmp.replace("M.mol", "[0.5,0.5,0]", "[3.0,3.0,0]");
        for (cells, cursor) in [(false, native), (true, serial)] {
            let model = prefix(&tmp, &[], false, cells);
            let mut sim =
                Simulation::with_coordinates(&model, seed, tmp.0.join("start.txt")).unwrap();
            sim.step().unwrap();
            let held = n + 1 - usize::from(n == 29 && !cells);
            assert_eq!(sim.surface_bound(), held);
            assert_eq!(sim.surface_free(), Some(3800 - held));
            let dir = tmp.0.join(format!("second-{cells}"));
            sim.run_to_with_cpp(2, &dir).unwrap();
            assert_eq!(sim.surface_bound(), n + 1);
            let state = fs::read(dir.join("rng_state")).unwrap();
            assert_eq!(
                u32::from_le_bytes(state[4992..4996].try_into().unwrap()),
                cursor
            );
        }
    }
}

#[test]
fn serial_sphere_uses_an_arc_for_the_contact_search_only() {
    // At step 5 the tip chord to molecule 29 is 6.26569. Its arc is
    // 6.2678, just outside the 6.26631 nm search distance (#190).
    let tmp = spherical_ring(32);
    tmp.replace("M.mol", "[0.5,0.5,0]", "[3.0,3.0,0]");
    let model = prefix(&tmp, &[], false, true);
    let mut sim = Simulation::with_coordinates(&model, 61, tmp.0.join("start.txt")).unwrap();
    let cut = tmp.0.join("five");
    sim.run_to_with_cpp(5, &cut).unwrap();
    let mut imported =
        Simulation::import_cpp_with_rng(&model, cut.join("restart.dat"), cut.join("rng_state"))
            .unwrap();
    for (name, replay) in [("direct", &mut sim), ("replay", &mut imported)] {
        let dir = tmp.0.join(name);
        replay.run_to_with_cpp(6, &dir).unwrap();
        assert_eq!(replay.surface_bound(), 33);
        let state = fs::read(dir.join("rng_state")).unwrap();
        assert_eq!(
            u32::from_le_bytes(state[4992..4996].try_into().unwrap()),
            624
        );
    }
}

#[test]
fn spherical_cluster_reverts_capture_after_failed_pair_fallback() {
    // #187 commits a 0.184 nm free-tip separation in the reference.
    // Preserve the valid positions and the fifteen prior captures.
    let tmp = spherical_ring(15);
    let model = prefix(&tmp, &[], false, true);
    let mut sim = Simulation::with_coordinates(&model, 23, tmp.0.join("start.txt")).unwrap();
    sim.step().unwrap();
    let before: Vec<_> = sim.particle_centers().collect();
    let out = tmp.0.join("two");
    sim.run_to_with_cpp(2, &out).unwrap();
    assert_eq!(sim.surface_bound(), 15);
    assert_eq!(sim.association_count(), 15);
    assert_eq!(sim.particle_centers().collect::<Vec<_>>(), before);
    let mut resumed = Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
    resumed.step().unwrap();
    assert_eq!(resumed.surface_bound(), 16);
}

#[test]
fn spherical_retry_draws_one_rotation_per_bound_body() {
    let tmp = spherical_neighbors();
    let model = prefix(&tmp, &[], false, true);
    let mut sim = Simulation::with_coordinates(&model, 832, tmp.0.join("start.txt")).unwrap();
    let path = tmp.0.join("step8");
    sim.run_to_with_cpp(8, &path).unwrap();
    let mut split = Simulation::restore(&model, path.join("restart.rsdat")).unwrap();
    let mut serial =
        Simulation::import_cpp_with_rng(&model, path.join("restart.dat"), path.join("rng_state"))
            .unwrap();
    for (name, s) in [
        ("direct", &mut sim),
        ("split", &mut split),
        ("serial", &mut serial),
    ] {
        let dir = tmp.0.join(name);
        s.run_to_with_cpp(9, &dir).unwrap();
        assert_eq!((s.surface_bound(), s.links().count()), (2, 0));
        let rng = fs::read(dir.join("rng_state")).unwrap();
        assert_eq!(u32::from_le_bytes(rng[4992..4996].try_into().unwrap()), 342);
        let xyz = fs::read_to_string(dir.join("final_coords.xyz")).unwrap();
        assert!(xyz.contains("43.272066    54.892514     0.592757"));
        assert!(xyz.contains("41.963422    55.890389     1.160200"));
    }
    assert_eq!(sim.snapshot(), split.snapshot());
}

#[test]
fn original_planar_join_restores_exact_sigma_without_translating_the_pair() {
    let (tmp, additions) = prepare(false);
    merge(&tmp, &additions[..1]);
    tmp.replace("short.inp", "onRate3DMacro = 2.0", "onRate3Dka = 1e7");
    tmp.replace("short.inp", "offRateMacro = 1.0", "offRatekb = 0");
    let paths = [
        rate_file(&tmp, "change", AB, "1", "0"),
        rate_file(&tmp, "active", AB, "10", "0"),
    ];
    let model = prefix(&tmp, &paths, false, true);
    let base = PathBuf::from("tests/fixtures/surface_add");
    let mut sim =
        Simulation::import_cpp_with_rng(&model, base.join("planar4.bin"), base.join("rng4.bin"))
            .unwrap();
    assert_eq!(
        (sim.iteration(), sim.links().count(), sim.surface_bound()),
        (4, 1, 2)
    );
    let p = sim.particle_centers().map(|(_, p)| p).collect::<Vec<_>>();
    assert!((p[0][0] + p[1][0] - 1.757131868615425).abs() < 1e-12);
    assert!((p[0][1] + p[1][1] + 0.5568016979144208).abs() < 1e-12);
    let saved = sim.snapshot();
    let mut tips = saved.lines().skip(3).take(2).map(|row| {
        let v = row
            .split_whitespace()
            .skip(2)
            .map(|x| x.parse::<f64>().unwrap())
            .collect::<Vec<_>>();
        [v[0] + v[3], v[1] + v[4], v[2] + v[5]]
    });
    let (a, b) = (tips.next().unwrap(), tips.next().unwrap());
    let gap = std::array::from_fn::<_, 3, _>(|k| a[k] - b[k]);
    assert!((gap.into_iter().map(|v| v * v).sum::<f64>().sqrt() - 1.).abs() < 1e-12);
    // A Rust writer has no legacy projection error. It must still pass
    // the ordinary bond check even if its rate table is identical.
    let raw = fs::read_to_string(base.join("planar4.bin")).unwrap();
    let fp = saved.split_whitespace().nth(3).unwrap();
    let line = raw
        .lines()
        .find(|s| s.starts_with("implicitLipidsParams ="))
        .unwrap();
    let marked = tmp.0.join("marked");
    fs::write(&marked, raw.replace(line, &format!("{line} BR1 {fp} {fp}"))).unwrap();
    assert!(
        Simulation::import_cpp_with_rng(&model, marked, base.join("rng4.bin"))
            .err()
            .unwrap()
            .contains("invalid assembly bond")
    );
    let dir = tmp.0.join("normalized");
    sim.run_to_with_cpp(4, &dir).unwrap();
    let mut cut = Simulation::restore(&model, dir.join("restart.rsdat")).unwrap();
    let mut exchanged =
        Simulation::import_cpp_with_rng(&model, dir.join("restart.dat"), dir.join("rng_state"))
            .unwrap();
    advance(&mut sim, 10);
    advance(&mut cut, 10);
    advance(&mut exchanged, 10);
    assert_eq!(sim.snapshot(), cut.snapshot());
    compare_serial(&sim.snapshot(), &exchanged.snapshot(), 2);
}

#[test]
fn independently_attached_rods_form_a_right_angle_and_keep_both_anchors() {
    for sphere in [false, true] {
        let (tmp, seed, step) = if sphere {
            (spherical_neighbors(), 832, 9)
        } else {
            let (tmp, additions) = prepare(false);
            merge(&tmp, &additions[..1]);
            tmp.replace("short.inp", "onRate3DMacro = 2.0", "onRate3Dka = 1e7");
            tmp.replace("short.inp", "offRateMacro = 1.0", "offRatekb = 0");
            tmp.replace(
                "start.txt",
                "-374.972",
                "-374.972\nATOM      2 COM    B     2       1.429   0.057-374.972",
            );
            (tmp, 1, 4)
        };
        let base = prefix(&tmp, &[], false, true);
        let mut sim = Simulation::with_coordinates(&base, seed, tmp.0.join("start.txt")).unwrap();
        advance(&mut sim, 2);
        assert_eq!(sim.surface_bound(), 2);
        let input = tmp.0.join("parent");
        fs::write(&input, sim.snapshot()).unwrap();
        let paths = [
            rate_file(&tmp, "change", AB, "1", "0"),
            rate_file(&tmp, "active", AB, "10", "0"),
        ];
        let model = prefix(&tmp, &paths, false, true);
        let mut next = Simulation::restore(&model, &input).unwrap();
        advance(&mut next, step - 1);
        assert_eq!(next.links().count(), 0);
        let first = next.particle_centers().next().unwrap().1;
        let dir = tmp.0.join("joined");
        next.run_to_with_cpp(step, &dir).unwrap();
        assert_eq!((next.surface_bound(), next.links().count()), (2, 1));
        let pair = next.particle_centers().map(|(_, p)| p).collect::<Vec<_>>();
        let norm = |p: [f64; 3]| p.iter().map(|v| v * v).sum::<f64>().sqrt();
        let axis = std::array::from_fn(|i| pair[1][i] - pair[0][i]);
        assert!((norm(axis) - 1.).abs() < 1e-10);
        if sphere {
            let height = (70f64.powi(2) - 0.25).sqrt() - 0.1;
            for p in pair {
                assert!((norm(p) - height.hypot(0.5)).abs() < 1e-10);
            }
        } else {
            assert!(axis[2].abs() < 1e-10);
            assert!((pair[0][2] - first[2]).abs() < 1e-10);
        }
        let mut cut = Simulation::restore(&model, dir.join("restart.rsdat")).unwrap();
        let mut serial =
            Simulation::import_cpp_with_rng(&model, dir.join("restart.dat"), dir.join("rng_state"))
                .unwrap();
        advance(&mut next, 10);
        advance(&mut cut, 10);
        advance(&mut serial, 10);
        assert_eq!(next.snapshot(), cut.snapshot());
        compare_serial(&serial.snapshot(), &next.snapshot(), 2);
    }
}

fn rate_file(tmp: &Temp, name: &str, expression: &str, on: &str, off: &str) -> PathBuf {
    let file = tmp.0.join(name);
    fs::write(&file,format!("start reactions\n    {expression}\n    onRate3Dka = {on}\n    offRatekb = {off}\nend reactions\n")).unwrap();
    file
}

#[test]
fn edit_before_first_addition_keeps_the_carrier_and_old_anchor() {
    for sphere in [false, true] {
        let (tmp, additions) = prepare(sphere);
        let parent = start(&tmp);
        let stop = rate_file(&tmp, "stop", AM, "0", "0");
        tmp.replace(
            "stop",
            "start reactions",
            "start parameters\n nItr = 21\nend parameters\nstart reactions",
        );
        let pulse = rate_file(&tmp, "pulse", AM, "0", "1e12");
        let resume = rate_file(&tmp, "again", AM, "1e7", "0");
        let edits = [
            stop,
            pulse,
            resume,
            additions[0].clone(),
            additions[1].clone(),
        ];
        let held = prefix(&tmp, &edits[..1], false, false);
        assert_eq!(held.last_iteration(), 20);
        assert!(Simulation::new(&held, 123).is_err());
        let mut cut = Simulation::restore(&held, &parent).unwrap();
        let saved = fs::read_to_string(&parent).unwrap();
        let version = if sphere { "22" } else { "43" };
        assert_eq!(cut.snapshot().split_whitespace().nth(1), Some(version));
        assert!(cut.snapshot().lines().skip(2).eq(saved.lines().skip(2)));
        let path = tmp.0.join("held");
        cut.run_to_with_cpp(11, &path).unwrap();
        assert_eq!((cut.surface_bound(), cut.association_count()), (1, 1));
        for serial in [false, true] {
            let mut files = vec![edits[0].clone()];
            files.extend_from_slice(&additions[..2]);
            let grown = prefix(&tmp, &files, serial, true);
            let direct = Simulation::restore(&grown, path.join("restart.rsdat")).unwrap();
            let imported = Simulation::import_cpp_with_rng(
                &grown,
                path.join("restart.dat"),
                path.join("rng_state"),
            )
            .unwrap();
            assert_eq!((direct.population(), direct.surface_bound()), (4, 1));
            compare_serial(&imported.snapshot(), &direct.snapshot(), 4);
        }
        let release = prefix(&tmp, &edits[..2], false, false);
        let mut next = Simulation::restore(&release, path.join("restart.rsdat")).unwrap();
        let mut serial = Simulation::import_cpp_with_rng(
            &release,
            path.join("restart.dat"),
            path.join("rng_state"),
        )
        .unwrap();
        let after = tmp.0.join("after");
        next.run_to_with_cpp(12, &after).unwrap();
        serial.step().unwrap();
        assert_eq!((next.surface_bound(), next.association_count()), (0, 1));
        compare_serial(&serial.snapshot(), &next.snapshot(), 1);
        let active = prefix(&tmp, &edits[..3], false, false);
        let mut ready = Simulation::restore(&active, after.join("restart.rsdat")).unwrap();
        assert_eq!((ready.surface_bound(), ready.association_count()), (0, 1));
        let again = tmp.0.join("again-cut");
        ready.run_to_with_cpp(12, &again).unwrap();
        let grown = prefix(&tmp, &edits, true, true);
        let mut direct = Simulation::restore(&grown, after.join("restart.rsdat")).unwrap();
        let mut split = Simulation::restore(&grown, again.join("restart.rsdat")).unwrap();
        let mut imported = Simulation::import_cpp_with_rng(
            &grown,
            again.join("restart.dat"),
            again.join("rng_state"),
        )
        .unwrap();
        assert_eq!(direct.snapshot(), split.snapshot());
        advance(&mut direct, 16);
        advance(&mut split, 16);
        advance(&mut imported, 16);
        assert_eq!(direct.snapshot(), split.snapshot());
        compare_serial(&imported.snapshot(), &direct.snapshot(), 4);
    }
}

#[test]
fn unmarked_initial_surface_uses_the_full_rate_table_and_marked_files_require_their_writer() {
    for sphere in [false, true] {
        let (tmp, _) = prepare(sphere);
        let base = Model::load(tmp.input()).unwrap();
        let mut first = Simulation::with_coordinates(&base, 123, tmp.0.join("start.txt")).unwrap();
        let cut = tmp.0.join("initial");
        first.run_to_with_cpp(1, &cut).unwrap();
        let edit = rate_file(&tmp, "edit", AM, "2.0", "1");
        tmp.replace("edit", "onRate3Dka", "onRate3DMacro");
        tmp.replace("edit", "offRatekb", "offRateMacro");
        let changed = Model::load_with_add(tmp.input(), &edit).unwrap();
        let mut direct = Simulation::restore(&changed, cut.join("restart.rsdat")).unwrap();
        let restored = Simulation::import_cpp_with_rng(
            &changed,
            cut.join("restart.dat"),
            cut.join("rng_state"),
        )
        .unwrap();
        compare_serial(&restored.snapshot(), &direct.snapshot(), 1);
        assert_eq!(direct.surface_bound(), 1);
        let out = tmp.0.join("edited");
        direct.run_to_with_cpp(2, &out).unwrap();
        let text = fs::read_to_string(out.join("restart.dat")).unwrap();
        let fp = direct
            .snapshot()
            .split_whitespace()
            .nth(3)
            .unwrap()
            .to_owned();
        let marker = format!(" BR1 {fp} {fp}");
        assert!(text.contains(&marker));
        for replacement in [format!(" BR1 0 {fp}"), format!(" BR1 {fp} 0")] {
            let file = tmp.0.join("bad");
            fs::write(&file, text.replace(&marker, &replacement)).unwrap();
            assert!(
                Simulation::import_cpp_with_rng(&changed, file, out.join("rng_state")).is_err()
            );
        }
        assert!(Simulation::restore(&base, out.join("restart.rsdat")).is_err());
        assert!(Simulation::import_cpp_with_rng(
            &base,
            out.join("restart.dat"),
            out.join("rng_state")
        )
        .is_err());
        let wrong = rate_file(&tmp, "wrong", AB, "0", "1");
        assert!(Model::load_with_add(tmp.input(), wrong).is_err());
        tmp.replace(
            "edit",
            "start reactions",
            "start parameters\n nItr = 1\nend parameters\nstart reactions",
        );
        let short = Model::load_with_add(tmp.input(), edit).unwrap();
        assert!(Simulation::restore(&short, cut.join("restart.rsdat")).is_err());
    }
}

#[test]
fn held_v8_bodies_resume_at_their_original_height_after_a_rate_change() {
    for (fixture, case, expr) in [
        (
            "implicit",
            "implicit_lipid",
            "B(m) + IL(m) <-> B(m!1).IL(m!1)",
        ),
        ("sphere", "sphere", "A(a) + IL(m) <-> A(a!1).IL(m!1)"),
        ("surface_body", "", AM),
    ] {
        let base = PathBuf::from("tests/fixtures").join(fixture);
        let (tmp, source) = if case.is_empty() {
            let tmp = Temp::new();
            fs::copy(base.join("M.mol"), tmp.0.join("M.mol")).unwrap();
            fs::copy(base.join("rotating-2.mol"), tmp.0.join("A.mol")).unwrap();
            (tmp, base.join("capture"))
        } else {
            (Temp::case(case), base.join("cycle"))
        };
        fs::copy(source.with_extension("inp"), tmp.input()).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let mut start =
            Simulation::with_coordinates(&model, 123, source.with_extension("txt")).unwrap();
        start.step().unwrap();
        assert_eq!(start.surface_bound(), 1);
        let parent = tmp.0.join("parent");
        fs::write(&parent, start.snapshot()).unwrap();
        let edits = [
            rate_file(&tmp, "keep", expr, "10", "0"),
            rate_file(&tmp, "release", expr, "10", "1e12"),
        ];
        let held = prefix(&tmp, &edits[..1], false, false);
        let mut sim = Simulation::restore(&held, &parent).unwrap();
        advance(&mut sim, 4);
        assert!(sim.snapshot().starts_with("NERDSS-RS 8 "));
        assert_eq!(sim.surface_bound(), 1);
        let cut = tmp.0.join("cut");
        fs::write(&cut, sim.snapshot()).unwrap();
        assert_eq!(
            Simulation::restore(&held, &cut).unwrap().snapshot(),
            sim.snapshot()
        );
        let release = prefix(&tmp, &edits, false, false);
        let mut next = Simulation::restore(&release, &cut).unwrap();
        next.step().unwrap();
        assert_eq!((next.surface_bound(), next.association_count()), (0, 1));
        if !case.is_empty() {
            let out = tmp.0.join("exchange");
            sim.run_to_with_cpp(4, &out).unwrap();
            let mut imported = Simulation::import_cpp_with_rng(
                &release,
                out.join("restart.dat"),
                out.join("rng_state"),
            )
            .unwrap();
            imported.step().unwrap();
            compare_serial(&imported.snapshot(), &next.snapshot(), 1);
        }
    }
}

#[test]
fn serial_import_keeps_earlier_releases_when_the_final_table_is_irreversible() {
    for sphere in [false, true] {
        for before_add in [false, true] {
            let (tmp, additions) = prepare(sphere);
            tmp.replace("B.inp", "offRateMacro = 1.0", "offRateMacro = 0");
            tmp.replace("B.inp", "offRateMacro = 1 #", "offRateMacro = 0 #");
            if !before_add {
                merge(&tmp, &additions[..1]);
            }
            let mut initial = fs::read_to_string(tmp.0.join("start.txt")).unwrap();
            if !before_add {
                initial = format!(
                    "{}\nATOM      2 COM    B     2       0.000   0.000   0.000\n",
                    initial.trim_end()
                );
                fs::write(tmp.0.join("start.txt"), initial).unwrap();
            }
            let base = prefix(&tmp, &[], false, false);
            let mut start =
                Simulation::with_coordinates(&base, 123, tmp.0.join("start.txt")).unwrap();
            start.step().unwrap();
            assert_eq!(start.surface_bound(), 1);
            let parent = tmp.0.join("parent");
            fs::write(&parent, start.snapshot()).unwrap();
            let release = rate_file(&tmp, "release", AM, "0", "1e12");
            let held = rate_file(&tmp, "off", AM, "0", "0");
            let mut changes = vec![release, held];
            if before_add {
                changes.push(additions[0].clone());
            }
            let intermediate = prefix(&tmp, &changes[..1], false, false);
            let mut pulse = Simulation::restore(&intermediate, &parent).unwrap();
            pulse.step().unwrap();
            assert_eq!((pulse.surface_bound(), pulse.association_count()), (0, 1));
            let cut = tmp.0.join("cut");
            fs::write(&cut, pulse.snapshot()).unwrap();
            let model = prefix(&tmp, &changes, false, false);
            let mut next = Simulation::restore(&model, &cut).unwrap();
            let out = tmp.0.join("out");
            next.run_to_with_cpp(2, &out).unwrap();
            let loaded = Simulation::import_cpp_with_rng(
                &model,
                out.join("restart.dat"),
                out.join("rng_state"),
            )
            .unwrap();
            assert_eq!((loaded.surface_bound(), loaded.association_count()), (0, 1));
            compare_serial(&loaded.snapshot(), &next.snapshot(), 2);
        }
    }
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
        assert!(updated.snapshot().starts_with("NERDSS-RS 41 "));
        assert_eq!(updated.snapshot().split_whitespace().nth(4), Some(version));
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
            direct.snapshot().split_whitespace().nth(4),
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

#[test]
fn mixed_release_reuses_the_reflected_spherical_component_center() {
    let (tmp, _) = prepare(true);
    let data = PathBuf::from("tests/fixtures/surface_add");
    fs::copy(data.join("mixed.inp"), tmp.input()).unwrap();
    let model = prefix(&tmp, &[], false, true);
    let mut fresh = Simulation::with_coordinates(&model, 123, data.join("mixed.txt")).unwrap();
    let mut original = Simulation::import_cpp_with_rng(
        &model,
        data.join("mixed3.bin"),
        data.join("mixed3-mt.bin"),
    )
    .unwrap();
    let out = tmp.0.join("three");
    fresh.run_to_with_cpp(3, &out).unwrap();
    assert!(fresh.snapshot().starts_with("NERDSS-RS 42 "));
    let mut native = Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
    let mut returned =
        Simulation::import_cpp_with_rng(&model, out.join("restart.dat"), out.join("rng_state"))
            .unwrap();
    for run in [&mut fresh, &mut original, &mut native, &mut returned] {
        // C is released on step 7 and captured again on step 9. A new
        // center computed from the molecule loses the last bit on step 3.
        advance(run, 9);
        let actual = run.particle_centers().nth(2).unwrap().1;
        let expected = [-58.227708473814715, -38.66894106412038, 0.5082826743258068];
        assert!(
            actual
                .iter()
                .zip(expected)
                .all(|(x, y)| (x - y).abs() < 1e-10),
            "{actual:?}"
        );
        advance(run, 10);
    }
    assert_eq!(native.snapshot(), fresh.snapshot());
    compare_serial(&original.snapshot(), &fresh.snapshot(), 4);
    compare_serial(&returned.snapshot(), &fresh.snapshot(), 4);
}

#[test]
fn planar_recapture_keeps_the_printed_binding_site_after_three_cuts() {
    let (tmp, _) = prepare(false);
    let data = PathBuf::from("tests/fixtures/surface_add");
    fs::copy(data.join("planar.inp"), tmp.input()).unwrap();
    let model = prefix(&tmp, &[], false, true);
    let mut sim = Simulation::with_coordinates(&model, 123, data.join("planar.txt")).unwrap();
    for step in [1, 4, 7] {
        let dir = tmp.0.join(step.to_string());
        sim.run_to_with_cpp(step, &dir).unwrap();
        assert!(sim.snapshot().starts_with("NERDSS-RS 41 "));
        let mut native = Simulation::restore(&model, dir.join("restart.rsdat")).unwrap();
        let mut serial =
            Simulation::import_cpp_with_rng(&model, dir.join("restart.dat"), dir.join("rng_state"))
                .unwrap();
        for (label, run) in [("native", &mut native), ("serial", &mut serial)] {
            let out = dir.join(label);
            run.run_to(9, &out).unwrap();
            // PBS 317691. B's tip is just below the decimal rounding boundary.
            let text = fs::read_to_string(out.join("final_coords.xyz")).unwrap();
            let tip = text
                .lines()
                .nth(7)
                .unwrap()
                .split_whitespace()
                .collect::<Vec<_>>();
            assert_eq!(tip, ["B", "-57.784412", "83.978514", "-374.002905"]);
            let center = run.particle_centers().nth(1).unwrap().1;
            assert!((center[1] - 83.97851450331416).abs() < 1e-11);
        }
    }
}

#[test]
fn zero_capture_can_hold_then_release_then_reopen_four_sites() {
    let (tmp, _) = prepare(false);
    let data = PathBuf::from("tests/fixtures/surface_add");
    fs::copy(data.join("planar.inp"), tmp.input()).unwrap();
    let mut changes = Vec::new();
    for (name, on, off) in [
        ("park", "0", "0"),
        ("drain", "0", "1e12"),
        ("rapid", "1e7", "1e12"),
    ] {
        let mut body = String::from("start reactions\n");
        for label in ['A', 'B', 'C', 'D'] {
            body.push_str(&format!(
                "{label}(m) + M(m) <-> {label}(m!1).M(m!1)\nonRate3Dka = {on}\noffRatekb = {off}\n"
            ));
        }
        let path = tmp.0.join(name);
        fs::write(&path, body + "end reactions\n").unwrap();
        changes.push(path);
    }
    let base = prefix(&tmp, &[], false, true);
    let mut start = Simulation::with_coordinates(&base, 123, data.join("planar.txt")).unwrap();
    let mut prior = tmp.0.join("initial");
    start.run_to_with_cpp(1, &prior).unwrap();
    assert_eq!(start.surface_bound(), 4);
    for (i, end, bound) in [(1, 4, 4), (2, 7, 0), (3, 10, 3)] {
        let model = prefix(&tmp, &changes[..i], false, true);
        let mut direct = Simulation::restore(&model, prior.join("restart.rsdat")).unwrap();
        let mut serial = Simulation::import_cpp_with_rng(
            &model,
            prior.join("restart.dat"),
            prior.join("rng_state"),
        )
        .unwrap();
        let edited = tmp.0.join(format!("edit{i}"));
        direct.run_to_with_cpp(end - 3, &edited).unwrap();
        assert_eq!(
            fs::read(edited.join("rng_state")).unwrap(),
            fs::read(prior.join("rng_state")).unwrap()
        );
        let mut split = Simulation::restore(&model, edited.join("restart.rsdat")).unwrap();
        let part = tmp.0.join(format!("part{i}"));
        direct.run_to_with_cpp(end, &part).unwrap();
        assert_eq!(direct.surface_bound(), bound);
        advance(&mut split, end);
        advance(&mut serial, end);
        assert_eq!(direct.snapshot(), split.snapshot());
        compare_serial(&serial.snapshot(), &direct.snapshot(), 4);
        let events = fs::read_to_string(part.join("assoc_dissoc_time.dat")).unwrap();
        match i {
            1 => assert!(events.is_empty()),
            2 => {
                assert_eq!(events.lines().count(), 4);
                assert!(events.lines().all(|s| s.starts_with("ITR:5,BREAK,")));
                // The original serial run wrote step 4 with both rates zero.
                // Apply the second edit to that unmarked file, as in PBS 317716.
                for file in ["park4.bin", "park4-mt.bin"] {
                    fs::copy(data.join(file), tmp.0.join(file)).unwrap();
                }
                let raw = tmp.0.join("original");
                let output = tmp
                    .cmd()
                    .args([
                        "-f",
                        "short.inp",
                        "--serial-neighbors",
                        "-a",
                        "park",
                        "-a",
                        "drain",
                        "--import-cpp",
                        "park4.bin",
                        "--cpp-rng",
                        "park4-mt.bin",
                        "--cpp-stage",
                        "1",
                        "--until",
                        "7",
                        "--out",
                        "original",
                    ])
                    .output()
                    .unwrap();
                assert!(
                    output.status.success(),
                    "{}",
                    String::from_utf8_lossy(&output.stderr)
                );
                // The same four live anchors also explain the archive's
                // event count without reconstructing the missing old rates.
                let standalone = tmp
                    .cmd()
                    .args([
                        "-r",
                        "park4.bin",
                        "--serial-neighbors",
                        "--cpp-rng",
                        "park4-mt.bin",
                        "-a",
                        "drain",
                        "--until",
                        "7",
                        "--out",
                        "standalone",
                    ])
                    .output()
                    .unwrap();
                assert!(
                    standalone.status.success(),
                    "{}",
                    String::from_utf8_lossy(&standalone.stderr)
                );
                for file in [
                    "trajectory.xyz",
                    "copy_numbers_time.dat",
                    "assoc_dissoc_time.dat",
                ] {
                    let reference = fs::read_to_string(part.join(file)).unwrap();
                    assert_eq!(fs::read_to_string(raw.join(file)).unwrap(), reference);
                    assert_eq!(
                        fs::read_to_string(tmp.0.join("standalone").join(file)).unwrap(),
                        reference
                    );
                }
            }
            _ => {
                assert_eq!(events.matches(",BOND,").count(), 4);
                assert_eq!(events.matches(",BREAK,").count(), 1);
            }
        }
        prior = part;
    }
}

#[test]
fn added_rods_keep_parent_transition_period_until_overridden() {
    for sphere in [false, true] {
        let (tmp, additions) = prepare(sphere);
        tmp.replace(
            "short.inp",
            "start parameters",
            "start parameters\ntransitionWrite = 3",
        );
        let parent = start(&tmp);
        tmp.replace(
            "C.inp",
            "start parameters",
            "start parameters\ntransitionWrite = 4",
        );
        for (n, expected) in [
            (1, vec![10, 12, 15, 17]),
            (2, vec![10, 12, 16, 17]),
            (3, vec![10, 12, 16, 17]),
        ] {
            let model = prefix(&tmp, &additions[..n], false, false);
            let mut sim = Simulation::restore(&model, &parent).unwrap();
            let out = tmp.0.join(format!("prefix-{n}"));
            sim.run_to(17, &out).unwrap();
            let text = fs::read_to_string(out.join("transition_matrix_time.dat")).unwrap();
            let steps: Vec<_> = text
                .lines()
                .filter_map(|l| l.strip_prefix("time: "))
                .map(|s| (s.parse::<f64>().unwrap() * 1e7).round() as u64)
                .collect();
            assert_eq!(steps, expected);
        }
    }
}
