use super::{common::Temp, make_teams};
use nerdss_rs::{
    distributed::{
        space::{Dynamics, Group},
        Exchange,
    },
    Model, Simulation,
};
use std::{fs, path::Path};

fn switches() -> (Temp, Model) {
    let dir = Temp::case("unimolecular_reverse");
    dir.replace(
        "short.inp",
        "rate = 20.12",
        "rate = 3000000\n    observeLabel = forward",
    );
    dir.replace(
        "short.inp",
        "rate = 10.",
        "rate = 5000000\n    observeLabel = reverse",
    );
    let model = Model::load(dir.input()).unwrap();
    (dir, model)
}

fn frames(
    model: &Model,
    source: &Simulation<'_>,
    ranks: usize,
    seed: u32,
    save: Option<&Path>,
    resume: Option<&Path>,
) -> Vec<Vec<Group>> {
    let start = source.iteration() + if resume.is_some() { 2 } else { 0 };
    let mut result = vec![vec![]; (source.iteration() + 5 - start) as usize];
    std::thread::scope(|scope| {
        let jobs: Vec<_> = make_teams(ranks)
            .into_iter()
            .map(|mut team| {
                scope.spawn(move || {
                    let shape = [ranks, 1, 1];
                    let first = (team.rank() == 0).then_some(source);
                    let mut run = match resume {
                        Some(path) => Dynamics::resume(model, path, shape, &mut team),
                        None => Dynamics::from_simulation(model, shape, &mut team, seed, first),
                    }
                    .unwrap();
                    assert_eq!(run.iteration(), start);
                    let mut frames = vec![];
                    for t in start..=source.iteration() + 4 {
                        if t != start {
                            run.advance(&mut team).unwrap();
                        }
                        if let Some(dir) = save.filter(|_| t == start + 2) {
                            run.save(&mut team, dir).unwrap();
                        }
                        frames.push(run.domain().owned().cloned().collect::<Vec<_>>());
                    }
                    frames
                })
            })
            .collect();
        for job in jobs {
            for (total, part) in result.iter_mut().zip(job.join().unwrap()) {
                total.extend(part);
            }
        }
    });
    for frame in &mut result {
        frame.sort_by_key(Group::id);
        let live: usize = frame.iter().map(|g| g.members().len()).sum();
        assert_eq!(live, source.population());
    }
    result
}

#[test]
fn serial_points_enter_at_their_absolute_step_and_change_rank_count() {
    let (dir, model) = switches();
    let mut sim = Simulation::new(&model, 123).unwrap();
    for _ in 0..5 {
        sim.step().unwrap();
    }
    let path = dir.0.join("native");
    fs::write(&path, sim.snapshot()).unwrap();
    let restored = Simulation::restore(&model, &path).unwrap();
    let saved = dir.0.join("split");
    let direct = frames(&model, &sim, 1, 19, None, None);
    let many = frames(&model, &restored, 4, 19, Some(&saved), None);
    assert_eq!(direct, many);
    assert!(direct[0].iter().any(|g| g.states() == [1]));
    for ((g, (id, kind, position)), (_, states)) in direct[0]
        .iter()
        .zip(sim.typed_centers())
        .zip(sim.particle_states())
    {
        let m = &g.members()[0];
        assert_eq!((m.id, m.kind, m.position), (id.0, kind, position));
        assert_eq!(g.states(), states);
    }
    for ranks in [1, 2, 4] {
        let resumed = frames(&model, &sim, ranks, 0, None, Some(&saved.join("manifest")));
        assert_eq!(resumed, direct[2..]);
    }
    let alternate = frames(&model, &sim, 2, 21, None, None);
    assert_eq!(alternate[0], direct[0]);
    assert_ne!(alternate[1], direct[1]);
}

#[test]
fn all_ranks_decline_inconsistent_or_missing_origins_before_scattering() {
    let (_dir, model) = switches();
    let source = Simulation::new(&model, 123).unwrap();
    for scenario in 0..4 {
        std::thread::scope(|scope| {
            for mut team in make_teams(2) {
                let rank = team.rank();
                let root = match scenario {
                    0 => None,
                    1 => Some(&source),
                    _ => (rank == 0).then_some(&source),
                };
                let seed = if scenario == 2 && rank == 1 { 20 } else { 19 };
                let shape = if scenario == 3 && rank == 1 {
                    [1, 2, 1]
                } else {
                    [2, 1, 1]
                };
                let model = &model;
                scope.spawn(move || {
                    let error = Dynamics::from_simulation(model, shape, &mut team, seed, root)
                        .err()
                        .unwrap();
                    assert!(error.contains("origin"), "{error}");
                });
            }
        });
    }
}

