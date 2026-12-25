use super::{common::Temp, make_teams};
use nerdss_rs::{
    distributed::{space::Assemblies, Exchange},
    Model, Simulation,
};

#[derive(Default, Debug, PartialEq)]
struct Frame {
    records: Vec<(u64, Vec<u8>)>,
    ids: Vec<u64>,
    bonds: usize,
    formed: u64,
    broken: u64,
}

fn frames(
    model: &Model,
    source: &Simulation<'_>,
    shape: [usize; 3],
    seed: u32,
) -> (Vec<Frame>, u64) {
    let first = source.iteration();
    let n = shape.iter().product();
    let ranks = std::thread::scope(|scope| {
        let handles: Vec<_> = make_teams(n)
            .into_iter()
            .map(|mut team| {
                scope.spawn(move || {
                    let initial = (team.rank() == 0).then_some(source);
                    let mut state =
                        Assemblies::from_simulation(model, shape, &mut team, seed, initial)
                            .unwrap();
                    let mut steps = vec![];
                    let mut cross = 0;
                    for i in first..=model.last_iteration() {
                        let events = if i == first {
                            Default::default()
                        } else {
                            state.step(&mut team).unwrap()
                        };
                        assert_eq!(state.iteration(), i);
                        cross += events.cross;
                        steps.push(Frame {
                            records: state.records().collect(),
                            ids: state.centers().map(|(id, _)| id.0).collect(),
                            bonds: state.bonds().count(),
                            formed: events.associations,
                            broken: events.releases,
                        });
                    }
                    (steps, cross)
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .collect::<Vec<_>>()
    });
    let mut frames: Vec<_> = (first..=model.last_iteration())
        .map(|_| Frame::default())
        .collect();
    let mut cross = 0;
    for (rank, count) in ranks {
        cross += count;
        for (frame, part) in frames.iter_mut().zip(rank) {
            frame.records.extend(part.records);
            frame.ids.extend(part.ids);
            frame.bonds += part.bonds;
            frame.formed += part.formed;
            frame.broken += part.broken;
        }
    }
    for frame in &mut frames {
        frame.records.sort();
        frame.ids.sort_unstable();
        assert!(frame.ids.iter().copied().eq(0..source.population() as u64));
    }
    for w in frames.windows(2) {
        assert_eq!(
            w[0].bonds as u64 + w[1].formed,
            w[1].bonds as u64 + w[1].broken
        );
    }
    (frames, cross)
}

#[test]
fn rigid_startup_declines_an_inconsistent_origin_on_every_rank() {
    let dir = Temp::case("homoTrimer");
    let base = "tests/fixtures/sites/homoTrimer-cycle";
    std::fs::copy(format!("{base}.inp"), dir.input()).unwrap();
    let model = Model::load(dir.input()).unwrap();
    let source = Simulation::with_coordinates(&model, 123, format!("{base}.txt")).unwrap();
    dir.replace("short.inp", "timestep = 0.3", "timestep = 0.2");
    let other = Model::load(dir.input()).unwrap();

    for scenario in 0..7 {
        std::thread::scope(|scope| {
            for mut team in make_teams(2) {
                let root = team.rank() == 0;
                let source = match scenario {
                    0 => None,
                    1 => Some(&source),
                    _ => root.then_some(&source),
                };
                let seed = if scenario == 2 && !root { 23 } else { 19 };
                let shape = match (scenario, root) {
                    (3, false) => [1, 2, 1],
                    (4, false) => [1, 1, 1],
                    _ => [2, 1, 1],
                };
                let rule = if scenario == 5 && !root || scenario == 6 {
                    &other
                } else {
                    &model
                };
                scope.spawn(move || {
                    let err = Assemblies::from_simulation(rule, shape, &mut team, seed, source)
                        .err()
                        .expect("inconsistent rigid origin");
                    assert!(err.contains("origin"), "{scenario} {root} {err}");
                });
            }
        });
    }
}

#[test]
fn rigid_region_binding_release_and_history() {
    for name in ["homoTrimer", "hexamer"] {
        let tmp = Temp::case(name);
        let base = format!("tests/fixtures/sites/{name}-cycle");
        std::fs::copy(format!("{base}.inp"), tmp.input()).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let initial = Simulation::with_coordinates(&model, 123, format!("{base}.txt")).unwrap();
        let mut totals = [0; 3];
        for seed in [1, 3, 15, 123] {
            let (one, _) = frames(&model, &initial, [1, 1, 1], seed);
            let (four, cross) = frames(&model, &initial, [2, 2, 1], seed);
            assert_eq!(one, four, "{name} seed {seed}");
            totals[0] += one.iter().map(|r| r.formed).sum::<u64>();
            totals[1] += one.iter().map(|r| r.broken).sum::<u64>();
            totals[2] += cross;
        }
        assert!(totals.iter().all(|&n| n > 0), "{name} {totals:?}");
        let mut bound = initial.clone();
        bound.step().unwrap();
        assert_eq!(bound.links().count(), 1);
        let (single, _) = frames(&model, &bound, [1, 1, 1], 3);
        let (two, _) = frames(&model, &bound, [2, 1, 1], 3);
        assert_eq!(single, two);
        assert!(single.iter().any(|r| r.broken > 0));
    }
}

#[test]
fn rigid_disjoint_groups_keep_nonconsecutive_site_ids() {
    let tmp = Temp::case("homoTrimer");
    let original = std::fs::read_to_string("tests/fixtures/sites/homoTrimer-cycle.inp").unwrap();
    std::fs::write(tmp.input(), original.replace("A : 2", "A : 12")).unwrap();
    let model = Model::load(tmp.input()).unwrap();
    let initial = Simulation::new(&model, 11).unwrap();
    let (one, _) = frames(&model, &initial, [1, 1, 1], 123);
    assert!(one[0].records.len() > 1);
    assert_eq!(one, frames(&model, &initial, [2, 2, 2], 123).0);
}

#[test]
fn rigid_transitions_include_an_isolated_owner_across_restarts() {
    let tmp = Temp::case("homoTrimer");
    tmp.replace(
        "A.mol",
        "checkOverlap = true",
        "checkOverlap = true\ncountTransition = true\ntransitionMatrixSize = 3",
    );
    let base = "tests/fixtures/sites/homoTrimer-cycle";
    let source = std::fs::read_to_string(format!("{base}.inp")).unwrap();
    std::fs::write(tmp.input(), source.replace("A : 2", "A : 3")).unwrap();
    let coords = std::fs::read_to_string(format!("{base}.txt")).unwrap();
    let path = tmp.0.join("coords");
    std::fs::write(
        &path,
        format!(
            "{}\nATOM      3 COM    A     3    {x:8.3}{x:8.3}{x:8.3}\n",
            coords.trim_end(),
            x = -100.0
        ),
    )
    .unwrap();
    let model = Model::load(tmp.input()).unwrap();
    let initial = Simulation::with_coordinates(&model, 123, path).unwrap();
    let mut one = make_teams(1).remove(0);
    let mut continuous =
        Assemblies::from_simulation(&model, [1; 3], &mut one, 123, Some(&initial)).unwrap();
    let mut last = None;
    for (shape, end) in [
        ([2, 2, 1], 1),
        ([1, 1, 2], 3),
        ([1, 1, 1], 5),
        ([2, 2, 2], 10),
    ] {
        while continuous.iteration() < end {
            continuous.step(&mut one).unwrap();
        }
        let expected = continuous.transition_report(&mut one).unwrap().unwrap();
        if end == 1 {
            // Two departures, one replaced slot and a remote monomer stay.
            assert_eq!(continuous.bonds().count(), 1);
            assert!(std::str::from_utf8(&expected)
                .unwrap()
                .contains("\nA\n 2 0 0\n 2 0 0\n 0 0 0\n"));
        }
        let destination = tmp.0.join(format!("step-{end}"));
        std::thread::scope(|scope| {
            for mut team in make_teams(shape.iter().product()) {
                let (model, dest, prev, expected) =
                    (&model, &destination, last.as_deref(), &expected);
                let source = (team.rank() == 0).then_some(&initial);
                scope.spawn(move || {
                    let mut state = match prev {
                        None => Assemblies::from_simulation(model, shape, &mut team, 123, source),
                        Some(path) => Assemblies::resume(model, path, shape, &mut team),
                    }
                    .unwrap();
                    while state.iteration() < end {
                        state.step(&mut team).unwrap();
                        state.rebalance(&mut team).unwrap();
                    }
                    let observed = state.transition_report(&mut team).unwrap();
                    assert_eq!(observed.as_ref(), (team.rank() == 0).then_some(expected));
                    state.save(&mut team, dest).unwrap();
                    // Resume in the same process group without a separate
                    // barrier or joining the rank-zero thread (#272).
                    let manifest = dest.join("manifest");
                    let other = [shape[1], shape[2], shape[0]];
                    let resumed = Assemblies::resume(model, &manifest, other, &mut team).unwrap();
                    assert_eq!(resumed.iteration(), end);
                    assert_eq!(resumed.transition_report(&mut team).unwrap(), observed);
                });
            }
        });
        last = Some(destination.join("manifest"));
    }
}

#[test]
fn rigid_rate_prefixes_match_a_serial_parent_through_immediate_resharding() {
    use std::fs;
    let tmp = Temp::case("homoTrimer");
    let original = include_str!("../fixtures/sites/homoTrimer-cycle.inp");
    fs::write(tmp.input(), original.replace("10000000.0", "1")).unwrap();
    let rate = |name: &str, on: &str| {
        let path = tmp.0.join(name);
        fs::write(&path, format!("start reactions\nA(c) + A(q) <-> A(c!1).A(q!1)\nonRate3Dka={on}\noffRatekb=1e9\nend reactions\n")).unwrap();
        path
    };
    let active = rate("active", "1e7");
    let base = Model::load(tmp.input()).unwrap();
    let mut initial =
        Simulation::with_coordinates(&base, 123, "tests/fixtures/sites/homoTrimer-cycle.txt")
            .unwrap();
    initial.step().unwrap();
    assert_eq!(initial.links().count(), 0);
    let native = tmp.0.join("serial");
    fs::write(&native, initial.snapshot()).unwrap();
    let home = tmp.0.join("home");
    let mut one = make_teams(1).pop().unwrap();
    let parent = Assemblies::from_simulation(&base, [1; 3], &mut one, 17, Some(&initial)).unwrap();
    parent.save(&mut one, &home).unwrap();
    let source = home.join("manifest");
    for pause in [false, true] {
        let edit = rate("edit", if pause { "0" } else { "100" });
        let first = Model::load_with_add(tmp.input(), &edit).unwrap();
        let final_model = Model::load_with_additions(tmp.input(), &[&edit, &active]).unwrap();
        let reference = Simulation::restore(&final_model, &native).unwrap();
        assert_eq!(reference.snapshot().starts_with("NERDSS-RS 39 "), !pause);
        let direct = frames(&final_model, &reference, [1; 3], 17).0;
        let imported = frames(&final_model, &initial, [2, 2, 1], 17).0;
        assert_eq!(
            direct, imported,
            "rate edit before first distributed step, pause={pause}"
        );
        let mut checkpoint = source.clone();
        for (label, model, n, end) in [
            ("start", &first, 4, 1),
            ("again", &final_model, 2, 1),
            ("next", &final_model, 3, 2),
            ("end", &final_model, 1, 10),
        ] {
            let dest = tmp.0.join(format!("{label}-{pause}"));
            let mut actual = std::thread::scope(|scope| {
                let mut workers = vec![];
                for mut team in make_teams(n) {
                    let (path, folder) = (&checkpoint, &dest);
                    workers.push(scope.spawn(move || {
                        let mut run =
                            Assemblies::resume(model, path, [n, 1, 1], &mut team).unwrap();
                        while run.iteration() < end {
                            run.step(&mut team).unwrap();
                        }
                        run.rebalance(&mut team).unwrap();
                        run.save(&mut team, folder).unwrap();
                        run.records().collect::<Vec<_>>()
                    }));
                }
                workers
                    .into_iter()
                    .flat_map(|h| h.join().unwrap())
                    .collect::<Vec<_>>()
            });
            actual.sort();
            assert_eq!(actual, direct[end as usize - 1].records, "{pause} {label}");
            checkpoint = dest.join("manifest");
            let header = fs::read_to_string(&checkpoint).unwrap();
            let fields: Vec<_> = header.lines().next().unwrap().split_whitespace().collect();
            assert_eq!(fields[0], "NRAM3");
            assert_eq!(fields[1] == fields[6], pause || end > 1);
            assert!(Assemblies::resume(&base, &checkpoint, [1; 3], &mut one).is_err());
        }
        let mut direct_cut = Assemblies::resume(&final_model, &source, [1; 3], &mut one).unwrap();
        for frame in direct.iter().skip(1) {
            direct_cut.step(&mut one).unwrap();
            assert_eq!(direct_cut.records().collect::<Vec<_>>(), frame.records);
        }
    }
}

#[test]
fn rigid_shards_resume_on_empty_and_rebalanced_owners() {
    let tmp = Temp::case("homoTrimer");
    let original = std::fs::read_to_string("tests/fixtures/sites/homoTrimer-cycle.inp").unwrap();
    for (i, rate) in ["10000000.0", "1"].into_iter().enumerate() {
        std::fs::write(tmp.input(), original.replace("10000000.0", rate)).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let mut initial =
            Simulation::with_coordinates(&model, 123, "tests/fixtures/sites/homoTrimer-cycle.txt")
                .unwrap();
        initial.step().unwrap();
        assert_eq!(initial.links().count(), usize::from(i == 0));
        let (one, _) = frames(&model, &initial, [1, 1, 1], 1);
        let mut last = None;
        for (segment, (shape, end)) in [
            ([2, 2, 1], 1),
            ([1, 1, 2], 3),
            ([1, 1, 1], 5),
            ([2, 1, 2], 10),
        ]
        .into_iter()
        .enumerate()
        {
            let destination = tmp.0.join(format!("{i}-{segment}"));
            let mut records = std::thread::scope(|scope| {
                let mut handles = vec![];
                for mut team in make_teams(shape.iter().product()) {
                    let model = &model;
                    let prev = last.as_deref();
                    let source = (team.rank() == 0).then_some(&initial);
                    let dest = &destination;
                    handles.push(scope.spawn(move || {
                        let mut state = match prev {
                            None => Assemblies::from_simulation(model, shape, &mut team, 1, source),
                            Some(path) => Assemblies::resume(model, path, shape, &mut team),
                        }
                        .unwrap();
                        state.rebalance(&mut team).unwrap();
                        while state.iteration() < end {
                            state.step(&mut team).unwrap();
                            state.rebalance(&mut team).unwrap();
                        }
                        state.save(&mut team, dest).unwrap();
                        state.records().collect::<Vec<_>>()
                    }));
                }
                handles
                    .into_iter()
                    .flat_map(|h| h.join().unwrap())
                    .collect::<Vec<_>>()
            });
            records.sort();
            assert_eq!(records, one[end as usize - 1].records);
            last = Some(destination.join("manifest"));
        }
    }
}

#[test]
fn rigid_template_batches_preserve_parent_and_pending_rate_order_across_grids() {
    use std::{fs, path::Path};
    fn resume(
        model: &Model,
        shape: [usize; 3],
        checkpoint: &Path,
        output: &Path,
        end: u64,
    ) -> Vec<(u64, Vec<u8>)> {
        let mut all = std::thread::scope(|scope| {
            let mut workers = vec![];
            for mut team in make_teams(shape.iter().product()) {
                workers.push(scope.spawn(move || {
                    let mut domain =
                        Assemblies::resume(model, checkpoint, shape, &mut team).unwrap();
                    domain.rebalance_hierarchical(&mut team).unwrap();
                    while domain.iteration() < end {
                        domain.step(&mut team).unwrap();
                    }
                    domain.save(&mut team, output).unwrap();
                    domain.records().collect::<Vec<_>>()
                }));
            }
            workers
                .into_iter()
                .flat_map(|h| h.join().unwrap())
                .collect::<Vec<_>>()
        });
        all.sort();
        all
    }

    for sphere in [false, true] {
        let tmp = Temp::case("hetTrimer");
        let input = include_str!("../fixtures/trimers/shared-cycle.inp");
        let boundary = if sphere {
            "isSphere=true\nsphereR=25"
        } else {
            "WaterBox=[45,45,45]"
        };
        fs::write(
            tmp.input(),
            input.replace("WaterBox = [321.47, 321.47, 321.47]", boundary),
        )
        .unwrap();
        let (_, reaction) = input.split_once("A(a1) + B(b2) <-> ").unwrap();
        let template = fs::read_to_string(tmp.0.join("B.mol")).unwrap();
        let add = |name: &str, copies: usize| {
            fs::write(
                tmp.0.join(format!("{name}.mol")),
                template.replace("Name = B", &format!("Name = {name}")),
            )
            .unwrap();
            let path = tmp.0.join(format!("{name}.inp"));
            let body = format!("start molecules\n{name} : {copies}\nend molecules\nstart reactions\nA(a1) + B(b2) <-> {reaction}");
            fs::write(&path, body.replace("B(", &format!("{name}("))).unwrap();
            path
        };
        let d = add("D", 6);
        let e = add("E", 4);
        let edit = |name: &str, on: &str| {
            let path = tmp.0.join(name);
            fs::write(&path,format!("start reactions\nA(a1) + B(b2) <-> A(a1!1).B(b2!1)\nonRate3Dka={on}\noffRatekb=1e9\nend reactions\n")).unwrap();
            path
        };
        let hold = edit("hold", "0");
        let active = edit("active", "1e7");
        let base = Model::load(tmp.input()).unwrap();
        let source =
            Simulation::with_coordinates(&base, 123, "tests/fixtures/trimers/shared-both.txt")
                .unwrap();
        let mut one = make_teams(1).pop().unwrap();
        let mut parent =
            Assemblies::from_simulation(&base, [1; 3], &mut one, 17, Some(&source)).unwrap();
        parent.step(&mut one).unwrap();
        let home = tmp.0.join("home");
        parent.save(&mut one, &home).unwrap();
        let file = home.join("manifest");
        let old = parent.centers().collect::<Vec<_>>();
        let bonds = parent.bonds().collect::<Vec<_>>();
        for (index, files) in [[&d, &hold, &e, &active], [&hold, &d, &active, &e]]
            .iter()
            .enumerate()
        {
            let full = Model::load_with_additions(tmp.input(), files).unwrap();
            let direct = Assemblies::resume(&full, &file, [1; 3], &mut one).unwrap();
            assert_eq!(direct.centers().count(), 13);
            assert_eq!(
                direct
                    .centers()
                    .filter(|(id, _)| id.0 < 3)
                    .collect::<Vec<_>>(),
                old
            );
            assert_eq!(direct.bonds().collect::<Vec<_>>(), bonds);
            let expected = direct.records().collect::<Vec<_>>();
            let mut previous = file.clone();
            for (i, grid) in [[2, 2, 1], [1, 2, 1], [3, 1, 1], [2, 1, 2]]
                .into_iter()
                .enumerate()
            {
                let stage = Model::load_with_additions(tmp.input(), &files[..=i]).unwrap();
                let output = tmp.0.join(format!("batch-{index}-{i}"));
                let rows = resume(&stage, grid, &previous, &output, 1);
                previous = output.join("manifest");
                assert!(Assemblies::resume(&base, &previous, [1; 3], &mut one).is_err());
                if i == 3 {
                    assert_eq!(rows, expected)
                }
            }
            let reference = resume(
                &full,
                [1; 3],
                &file,
                &tmp.0.join(format!("direct-{index}")),
                6,
            );
            let tail = resume(
                &full,
                [2, 2, 1],
                &previous,
                &tmp.0.join(format!("tail-{index}")),
                6,
            );
            assert_eq!(reference, tail);
        }
    }
}

#[test]
fn rigid_turnover_restarts_with_id_gaps_and_empty_owners() {
    use std::{collections::BTreeSet, fs, path::Path};

    #[derive(Default, Debug, PartialEq)]
    struct Live {
        physical: Frame,
        created: u64,
        removed: u64,
    }

    fn segment(
        model: &Model,
        source: &Simulation<'_>,
        shape: [usize; 3],
        start: u64,
        stop: u64,
        dir: &Path,
    ) -> Vec<Live> {
        let total = (stop - start) as usize;
        let mut result: Vec<_> = (0..total).map(|_| Live::default()).collect();
        std::thread::scope(|scope| {
            let mut workers = Vec::new();
            for mut team in make_teams(shape.iter().product()) {
                workers.push(scope.spawn(move || {
                    let mut state = if start == 0 {
                        let seed = (team.rank() == 0).then_some(source);
                        Assemblies::from_simulation(model, shape, &mut team, 123, seed).unwrap()
                    } else {
                        Assemblies::resume(
                            model,
                            &dir.join(format!("{start}/manifest")),
                            shape,
                            &mut team,
                        )
                        .unwrap()
                    };
                    let mut frames = vec![];
                    for step in start + 1..=stop {
                        let e = state.step(&mut team).unwrap();
                        if step % 2 == 0 {
                            state.rebalance_hierarchical(&mut team).unwrap();
                        }
                        frames.push(Live {
                            physical: Frame {
                                records: state.records().collect(),
                                ids: state.centers().map(|(id, _)| id.0).collect(),
                                bonds: state.bonds().count(),
                                formed: e.associations,
                                broken: e.releases,
                            },
                            created: e.created,
                            removed: e.removed,
                        });
                    }
                    if stop < 10 {
                        state.save(&mut team, &dir.join(stop.to_string())).unwrap();
                    }
                    frames
                }));
            }
            for h in workers {
                for (frame, local) in result.iter_mut().zip(h.join().unwrap()) {
                    frame.created += local.created;
                    frame.removed += local.removed;
                    frame.physical.records.extend(local.physical.records);
                    frame.physical.ids.extend(local.physical.ids);
                    frame.physical.bonds += local.physical.bonds;
                    frame.physical.formed += local.physical.formed;
                    frame.physical.broken += local.physical.broken;
                }
            }
        });
        for frame in &mut result {
            frame.physical.records.sort();
            frame.physical.ids.sort_unstable();
        }
        result
    }

    for mode in ["empty", "replace", "state", "birth"] {
        let tmp = Temp::case("homoTrimer");
        let mol = tmp.0.join("A.mol");
        let mut template = fs::read_to_string(&mol).unwrap() + "\nx 0.15 0.10 0.05\n";
        let mut input = include_str!("../fixtures/sites/homoTrimer-cycle.inp").to_owned();
        let extra = match mode {
            "empty" => "A(c,q,x) -> 0\nrate = 1e12",
            "birth" => "0 -> A(c,q,x)\nrate = 0.5",
            "replace" => "0 -> A(c,q,x)\nrate = 0.5\nA(c,q,x) -> 0\nrate = 1e12",
            _ => {
                template += "state = c~U~P\nstate = q~U~P\nstate = x~U~P\n";
                input = input.replace("A : 2", "A : 2(c~U,q~U,x~U)").replace(
                    "A(c) + A(q) <-> A(c!1).A(q!1)",
                    "A(c~U) + A(q~U) <-> A(c~U!1).A(q~U!1)",
                );
                "0 -> A(c~U,q~U,x~P)\nrate = 0.5\nobserveLabel = created\nA(c~U,q~U,x~P) -> 0\nrate = 1e12\nobserveLabel = retired"
            }
        };
        fs::write(&mol, template).unwrap();
        fs::write(
            tmp.input(),
            input.replace("end reactions", &format!("{extra}\nend reactions")),
        )
        .unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let start =
            Simulation::with_coordinates(&model, 123, "tests/fixtures/sites/homoTrimer-cycle.txt")
                .unwrap();
        let one = segment(&model, &start, [1; 3], 0, 10, &tmp.0);
        let mut multiple = segment(&model, &start, [2, 2, 1], 0, 3, &tmp.0);
        multiple.extend(segment(&model, &start, [1, 1, 2], 3, 6, &tmp.0));
        multiple.extend(segment(&model, &start, [3, 1, 1], 6, 10, &tmp.0));
        assert_eq!(one, multiple, "{mode}");
        let (mut ids, mut next, mut bonds) = (BTreeSet::from([0, 1]), 2u64, 0u64);
        for (i, live) in one.iter().enumerate() {
            let frame = &live.physical;
            let now: BTreeSet<_> = frame.ids.iter().copied().collect();
            assert_eq!(now.len(), frame.ids.len());
            assert!(now.difference(&ids).copied().eq(next..next + live.created));
            assert_eq!(ids.difference(&now).count() as u64, live.removed);
            next += live.created;
            bonds += frame.formed;
            bonds -= frame.broken;
            assert_eq!(bonds as usize, frame.bonds);
            match mode {
                "empty" => assert!(now.is_empty()),
                "birth" => assert_eq!(live.removed, 0),
                "replace" => assert_eq!(now.len(), live.created as usize),
                _ => assert_eq!(now.len(), live.created as usize + 2),
            }
            if i == 2 || i == 5 {
                let header = fs::read_to_string(tmp.0.join(format!("{}/manifest", i + 1))).unwrap();
                let words: Vec<_> = header.lines().next().unwrap().split_whitespace().collect();
                assert_eq!(words[0], "NRAM4");
                assert_eq!(words[4], next.to_string());
                assert_eq!(words[7], now.len().to_string());
            }
            ids = now;
        }
        assert_eq!(next > 2, mode != "empty");
        if matches!(mode, "birth" | "state") {
            assert!(one.iter().any(|v| v.physical.formed > 0));
            assert!(one.iter().any(|v| v.physical.broken > 0));
        }
    }
}

#[test]
fn rigid_compartment_channels_resume_on_different_owners() {
    use std::path::Path;
    let path = Path::new("tests/fixtures/compartment/partners");
    let model = Model::load(path.join("model.inp")).unwrap();
    let paused = Model::load_with_add(path.join("model.inp"), path.join("stop.add")).unwrap();
    for setup in ["cross", "close"] {
        let start =
            Simulation::with_coordinates(&model, 123, path.join(format!("{setup}.txt"))).unwrap();
        let one = frames(&model, &start, [1; 3], 17).0;
        let four = frames(&model, &start, [2, 2, 1], 17).0;
        assert!(one == four);
        let tmp = Temp::new();
        let mut previous = None;
        let mut total = 0;
        for (n, end) in [(2, 3), (4, 6), (1, 9), (3, 9)] {
            let dest = tmp.0.join(n.to_string());
            let current = if n == 3 { &paused } else { &model };
            let results = std::thread::scope(|scope| {
                let mut tasks = vec![];
                for mut team in make_teams(n) {
                    let source = (team.rank() == 0).then_some(&start);
                    let last = previous.as_deref();
                    let out = &dest;
                    tasks.push(scope.spawn(move || {
                        let mut run = match last {
                            Some(file) => Assemblies::resume(current, file, [n, 1, 1], &mut team),
                            None => Assemblies::from_simulation(
                                current,
                                [n, 1, 1],
                                &mut team,
                                17,
                                source,
                            ),
                        }
                        .unwrap();
                        assert!(run.transfers().is_empty());
                        let mut transfers = 0;
                        while run.iteration() < end {
                            run.step(&mut team).unwrap();
                            transfers += run.transfers().len();
                            run.rebalance_hierarchical(&mut team).unwrap();
                        }
                        run.save(&mut team, out).unwrap();
                        let records = run.records().collect::<Vec<_>>();
                        if n == 3 {
                            run.step(&mut team).unwrap();
                            assert!(run.transfers().is_empty());
                        }
                        (records, transfers)
                    }));
                }
                tasks
                    .into_iter()
                    .map(|t| t.join().unwrap())
                    .collect::<Vec<_>>()
            });
            let mut actual = vec![];
            for (group, transfers) in results {
                actual.extend(group);
                total += transfers;
            }
            actual.sort();
            assert!(actual == one[end as usize].records);
            previous = Some(dest.join("manifest"));
        }
        if setup == "cross" {
            assert!(total > 0);
        }
    }
}

#[test]
fn rigid_explicit_plane_matches_three_rank_layouts() {
    use std::fs;

    for case in [
        "fast-mem",
        "small_plane_held",
        "small_survive",
        "switch",
        "plane",
        "survive",
    ] {
        let tmp = if case == "fast-mem" {
            let tmp = Temp::case("mem_localization/SmallBox/FastDsol");
            fs::copy("tests/fixtures/localization/fast-mem.inp", tmp.input()).unwrap();
            fs::copy(
                "tests/fixtures/localization/fast-mem.txt",
                tmp.0.join("coords"),
            )
            .unwrap();
            tmp
        } else if case.starts_with("small") {
            super::line_edit::line_edit_case(
                "tests/fixtures/explicit_plane",
                case,
                "../sample_inputs/clathrin_coat/flat_clat-ap2-pip2.dir/parms_clath_ap_pip.inp",
                &["pip2.mol", "ap2.mol", "clat.mol"],
            )
        } else {
            super::line_edit::line_edit_case(
                "tests/fixtures/state_plane",
                case,
                "../sample_inputs/enzyme/parms_clat_enzyme.inp",
                &["pip2.mol", "ap2.mol", "clat.mol", "syn.mol"],
            )
        };
        let model = Model::load(tmp.input()).unwrap();
        let initial = Simulation::with_coordinates(&model, 123, tmp.0.join("coords")).unwrap();
        let (one, _) = frames(&model, &initial, [1; 3], 123);
        assert_eq!(one.len(), 11);
        if case == "switch" {
            assert!(one.iter().all(|f| f.bonds == 0));
        } else if !case.ends_with("survive") {
            assert_eq!(one[1].bonds, 1, "{case}");
        }
        for shape in [[2, 1, 1], [2, 1, 2]] {
            let (other, _) = frames(&model, &initial, shape, 123);
            assert!(one == other, "{case} {shape:?}");
        }
    }
}
