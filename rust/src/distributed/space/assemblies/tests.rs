use super::*;
struct One;

impl Exchange for One {
    fn rank(&self) -> usize {
        0
    }
    fn size(&self) -> usize {
        1
    }
    fn gather(&mut self, local: &[u8]) -> Result<Vec<Vec<u8>>> {
        Ok(vec![local.to_vec()])
    }
    fn route(&mut self, outgoing: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>> {
        Ok(outgoing)
    }
}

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
