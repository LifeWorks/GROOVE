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

    pub(crate) fn visits(&self) -> usize {
        self.visits
    }

    // A ruled-out candidate still counts for the forced first choice and
    // consumes the same pair of words as a draw.
    pub(crate) fn skip(&mut self, rng: &mut Rng) {
        self.visits += 1;
        rng.skip_uniforms(2);
    }

    // Out-of-range pairs never enter the list.
    pub fn draw(&mut self, rng: &mut Rng) -> f64 {
        self.visits += 1;
        let [high, low] = rng.uniforms();
        high + low / 4294967296.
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
    fn cleared_draws_cross_refills_without_changing_the_next_choice() {
        for force in [false, true] {
            let mut full = Rng::new(71);
            full.skip_uniforms(crate::math::WORDS - 1);
            let mut fast = full.clone();
            let mut a = Selection::new(force);
            let mut b = Selection::new(force);
            for i in 0..crate::math::WORDS {
                let draw = a.draw(&mut full);
                assert!(!a.consider(i, 0., draw));
                b.skip(&mut fast);
            }
            let draw = a.draw(&mut full);
            assert_eq!(draw, b.draw(&mut fast));
            assert!(a.consider(0, 1., draw));
            assert!(b.consider(0, 1., draw));
            assert_eq!(a.visits(), b.visits());
            assert_eq!(a.picked, b.picked);
            assert_eq!(b.picked, (!force).then_some(0));
            assert_eq!(full.words, fast.words);
            assert_eq!(full.next, fast.next);
        }
    }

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
