//! Reproduce the serial SimulVolume traversal without allocating dense cells.
//! The sparse spatial index still determines the complete candidate set.
use crate::{input::Vec3, simulation::Particle, turnover::PointSlots, Contact, Endpoint};

type Cell = [i32; 3];

// Neighbor insertion order in create_cell_neighbor_list_cubic, including
// the same cell first. Every offset points forward in (z,y,x) order.
const NEIGHBORS: [Cell; 14] = [
    [0, 0, 0],
    [1, 0, 0],
    [1, 1, 0],
    [1, 1, 1],
    [1, 0, 1],
    [0, 1, 0],
    [-1, 1, 0],
    [-1, 1, 1],
    [0, 1, 1],
    [0, 0, 1],
    [-1, 0, 1],
    [-1, -1, 1],
    [0, -1, 1],
    [1, -1, 1],
];

fn neighbor_rank([x, y, z]: Cell) -> usize {
    // The order is the one above, including the same cell at rank zero.
    const RANK: [[[usize; 3]; 3]; 2] = {
        let mut table = [[[NEIGHBORS.len(); 3]; 3]; 2];
        let mut i = 0;
        while i < NEIGHBORS.len() {
            let [x, y, z] = NEIGHBORS[i];
            table[z as usize][(y + 1) as usize][(x + 1) as usize] = i;
            i += 1;
        }
        table
    };
    if (-1..=1).contains(&x) && (-1..=1).contains(&y) && (0..=1).contains(&z) {
        RANK[z as usize][(y + 1) as usize][(x + 1) as usize]
    } else {
        NEIGHBORS.len()
    }
}

pub(crate) fn dimensions(size: Vec3, cutoff: f64, n: usize) -> Cell {
    let raw = size.map(|w| (w / cutoff) as i32);
    let mut dims = raw.map(|v| v.clamp(1, 30));
    dims[2] = dims[2].max(4);
    let limit = 4000_f64.max(0.5 * (n as f64).powi(2));
    let count = |d: Cell| d.into_iter().map(f64::from).product::<f64>();
    if count(dims) <= limit {
        return dims;
    }
    // C++ tries successive integer divisors until the grid is small enough.
    // Find the first fitting divisor in bounded time even for very large boxes.
    let scaled = |k: i32| {
        [
            (raw[0] / k).max(2),
            (raw[1] / k).max(2),
            (raw[2] / k / 2).max(2),
        ]
    };
    let mut lo = 2;
    let mut hi = *raw.iter().max().unwrap();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if count(scaled(mid)) > limit {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    scaled(lo)
}

pub(crate) fn cell(point: Vec3, size: Vec3, dims: Cell) -> Cell {
    let [x, y, z] = point;
    let shifted = [
        x + size[0] / 2.,
        y + size[1] / 2.,
        size[2] / 2. - (z + 1e-6),
    ];
    std::array::from_fn(|i| {
        ((shifted[i] / (size[i] / dims[i] as f64)) as i32).clamp(0, dims[i] - 1)
    })
}

/// Order in which the serial loop reaches each particle's surface test.
pub(crate) fn visit_order(particles: &[Particle], size: Vec3, cutoff: f64) -> Vec<(Cell, usize)> {
    let dims = dimensions(size, cutoff, particles.len());
    particles
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let [x, y, z] = cell(p.center, size, dims);
            ([z, y, x], i)
        })
        .collect()
}

pub(crate) fn order_sites(
    contacts: &mut Vec<Contact>,
    particles: &[Particle],
    size: Vec3,
    cutoff: f64,
    order_rank: &[Vec<usize>],
    serial_neighbors: bool,
) {
    // For the same pair of molecules the first visited molecule's free
    // interface list determines which contact gets the first draw.
    // Within that site parse_input sorts rxnPartners by absolute site
    // index. A release reorders only the outer free list here.
    order(
        contacts,
        particles,
        size,
        cutoff,
        serial_neighbors,
        &PointSlots::default(),
        Some(order_rank),
    )
}

pub(crate) fn order_points(
    contacts: &mut Vec<Contact>,
    particles: &[Particle],
    size: Vec3,
    cutoff: f64,
    serial_neighbors: bool,
    slots: &PointSlots,
) {
    order(
        contacts,
        particles,
        size,
        cutoff,
        serial_neighbors,
        slots,
        None,
    )
}

