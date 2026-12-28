//! Deterministic inter-component site queries for a non-periodic box.
use crate::{input::Vec3, ComplexId, Endpoint, Result, Simulation};
use std::collections::HashMap;

#[cfg(feature = "candidate-search")]
pub mod batch;
mod compact;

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

/// A site and its current component for one search.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    /// Unique endpoint for the duration of the batch.
    pub key: Endpoint,
    /// Sites with the same owner do not interact in this search.
    pub owner: ComplexId,
    /// Coordinates in nm. A planar projection has z set to zero.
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

#[derive(Clone, Copy)]
struct Grid {
    radius: f64,
    width: f64,
}

impl Grid {
    fn new(radius: f64) -> Self {
        Self {
            radius,
            width: cell_width(radius),
        }
    }

    // Overlap sweeps have a much shorter cutoff than reaction searches.
    // In a dilute box, wider cells reduce probes of empty neighbors.
    fn overlap(radius: f64, size: Vec3, population: usize) -> Self {
        let mut grid = Self::new(radius);
        let wider = 4. * grid.width;
        if wider.is_finite()
            && size.iter().all(|&d| d >= wider)
            && size.iter().map(|d| d / wider).product::<f64>() >= population as f64
        {
            grid.width = wider;
        }
        grid
    }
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
            Grid::new(radius),
            false,
            |key| cells.get(&key).into_iter().flatten().copied(),
            &mut emit,
        ) {
            return Ok(());
        }
        cells.entry(cell).or_default().push(point)
    }
    Ok(())
}

// A neighboring cell cannot contribute if its nearest face is already
// farther away than the cutoff on any axis. Cell widths are powers of two,
// so the faces are exact for ordinary integral cell coordinates. Retain
// the full stencil for very large indices and non-finite widths.
fn probe_span(position: f64, key: i64, width: f64, radius: f64) -> (i64, i64) {
    if !width.is_finite() || key.unsigned_abs() >= 1 << 52 {
        return (key - 1, key + 1);
    }
    let low = key as f64 * width;
    let high = (key + 1) as f64 * width;
    (
        key - i64::from(position - low <= radius),
        key + i64::from(high - position <= radius),
    )
}