#[test]
fn a_fixed_link_does_not_become_a_reversible_point_bond() {
    use nerdss_rs::Endpoint;

    let dir = Temp::case("pair");
    let input = fs::read_to_string(dir.input()).unwrap();
    let (prefix, _) = input.split_once("start reactions").unwrap();
    fs::write(
        dir.input(),
        format!("{prefix}start reactions\nend reactions\n"),
    )
    .unwrap();
    let model = Model::load(dir.input()).unwrap();
    let mut sim = Simulation::new(&model, 123).unwrap();
    sim.replace_links([(Endpoint::new(0, 0), Endpoint::new(1, 0))])
        .unwrap();
    let mut one = make_teams(1).remove(0);
    let err = Dynamics::from_simulation(&model, [1; 3], &mut one, 15, Some(&sim))
        .err()
        .unwrap();
    assert!(err.contains("fixed link"), "{err}");
}

#[test]
fn original_pair_cuts_match_native_origins_and_repartitioned_suffixes() {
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
        let dir = Temp::new();
        let model = Model::load(format!("tests/fixtures/network/{name}.inp")).unwrap();
        let path = format!("tests/fixtures/serial_pairs/{name}-{step}.txt");
        let sim = Simulation::import_cpp(&model, path, 123).unwrap();
        let file = dir.0.join("native");
        fs::write(&file, sim.snapshot()).unwrap();
        let native = Simulation::restore(&model, file).unwrap();
        let direct = frames(&model, &sim, 1, 19, None, None);
        let save = dir.0.join("split");
        let many = frames(&model, &native, 4, 19, Some(&save), None);
        assert_eq!(direct, many, "{name}-{step}");
        let tail = frames(&model, &sim, 2, 0, None, Some(&save.join("manifest")));
        assert_eq!(tail, direct[2..], "{name}-{step}");
        let start = &direct[0];
        let bound = start
            .iter()
            .filter(|g| g.members().len() == 2)
            .map(|g| (g.members()[0].id, g.members()[1].id))
            .collect::<Vec<_>>();
        assert_eq!(
            bound,
            sim.links()
                .map(|(a, b)| (a.particle.0, b.particle.0))
                .collect::<Vec<_>>()
        );
        assert_eq!(start.len(), sim.complex_count());
        if name == "partial" && step == 5 {
            // The original count row has two A-R and two A-B products.
            let mut kinds = start
                .iter()
                .map(|g| {
                    let [a, b] = g.members() else {
                        panic!("missing dimer")
                    };
                    [a.kind, b.kind]
                })
                .collect::<Vec<_>>();
            kinds.sort_unstable();
            assert_eq!(kinds, [[0, 1], [0, 1], [0, 2], [0, 2]]);
        }
    }
}

#[test]
fn labeled_dimer_preserves_both_states_at_the_origin_and_during_release() {
    let path = Path::new("tests/fixtures/labeled_pair");
    let model = Model::load(path.join("short.inp")).unwrap();
    let sim = Simulation::import_cpp(&model, path.join("bound.txt"), 123).unwrap();
    let direct = frames(&model, &sim, 1, 17, None, None);
    assert_eq!(direct, frames(&model, &sim, 4, 17, None, None));
    assert_eq!(direct[0].len(), 1);
    assert_eq!(direct[0][0].states(), [0, 1]);
    assert_eq!(direct[1].len(), 2);
    for frame in direct {
        for g in frame {
            for (p, &state) in g.members().iter().zip(g.states()) {
                assert_eq!(p.id, state as u64);
            }
        }
    }
}