fn order(
    contacts: &mut Vec<Contact>,
    particles: &[Particle],
    size: Vec3,
    cutoff: f64,
    serial_neighbors: bool,
    slots: &PointSlots,
    sites: Option<&[Vec<usize>]>,
) {
    if contacts.is_empty() || (!serial_neighbors && contacts.len() == 1) {
        return;
    }
    let dims = dimensions(size, cutoff, particles.len());
    let position = |p: &Particle| {
        let [x, y, z] = cell(p.center, size, dims);
        [z, y, x]
    };
    // Cache cell coordinates only when more endpoints than particles
    // would be visited. Sparse queries need just the participating sites.
    let cells = (contacts.len() > particles.len() / 2)
        .then(|| particles.iter().map(position).collect::<Vec<_>>());
    let index = |end: Endpoint| {
        // Population edits can leave holes in the ID sequence.
        let i = crate::turnover::point_slot(particles, end.particle).expect("live candidate");
        let coords = cells
            .as_ref()
            .map_or_else(|| position(&particles[i]), |c| c[i]);
        (coords, slots.rank(i))
    };
    let filter_neighbors = |pairs: &mut Vec<Contact>| {
        if serial_neighbors {
            pairs.retain(|c| {
                let a = index(c.a).0;
                let b = index(c.b).0;
                (0..3).all(|i| (a[i] - b[i]).abs() <= 1)
            });
        }
    };
    let key = |c: &Contact| {
        let a = index(c.a);
        let b = index(c.b);
        let (([z, y, x], i), ([v, u, t], j), first, second) = if a < b {
            (a, b, c.a, c.b)
        } else {
            (b, a, c.b, c.a)
        };
        let delta = [t - x, u - y, v - z];
        // Exceptionally thin boxes may span more than one neighbor. Retain
        // such contacts after ordinary neighbors, in deterministic order.
        let rank = neighbor_rank(delta);
        let (s, t) = sites.map_or((0, 0), |rows| (rows[i][first.site], second.site));
        (z, y, x, i, rank, j, s, t)
    };
    // Dense queries already visit every particle. The order of sites on
    // each particle is a permutation, so the longest row gives a radix
    // for both site fields. A point always has radix one, even for a
    // sparse query. Only sparse multi-site queries need the tuple sort.
    if sites.is_none() || cells.is_some() {
        let n = particles.len() as u64;
        let neighbors = NEIGHBORS.len() as u64 + 1;
        let width = sites.map_or(1, |rows| {
            rows.iter()
                .map(Vec::len)
                .chain(particles.iter().map(|p| p.offsets.len()))
                .max()
                .unwrap_or(1)
        }) as u64;
        let [dx, dy, dz] = dims.map(|d| d as u64);
        let cardinality = [dz, dy, dx, n, neighbors, n, width, width]
            .into_iter()
            .try_fold(1u64, u64::checked_mul);
        if let Some(cardinality) = cardinality {
            let packed = |(z, y, x, i, rank, j, s, t)| {
                let cell = (z as u64 * dy + y as u64) * dx + x as u64;
                let leading = (cell * n + i as u64) * neighbors + rank as u64;
                ((leading * n + j as u64) * width + s as u64) * width + t as u64
            };
            // For a dense query each cell is already known. The forward
            // neighbor table covers every admissible displacement once.
            // Append the input index to break ties exactly as a stable sort.
            let bits = usize::BITS - (contacts.len() - 1).leading_zeros();
            if cells.is_some() && contacts.len() >= 32 && cardinality <= u64::MAX >> bits {
                let mut order = Vec::with_capacity(contacts.len());
                for (i, c) in contacts.iter().enumerate() {
                    let tuple = key(c);
                    if !serial_neighbors || tuple.4 < NEIGHBORS.len() {
                        order.push((packed(tuple) << bits) | i as u64);
                    }
                }
                order.sort_unstable();
                let mask = (1_u64 << bits) - 1;
                *contacts = order
                    .into_iter()
                    .map(|v| contacts[(v & mask) as usize])
                    .collect();
                return;
            }
            filter_neighbors(contacts);
            contacts.sort_by_cached_key(|c| packed(key(c)));
            return;
        }
    }
    filter_neighbors(contacts);
    contacts.sort_by_cached_key(key);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn particles() -> Vec<Particle> {
        [(10, -35.), (20, -45.), (30, -42.), (40, 35.)]
            .into_iter()
            .map(|(id, x)| Particle {
                id: crate::ParticleId(id),
                kind: 0,
                center: [x, 0., 0.],
                offsets: vec![[0.; 3]; 2],
                states: vec![0; 2],
            })
            .collect()
    }

    fn contact(a: u64, i: usize, b: u64, j: usize) -> Contact {
        Contact {
            a: Endpoint::new(a, i),
            b: Endpoint::new(b, j),
            distance: 1.,
        }
    }

    #[test]
    fn molecule_order_precedes_reordered_sites_even_when_second_id_leads() {
        let particles = particles();
        let ranks = vec![vec![0, 1], vec![1, 0], vec![0, 1], vec![0, 1]];
        let local = contact(20, 0, 30, 0);
        let first = contact(10, 0, 20, 1);
        let next = contact(10, 1, 20, 1);
        let last = contact(10, 0, 20, 0);
        let far = contact(20, 1, 40, 1);
        let mut contacts = vec![far, last, next, local, first];
        order_sites(&mut contacts, &particles, [100.; 3], 10., &ranks, false);
        assert_eq!(contacts, [local, first, next, last, far]);
        order_sites(&mut contacts, &particles, [100.; 3], 10., &ranks, true);
        assert_eq!(contacts, [local, first, next, last]);
        let mut sparse = vec![far, next];
        order_sites(&mut sparse, &particles, [100.; 3], 10., &ranks, true);
        assert_eq!(sparse, [next]);
    }

    #[test]
    fn combined_neighbor_and_stable_index_sort_matches_tuple_order() {
        let base = particles();
        let ranks = vec![vec![0, 1], vec![1, 0], vec![0, 1], vec![0, 1]];
        let mut sparse = base.clone();
        let mut more_ranks = ranks.clone();
        for id in 50..180 {
            let mut spectator = base[0].clone();
            spectator.id = crate::ParticleId(id);
            sparse.push(spectator);
            more_ranks.push(vec![0, 1]);
        }
        let mut input = Vec::new();
        for i in 0..65 {
            let a = 10 * (1 + i % 2);
            let b = 10 * (3 + i / 3 % 2);
            let mut c = contact(a, (i / 4 % 2) as usize, b, (i / 5 % 2) as usize);
            c.distance = 1. + i as f64;
            input.push(c);
        }
        for serial in [true, false] {
            let mut actual = input.clone();
            let mut expected = input.clone();
            order_sites(&mut actual, &base, [100.; 3], 10., &ranks, serial);
            order_sites(&mut expected, &sparse, [100.; 3], 10., &more_ranks, serial);
            assert_eq!(actual, expected);
            assert_eq!(actual.len() < input.len(), serial);
        }
    }

    #[test]
    fn dense_and_sparse_keys_agree_on_duplicate_and_reordered_visits() {
        let mut particles = particles();
        let mut ranks = vec![vec![0, 1], vec![1, 0], vec![0, 1], vec![0, 1]];
        let input = vec![
            contact(10, 0, 20, 0),
            contact(10, 1, 20, 1),
            contact(20, 1, 40, 0),
            contact(20, 0, 30, 1),
            contact(10, 0, 20, 1),
            Contact {
                distance: 2.,
                ..contact(10, 0, 20, 0)
            },
        ];
        let mut dense = input.clone();
        order_sites(&mut dense, &particles, [100.; 3], 10., &ranks, false);
        // Keep the same grid and participating molecules. Additional
        // spectators make the original tuple sort preferable.
        for id in 50..58 {
            let mut spectator = particles[0].clone();
            spectator.id = crate::ParticleId(id);
            particles.push(spectator);
            ranks.push(vec![0, 1]);
        }
        let mut sparse = input;
        order_sites(&mut sparse, &particles, [100.; 3], 10., &ranks, false);
        assert_eq!(dense, sparse);
        assert_eq!(dense[3].distance, 1.);
        assert_eq!(dense[4].distance, 2.);
    }

    #[test]
    fn sparse_points_follow_serial_tail_replacement_with_retired_ids() {
        let mut slots = PointSlots::default();
        slots.restore(vec![0, 2, 1, 3]).unwrap();
        let a = contact(10, 0, 20, 0);
        let b = contact(10, 0, 30, 0);
        let mut contacts = vec![a, b];
        order_points(&mut contacts, &particles(), [100.; 3], 10., true, &slots);
        assert_eq!(contacts, [b, a]);
    }

    #[test]
    fn dimensions_and_axis_conventions() {
        let size = [939.993; 3];
        let dims = dimensions(size, 16.6969, 3);
        assert_eq!(dims, [18, 18, 9]);
        assert_eq!(dimensions(size, 16.6969, 2000), [30, 30, 30]);
        assert_eq!(cell([0.; 3], size, dims), [9, 9, 4]);
        assert_eq!(cell([0.; 3], [100.; 3], [4; 3]), [2, 2, 1]);
        assert_eq!(cell([50., -50., -50.], [100.; 3], [4; 3]), [3, 0, 3]);
        assert!(dimensions([1.; 3], 1e-30, 2).iter().product::<i32>() <= 4000);
    }

    #[test]
    fn forward_neighbors_cover_every_direction_once() {
        for x in -1..=1 {
            for y in -1..=1 {
                for z in -1..=1 {
                    assert_eq!(
                        neighbor_rank([x, y, z]),
                        NEIGHBORS
                            .iter()
                            .position(|&d| d == [x, y, z])
                            .unwrap_or(NEIGHBORS.len())
                    );
                    assert_eq!(
                        NEIGHBORS
                            .iter()
                            .filter(|&&d| d == [x, y, z] || d == [-x, -y, -z])
                            .count(),
                        1
                    );
                }
            }
        }
    }
}
