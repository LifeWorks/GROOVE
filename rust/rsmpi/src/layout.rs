//! Same 8-byte little-endian length headers as the Open MPI 4 transport.
use super::Result;
use mpi::Count;

pub(super) fn lengths(packets: &[Vec<u8>]) -> Vec<u8> {
    packets
        .iter()
        .flat_map(|p| (p.len() as u64).to_le_bytes())
        .collect()
}

pub(super) struct Layout {
    pub counts: Vec<Count>,
    pub offsets: Vec<Count>,
    pub total: usize,
}

impl Layout {
    pub fn new(headers: &[u8]) -> Result<Self> {
        let mut counts = Vec::with_capacity(headers.len() / 8);
        let mut offsets = Vec::with_capacity(headers.len() / 8);
        let mut total: Count = 0;
        for bytes in headers.chunks(8) {
            let raw = u64::from_le_bytes(bytes.try_into().map_err(|_| "invalid length header")?);
            let n = Count::try_from(raw).map_err(|_| "rank message exceeds MPI count")?;
            offsets.push(total);
            counts.push(n);
            total = total
                .checked_add(n)
                .ok_or("combined messages exceed MPI displacement")?;
        }
        Ok(Self {
            counts,
            offsets,
            total: total as usize,
        })
    }

    pub fn pack(&self, packets: Vec<Vec<u8>>) -> Vec<u8> {
        let mut parts = packets.into_iter();
        let mut data = parts.next().unwrap_or_default();
        data.reserve(self.total - data.len());
        for part in parts {
            data.extend(part);
        }
        // Keep the all-idle collective active with zero counts on every rank.
        if data.is_empty() {
            data.push(0);
        }
        data
    }

    pub fn buffer(&self) -> Vec<u8> {
        vec![0; self.total.max(1)]
    }

    pub fn unpack(&self, data: &[u8]) -> Vec<Vec<u8>> {
        self.offsets
            .iter()
            .zip(&self.counts)
            .map(|(&at, &n)| data[at as usize..(at + n) as usize].to_vec())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn little_endian_headers_and_sparse_rank_order() {
        for packets in [
            vec![vec![], vec![1, 2, 3], vec![], vec![9]],
            vec![vec![]; 4],
        ] {
            let headers = lengths(&packets);
            assert_eq!(headers[8..16], (packets[1].len() as u64).to_le_bytes());
            let layout = Layout::new(&headers).unwrap();
            assert_eq!(layout.unpack(&layout.pack(packets.clone())), packets);
        }
    }
}
