//! Shared checks for a recorded transport and the live MPI example.
use nerdss_rs::distributed::Exchange;

pub fn packet(round: usize, src: usize, dst: usize, ranks: usize) -> Option<Vec<u8>> {
    if src == dst {
        return None;
    }
    let active = match round {
        0 | 5 => false,
        1 => dst == (src + 1) % ranks,
        2 => src == ranks - 1,
        3 => dst == 0,
        4 => src.abs_diff(dst) == 1 && src != 1 && dst != 1,
        _ => unreachable!(),
    };
    active.then(|| {
        let mut bytes = vec![round as u8, src as u8, dst as u8];
        bytes.resize(3 + src * 131 + dst * 17, 0);
        bytes
    })
}

pub fn contract(team: &mut dyn Exchange) -> Result<Vec<(usize, usize)>, String> {
    let (rank, n) = (team.rank(), team.size());
    let mut totals = Vec::new();
    for round in 0..6 {
        let mut sends = Vec::new();
        for peer in (0..n).rev() {
            if let Some(data) = packet(round, rank, peer, n) {
                sends.push((peer, data));
            } else if round == 5 && peer != rank {
                sends.push((peer, vec![]));
            }
        }
        let received = team.neighbors(sends)?;
        let expected: Vec<_> = (0..n)
            .filter_map(|src| packet(round, src, rank, n).map(|msg| (src, msg)))
            .collect();
        if received != expected {
            return Err(format!(
                "neighbor contract mismatch on rank {rank} round {round}"
            ));
        }
        totals.push((received.len(), received.iter().map(|(_, p)| p.len()).sum()));
    }
    Ok(totals)
}
