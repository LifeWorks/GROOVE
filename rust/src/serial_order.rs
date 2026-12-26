//! Reproduce the serial SimulVolume traversal without allocating dense cells.
//! The sparse spatial index still determines the complete candidate set.
use crate::{input::Vec3, simulation::Particle, Contact};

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
    let dims = dimensions(size, cutoff, particles.len());
    // For the same pair of molecules the first visited molecule's free
    // interface list determines which contact gets the first draw.
    // Within that site parse_input sorts rxnPartners by absolute site
    // index. A release reorders only the outer free list here.
    contacts.sort_by_cached_key(|c| {
        let key = |end: crate::Endpoint| {
            let i = crate::turnover::point_slot(particles, end.particle).expect("live site");
            let [x, y, z] = cell(particles[i].center, size, dims);
            (z, y, x, i, order_rank[i][end.site])
        };
        let a = key(c.a);
        let b = key(c.b);
        if a < b {
            (a.4, c.b.site)
        } else {
            (b.4, c.a.site)
        }
    });
    order(contacts, particles, size, cutoff, serial_neighbors)
}

pub(crate) fn order(
    contacts: &mut Vec<Contact>,
    particles: &[Particle],
    size: Vec3,
    cutoff: f64,
    serial_neighbors: bool,
) {
    order_points(
        contacts,
        particles,
        size,
        cutoff,
        serial_neighbors,
        &Default::default(),
    )
}

pub(crate) fn order_points(
    contacts: &mut Vec<Contact>,
    particles: &[Particle],
    size: Vec3,
    cutoff: f64,
    serial_neighbors: bool,
    slots: &crate::turnover::PointSlots,
) {
    let dims = dimensions(size, cutoff, particles.len());
    let index = |end: crate::Endpoint| {
        // Population edits can leave holes in the ID sequence.
        let i = crate::turnover::point_slot(particles, end.particle).expect("live candidate");
        let [x, y, z] = cell(particles[i].center, size, dims);
        ([z, y, x], slots.rank(i))
    };
    if serial_neighbors {
        contacts.retain(|c| {
            let a = index(c.a).0;
            let b = index(c.b).0;
            (0..3).all(|i| (a[i] - b[i]).abs() <= 1)
        });
    }
    contacts.sort_by_cached_key(|c| {
        let a = index(c.a);
        let b = index(c.b);
        let (([z, y, x], i), ([v, u, t], j)) = if a < b { (a, b) } else { (b, a) };
        let delta = [t - x, u - y, v - z];
        // Exceptionally thin boxes may span more than one neighbor. Retain
        // such contacts after ordinary neighbors, in deterministic order.
        let rank = NEIGHBORS
            .iter()
            .position(|&d| d == delta)
            .unwrap_or(NEIGHBORS.len());
        (z, y, x, i, rank, j)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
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
