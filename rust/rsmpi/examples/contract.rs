//! Live collective contract for each installed MPI implementation.
#[path = "../../tests/common/sparse_contract.rs"]
mod sparse_contract;

fn main() -> std::process::ExitCode {
    nerdss_rs_rsmpi::run(false, |world| {
        let (rank, n) = (world.rank(), world.size());
        let empty = vec![Vec::<u8>::new(); n];
        if world.gather(&[])? != empty {
            return Err("empty gather disagreed".into());
        }
        for root in [0, n - 1] {
            let data = (0..n).map(|i| vec![i as u8; i * 5]).collect::<Vec<_>>();
            let packets = if rank == root { data.clone() } else { vec![] };
            let packet = world.scatter_from(root, packets)?;
            let replies = world.collect_work(packet.clone())?;
            let expected = if rank == 0 { data.clone() } else { vec![] };
            let message = if rank == root {
                data[root].clone()
            } else {
                vec![]
            };
            if world.broadcast_from(root, message)? != data[root]
                || replies != expected
                || packet != data[rank]
            {
                return Err("work assignment or broadcast disagreed".into());
            }
        }
        let expected = sparse_contract::contract(world)?;
        world.begin_exchange_profile()?;
        let gathered = world.gather(&[])?;
        let packets = world.gather(&vec![rank as u8; rank])?;
        let timed = sparse_contract::contract(world)?;
        let profile = world.finish_exchange_profile()?;
        let idle = (0..6)
            .filter(|&round| {
                (0..n).all(|other| {
                    sparse_contract::packet(round, rank, other, n).is_none()
                        && sparse_contract::packet(round, other, rank, n).is_none()
                })
            })
            .count();
        if gathered != empty
            || packets != (0..n).map(|r| vec![r as u8; r]).collect::<Vec<_>>()
            || timed != expected
            || profile.alltoall_calls != 12
            || profile.allgather_calls != if n == 1 { 2 } else { 3 }
            || profile.idle_routes != idle as u64
        {
            return Err(format!("profile disagreed on rank {rank}: {profile:?}"));
        }
        if rank == 0 {
            println!("contract passed ranks={n} rounds=6 profiled_rounds=6");
        }
        Ok(())
    })
}
