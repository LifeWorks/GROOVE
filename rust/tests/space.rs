#[path = "common/space_contract.rs"]
mod space_contract;
use nerdss_rs::distributed::{space::Grid, Exchange};
use std::sync::mpsc::{channel, Receiver, Sender};

struct Team {
    rank: usize,
    send: Vec<Sender<Vec<u8>>>,
    receive: Vec<Receiver<Vec<u8>>>,
}
impl Exchange for Team {
    fn rank(&self) -> usize {
        self.rank
    }
    fn size(&self) -> usize {
        self.send.len()
    }
    fn gather(&mut self, _: &[u8]) -> Result<Vec<Vec<u8>>, String> {
        Err("unexpected gather".into())
    }
    fn route(&mut self, data: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>, String> {
        assert_eq!(data.len(), self.size());
        for (dst, packet) in self.send.iter().zip(data) {
            dst.send(packet).map_err(|e| e.to_string())?;
        }
        self.receive
            .iter()
            .map(|src| src.recv().map_err(|e| e.to_string()))
            .collect()
    }
}
#[test]
fn contact_ownership_and_migration() {
    for n in [1, 2, 4, 8, 16] {
        let mut teams: Vec<_> = (0..n)
            .map(|rank| Team {
                rank,
                send: vec![],
                receive: vec![],
            })
            .collect();
        for i in 0..n {
            for j in 0..n {
                let (tx, rx) = channel();
                teams[i].send.push(tx);
                teams[j].receive.push(rx);
            }
        }
        std::thread::scope(|s| {
            for mut team in teams {
                s.spawn(move || space_contract::contract(&mut team).unwrap());
            }
        });
    }
}
#[test]
fn boundary_conventions() {
    let grid = Grid::new([20., 12., 6.], [4, 2, 2]).unwrap();
    assert_eq!(grid.owner([-10., -6., -3.]), 0);
    assert_eq!(grid.owner([0.; 3]), 14);
    assert_eq!(grid.owner([10., 6., 3.]), 15);
    assert!(Grid::new([20.; 3], [0, 2, 2]).is_err());
}
