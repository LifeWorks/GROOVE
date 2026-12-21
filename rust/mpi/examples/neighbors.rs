#[path = "../../tests/common/sparse_contract.rs"]
mod sparse_contract;
#[path = "../src/transport.rs"]
mod transport;

use nerdss_rs::distributed::Exchange;

fn main() -> std::process::ExitCode {
    let result = transport::run(false, |team| {
        if team.gather(&[])? != vec![Vec::<u8>::new(); team.size()] {
            return Err("inconsistent empty gather".into());
        }
        let rounds = sparse_contract::contract(team)?;
        team.begin_exchange_profile()?;
        let empty = team.gather(&[])?;
        let timed = sparse_contract::contract(team)?;
        let profile = team.finish_exchange_profile()?;
        let expected_idle = (0..6)
            .filter(|&round| {
                (0..team.size()).all(|other| {
                    sparse_contract::packet(round, team.rank(), other, team.size()).is_none()
                        && sparse_contract::packet(round, other, team.rank(), team.size()).is_none()
                })
            })
            .count();
        if empty != vec![Vec::<u8>::new(); team.size()]
            || rounds != timed
            || profile.alltoall_calls != 12
            || profile.allgather_calls != 1
            || profile.idle_routes != expected_idle as u64
        {
            return Err(format!(
                "unexpected timed exchange on rank {}: {profile:?}",
                team.rank()
            ));
        }
        let stats = format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            team.size(),
            team.rank(),
            profile.alltoall_calls,
            profile.allgather_calls,
            profile.idle_routes,
            profile.pack_ns,
            profile.post_ns,
            profile.wait_ns,
            profile.unpack_ns
        );
        let profiles = team.gather(stats.as_bytes())?;
        let mut table = String::new();
        for (step, (count, bytes)) in rounds.into_iter().enumerate() {
            table.push_str(&format!(
                "{}\t{}\t{step}\t{count}\t{bytes}\n",
                team.size(),
                team.rank()
            ));
        }
        let records = team.gather(table.as_bytes())?;
        if team.rank() == 0 {
            for row in profiles {
                eprintln!(
                    "neighbor_profile\t{}",
                    String::from_utf8(row).map_err(|e| e.to_string())?
                );
            }
            for rows in records {
                print!("{}", String::from_utf8(rows).map_err(|e| e.to_string())?);
            }
        }
        Ok(())
    });
    if let Err(e) = result {
        eprintln!("{e}");
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}
