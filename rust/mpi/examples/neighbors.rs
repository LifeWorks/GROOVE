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
