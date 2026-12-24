//! Deterministic inter-component site queries for a non-periodic box.
use crate::{input::Vec3, ComplexId, Endpoint, Result, Simulation};
use std::collections::HashMap;

/// Distinct sites on different components, ordered by particle and site ID.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Contact {
    pub a: Endpoint,
    pub b: Endpoint,
    /// Euclidean distance in nm.
    pub distance: f64,
}

/// Write the command-line contact table in the supplied order.
pub fn write_contacts(mut output: impl std::io::Write, pairs: &[Contact]) -> std::io::Result<()> {
    writeln!(output, "particle_a,site_a,particle_b,site_b,distance_nm")?;
    for pair in pairs {
        writeln!(
            output,
            "{},{},{},{},{}",
            pair.a.particle.0, pair.a.site, pair.b.particle.0, pair.b.site, pair.distance
        )?;
    }
    Ok(())
}

#[derive(Clone, Copy)]
pub(crate) struct Point {
    pub key: Endpoint,
    pub owner: ComplexId,
    pub position: Vec3,
}

pub(crate) fn distance(a: Vec3, b: Vec3) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}

// The next power of two avoids non-binary division at cell boundaries.
// Limit the index range so adding the neighboring offsets cannot overflow.
// Clamping may add candidates, but we still check exact pair distances.
pub(crate) fn cell_width(radius: f64) -> f64 {
    let exponent = (radius.to_bits() >> 52) + 1;
    f64::from_bits(exponent << 52)
}
pub(crate) fn cell_index(position: Vec3, width: f64) -> [i64; 3] {
    position.map(|x| ((x / width).floor() as i64).clamp(i64::MIN + 1, i64::MAX - 1))
}
fn visit(
    points: impl Iterator<Item = Point>,
    radius: f64,
    emit: impl FnMut(Contact) -> bool,
) -> Result<()> {
    visit_after(points, radius, 0, emit)
}

// A prefix of particles without mutual rules needs to be indexed but
// never queried against itself. The first soluble site sees all of it.
fn visit_after(
    points: impl Iterator<Item = Point>,
    radius: f64,
    prefix: u64,
    emit: impl FnMut(Contact) -> bool,
) -> Result<()> {
    visit_region(points, radius, prefix, None, emit)
}

// Rebuild the halo on every query. Only an owned site probes the
// previously indexed sites, so exactly one rank emits a given pair.
pub(crate) fn visit_region(
    points: impl Iterator<Item = Point>,
    radius: f64,
    prefix: u64,
    region: Option<crate::distributed::Slab>,
    mut emit: impl FnMut(Contact) -> bool,
) -> Result<()> {
    if !radius.is_finite() || radius <= 0. {
        return Err("site cutoff must be positive and finite".into());
    }
    let width = cell_width(radius);
    let mut cells: HashMap<[i64; 3], Vec<Point>> = HashMap::new();
    for point in points {
        let x = point.position[0];
        if region.is_some_and(|part| !part.visible(x, radius)) {
            continue;
        }
        let cell = cell_index(point.position, width);
        if point.key.particle.0 < prefix || region.is_some_and(|part| !part.owns(x)) {
            cells.entry(cell).or_default().push(point);
            continue;
        }
        if !probe(
            point,
            cell,
            radius,
            |key| cells.get(&key).into_iter().flatten().copied(),
            &mut emit,
        ) {
            return Ok(());
        }
        cells.entry(cell).or_default().push(point)
    }
    Ok(())
}

// Both the streaming index and the read-only parallel index enumerate
// prior points in exactly the same cell and insertion order.
fn probe<I: Iterator<Item = Point>>(
    point: Point,
    [x, y, z]: [i64; 3],
    radius: f64,
    earlier: impl Fn([i64; 3]) -> I,
    emit: &mut impl FnMut(Contact) -> bool,
) -> bool {
    for i in x - 1..=x + 1 {
        for j in y - 1..=y + 1 {
            for k in z - 1..=z + 1 {
                for other in earlier([i, j, k]) {
                    if point.owner == other.owner {
                        continue;
                    }
                    let r = distance(point.position, other.position);
                    if r <= radius
                        && !emit(Contact {
                            a: point.key.min(other.key),
                            b: point.key.max(other.key),
                            distance: r,
                        })
                    {
                        return false;
                    }
                }
            }
        }
    }
    true
}

