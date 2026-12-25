use super::*;
use crate::Model;
use std::path::Path;

pub(super) struct One;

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
fn canceled_contact_keeps_the_original_survival_on_either_endpoint() {
    // In the blocked case of domain_contact.py, seed 17 proposes changes
    // at steps 2 and 3. The larger product radius prevents either change.
    // The scan used the reactant kernel throughout both steps (#278).
    let folder = Path::new("tests/fixtures/point_types/blocked");
    for order in ["ab", "ba"] {
        let model = Model::load(folder.join(format!("{order}.inp"))).unwrap();
        let coords = folder.join(format!("{order}.txt"));
        let mut state = Dynamics::start(&model, 17, Some(&coords), [1; 3], &mut One).unwrap();
        for step in 1..=8 {
            let events = state.advance(&mut One).unwrap();
            assert_eq!(events.proposals, u64::from(matches!(step, 2 | 3)));
            assert_eq!(events.associations, 0);
            assert_eq!(state.domain().site_state(0), Some(0));
            assert_eq!(state.domain().site_state(1), Some(0));
            let saved = state.domain().owned[&0]
                .history
                .get(&1)
                .unwrap_or_else(|| panic!("{order} lost the reactant history at step {step}"));
            assert_eq!(saved.source, None);
            if step == 8 {
                // Independent radial expression in domain_contact.encounter.
                assert!(
                    (saved.weight - 0.301716443853224).abs() < 1e-10,
                    "{order} {}",
                    saved.weight
                );
            }
        }
    }
}

#[test]
fn hierarchical_halos_visit_both_sides_of_a_partial_face() {
    let mut grid = Grid::new([16.; 3], [2; 3]).unwrap();
    grid.cuts[1] = vec![vec![-3.], vec![3.]];
    grid.cuts[2] = vec![vec![-5.], vec![1.], vec![-1.], vec![5.]];
    assert_eq!(grid.owner([0., 0., 1.]), 5);
    assert_eq!(grid.owner([-0.25, 0., 0.]), 6);
    let mut visits = vec![];
    grid.visit([-0.25, 0., 0.], 0.25, |rank| visits.push(rank));
    visits.sort_unstable();
    assert_eq!(visits, [1, 6]);
    visits.clear();
    grid.visit([0.; 3], 3., |rank| visits.push(rank));
    visits.sort_unstable();
    assert_eq!(visits, [1, 2, 3, 4, 5, 6]);
    visits.clear();
    grid.visit([0.; 3], 8., |rank| visits.push(rank));
    visits.sort_unstable();
    assert_eq!(visits, (0..8).collect::<Vec<_>>());
}

#[test]
fn imported_network_histories_stay_with_the_lower_id_before_the_first_move() {
    let model = Model::load("tests/fixtures/network/history.inp").unwrap();
    let sim =
        crate::Simulation::import_cpp(&model, "tests/fixtures/serial_pairs/history-3.txt", 123)
            .unwrap();
    let state = Dynamics::from_simulation(&model, [1; 3], &mut One, 19, Some(&sim)).unwrap();
    let groups = &state.domain().owned;
    assert_eq!(sim.history.len(), 2);
    assert_eq!(groups.values().map(|g| g.history.len()).sum::<usize>(), 2);
    for (&(a, b), event) in &sim.history {
        let old = groups[&a.0].history[&b.0];
        assert_eq!(
            (old.distance, old.weight),
            (event.distance(), event.weight())
        );
        assert_eq!(old.source, None);
        assert_eq!(old.peer_state, sim.particles[sim.slot(b)].states[0]);
    }
}
