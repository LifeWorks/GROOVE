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
