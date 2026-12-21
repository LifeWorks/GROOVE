#[path = "../../tests/common/space_contract.rs"]
mod space_contract;
#[path = "../src/transport.rs"]
mod transport;

use nerdss_rs::distributed::Exchange;

fn main() -> std::process::ExitCode {
    let result = transport::run(false, |team| {
        let table = space_contract::contract(team)?;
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
