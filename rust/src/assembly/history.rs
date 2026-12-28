//! Per-step site survival records. Bulk contacts arrive in runs with the
//! same first particle. Store short runs together for the next step's scan.
use super::{Encounter, Key};
use std::{collections::HashMap, ops::Range};

type Record = (f64, Encounter);

#[derive(Clone, Default)]
pub(crate) struct History {
    // A batch either uses the ordinary map or the two row vectors.
    map: HashMap<Key, Record>,
    rows: Vec<Range<usize>>,
    entries: Vec<(Key, Record)>,
}

impl History {
    pub(super) fn reserve_bulk(&mut self, count: usize) {
        // Allocate in proportion to active contacts, independent of the
        // highest issued particle number after population changes.
        if count >= 32 && self.is_empty() {
            self.rows.resize(count, 0..0);
            self.entries.reserve(count);
        } else {
            self.map.reserve(count);
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.map.len() + self.entries.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub(super) fn clear(&mut self) {
        self.map.clear();
        self.entries.clear();
        self.rows.clear();
    }

    pub(super) fn get(&self, key: &Key) -> Option<&Record> {
        if self.rows.is_empty() {
            return self.map.get(key);
        }
        let range = self.rows.get(usize::try_from(key[0].particle.0).ok()?)?;
        self.entries[range.clone()]
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }

    fn flatten(&mut self) {
        self.map.extend(self.entries.drain(..));
        self.rows.clear();
    }

    pub(crate) fn insert(&mut self, key: Key, value: Record) -> Option<Record> {
        if !self.rows.is_empty() {
            let id = key[0].particle.0;
            if id < self.rows.len() as u64 {
                let row = &mut self.rows[id as usize];
                let n = self.entries.len();
                if row.start == row.end {
                    *row = n..n;
                }
                for (k, v) in &mut self.entries[row.clone()] {
                    if *k == key {
                        return Some(std::mem::replace(v, value));
                    }
                }
                // Bound the cost of a linear search. A later run for an
                // earlier particle also needs the general representation.
                if row.end == n && row.len() < 16 {
                    self.entries.push((key, value));
                    row.end += 1;
                    return None;
                }
            }
            self.flatten();
        }
        self.map.insert(key, value)
    }

    pub(super) fn remove(&mut self, key: &Key) -> Option<Record> {
        if !self.rows.is_empty() {
            self.flatten();
        }
        self.map.remove(key)
    }

    pub(super) fn retain(&mut self, mut keep: impl FnMut(&Key, &mut Record) -> bool) {
        if self.rows.is_empty() {
            self.map.retain(keep);
            return;
        }
        let n = self.entries.len();
        self.entries.retain_mut(|(k, v)| keep(k, v));
        if self.entries.len() != n {
            self.rows.fill(0..0);
            for (i, (key, _)) in self.entries.iter().enumerate() {
                let row = &mut self.rows[key[0].particle.0 as usize];
                if row.start == row.end {
                    row.start = i;
                }
                row.end = i + 1;
            }
        }
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (&Key, &Record)> {
        self.map
            .iter()
            .chain(self.entries.iter().map(|(k, v)| (k, v)))
    }

    #[cfg(test)]
    pub(super) fn iter_mut(&mut self) -> impl Iterator<Item = (&Key, &mut Record)> {
        self.map
            .iter_mut()
            .chain(self.entries.iter_mut().map(|(k, v)| (&*k, v)))
    }
}

// Imported or remapped records can arrive in any order.
impl FromIterator<(Key, Record)> for History {
    fn from_iter<T: IntoIterator<Item = (Key, Record)>>(iter: T) -> Self {
        Self {
            map: iter.into_iter().collect(),
            ..Self::default()
        }
    }
}

impl IntoIterator for History {
    type Item = (Key, Record);
    type IntoIter = std::iter::Chain<
        std::collections::hash_map::IntoIter<Key, Record>,
        std::vec::IntoIter<Self::Item>,
    >;
    fn into_iter(self) -> Self::IntoIter {
        self.map.into_iter().chain(self.entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Endpoint, PairKernel3D};

    #[test]
    fn row_lookup_matches_map_across_filter_replacement_and_fallback() {
        let kernel = PairKernel3D::new(10., 0.1, 1., 2.).unwrap();
        let pair = |a, b| [Endpoint::new(a, 0), Endpoint::new(b, 1)];
        let mut rows = History::default();
        rows.reserve_bulk(64);
        let mut reference = HashMap::new();
        for a in 0..16 {
            for b in [17, 31, 17, 41] {
                let k = pair(a, b);
                let v = (
                    10.,
                    kernel
                        .weighted(1.5, 1. + 0.001 * reference.len() as f64)
                        .unwrap(),
                );
                assert_eq!(rows.insert(k, v), reference.insert(k, v));
            }
        }
        let keep =
            |k: &Key, _: &mut Record| k[0].particle.0.is_multiple_of(2) && k[1].particle.0 != 31;
        rows.retain(keep);
        reference.retain(keep);
        assert!(!rows.rows.is_empty());
        for a in 0..16 {
            for b in [17, 31, 41] {
                let k = pair(a, b);
                assert_eq!(rows.get(&k), reference.get(&k));
            }
        }
        for extra in [pair(0, 99), pair(5_000_000, 9_000_000)] {
            let mut copy = rows.clone();
            let mut expected = reference.clone();
            let v = reference[&pair(0, 17)];
            assert_eq!(copy.insert(extra, v), expected.insert(extra, v));
            assert!(copy.rows.is_empty());
            assert_eq!(copy.into_iter().collect::<HashMap<_, _>>(), expected);
        }
        let remapped: History = rows
            .clone()
            .into_iter()
            .map(|(mut k, v)| {
                k[0].particle.0 += 1;
                (k, v)
            })
            .collect();
        assert_eq!(remapped.len(), reference.len());
        for (&[a, b], value) in &reference {
            assert_eq!(
                remapped.get(&pair(a.particle.0 + 1, b.particle.0)),
                Some(value)
            );
        }
        let key = pair(2, 41);
        assert_eq!(rows.remove(&key), reference.remove(&key));
        assert_eq!(rows.into_iter().collect::<HashMap<_, _>>(), reference);
    }
}