#[test]
fn point_origin_requires_an_explicit_new_seed_and_one_source() {
    for options in [
        "--import-native old",
        "--import-cpp frame --cpp-rng stream",
        "--import-native old --import-cpp frame -s 19",
        "--import-native old -r manifest -s 19",
        "--import-native old -c coords -s 19",
    ] {
        let mut one = make_teams(1).remove(0);
        let args = format!("-f missing --distributed 1x1x1 {options}");
        let error = nerdss_rs::cli::run(args.split_whitespace().map(String::from), Some(&mut one))
            .unwrap_err();
        assert!(
            error.contains("distributed import requires one serial source"),
            "{error}"
        );
    }
}

fn point_origin_edits(
    dir: &Temp,
    option: &str,
    saved: &str,
    count: usize,
    files: &[&str],
    cut: u64,
) {
    let run = |label: &str, ranks, option: &str, path: &str, edits: &[&str], end: u64| {
        let name = format!("{}-{count}-{label}", saved.replace('/', "-"));
        let mut args = vec!["--until".into(), end.to_string()];
        if option == "--import-cpp" && count > 0 {
            args.extend(["--cpp-stage".into(), count.to_string()]);
        }
        for file in edits {
            args.extend(["-a".into(), dir.0.join(file).display().to_string()]);
        }
        for result in run_import_with(dir, &name, ranks, option, path, &args) {
            result.unwrap();
        }
        format!("{name}/restart-{end}")
    };
    let home = run("home", 1, option, saved, &files[..count], cut);
    let staged = run("staged", 4, "-r", &format!("{home}/manifest"), files, cut);
    let direct = run("direct", 4, option, saved, files, cut);
    let full = run("full", 2, option, saved, files, 5);
    let tail = run("tail", 2, "-r", &format!("{direct}/manifest"), files, 5);
    for (a, b) in [(staged, direct), (full, tail)] {
        for entry in fs::read_dir(dir.0.join(&a)).unwrap() {
            let file = entry.unwrap().file_name();
            assert_eq!(
                fs::read(dir.0.join(&a).join(&file)).unwrap(),
                fs::read(dir.0.join(&b).join(&file)).unwrap(),
                "{a} {b} {file:?}"
            );
        }
    }
}

#[test]
fn point_contact_text_selects_its_writer_before_scatter() {
    let dir = Temp::new();
    let root = Path::new("tests/fixtures/gui/state");
    fs::copy(root.join("reverse.inp"), dir.input()).unwrap();
    for name in ["A.mol", "B.mol"] {
        fs::copy(root.join(name), dir.0.join(name)).unwrap();
    }
    let files = ["disable", "schedule", "restore"].map(|name| dir.0.join(name));
    for (file, off) in [(&files[0], "0"), (&files[2], "99.15")] {
        fs::write(file, format!("start reactions\nA(s)+B(s~U)<->A(s)+B(s~P)\nonRate3Dka=988.19\noffRatekb={off}\nend reactions\n")).unwrap();
    }
    fs::write(&files[1], "start parameters\nnItr=16\nend parameters\n").unwrap();
    let base = Model::load(dir.input()).unwrap();
    let mut initial = Simulation::with_coordinates(&base, 3, root.join("contact.txt")).unwrap();
    initial.run_to_with_cpp(1, dir.0.join("origin")).unwrap();
    let mut edits = vec!["--until".to_string(), "3".to_string()];
    for file in &files {
        edits.extend(["-a".into(), file.display().to_string()]);
    }
    let mut from = "origin/restart.rsdat".to_string();
    for (stage, n) in [(0, 0), (1, 2), (2, 3)] {
        let model = Model::load_with_additions(dir.input(), &files[..n]).unwrap();
        let mut state = Simulation::restore(&model, dir.0.join(&from)).unwrap();
        let cut = format!("cut-{stage}");
        state.run_to_with_cpp(1, dir.0.join(&cut)).unwrap();
        from = format!("{cut}/restart.rsdat");
        let text = format!("{cut}/restart.dat");
        assert!(fs::read_to_string(dir.0.join(&text))
            .unwrap()
            .contains(" PC1 "));
        let run = |tag: &str, mode: &str, path: &str, index: Option<usize>| {
            let mut args = edits.clone();
            if let Some(i) = index {
                args.extend(["--cpp-stage".into(), i.to_string()]);
            }
            run_import_with(&dir, &format!("{tag}-{stage}"), 2, mode, path, &args)
        };
        for (tag, mode, path, index) in [
            ("native", "--import-native", &from, None),
            ("auto", "--import-cpp", &text, None),
            ("explicit", "--import-cpp", &text, Some(stage)),
        ] {
            for result in run(tag, mode, path, index) {
                result.unwrap();
            }
        }
        let checkpoint = |tag: &str| dir.0.join(format!("{tag}-{stage}/restart-3"));
        for entry in fs::read_dir(checkpoint("native")).unwrap() {
            let file = entry.unwrap().file_name();
            let reference = fs::read(checkpoint("native").join(&file)).unwrap();
            for tag in ["auto", "explicit"] {
                assert_eq!(
                    fs::read(checkpoint(tag).join(&file)).unwrap(),
                    reference,
                    "{tag} {stage} {file:?}"
                );
            }
        }
        let errors = run("wrong", "--import-cpp", &text, Some((stage + 1) % 3));
        assert!(errors.iter().all(Result::is_err));
        assert!(errors[0]
            .as_ref()
            .unwrap_err()
            .contains("--cpp-stage disagrees with PC1 writer"));
    }
}

