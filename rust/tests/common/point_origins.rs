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

#[test]
fn point_import_keeps_its_own_option_rules() {
    let dir = Temp::case("pair");
    let schedule = dir.0.join("schedule");
    fs::write(&schedule, "start parameters\nnItr = 21\nend parameters\n").unwrap();
    for extra in [
        ["-a".into(), schedule.display().to_string()],
        ["--cpp-stage".into(), "0".into()],
    ] {
        for result in run_import_with(&dir, "unused", 2, "--import-cpp", "absent", &extra) {
            assert!(result.unwrap_err().contains("point origins"));
        }
    }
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
