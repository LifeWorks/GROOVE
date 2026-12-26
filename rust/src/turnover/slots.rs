//! Serial point deletion fills each vacancy from the live tail. Keep this
//! traversal separate from the stable IDs used for bonds and encounter keys.
use crate::{Model, Result};

impl Model {
    pub(crate) fn serial_point_deletions(&self) -> bool {
        self.serial_neighbors
            && self
                .rules
                .pair
                .as_ref()
                .is_some_and(|r| !r.population.deaths.is_empty() && !r.population.has_births())
    }
}

#[derive(Clone, Default)]
pub(crate) struct PointSlots {
    // Empty vectors denote identity. The inverse is for tie breaks in a cell.
    pub order: Vec<usize>,
    inverse: Vec<usize>,
    // Only needed between removal and the end of the current step.
    pub retired: Vec<usize>,
    // C++ writes scheduled XYZ before tail compaction and final XYZ after it.
    pub(crate) frame: Vec<usize>,
}

impl PointSlots {
    pub fn slot(&self, serial: usize) -> usize {
        self.order.get(serial).copied().unwrap_or(serial)
    }

    pub fn rank(&self, slot: usize) -> usize {
        self.inverse.get(slot).copied().unwrap_or(slot)
    }

    pub fn frame_slot(&self, serial: usize) -> usize {
        self.frame
            .get(serial)
            .copied()
            .unwrap_or_else(|| self.slot(serial))
    }

    pub fn restore(&mut self, order: Vec<usize>) -> Result<()> {
        let mut inverse = vec![usize::MAX; order.len()];
        for (i, &slot) in order.iter().enumerate() {
            if slot >= order.len() || inverse[slot] != usize::MAX {
                return Err("invalid serial point slot order".into());
            }
            inverse[slot] = i;
        }
        if order.is_sorted() {
            self.order.clear();
            self.inverse.clear();
        } else {
            self.order = order;
            self.inverse = inverse;
        }
        Ok(())
    }

    pub fn finish(&mut self, removed: &[bool]) -> Result<()> {
        self.frame.clear();
        let mut retired = std::mem::take(&mut self.retired);
        // A rolled-back dissociation keeps both partners in place.
        retired.retain(|&i| removed[i]);
        if retired.is_empty() {
            return Ok(());
        }
        let n = removed.len();
        let mut live = 0;
        let mut compact = Vec::with_capacity(n);
        for &gone in removed {
            compact.push(live);
            live += usize::from(!gone);
        }
        let mut slots = (0..n).map(|i| self.slot(i)).collect::<Vec<_>>();
        let frame = slots
            .iter()
            .filter(|&&i| !removed[i])
            .map(|&i| compact[i])
            .collect::<Vec<_>>();
        for slot in retired.into_iter().rev() {
            while slots.last().is_some_and(|&i| removed[i]) {
                slots.pop();
            }
            let rank = self.rank(slot);
            if rank < slots.len() {
                slots.swap_remove(rank);
            }
        }
        if slots.len() != live || slots.iter().any(|&i| removed[i]) {
            return Err("inconsistent serial point deletion order".into());
        }
        let order = slots.into_iter().map(|i| compact[i]).collect::<Vec<_>>();
        if order != frame {
            self.frame = frame;
        }
        self.restore(order)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vacancy_stack_uses_live_tails_and_skips_cancelled_breaks() {
        let mut slots = PointSlots::default();
        slots.retired.extend([0, 3, 1, 6]);
        slots
            .finish(&[true, true, false, false, false, false, true])
            .unwrap();
        assert_eq!(slots.order, [2, 3, 0, 1]);
        for i in 0..4 {
            assert_eq!(slots.frame_slot(i), i);
            assert_eq!(slots.rank(slots.slot(i)), i);
        }
        slots.retired.push(2);
        slots.finish(&[false, false, true, false]).unwrap();
        assert_eq!(slots.order, [1, 2, 0]);
        assert_eq!(
            (0..3).map(|i| slots.frame_slot(i)).collect::<Vec<_>>(),
            [2, 0, 1]
        );
        slots.finish(&[false; 3]).unwrap();
        assert_eq!(slots.frame_slot(0), 1);
        assert!(slots.restore(vec![1, 1]).is_err());
    }
}
