#[path = "common/sparse_contract.rs"]
mod sparse_contract;
use nerdss_rs::distributed::Exchange;

struct Recorded {
    rank: usize,
    ranks: usize,
    round: usize,
}
impl Exchange for Recorded {
    fn rank(&self) -> usize {
        self.rank
    }
    fn size(&self) -> usize {
        self.ranks
    }
    fn gather(&mut self, _: &[u8]) -> Result<Vec<Vec<u8>>, String> {
        Err("neighbor exchange should use routing".into())
    }
    fn route(&mut self, outgoing: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>, String> {
        let send = |s, d| sparse_contract::packet(self.round, s, d, self.ranks).unwrap_or_default();
        let expected: Vec<_> = (0..self.ranks).map(|d| send(self.rank, d)).collect();
        assert_eq!(outgoing, expected);
        let received = (0..self.ranks).map(|s| send(s, self.rank)).collect();
        self.round += 1;
        Ok(received)
    }
}

#[test]
fn neighbor_contract_includes_asymmetric_and_idle_rounds() {
    for ranks in [1, 2, 4] {
        for rank in 0..ranks {
            let mut transport = Recorded {
                rank,
                ranks,
                round: 0,
            };
            let results = sparse_contract::contract(&mut transport).unwrap();
            assert_eq!(transport.round, 6);
            assert_eq!(results[0], (0, 0));
            assert_eq!(results[5], (0, 0));
            assert_eq!(results[3].0, if rank == 0 { ranks - 1 } else { 0 });
        }
    }
}

#[test]
fn reject_duplicate_and_non_neighbor_destinations_before_routing() {
    let mut transport = Recorded {
        rank: 1,
        ranks: 4,
        round: 0,
    };
    for sends in [
        vec![(1, vec![1])],
        vec![(4, vec![])],
        vec![(0, vec![]), (0, vec![2])],
    ] {
        assert!(transport.neighbors(sends).is_err());
    }
    assert_eq!(transport.round, 0);
}
