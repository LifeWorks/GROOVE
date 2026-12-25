use super::super::tests::One;
use super::*;

#[test]
fn rigid_trial_with_a_new_neighbor_replays_only_committed_events() {
    let path = "tests/fixtures/sites/replay";
    let model = Model::load(format!("{path}/model.inp")).unwrap();
    let source = Simulation::with_coordinates(&model, 123, format!("{path}/coords.txt")).unwrap();
    let mut run =
        Assemblies::from_simulation(&model, [1; 3], &mut One, 123, Some(&source)).unwrap();
    let initial: Vec<_> = run
        .local
        .iter()
        .map(|p| p.envelope(&model, p.id(), true))
        .collect();
    let labels = run.grid.contact_regions(&mut One, &initial).unwrap();
    assert_eq!(labels[&0].id, 0);
    assert_eq!(labels[&1].id, 0);
    assert_eq!(labels[&2].id, 2, "{initial:?}");
    let mut reference = source;
    reference.rng = Rng::new(assembly_seed(123, 0, 0));
    reference.step().unwrap();
    let result = run.step(&mut One).unwrap();
    assert_eq!(result.replays, 1, "{result:?}");
    assert_eq!(
        (result.regions, result.associations, result.releases),
        (1, 1, 0)
    );
    assert_eq!(run.changes.len(), 1);
    assert_eq!(run.bonds().count(), 1);
    let mut expected = vec![];
    for piece in Piece::split(&reference) {
        let mut record = vec![];
        piece.write(&mut record);
        expected.push((piece.id(), record));
    }
    assert_eq!(run.records().collect::<Vec<_>>(), expected);
    let mut report = vec![];
    reference.write_transitions(&mut report).unwrap();
    assert_eq!(run.transition_report(&mut One).unwrap().unwrap(), report);
}

#[test]
fn rigid_connected_region_matches_serial_kernel_after_exact_pose_import() {
    for name in ["homoTrimer", "hexamer", "hetTrimer"] {
        let (base, coords) = if name == "hetTrimer" {
            (
                "tests/fixtures/trimers/shared-cycle".to_string(),
                "tests/fixtures/trimers/shared-both.txt".to_string(),
            )
        } else {
            let path = format!("tests/fixtures/sites/{name}-cycle");
            (path.clone(), format!("{path}.txt"))
        };
        let model = Model::load_with_template_dir(
            format!("{base}.inp"),
            format!("../sample_inputs/VALIDATE_SUITE/{name}"),
        )
        .unwrap();
        let mut initial = Simulation::with_coordinates(&model, 123, coords).unwrap();
        for step in 0..=1 {
            for seed in [1, 2, 3, 4, 5, 8, 13, 21] {
                let mut oracle = initial.clone();
                oracle.rng = Rng::new(assembly_seed(seed, step, 0));
                let previous = oracle.association_count();
                oracle.step().unwrap();
                let mut run =
                    Assemblies::from_simulation(&model, [1; 3], &mut One, seed, Some(&initial))
                        .unwrap();
                let events = run.step(&mut One).unwrap();
                assert_eq!(events.regions, 1);
                assert_eq!(events.associations, oracle.association_count() - previous);
                assert_eq!(
                    run.particle_states().collect::<BTreeMap<_, _>>(),
                    oracle.particle_states().collect::<BTreeMap<_, _>>()
                );
                let mut expected = vec![];
                for part in Piece::split(&oracle) {
                    let mut data = vec![];
                    part.write(&mut data);
                    expected.push((part.id(), data));
                }
                assert_eq!(run.records().collect::<Vec<_>>(), expected);
                for row in oracle
                    .sites
                    .transitions
                    .0
                    .iter_mut()
                    .flatten()
                    .flat_map(|t| &mut t.lifetimes)
                {
                    row.sort_unstable();
                }
                let mut report = vec![];
                oracle.write_transitions(&mut report).unwrap();
                assert_eq!(run.transition_report(&mut One).unwrap().unwrap(), report);
            }
            initial.step().unwrap();
        }
    }
}

#[test]
fn reversed_worker_ranges_commit_only_the_final_region_proposals() {
    use crate::workers::{Job, Workers};
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };

    #[derive(Debug, Default)]
    struct Backwards(AtomicUsize);

    impl Workers for Backwards {
        fn width(&self) -> usize {
            3
        }
        fn execute(&self, jobs: Vec<Job<'_>>) {
            self.0.fetch_add(1, Ordering::Relaxed);
            for job in jobs.into_iter().rev() {
                job();
            }
        }
    }

    let folder = std::path::Path::new("tests/fixtures/sites/replay");
    let base = Model::load(folder.join("model.inp")).unwrap();
    let poses = Simulation::with_coordinates(&base, 123, folder.join("coords.txt")).unwrap();
    let path = folder.join("groups.inp");
    let model = Model::load(&path).unwrap();
    let pool = Arc::new(Backwards::default());
    let threaded = Model::load(&path).unwrap().with_workers(pool.clone());
    let mut source = Simulation::new(&model, 123).unwrap();
    // Four shifted copies, retaining the exact original orientations.
    for (i, p) in source.particles.iter_mut().enumerate() {
        let pattern = &poses.particles[i % 3];
        p.offsets.clone_from(&pattern.offsets);
        p.center = pattern.center;
        p.center[0] += if (i / 3).is_multiple_of(2) { -14. } else { 14. };
        p.center[2] += if i < 6 { -14. } else { 14. };
    }
    let mut reference =
        Assemblies::from_simulation(&model, [1; 3], &mut One, 123, Some(&source)).unwrap();
    let mut workers =
        Assemblies::from_simulation(&threaded, [1; 3], &mut One, 123, Some(&source)).unwrap();
    let mut retries = 0;
    let mut actions = 0;
    let report = |state: &Assemblies<'_>| {
        let mut out = vec![];
        for event in &state.changes {
            event.write(&mut out, state.model, state.step).unwrap();
        }
        statistics::encode(&mut out, &state.transitions);
        out
    };
    for i in 1..=model.last_iteration() {
        let events = reference.step(&mut One).unwrap();
        assert_eq!(events, workers.step(&mut One).unwrap());
        assert!(events.regions >= 4);
        retries += events.replays;
        actions += events.associations + events.releases;
        assert_eq!(pool.0.load(Ordering::Relaxed) as u64, i + retries);
        assert!(reference.records().eq(workers.records()));
        assert_eq!(report(&reference), report(&workers));
        assert_eq!(reference.switches, workers.switches);
    }
    assert!(retries > 0 && actions >= 4);
}

#[test]
fn rigid_compartment_piece_rejects_a_label_on_the_other_side() {
    let path = "tests/fixtures/compartment/partners";
    let model = Model::load(format!("{path}/model.inp")).unwrap();
    let initial = Simulation::with_coordinates(&model, 7, format!("{path}/cross.txt")).unwrap();
    for mut part in Piece::split(&initial) {
        let mut data = vec![];
        part.write(&mut data);
        Piece::read(&model, &mut data.as_slice()).unwrap();
        let p = &mut part.particles[0];
        let c = model.compartment.as_ref().unwrap();
        p.center = c.mirror(p.center).unwrap();
        data.clear();
        part.write(&mut data);
        assert!(Piece::read(&model, &mut data.as_slice()).is_err());
    }
}
