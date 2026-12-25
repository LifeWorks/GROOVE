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
        assert_eq!(frame.len(), source.population());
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
fn reject_interacting_and_variable_origins_without_losing_their_history() {
    let dir = Temp::case("create_destroy");
    let variable = Model::load(dir.input()).unwrap();
    let pair = Model::load("tests/fixtures/pair/distributed.inp").unwrap();
    for model in [&variable, &pair] {
        let sim = Simulation::new(model, 123).unwrap();
        let mut one = make_teams(1).remove(0);
        assert!(Dynamics::from_simulation(model, [1; 3], &mut one, 15, Some(&sim)).is_err());
    }
}

#[test]
fn point_origin_requires_an_explicit_new_seed_and_one_source() {
    for options in [
        "--import-native old",
        "--import-cpp frame --cpp-rng stream",
        "--import-native old --import-cpp frame -s 19",
        "--import-native old -r manifest -s 19",
        "--import-cpp frame -s 19 -a extra",
        "--import-native old -c coords -s 19",
    ] {
        let mut one = make_teams(1).remove(0);
        let args = format!("-f missing --distributed 1x1x1 {options}");
        let error = nerdss_rs::cli::run(args.split_whitespace().map(String::from), Some(&mut one))
            .unwrap_err();
        assert!(error.contains("distributed point import"), "{error}");
    }
}
