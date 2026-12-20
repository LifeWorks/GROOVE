//! The serial debug override is applied *after* ordinary candidate
//! selection. A cleared first contact blocks a later positive contact.
//! In either mode the ordinary scan determines how many draws are used.
use crate::math::Rng;
pub(crate) struct Selection<T> {
    force: bool,
    visits: usize,
    pub picked: Option<T>,
}

impl<T> Selection<T> {
    pub fn new(force: bool) -> Self {
        Self {
            force,
            visits: 0,
            picked: None,
        }
    }

    // The writer has already consumed the first draw of an isolated visit.
    pub(crate) fn first(force: bool) -> Self {
        Self {
            force,
            visits: 1,
            picked: None,
        }
    }

    pub(crate) fn visits(&self) -> usize {
        self.visits
    }

    // Call even for a zeroed contact. Out-of-range pairs never enter the list.
    pub fn draw(&mut self, rng: &mut Rng) -> f64 {
        self.visits += 1;
        rng.uniform() + rng.uniform() / 4294967296.
    }

    // Record the eventual choice. Return whether the ordinary scan stops here.
    pub fn consider(&mut self, item: T, probability: f64, draw: f64) -> bool {
        let hit = draw < probability;
        let accept = if self.force {
            self.visits == 1 && probability > 0.
        } else {
            hit
        };
        if accept {
            self.picked = Some(item);
        }
        hit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn force_keeps_the_normal_stopping_point_even_if_it_changes_the_winner() {
        for first in [0., 1e-100] {
            let mut ordinary = Rng::new(123);
            let mut forced = ordinary.clone();
            let choose = |rng: &mut Rng, force| {
                let mut scan = Selection::new(force);
                for (i, p) in [first, 1., 1.].into_iter().enumerate() {
                    let draw = scan.draw(rng);
                    if scan.consider(i, p, draw) {
                        break;
                    }
                }
                assert_eq!(scan.visits, 2);
                scan.picked
            };
            assert_eq!(choose(&mut ordinary, false), Some(1));
            assert_eq!(choose(&mut forced, true), (first > 0.).then_some(0));
            assert_eq!(forced.uniform(), ordinary.uniform());
        }
    }
}
