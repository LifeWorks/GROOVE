//! Intersect three small sets of axis bins for compact site searches.
use super::{distance, Contact, Grid, Point};

const WORDS: usize = 8;
const BINS: usize = 64;
const SUBDIVISIONS: usize = 16;
type Bits = [u64; WORDS];

struct Location {
    bins: [usize; 3],
    rank: usize,
}

pub(super) fn contacts(
    points: &[Point],
    Grid { radius, width }: Grid,
    prefix: u64,
    role: &impl Fn(usize) -> u64,
    accept: &impl Fn(Contact) -> bool,
) -> Option<Vec<Contact>> {
    // Each axis covers four of the original lattice cells. More spread-out
    // populations and large batches keep the ordinary cell list.
    let scale = SUBDIVISIONS as f64 / width;
    if !(64..=64 * WORDS).contains(&points.len()) || !scale.is_normal() {
        return None;
    }
    let mut locations = Vec::with_capacity(points.len());
    let mut cursor = [0; 64];
    for p in points {
        let bin = |x: f64| (x * scale).floor() + (BINS / 2) as f64;
        let bins = p.position.map(bin);
        if !bins.iter().all(|&v| (0.0..BINS as f64).contains(&v)) {
            return None;
        }
        let bins = bins.map(|v| v as usize);
        let [x, y, z] = bins.map(|v| v / SUBDIVISIONS);
        let cell = (x * 4 + y) * 4 + z;
        cursor[cell] += 1;
        locations.push(Location { bins, rank: cell });
    }

    // Assign bits in (x, y, z, insertion) order, exactly as in probe().
    let mut start = 0;
    for n in &mut cursor {
        start += std::mem::replace(n, start);
    }
    let mut original = [0; 64 * WORDS];
    let mut axes = [[[0_u64; WORDS]; BINS + 1]; 3];
    for (i, place) in locations.iter_mut().enumerate() {
        let next = &mut cursor[place.rank];
        place.rank = *next;
        *next += 1;
        original[place.rank] = i;
        for (axis, bin) in axes.iter_mut().zip(place.bins) {
            axis[bin + 1][place.rank / 64] |= 1 << (place.rank % 64);
        }
    }
    // Exclusive prefixes. XOR of two prefixes yields the closed bin range.
    for axis in &mut axes {
        let mut prefix = [0; WORDS];
        for row in &mut axis[1..] {
            for (set, running) in row.iter_mut().zip(&mut prefix) {
                *running |= *set;
                *set = *running;
            }
        }
    }

    // The power-of-two scale preserves binary cell faces. Include an
    // extra bin at integral cutoffs and decide the final distance as usual.
    let span = (radius * scale).next_up() as usize + 1;
    let limit = (radius * radius).max(f64::MIN_POSITIVE) * (1. + 32. * f64::EPSILON);
    let mut seen = 0_u64;
    let mut earlier = [[0_u64; WORDS]; 64];
    let mut hits = Vec::new();
    for (i, place) in locations.iter().enumerate() {
        let p = points[i];
        let mask = role(i);
        if mask == 0 {
            continue;
        }
        let target = mask.rotate_left(32);
        if p.key.particle.0 >= prefix && seen & target != 0 {
            let group = &earlier[target.trailing_zeros() as usize];
            let [x, y, z] = place
                .bins
                .map(|v| (v.saturating_sub(span), (v + span + 1).min(BINS)));
            for (w, &active) in group.iter().enumerate() {
                let mut hits_in_word = active
                    & (axes[0][x.1][w] ^ axes[0][x.0][w])
                    & (axes[1][y.1][w] ^ axes[1][y.0][w])
                    & (axes[2][z.1][w] ^ axes[2][z.0][w]);
                while hits_in_word != 0 {
                    let j = original[64 * w + hits_in_word.trailing_zeros() as usize];
                    hits_in_word &= hits_in_word - 1;
                    let q = points[j];
                    if p.owner == q.owner || target & role(j) == 0 {
                        continue;
                    }
                    let [dx, dy, dz] = std::array::from_fn(|k| p.position[k] - q.position[k]);
                    if dx * dx + dy * dy + dz * dz > limit {
                        continue;
                    }
                    let r = distance(p.position, q.position);
                    if r <= radius {
                        let contact = Contact {
                            a: p.key.min(q.key),
                            b: p.key.max(q.key),
                            distance: r,
                        };
                        if accept(contact) {
                            hits.push(contact);
                        }
                    }
                }
            }
        }
        seen |= mask;
        earlier[mask.trailing_zeros() as usize][place.rank / 64] |= 1 << (place.rank % 64);
    }
    Some(hits)
}
