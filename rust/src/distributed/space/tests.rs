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
fn indexed_free_contacts_match_full_search_then_filter() {
    let member = |id, x| Member {
        id,
        kind: 0,
        position: [x, 0., 0.],
    };
    let groups = [
        Group::new(vec![member(0, -2.)]).unwrap(),
        Group::new(vec![member(1, -1.), member(2, 1.)]).unwrap(),
        Group::new(vec![member(3, 0.)]).unwrap(),
        Group::new(vec![member(4, 1.5)]).unwrap(),
    ];
    let mut d = Domain::new(Grid::new([16.; 3], [1; 3]).unwrap(), 0, 5., groups).unwrap();
    d.halo(&mut One).unwrap();
    let all = d.contacts(None).unwrap();
    assert!(all.iter().any(|c| !d.sites[&c.a.particle.0].free));
    for (radius, expected) in [(5., 3), (2., 2), (1., 0)] {
        let filtered: Vec<_> = all
            .iter()
            .copied()
            .filter(|c| {
                c.distance <= radius
                    && d.sites[&c.a.particle.0].free
                    && d.sites[&c.b.particle.0].free
            })
            .collect();
        assert_eq!(filtered.len(), expected);
        let found = d
            .contacts_at(None, radius, |s| s.free, |p| p.position)
            .unwrap();
        assert_eq!(found, filtered);
    }
    assert_eq!(d.contacts(None).unwrap(), all);
    d.halo_with_votes(&mut One, std::iter::empty(), Some(2.))
        .unwrap();
    assert_eq!(d.sites.keys().copied().collect::<Vec<_>>(), [0, 3, 4]);
    d.refresh(&mut One).unwrap();
    assert_eq!(d.contacts(None).unwrap(), all);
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

#[test]
fn a_new_dimer_retires_the_captured_peers_other_encounters() {
    // The mixed case of rank_state.py, seed 1, imported at step one (#396).
    let dir = Path::new("tests/fixtures/point_types");
    let model = Model::load(dir.join("mixed.inp")).unwrap();
    let mut sim = crate::Simulation::with_coordinates(&model, 1, dir.join("mixed.txt")).unwrap();
    sim.step().unwrap();
    let mut state = Dynamics::from_simulation(&model, [1; 3], &mut One, 1, Some(&sim)).unwrap();
    for t in 2..=10 {
        state.advance(&mut One).unwrap();
        let d = state.domain();
        if t == 5 {
            assert_eq!(d.owned[&0].members[1].id, 4);
            assert_eq!(
                d.owned[&1].history.keys().copied().collect::<Vec<_>>(),
                [5, 6, 7]
            );
            assert_eq!(d.owned.values().map(|g| g.history.len()).sum::<usize>(), 8);
        }
        for g in d.owned() {
            for &peer in g.history.keys() {
                assert!(
                    d.sites[&g.id()].free && d.sites[&peer].free,
                    "step {t}: {}-{peer}",
                    g.id()
                );
            }
        }
    }
}

#[test]
fn selected_site_outside_the_trial_halo_still_notifies_its_old_neighbor() {
    #[derive(Default)]
    struct Peer {
        rank: usize,
        calls: usize,
        packet: Vec<u8>,
    }
    impl Exchange for Peer {
        fn rank(&self) -> usize {
            self.rank
        }
        fn size(&self) -> usize {
            2
        }
        fn gather(&mut self, _: &[u8]) -> Result<Vec<Vec<u8>>> {
            unreachable!()
        }
        fn route(&mut self, mut outgoing: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>> {
            self.calls += 1;
            match self.rank {
                0 => {
                    self.packet = outgoing.pop().unwrap();
                    Ok(vec![vec![], vec![]])
                }
                _ => {
                    assert!(outgoing.iter().all(Vec::is_empty));
                    Ok(vec![std::mem::take(&mut self.packet), vec![]])
                }
            }
        }
    }
    let grid = Grid::new([16.; 3], [2, 1, 1]).unwrap();
    let groups = [4, 5].map(|id| {
        Group::new(vec![Member {
            id,
            kind: 0,
            position: [-0.25, id as f64, 0.],
        }])
        .unwrap()
    });
    let mut left = Domain::new(grid.clone(), 0, 1., groups).unwrap();
    let mut right = Domain::new(grid, 1, 1., []).unwrap();
    let mut peer = Peer::default();
    left.halo(&mut peer).unwrap();
    let two_sites = peer.packet.len();
    left.owned.get_mut(&4).unwrap().members[0].position[0] = -3.;
    let local = left
        .halo_with_votes(&mut peer, [4].into_iter(), None)
        .unwrap();
    assert_eq!(local, BTreeSet::from([4]));
    assert_eq!(peer.calls, 2);
    assert_eq!(peer.packet.len(), two_sites / 2 + 9);
    peer.rank = 1;
    let remote = right
        .halo_with_votes(&mut peer, std::iter::empty(), None)
        .unwrap();
    assert_eq!(peer.calls, 3);
    assert_eq!(remote, local);
    assert_eq!(right.ghost_ids().collect::<Vec<_>>(), [5]);

    // The narrow trial no longer sends site 5, but its old neighbor
    // must still drop every history involving that selected endpoint.
    peer.rank = 0;
    left.halo_with_votes(&mut peer, [5].into_iter(), Some(0.1))
        .unwrap();
    assert_eq!(peer.packet.len(), 9);
    peer.rank = 1;
    let votes = right
        .halo_with_votes(&mut peer, std::iter::empty(), Some(0.1))
        .unwrap();
    assert_eq!(votes, BTreeSet::from([5]));
    assert_eq!(right.ghost_ids().count(), 0);
}