#[test]
fn free_return_addition_before_a_rate_edit_survives_redistribution() {
    // The separate counter case in gui_pairs also has to work when a
    // single owner loads the old schedule for a new spatial grid (#455).
    let dir = Temp::new();
    let root = Path::new("tests/fixtures/gui/state");
    for name in ["A.mol", "B.mol"] {
        fs::copy(root.join(name), dir.0.join(name)).unwrap();
    }
    fs::copy(root.join("convert.inp"), dir.input()).unwrap();
    dir.replace("short.inp", "B : 1 (s~U)", "B : 1 (s~P)");
    dir.replace(
        "short.inp",
        "end reactions",
        "observeLabel=touch\nend reactions",
    );
    let files = ["recover", "enable"];
    for (file, rate) in [("recover", "0\nobserveLabel=back"), ("enable", "1e11")] {
        fs::write(
            dir.0.join(file),
            format!("start reactions\nB(s~P)->B(s~U)\nrate={rate}\nend reactions\n"),
        )
        .unwrap();
    }
    let coords = dir.0.join("coords");
    fs::write(&coords,"ATOM      1 COM    A     1     -30.000   0.000   0.000\nATOM      2 COM    B     2      30.000   0.000   0.000\n").unwrap();
    let model = Model::load(dir.input()).unwrap();
    let mut source = Simulation::with_coordinates(&model, 3, coords).unwrap();
    source.run_to_with_cpp(2, dir.0.join("origin")).unwrap();
    for (option, file) in [
        ("--import-native", "origin/restart.rsdat"),
        ("--import-cpp", "origin/restart.dat"),
    ] {
        point_origin_edits(&dir, option, file, 0, &files, 2);
    }
}

#[test]
fn point_rates_and_additions_can_start_from_each_serial_prefix() {
    let dir = Temp::case("pair");
    fs::copy("tests/fixtures/rate_restart/pair-history.inp", dir.input()).unwrap();
    fs::copy(
        "tests/fixtures/rate_restart/pair-history.add",
        dir.0.join("rate"),
    )
    .unwrap();
    let template = fs::read_to_string(dir.0.join("R.mol")).unwrap();
    let rule = fs::read_to_string(dir.input()).unwrap();
    for kind in ["C", "D"] {
        fs::write(
            dir.0.join(format!("{kind}.mol")),
            template.replace("Name    = R", &format!("Name    = {kind}")),
        )
        .unwrap();
        let row = rule
            .split_once("start reactions")
            .unwrap()
            .1
            .replace("R(", &format!("{kind}("));
        fs::write(
            dir.0.join(kind),
            format!("start molecules\n{kind} : 3\nend molecules\nstart reactions{row}"),
        )
        .unwrap();
    }
    let files = ["rate", "C", "D"];
    let paths = files.map(|s| dir.0.join(s));
    let base = Model::load(dir.input()).unwrap();
    let mut original =
        Simulation::with_coordinates(&base, 123, "tests/fixtures/pair/contact.txt").unwrap();
    original.run_to_with_cpp(1, dir.0.join("start")).unwrap();
    for count in 0..=files.len() {
        let model = Model::load_with_additions(dir.input(), &paths[..count]).unwrap();
        let mut state = Simulation::restore(&model, dir.0.join("start/restart.rsdat")).unwrap();
        let name = format!("prefix-{count}");
        state.run_to_with_cpp(1, dir.0.join(&name)).unwrap();
        for (mode, file) in [
            ("--import-native", "restart.rsdat"),
            ("--import-cpp", "restart.dat"),
        ] {
            point_origin_edits(&dir, mode, &format!("{name}/{file}"), count, &files, 1);
        }
    }
    let errors = run_import_with(
        &dir,
        "invalid",
        2,
        "--import-cpp",
        "start/restart.dat",
        &["--cpp-stage".into(), "1".into()],
    );
    assert!(errors.iter().all(Result::is_err));
    assert!(errors[0].as_ref().unwrap_err().contains("--cpp-stage"));
}

