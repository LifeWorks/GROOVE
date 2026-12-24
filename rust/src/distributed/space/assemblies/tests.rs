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
fn rigid_connected_region_matches_serial_kernel_after_exact_pose_import() {
    for name in ["homoTrimer", "hexamer"] {
        let base = format!("tests/fixtures/sites/{name}-cycle");
        let model = Model::load_with_template_dir(
            format!("{base}.inp"),
            format!("../sample_inputs/VALIDATE_SUITE/{name}"),
        )
        .unwrap();
        let mut initial = Simulation::with_coordinates(&model, 123, format!("{base}.txt")).unwrap();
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
            }
            initial.step().unwrap();
        }
    }
}