pub(crate) fn collect_region(
    points: impl Iterator<Item = Point>,
    radius: f64,
    prefix: u64,
    region: Option<crate::distributed::Slab>,
    workers: Option<&dyn crate::workers::Workers>,
    accept: impl Fn(Contact) -> bool + Sync,
) -> Result<Vec<Contact>> {
    let Some(pool) = workers else {
        let mut hits = Vec::new();
        visit_region(points, radius, prefix, region, |hit| {
            if accept(hit) {
                hits.push(hit);
            }
            true
        })?;
        return Ok(hits);
    };
    if !radius.is_finite() || radius <= 0. {
        return Err("site cutoff must be positive and finite".into());
    }
    let width = cell_width(radius);
    let points: Vec<_> = points
        .filter(|p| region.is_none_or(|r| r.visible(p.position[0], radius)))
        .collect();
    if points.is_empty() {
        return Ok(Vec::new());
    }
    let mut cells: HashMap<_, Vec<usize>> = HashMap::new();
    for (i, p) in points.iter().enumerate() {
        cells
            .entry(cell_index(p.position, width))
            .or_default()
            .push(i);
    }
    let size = points.len().div_ceil(pool.width().max(1));
    let mut buffers = vec![Vec::new(); points.len().div_ceil(size)];
    crate::workers::chunks(pool, &mut buffers, |start, buffers| {
        for (chunk, hits) in buffers.iter_mut().enumerate() {
            let begin = (start + chunk) * size;
            for i in begin..(begin + size).min(points.len()) {
                let p = points[i];
                if p.key.particle.0 < prefix || region.is_some_and(|r| !r.owns(p.position[0])) {
                    continue;
                }
                probe(
                    p,
                    cell_index(p.position, width),
                    radius,
                    |key| {
                        cells
                            .get(&key)
                            .into_iter()
                            .flatten()
                            .take_while(move |&&j| j < i)
                            .map(|&j| points[j])
                    },
                    &mut |hit| {
                        if accept(hit) {
                            hits.push(hit);
                        }
                        true
                    },
                );
            }
        }
        Ok(())
    })?;
    Ok(buffers.into_iter().flatten().collect())
}

// A linear scan of contiguous earlier points is cheaper than probing 27
// hash buckets per site for a short point-pair population. Test each axis
// first, then use the same inclusive Euclidean comparison as the grid.
fn direct_contacts(
    points: &[Point],
    cutoff: f64,
    region: Option<crate::distributed::Slab>,
) -> Result<Vec<Contact>> {
    if !cutoff.is_finite() || cutoff <= 0. {
        return Err("site cutoff must be positive and finite".into());
    }
    let mut pairs = Vec::new();
    for (i, p) in points.iter().enumerate() {
        if region.is_some_and(|r| !r.owns(p.position[0])) {
            continue;
        }
        for q in &points[..i] {
            if p.owner == q.owner
                || (0..3).any(|axis| (p.position[axis] - q.position[axis]).abs() > cutoff)
            {
                continue;
            }
            let d = distance(p.position, q.position);
            if d <= cutoff {
                pairs.push(Contact {
                    a: p.key.min(q.key),
                    b: p.key.max(q.key),
                    distance: d,
                });
            }
        }
    }
    Ok(pairs)
}

impl crate::Model {
    pub(crate) fn assembly_filter(&self) -> Result<(u64, bool)> {
        let rules = self.assembly.as_ref().ok_or("missing site rules")?;
        let include_bound = rules.products.iter().any(|p| p.exclude_bound);
        let prefix =
            if self.templates[0].planar && !rules.products.iter().any(|p| p.kinds == [0, 0]) {
                self.templates[0].copies as u64
            } else {
                0
            };
        Ok((prefix, include_bound))
    }
}