#[test]
fn point_import_retains_fixed_batch_ids_between_parent_driven_births() {
    let dir = super::population_case("B:1\nD:1\nE:1","B(x) + D(x) <-> B(x!1).D(x!1)\nonRate3Dka=1e7\noffRatekb=0\nsigma=1\nobserveLabel=pairs\nB(x!*).D(x!*) -> B(x!*).D(x!*) + E(x)\nrate=1e10\ncreationRadius=1.75\nE(x) -> NULL\nrate=1e10");
    for name in ["D", "E", "F", "G"] {
        super::added_template(&dir, name);
    }
    for (name, n) in [("F", 3), ("G", 2)] {
        fs::write(dir.0.join(name),format!("start molecules\n{name}:{n}\nend molecules\nstart reactions\n{name}(x) + E(x) <-> {name}(x!1).E(x!1)\nonRate3Dka=100\noffRatekb=1e6\nsigma=1.4\nend reactions\n")).unwrap();
    }
    let coords = dir.0.join("positions");
    fs::write(&coords,"ATOM      1 COM    B     1      -0.500   0.000   0.000\nATOM      2 COM    D     2       0.500   0.000   0.000\nATOM      3 COM    E     3       7.000   0.000   0.000\n").unwrap();
    let base = Model::load(dir.input()).unwrap();
    let mut parent = Simulation::with_coordinates(&base, 123, coords).unwrap();
    parent.run_to(2, dir.0.join("parent")).unwrap();
    let first = Model::load_with_add(dir.input(), dir.0.join("F")).unwrap();
    let mut mid = Simulation::restore(&first, dir.0.join("parent/restart.rsdat")).unwrap();
    mid.run_to(4, dir.0.join("mid")).unwrap();
    point_origin_edits(
        &dir,
        "--import-native",
        "mid/restart.rsdat",
        1,
        &["F", "G"],
        4,
    );
}

pub(super) fn run_import(
    dir: &Temp,
    name: &str,
    ranks: usize,
    option: &str,
    source: &str,
) -> Vec<Result<(), String>> {
    run_import_with(dir, name, ranks, option, source, &[])
}

pub(super) fn run_import_with(
    dir: &Temp,
    name: &str,
    ranks: usize,
    option: &str,
    source: &str,
    extra: &[String],
) -> Vec<Result<(), String>> {
    let mut args = vec![
        "-f".to_owned(),
        dir.input().display().to_string(),
        "--distributed".to_owned(),
        format!("{ranks}x1x1"),
        "--rank-output".to_owned(),
        "--out".to_owned(),
        dir.0.join(name).display().to_string(),
        option.to_owned(),
        dir.0.join(source).display().to_string(),
    ];
    if option != "-r" {
        args.extend(["-s".to_owned(), "123".to_owned()]);
    }
    args.extend_from_slice(extra);
    std::thread::scope(|scope| {
        let jobs: Vec<_> = make_teams(ranks)
            .into_iter()
            .map(|mut team| {
                let args = &args;
                scope.spawn(move || nerdss_rs::cli::run(args.iter().cloned(), Some(&mut team)))
            })
            .collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    })
}