// Both the streaming index and the read-only parallel index enumerate
// prior points in exactly the same cell and insertion order.
fn probe<I: Iterator<Item = Point>>(
    point: Point,
    [x, y, z]: [i64; 3],
    Grid { radius, width }: Grid,
    one_layer: bool,
    earlier: impl Fn([i64; 3]) -> I,
    emit: &mut impl FnMut(Contact) -> bool,
) -> bool {
    let (x0, x1) = probe_span(point.position[0], x, width, radius);
    let (y0, y1) = probe_span(point.position[1], y, width, radius);
    // Only a complete index can prove that both adjacent layers are empty.
    // Sites within this layer can still have different heights.
    let (z0, z1) = if one_layer {
        (z, z)
    } else {
        probe_span(point.position[2], z, width, radius)
    };
    // Discard distant corners before computing two hypots. Leave a margin
    // for rounding the squared products and sums. Squaring a very small
    // or very large cutoff falls back to the ordinary distance comparison.
    let limit = (radius * radius).max(f64::MIN_POSITIVE) * (1. + 32. * f64::EPSILON);
    for i in x0..=x1 {
        for j in y0..=y1 {
            for k in z0..=z1 {
                for other in earlier([i, j, k]) {
                    if point.owner == other.owner {
                        continue;
                    }
                    let x = point.position[0] - other.position[0];
                    let y = point.position[1] - other.position[1];
                    let z = point.position[2] - other.position[2];
                    if x * x + y * y + z * z > limit {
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

// A compact index for repeated neighbor queries. Each bucket stores a
// chain of input indices in increasing order. Several lattice cells can
// share a bucket, so only matching cell coordinates count as neighbors.
// The streaming implementation above remains useful for early exits.
struct CellList {
    keys: Vec<[i64; 3]>,
    heads: Vec<usize>,
    next: Vec<usize>,
}

impl CellList {
    fn new(points: &[Point], width: f64, tag: impl Fn(usize) -> usize) -> Self {
        let n = points.len();
        let mut cells = Self {
            keys: points
                .iter()
                .map(|p| cell_index(p.position, width))
                .collect(),
            heads: vec![n; (4 * n).next_power_of_two()],
            next: vec![n; n],
        };
        for i in (0..n).rev() {
            let bucket = cells.bucket(cells.keys[i], tag(i));
            cells.next[i] = std::mem::replace(&mut cells.heads[bucket], i);
        }
        cells
    }

    fn bucket(&self, [x, y, z]: [i64; 3], tag: usize) -> usize {
        // Odd lattice strides spread rows and planes across a power-of-two table.
        let offset = (x as usize)
            .wrapping_add((y as usize).wrapping_mul(19_349_663))
            .wrapping_add((z as usize).wrapping_mul(83_492_791))
            .wrapping_add(tag.wrapping_mul(73_856_093));
        offset & (self.heads.len() - 1)
    }

    fn earlier<'a>(
        &'a self,
        key: [i64; 3],
        tag: usize,
        points: &'a [Point],
        end: usize,
        eligible: impl Fn(usize) -> bool + 'a,
    ) -> impl Iterator<Item = Point> + 'a {
        let mut at = self.heads[self.bucket(key, tag)];
        std::iter::from_fn(move || {
            while at < end {
                let j = at;
                at = self.next[j];
                if self.keys[j] == key && eligible(j) {
                    return Some(points[j]);
                }
            }
            None
        })
    }
}

pub(crate) fn collect_region(
    points: impl Iterator<Item = Point>,
    radius: f64,
    prefix: u64,
    region: Option<crate::distributed::Slab>,
    workers: Option<&dyn crate::workers::Workers>,
    accept: impl Fn(Contact) -> bool + Sync,
) -> Result<Vec<Contact>> {
    collect_matching(
        points,
        Grid::new(radius),
        prefix,
        region,
        workers,
        |_| (|_| u64::MAX, false),
        accept,
    )
}

fn collect_matching<F: Fn(usize) -> u64 + Sync>(
    points: impl Iterator<Item = Point>,
    grid: Grid,
    prefix: u64,
    region: Option<crate::distributed::Slab>,
    workers: Option<&dyn crate::workers::Workers>,
    prepare: impl FnOnce(&[Point]) -> (F, bool),
    accept: impl Fn(Contact) -> bool + Sync,
) -> Result<Vec<Contact>> {
    collect_prepared(
        grid,
        prefix,
        region,
        workers,
        || {
            let points: Vec<_> = points
                .filter(|p| region.is_none_or(|r| r.visible(p.position[0], grid.radius)))
                .collect();
            let (role, disjoint) = prepare(&points);
            (points, role, disjoint)
        },
        accept,
    )
}

fn collect_prepared<F: Fn(usize) -> u64 + Sync>(
    grid: Grid,
    prefix: u64,
    region: Option<crate::distributed::Slab>,
    workers: Option<&dyn crate::workers::Workers>,
    prepare: impl FnOnce() -> (Vec<Point>, F, bool),
    accept: impl Fn(Contact) -> bool + Sync,
) -> Result<Vec<Contact>> {
    let _timer = crate::phases::measure("neighbor_search");
    let Grid { radius, width } = grid;
    if !radius.is_finite() || radius <= 0. {
        return Err("site cutoff must be positive and finite".into());
    }
    let (points, role, disjoint) = prepare();
    if points.is_empty() {
        return Ok(Vec::new());
    }
    if disjoint && workers.is_none() && region.is_none() {
        if let Some(hits) = compact::contacts(&points, grid, prefix, &role, &accept) {
            return Ok(hits);
        }
    }
    // When each site has only one possible partner role, index that
    // role along with the cell. The full mask still resolves collisions.
    let tag = |mask: u64| {
        if disjoint {
            mask.trailing_zeros() as usize
        } else {
            0
        }
    };
    let cells = CellList::new(&points, width, |i| tag(role(i)));
    let one_layer = cells.keys.iter().all(|key| key[2] == cells.keys[0][2]);
    let scan = |begin: usize, end: usize, hits: &mut Vec<Contact>| {
        // Only the first chunk knows the exact prefix. Other chunks must
        // also consider all earlier chunks, including sites in the halo.
        let mut seen = if begin == 0 { 0 } else { u64::MAX };
        for i in begin..end {
            let p = points[i];
            let mask = role(i);
            let partner = mask.rotate_left(32);
            let earlier = seen;
            seen |= mask;
            if partner & earlier == 0
                || p.key.particle.0 < prefix
                || region.is_some_and(|r| !r.owns(p.position[0]))
            {
                continue;
            }
            let target = tag(partner);
            probe(
                p,
                cells.keys[i],
                grid,
                one_layer,
                |key| cells.earlier(key, target, &points, i, |j| partner & role(j) != 0),
                &mut |hit| {
                    if accept(hit) {
                        hits.push(hit);
                    }
                    true
                },
            );
        }
    };
    let Some(pool) = workers else {
        let mut hits = Vec::new();
        scan(0, points.len(), &mut hits);
        return Ok(hits);
    };
    let size = points.len().div_ceil(pool.width().max(1));
    let mut buffers = vec![Vec::new(); points.len().div_ceil(size)];
    crate::workers::chunks(pool, &mut buffers, |start, buffers| {
        for (chunk, hits) in buffers.iter_mut().enumerate() {
            let begin = (start + chunk) * size;
            scan(begin, (begin + size).min(points.len()), hits);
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
        self.assembly_query(radius, region, false)
    }

    // The serial candidate pass matches the rule after ordering. It can
    // defer the state check for free sites to that lookup. Overlap and
    // distributed searches require a fully filtered list at return.
    pub(crate) fn assembly_candidates(&self, radius: f64) -> Result<Vec<Contact>> {
        self.assembly_query(radius, None, true)
    }

    fn assembly_query(
        &self,
        radius: f64,
        region: Option<crate::distributed::Slab>,
        candidates: bool,
    ) -> Result<Vec<Contact>> {
        let rules = self.model.assembly.as_ref().ok_or("missing site rules")?;
        if rules.products.is_empty() {
            return Ok(Vec::new());
        }
        let (prefix, include_bound) = self.model.assembly_filter()?;
        let grid = if radius == rules.radius {
            Grid::overlap(radius, self.model.size, self.population())
        } else {
            Grid::new(radius)
        };
        let mut pairs = collect_prepared(
            grid,
            prefix,
            region,
            self.model
                .workers
                .as_deref()
                .filter(|_| !self.sites.region_worker),
            || {
                // Each product has a bit in each half of the word, one per
                // reactant side. Rotating swaps the halves. Reusing bits
                // beyond 32 products can only admit additional candidates.
                // The normal rule lookup still checks states and occupancy.
                let mut masks: Vec<_> = self
                    .model
                    .templates
                    .iter()
                    .map(|t| vec![0_u64; t.sites.len()])
                    .collect();
                for (index, p) in rules.products.iter().enumerate() {
                    for side in 0..2 {
                        masks[p.kinds[side]][p.sites[side]] |= 1_u64 << (index % 32 + 32 * side);
                    }
                }
                // A shared reactant may have several partners. In that
                // case preserve a single ordered chain for the whole cell.
                let disjoint = rules.products.iter().all(|p| {
                    masks[p.kinds[0]][p.sites[0]].rotate_left(32) == masks[p.kinds[1]][p.sites[1]]
                });
                // The particle already supplies its kind and owner. Pair the
                // role with the point as it enters the visible part of the grid.
                let count = self.particles.iter().map(|p| p.offsets.len()).sum();
                let mut points = Vec::with_capacity(count);
                let mut roles = Vec::with_capacity(count);
                for p in &self.particles {
                    let filter = !include_bound && self.complexes.linked(p.id);
                    for (site, offset) in p.offsets.iter().enumerate() {
                        let role = masks[p.kind][site];
                        let key = Endpoint {
                            particle: p.id,
                            site,
                        };
                        if role == 0 || (filter && self.partner(key).is_some()) {
                            continue;
                        }
                        let position = std::array::from_fn(|i| p.center[i] + offset[i]);
                        if region.is_some_and(|r| !r.visible(position[0], radius)) {
                            continue;
                        }
                        points.push(Point {
                            key,
                            owner: ComplexId(p.id),
                            position,
                        });
                        roles.push(role);
                    }
                }
                (points, move |i| roles[i], disjoint)
            },
            |pair| (candidates && !include_bound) || self.accept_assembly_pair(pair, include_bound),
        )?;
        let fine = cell_width(radius);
        if grid.width != fine {
            // Assembly points are in endpoint order. Within each later
            // endpoint, restore the original lattice order for redraws.
            // A fine cell lies inside one wider cell, so ties are stable.
            for group in pairs.chunk_by_mut(|a, b| a.b == b.b) {
                group.sort_by_key(|c| cell_index(self.position(c.a), fine));
            }
        }
        Ok(pairs)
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
        self.point_region(self.sites(), cutoff, region)
    }

    // The point solver has one site per molecule. Retained dimers and
    // deleted slots take no part in the free-site scan. A released site
    // still participates, including its zero-probability visits.
    pub(crate) fn free_pair_contacts(
        &self,
        cutoff: f64,
        occupied: &[bool],
    ) -> Result<Vec<Contact>> {
        self.point_region(self.free_pair_points(occupied), cutoff, None)
    }

    // The pair solver marks occupied slots after releases and edits.
    // Serial and routed searches use the same remaining sites in storage order.
    pub(crate) fn free_pair_points<'s>(
        &'s self,
        occupied: &'s [bool],
    ) -> impl Iterator<Item = Point> + 's {
        debug_assert_eq!(occupied.len(), self.population());
        self.particles
            .iter()
            .zip(occupied)
            .filter(|(_, busy)| !**busy)
            .map(|(p, _)| Point {
                key: Endpoint {
                    particle: p.id,
                    site: 0,
                },
                owner: ComplexId(p.id),
                position: p.contact_position(),
            })
    }

    fn point_region(
        &self,
        points: impl Iterator<Item = Point>,
        cutoff: f64,
        region: Option<crate::distributed::Slab>,
    ) -> Result<Vec<Contact>> {
        // The prototype handles complete local batches only. Assembly
        // visits and halo ownership keep their established enumeration.
        #[cfg(feature = "candidate-search")]
        if region.is_none() {
            if let Some(search) = self
                .model
                .workers
                .as_deref()
                .and_then(|w| w.candidate_search())
            {
                return batch::contacts(&points.collect::<Vec<_>>(), cutoff, search);
            }
        }
        let mut pairs = if self.model.rules.pair.is_some() && self.population() <= 128 {
            direct_contacts(&points.collect::<Vec<_>>(), cutoff, region)?
        } else {
            collect_region(
                points,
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
        let mut streamed = vec![];
        visit(input.iter().copied(), radius, |c| {
            streamed.push(c);
            true
        })
        .unwrap();
        assert_eq!(serial, streamed);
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
    fn diagonal_cutoffs_match_the_full_distance_comparison() {
        for scale in [1e-170, 1., 1e170] {
            let diagonal = [3., 4., 12.].map(|x| x * scale);
            let radius = distance(diagonal, [0.; 3]);
            let sites = points(vec![[0.; 3], diagonal, [10. * scale; 3]]);
            for cutoff in [radius.next_down(), radius, radius.next_up()] {
                compare(&sites, cutoff);
                let hits =
                    collect_region(sites.iter().copied(), cutoff, 0, None, None, |_| true).unwrap();
                let pair = hits
                    .iter()
                    .find(|hit| hit.a == sites[0].key && hit.b == sites[1].key);
                assert_eq!(
                    pair.map(|c| c.distance),
                    (cutoff >= radius).then_some(radius)
                );
            }
        }
    }

    #[test]
    fn single_layer_preserves_height_cutoffs_and_visit_order() {
        for z in [0., -2., -0.01] {
            let sites = points(vec![
                [0., 0., z],
                [0., 0., z + 1.25],
                [0., 0., z + 0.5],
                [0.75, 0., z + 0.5],
            ]);
            let mut expected = Vec::new();
            visit(sites.iter().copied(), 1., |hit| {
                expected.push(hit);
                true
            })
            .unwrap();
            let actual =
                collect_region(sites.iter().copied(), 1., 0, None, None, |_| true).unwrap();
            assert_eq!(actual, expected);
            compare(&sites, 1.);
        }
    }

    #[test]
    fn assembly_roles_retain_the_order_of_the_unfiltered_search() {
        let model =
            crate::Model::load("../sample_inputs/VALIDATE_SUITE/trimer/parm_hetTri.inp").unwrap();
        let sim = Simulation::new(&model, 123).unwrap();
        let (prefix, bound) = model.assembly_filter().unwrap();
        let radius = 24.;
        let expected = collect_region(
            sim.assembly_points(bound),
            radius,
            prefix,
            None,
            None,
            |pair| sim.accept_assembly_pair(pair, bound),
        )
        .unwrap();
        assert!(!expected.is_empty());
        assert_eq!(sim.assembly_contacts(radius).unwrap(), expected);

        let mut bound_sim = sim;
        let first = expected[0];
        bound_sim.complexes =
            crate::complex::Complexes::build(&model, &bound_sim.particles, [(first.a, first.b)])
                .unwrap();
        let remaining = collect_region(
            bound_sim.assembly_points(bound),
            radius,
            prefix,
            None,
            None,
            |pair| bound_sim.accept_assembly_pair(pair, bound),
        )
        .unwrap();
        assert_eq!(bound_sim.assembly_contacts(radius).unwrap(), remaining);
    }

    #[test]
    fn dilute_overlap_query_restores_fine_cell_order_and_exact_cutoff() {
        let mut model =
            crate::Model::load("../sample_inputs/VALIDATE_SUITE/trimer/parm_hetTri.inp").unwrap();
        for (t, n) in model.templates.iter_mut().zip([3, 1, 1]) {
            t.copies = n;
            t.groups[0].0 = n;
        }
        let mut sim = Simulation::new(&model, 123).unwrap();
        let radius = model.assembly.as_ref().unwrap().radius;
        assert_eq!(radius, 1.);
        assert_eq!(
            Grid::overlap(radius, model.size, sim.population()).width,
            8.
        );
        assert_eq!(Grid::overlap(radius, [4.; 3], sim.population()).width, 2.);
        for boundary in [2., -2., 8.] {
            // The first A belongs to the later fine cell. The second
            // touches B at the exact cutoff. The third is tied by cell.
            for (p, dx) in sim.particles.iter_mut().zip([0.25, -1., -0.5, 0., 12.]) {
                p.center = [boundary + dx, 0., 0.];
                p.offsets.fill([0.; 3]);
            }
            let hits = sim.assembly_contacts(radius).unwrap();
            let expected = collect_region(sim.assembly_points(false), radius, 0, None, None, |c| {
                sim.accept_assembly_pair(c, false)
            })
            .unwrap();
            assert_eq!(hits, expected);
            assert_eq!(
                hits.iter().map(|c| c.a.particle.0).collect::<Vec<_>>(),
                [1, 2, 0]
            );
            assert_eq!(hits[0].distance, radius);
        }
    }

    #[test]
    fn reactant_buckets_preserve_order_for_shared_and_distinct_sites() {
        let data = points(vec![
            [-0.25, 0., 0.],
            [0., 0., 0.],
            [0.5, 0., 0.],
            [0., 0., 0.],
            [0.1, 0., 0.],
            [-0.1, 0., 0.],
            [0.25, 0., 0.],
            [0., 0., 0.],
        ]);
        let a = 1_u64;
        let b = 2_u64;
        let homodimer = 4 | (4 << 32);
        for (roles, disjoint) in [
            ([a, a << 32, homodimer, 0, homodimer, b, b << 32, a], true),
            (
                [
                    a | b,
                    a << 32,
                    homodimer,
                    0,
                    homodimer,
                    b << 32,
                    b << 32,
                    a | b,
                ],
                false,
            ),
        ] {
            let expected = collect_region(data.iter().copied(), 1., 1, None, None, |c| {
                let x = roles[c.a.particle.0 as usize];
                let y = roles[c.b.particle.0 as usize];
                x.rotate_left(32) & y != 0
            })
            .unwrap();
            assert!(expected.len() >= 4);
            let query = |workers: Option<&dyn crate::workers::Workers>| {
                collect_matching(
                    data.iter().copied(),
                    Grid::new(1.),
                    1,
                    None,
                    workers,
                    |_| (|i| roles[i], disjoint),
                    |_| true,
                )
                .unwrap()
            };
            assert_eq!(query(None), expected);
            assert_eq!(query(Some(&crate::workers::Reverse(3))), expected);
        }
    }

    #[test]
    fn compact_axis_intersections_match_the_ordered_cell_scan() {
        let mut sites = points(
            (0..247)
                .map(|i| {
                    let k = i as f64;
                    [
                        (17. * k % 63.) / 16. - 1.9,
                        (13. * k % 53.) / 16. - 1.5,
                        (11. * k % 47.) / 16. - 1.6,
                    ]
                })
                .collect(),
        );
        sites[0].position = [-1., 0., 0.];
        sites[1].position = [0., 0., 0.];
        sites[3].position = [-1.0f64.next_up(), 0., 0.];
        sites[4].position = [-1.0f64.next_down(), 0., 0.];
        sites[8].owner = sites[7].owner;
        let roles = [1u64, 1 << 32, 2 | (2 << 32), 1, 1, 0, 2 | (2 << 32)];
        let role = |i: usize| roles[i % roles.len()];
        let accept = |c: Contact| !c.b.particle.0.is_multiple_of(5);
        for r in [1., 1.25, 1.875] {
            let grid = Grid::new(r);
            let expected = collect_matching(
                sites.iter().copied(),
                grid,
                1,
                None,
                Some(&crate::workers::Reverse(4)),
                |_| (role, true),
                accept,
            )
            .unwrap();
            let compact = compact::contacts(&sites, grid, 1, &role, &accept).unwrap();
            assert_eq!(compact, expected);
            assert!(compact
                .iter()
                .any(|c| c.a.particle.0 == 0 && c.b.particle.0 == 1));
        }
        sites[0].position[2] = 1e12;
        assert!(compact::contacts(&sites, Grid::new(1.), 1, &role, &accept).is_none());
    }

    #[test]
    fn compact_and_sparse_roles_preserve_order_with_missing_partners() {
        let mut data = points(
            (0..128)
                .map(|i| {
                    [
                        (i % 7) as f64 * 0.5 - 1.5,
                        ((i / 7) % 5) as f64 * 0.5 - 1.,
                        ((i / 35) % 3) as f64 - 1.,
                    ]
                })
                .collect(),
        );
        let roles = [1u64, 1 << 32, 4 | (4 << 32), 1 << 31, 0];
        let role = |i: usize| roles[i % roles.len()];
        for compact in [true, false] {
            if !compact {
                data[5].position[1] = 1e12;
            }
            let expected = collect_region(data.iter().copied(), 1., 3, None, None, |c| {
                role(c.a.particle.0 as usize).rotate_left(32) & role(c.b.particle.0 as usize) != 0
            })
            .unwrap();
            assert!(!expected.is_empty());
            for workers in [
                None,
                Some(&crate::workers::Reverse(4) as &dyn crate::workers::Workers),
            ] {
                let hits = collect_matching(
                    data.iter().copied(),
                    Grid::new(1.),
                    3,
                    None,
                    workers,
                    |_| (role, true),
                    |_| true,
                )
                .unwrap();
                assert_eq!(hits, expected);
            }
        }
    }

    #[test]
    fn probes_keep_touching_faces_on_both_sides_of_zero() {
        assert_eq!(probe_span(-3., -1, 4., 2.), (-2, -1));
        assert_eq!(probe_span(2., 0, 4., 2.), (-1, 1));
        assert_eq!(probe_span(3., 0, 4., 2.), (0, 1));
        let positions = [-6., -4., -2., 0., 2., 4., 6.]
            .into_iter()
            .flat_map(|x| [[x, 0., 0.], [0., x, 0.], [0., 0., x]])
            .collect();
        compare(&points(positions), 2.);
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
    fn terminal_reactants_visit_all_earlier_partners_in_order() {
        let data = points(vec![[0.; 3]; 7]);
        let a = 1_u64;
        let b = 2_u64;
        let masks = [a, b, a | b, b << 32, 0, a << 32, a << 32];
        let role = |i: usize| masks[i];
        let expected = collect_region(data.iter().copied(), 1., 3, None, None, |pair| {
            role(pair.a.particle.0 as usize).rotate_left(32) & role(pair.b.particle.0 as usize) != 0
        })
        .unwrap();
        assert_eq!(expected.len(), 6);
        for workers in [
            None,
            Some(&crate::workers::Reverse(3) as &dyn crate::workers::Workers),
        ] {
            let hits = collect_matching(
                data.iter().copied(),
                Grid::new(1.),
                3,
                None,
                workers,
                |_| (role, false),
                |_| true,
            )
            .unwrap();
            assert_eq!(hits, expected);
        }
    }

    #[test]
    fn shared_buckets_keep_lattice_order_and_prefix_filter() {
        let data = points(vec![
            [0., 0., 0.],
            [-0.25, 0., 0.],
            [64., 0., 0.],
            [0.5, 0., 0.],
            [64.25, 0., 0.],
            [0.25, 0., 0.],
        ]);
        let list = CellList::new(&data, cell_width(1.), |_| 0);
        assert_eq!(list.bucket(list.keys[0], 0), list.bucket(list.keys[2], 0));
        let mut expected = vec![];
        visit_after(data.iter().copied(), 1., 2, |c| {
            expected.push(c);
            true
        })
        .unwrap();
        assert_eq!(expected.len(), 6);
        let query = |workers: Option<&dyn crate::workers::Workers>| {
            collect_region(data.iter().copied(), 1., 2, None, workers, |_| true).unwrap()
        };
        assert_eq!(query(None), expected);
        assert_eq!(query(Some(&crate::workers::Reverse(3))), expected);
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