impl Simulation<'_> {
    pub(crate) fn sites(&self) -> impl Iterator<Item = Point> + '_ {
        self.particles.iter().flat_map(|p| {
            let owner = self.complexes.owner(p.id);
            p.offsets
                .iter()
                .enumerate()
                .map(move |(site, offset)| Point {
                    key: Endpoint {
                        particle: p.id,
                        site,
                    },
                    owner,
                    position: std::array::from_fn(|i| p.center[i] + offset[i]),
                })
        })
    }
    // Include occupied endpoints only for products that retain their
    // volume. Distinct particle keys also allow intracomponent visits.
    pub(crate) fn assembly_contacts(&self, radius: f64) -> Result<Vec<Contact>> {
        self.assembly_region(radius, None)
    }

    pub(crate) fn assembly_region(
        &self,
        radius: f64,
        region: Option<crate::distributed::Slab>,
    ) -> Result<Vec<Contact>> {
        self.assembly_search(radius, region, self.model.workers.as_deref())
    }

    pub(crate) fn assembly_search(
        &self,
        radius: f64,
        region: Option<crate::distributed::Slab>,
        workers: Option<&dyn crate::workers::Workers>,
    ) -> Result<Vec<Contact>> {
        if self
            .model
            .assembly
            .as_ref()
            .is_some_and(|a| a.products.is_empty())
        {
            return Ok(Vec::new());
        }
        let (prefix, include_bound) = self.model.assembly_filter()?;
        collect_region(
            self.assembly_points(include_bound),
            radius,
            prefix,
            region,
            workers,
            |pair| self.accept_assembly_pair(pair, include_bound),
        )
    }

    pub(crate) fn assembly_points(&self, include_bound: bool) -> impl Iterator<Item = Point> + '_ {
        self.sites()
            .filter(move |p| include_bound || self.partner(p.key).is_none())
            .map(|mut p| {
                p.owner = ComplexId(p.key.particle);
                p
            })
    }

    pub(crate) fn accept_assembly_pair(&self, pair: Contact, include_bound: bool) -> bool {
        let rules = self.model.assembly.as_ref().expect("assembly search");
        rules.lookup(self, [pair.a, pair.b]).is_some_and(|p| {
            !include_bound
                || p.exclude_bound
                || (self.partner(pair.a).is_none() && self.partner(pair.b).is_none())
        })
    }
    /// All unordered inter-component site pairs within an inclusive cutoff in nm.
    /// Rebuilt on each call and sorted by stable IDs. No RNG draws.
    pub fn nearby_sites(&self, cutoff: f64) -> Result<Vec<Contact>> {
        self.nearby_region(cutoff, None)
    }

    pub(crate) fn nearby_region(
        &self,
        cutoff: f64,
        region: Option<crate::distributed::Slab>,
    ) -> Result<Vec<Contact>> {
        let mut pairs = if self.model.rules.pair.is_some() && self.population() <= 128 {
            direct_contacts(&self.sites().collect::<Vec<_>>(), cutoff, region)?
        } else {
            collect_region(
                self.sites(),
                cutoff,
                0,
                region,
                self.model.workers.as_deref(),
                |_| true,
            )?
        };
        pairs.sort_unstable_by_key(|pair| (pair.a, pair.b));
        Ok(pairs)
    }
    /// Test a strict minimum separation between sites of distinct components.
    /// Stops on the first violation without materializing a pair list.
    pub fn has_site_overlap(&self, minimum: f64) -> Result<bool> {
        let mut overlap = false;
        visit(self.sites(), minimum, |pair| {
            overlap = pair.distance < minimum;
            !overlap
        })?;
        Ok(overlap)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{math::Rng, ParticleId};
    fn points(positions: Vec<Vec3>) -> Vec<Point> {
        positions
            .into_iter()
            .enumerate()
            .map(|(i, position)| Point {
                key: Endpoint::new(i as u64, 0),
                owner: ComplexId(ParticleId(i as u64)),
                position,
            })
            .collect()
    }
    fn compare(input: &[Point], radius: f64) {
        let ordered = |pool: Option<&dyn crate::workers::Workers>| {
            collect_region(input.iter().copied(), radius, 0, None, pool, |_| true).unwrap()
        };
        let serial = ordered(None);
        for width in [1, 3, 64] {
            assert_eq!(serial, ordered(Some(&crate::workers::Reverse(width))));
        }
        let mut expected = vec![];
        for (i, p) in input.iter().enumerate() {
            for q in &input[..i] {
                if p.owner != q.owner && distance(p.position, q.position) <= radius {
                    expected.push((p.key.min(q.key), p.key.max(q.key)));
                }
            }
        }
        let mut actual = vec![];
        visit(input.iter().copied(), radius, |pair| {
            actual.push((pair.a, pair.b));
            true
        })
        .unwrap();
        expected.sort();
        let mut direct = direct_contacts(input, radius, None)
            .unwrap()
            .into_iter()
            .map(|c| (c.a, c.b))
            .collect::<Vec<_>>();
        direct.sort();
        assert_eq!(direct, expected);
        actual.sort();
        assert_eq!(actual, expected);
    }
    #[test]
    fn nonreacting_prefix_keeps_every_mixed_pair() {
        let data = points(vec![[0.; 3]; 10]);
        for n in 0..=10 {
            let mut contacts = vec![];
            visit_after(data.iter().copied(), 1., n, |c| {
                contacts.push((c.a.particle.0, c.b.particle.0));
                true
            })
            .unwrap();
            let expected: Vec<_> = (n..10).flat_map(|b| (0..b).map(move |a| (a, b))).collect();
            assert_eq!(contacts, expected);
        }
    }
    #[test]
    fn grid_agrees_with_all_pairs() {
        let mut rng = Rng::new(7);
        let mut data = points(
            (0..128)
                .map(|_| std::array::from_fn(|_| 20. * rng.uniform() - 10.))
                .collect(),
        );
        for (i, p) in data.iter_mut().enumerate() {
            p.owner = ComplexId(ParticleId((i / 4) as u64))
        }
        for radius in [0.01, 0.5, 1.125, 4., 32.] {
            compare(&data, radius);
            data.reverse();
            compare(&data, radius);
        }
    }
    #[test]
    fn direct_and_grid_return_the_same_order_across_the_population_threshold() {
        for n in [0, 1, 2, 127, 128, 129, 256] {
            let mut m = crate::Model::load("tests/fixtures/pair/short.inp").unwrap();
            for (template, count) in m.templates.iter_mut().zip([n / 2, n - n / 2]) {
                template.copies = count;
                template.groups[0].0 = count;
            }
            let mut s = Simulation::new(&m, 123).unwrap();
            assert_eq!(s.population(), n);
            // Stable keys and current slots can disagree after a compaction.
            s.particles.reverse();
            for cutoff in [1., 100., 1000.] {
                let mut grid = vec![];
                visit(s.sites(), cutoff, |c| {
                    grid.push(c);
                    true
                })
                .unwrap();
                grid.sort_unstable_by_key(|c| (c.a, c.b));
                assert_eq!(s.nearby_sites(cutoff).unwrap(), grid);
            }
            for cutoff in [0., -1., f64::INFINITY, f64::NAN] {
                assert!(s.nearby_sites(cutoff).is_err());
            }
        }
    }

    #[test]
    fn signed_cells_duplicates_extremes_and_exact_cutoff() {
        let mut data = points(vec![
            [-2., 0., 0.],
            [-1., 0., 0.],
            [0.; 3],
            [0.; 3],
            [1., 0., 0.],
            [1.0000000000000002, 0., 0.],
            [0., 3., 4.],
            [-1e-80, 0., 0.],
            [f64::MAX, 0., 0.],
            [-f64::MAX, 0., 0.],
        ]);
        data[1].owner = data[0].owner;
        for radius in [f64::from_bits(1), 1e-90, 1., 2., 5., f64::MAX] {
            compare(&data, radius)
        }
        compare(&[], 1.);
    }
}
