//! Split polar candidate tests between ranks in consecutive stream order.
//! A bit denotes an accepted pair. Only owners evaluate Gaussian scales.
use super::{block, checked, put, seal, take, Exchange, Result, Rng};

fn packet(rng: &Rng, step: u64, start: usize, count: usize, rank: usize, size: usize) -> Vec<u8> {
    let range = block(count, rank, size);
    let mut msg = b"NRPA\x01".to_vec();
    for v in [step, start as u64, count as u64, rank as u64, size as u64] {
        put(&mut msg, v);
    }
    let mut probe = rng.clone();
    probe.skip_uniforms(2 * (start + 64 * range.start));
    for _ in range {
        let mut mask = 0u64;
        for i in 0..64 {
            if probe.polar_candidate().is_some() {
                mask |= 1 << i;
            }
        }
        put(&mut msg, mask);
    }
    seal(&mut msg);
    msg
}

pub(super) struct Stream {
    masks: Vec<u64>,
    word: usize,
    used: usize,
}

impl Stream {
    pub(super) fn new(
        rng: &Rng,
        step: u64,
        required: usize,
        team: &mut dyn Exchange,
    ) -> Result<Self> {
        let mut masks = Vec::new();
        let mut missing = required;
        let size = team.size();
        while missing > 0 {
            // Reserve a small tail beyond the expected 4/pi candidates per
            // normal. A short batch extends from the first untested pair.
            let count = (missing * 128).div_ceil(6400) + 1;
            let start = masks.len() * 64;
            let local = packet(rng, step, start, count, team.rank(), size);
            let packets = team.gather(&local)?;
            if packets.len() != size {
                return Err("missing polar masks".into());
            }
            for (rank, msg) in packets.iter().enumerate() {
                let mut rows = checked(msg)?
                    .strip_prefix(b"NRPA\x01")
                    .ok_or("bad polar header")?;
                for v in [step, start as u64, count as u64, rank as u64, size as u64] {
                    if take(&mut rows)? != v {
                        return Err("misrouted polar mask".into());
                    }
                }
                if rows.len() != block(count, rank, size).len() * 8 {
                    return Err("bad polar length".into());
                }
                while !rows.is_empty() {
                    let mask = take(&mut rows)?;
                    missing = missing.saturating_sub(mask.count_ones() as usize);
                    masks.push(mask);
                }
            }
        }
        Ok(Self {
            masks,
            word: 0,
            used: 0,
        })
    }

    // Return the exact number of MT words consumed by these normals.
    pub(super) fn consume(&mut self, n: usize) -> Result<usize> {
        let before = self.used;
        for _ in 0..n {
            while self.masks.get(self.word) == Some(&0) {
                self.word += 1;
            }
            let mask = self.masks.get_mut(self.word).ok_or("short polar stream")?;
            self.used = 64 * self.word + mask.trailing_zeros() as usize + 1;
            *mask &= *mask - 1;
        }
        Ok(2 * (self.used - before))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Team(Rng, bool);
    impl Exchange for Team {
        fn size(&self) -> usize {
            5
        }
        fn rank(&self) -> usize {
            0
        }
        fn gather(&mut self, local: &[u8]) -> Result<Vec<Vec<u8>>> {
            let mut header = &local[5..];
            let step = take(&mut header)?;
            let start = take(&mut header)? as usize;
            let count = take(&mut header)? as usize;
            let mut packets: Vec<_> = (0..5)
                .map(|r| packet(&self.0, step, start, count, r, 5))
                .collect();
            assert_eq!(packets[0], local);
            if self.1 {
                packets.swap(1, 2);
            }
            Ok(packets)
        }
    }

    #[test]
    fn uneven_blocks_and_mt_refills_preserve_local_samples() {
        for n in [1, 127, 773, 12101] {
            let mut rng = Rng::new(47);
            rng.skip_uniforms(619);
            let mut team = Team(rng.clone(), false);
            let mut stream = Stream::new(&rng, 31, n * 3, &mut team).unwrap();
            let mut serial = rng.clone();
            for i in 0..n {
                let count = stream.consume(3).unwrap();
                let expected = serial.displacement([1.; 3], 0.1);
                if i % 5 == 1 {
                    assert_eq!(rng.displacement([1.; 3], 0.1), expected);
                } else {
                    rng.skip_uniforms(count);
                }
            }
            assert_eq!(rng.next, serial.next);
            assert_eq!(rng.words, serial.words);
            team.1 = true;
            assert!(Stream::new(&team.0.clone(), 31, n * 3, &mut team).is_err());
        }
    }
}