#[test]
fn imported_retired_ids_and_births_survive_repartition_without_renumbering() {
    let dir = super::population_case(
        "A:4(x~L),4(x~H)\nB:12",
        "A(x~H) -> NULL
rate=1e10
observeLabel=a
B(x) -> NULL
rate=1e10
observeLabel=b
A(x~L) -> A(x~L) + B(x)
rate=1e10
creationRadius=1.75
observeLabel=b",
    );
    let model = Model::load(dir.input()).unwrap();
    let mut serial = Simulation::new(&model, 123).unwrap();
    serial.run_to_with_cpp(2, dir.0.join("origin")).unwrap();
    let mut ids = serial
        .particle_centers()
        .map(|p| p.0 .0)
        .collect::<Vec<_>>();
    ids.sort_unstable();
    assert_eq!(ids, [0, 1, 2, 3, 24, 25, 26, 27]);
    for (name, ranks, option, source) in [
        ("one", 1, "--import-native", "origin/restart.rsdat"),
        ("text", 4, "--import-cpp", "origin/restart.dat"),
        ("same", 4, "-r", "text/restart-3/manifest"),
        ("fewer", 2, "-r", "text/restart-3/manifest"),
    ] {
        for verdict in run_import(&dir, name, ranks, option, source) {
            verdict.unwrap();
        }
    }
    for table in ["domains", "copy_numbers", "observables"] {
        let direct = super::state_table(&dir, "one", 1, table);
        assert_eq!(direct, super::state_table(&dir, "text", 4, table));
        for (name, n) in [("same", 4), ("fewer", 2)] {
            let tail = super::state_table(&dir, name, n, table);
            assert!(direct.ends_with(tail.split_once('\n').unwrap().1));
        }
    }
    let obs = super::state_table(&dir, "text", 4, "observables");
    assert!(obs.lines().skip(1).all(|s| s.ends_with(",4,4")), "{obs}");
    let poses = super::state_table(&dir, "text", 4, "domains");
    for t in 2..=5 {
        let mut seen = poses
            .lines()
            .skip(1)
            .filter_map(|line| {
                let mut words = line.split('\t');
                (words.next()?.parse::<u64>().unwrap() == t)
                    .then(|| words.next().unwrap().parse::<u64>().unwrap())
            })
            .collect::<Vec<_>>();
        seen.sort_unstable();
        let first = 16 + 4 * t;
        assert_eq!(seen, [0, 1, 2, 3, first, first + 1, first + 2, first + 3]);
    }
}

#[test]
fn point_import_keeps_the_cursor_even_after_every_particle_was_removed() {
    let dir = super::population_case(
        "A:3(x~L)\nB:0",
        "A(x~L) -> NULL\nrate=1e10\nobserveLabel=lost",
    );
    let model = Model::load(dir.input()).unwrap();
    let mut serial = Simulation::new(&model, 123).unwrap();
    serial.run_to(2, dir.0.join("origin")).unwrap();
    assert_eq!(serial.population(), 0);
    for result in run_import(&dir, "empty", 4, "--import-native", "origin/restart.rsdat") {
        result.unwrap();
    }
    for result in run_import(&dir, "tail", 2, "-r", "empty/restart-3/manifest") {
        result.unwrap();
    }
    for name in ["empty", "tail"] {
        let header = fs::read_to_string(dir.0.join(name).join("restart-5/manifest")).unwrap();
        assert!(header.lines().next().unwrap().ends_with(" 3 0"), "{header}");
    }
}

#[test]
fn serial_point_import_distinguishes_a_compacted_slot_from_a_permanent_id() {
    let dir = super::population_case("A:1(x~L),2(x~H)\nB:0", "A(x~H) -> NULL\nrate=1e10");
    let model = Model::load(dir.input()).unwrap();
    let mut serial = Simulation::new(&model, 123).unwrap();
    serial.run_to_with_cpp(1, dir.0.join("origin")).unwrap();
    let text = fs::read_to_string(dir.0.join("origin/restart.dat")).unwrap();
    assert!(text.contains(" RX1 "));
    let mut bare = text
        .lines()
        .map(|line| line.split_once(" RX1 ").map_or(line, |p| p.0))
        .collect::<Vec<_>>()
        .join("\n");
    bare.push('\n');
    fs::write(dir.0.join("bare.dat"), bare).unwrap();
    let errors = run_import(&dir, "declined", 2, "--import-cpp", "bare.dat");
    assert!(errors.iter().all(Result::is_err));
    assert!(errors[0].as_ref().unwrap_err().contains("RX1"));
    assert!(!dir.0.join("declined").exists());
}
