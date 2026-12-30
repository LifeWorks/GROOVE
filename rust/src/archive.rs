//! Named and positional NERDSS restart exchange.
mod bridge;
mod json;
pub(crate) use bridge::{read, Format};
mod reactions;
mod records;
mod save;
pub(crate) use save::named;
mod wire;

use crate::Result;
pub(crate) use json::J;
use wire::Wire;

fn decode(text: &str, internal: bool) -> Result<J> {
    let mut wire = Wire::input(text);
    wire.internal = internal;
    let mut root = J::object();
    wire.records(&mut root)
        .map_err(|e| format!("archive line {}: {e}", wire.line))?;
    Ok(root)
}
fn encode(root: &mut J, internal: bool) -> Result<String> {
    let mut wire = Wire::output();
    wire.internal = internal;
    wire.records(root)
        .map_err(|e| format!("archive row {}: {e}", wire.line + 1))?;
    Ok(wire.text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf};

    #[test]
    #[ignore = "requires the pinned NERDSS 1.4 conversions and a PBS work directory"]
    fn reference_archives() {
        let source = PathBuf::from(std::env::var_os("GROOVE_ARCHIVES").unwrap());
        let target = PathBuf::from(std::env::var_os("TMPDIR").unwrap());
        let mut failures = Vec::new();
        let mut count = 0;
        for row in fs::read_to_string(source.join("upstream/cases.tsv"))
            .unwrap()
            .lines()
        {
            if row.trim().is_empty() || row.starts_with('#') {
                continue;
            }
            let name = row.split('\t').next().unwrap();
            let run = || -> Result<()> {
                let json = source.join(format!("cases/{name}/DATA/restart.json"));
                let dat = source.join(format!("cases/{name}_norm/reference.dat"));
                let mut original = J::parse(&crate::read(&json)?)?;
                let text = encode(&mut original, false)?;
                let round = decode(&text, false)?;
                fs::write(target.join(format!("{name}.dat")), text).map_err(|e| e.to_string())?;
                fs::write(target.join(format!("{name}.json")), round.to_string())
                    .map_err(|e| e.to_string())?;
                let imported = decode(&crate::read(&dat)?, false)?;
                fs::write(
                    target.join(format!("{name}-dat.json")),
                    imported.to_string(),
                )
                .map_err(|e| e.to_string())?;
                Ok(())
            };
            count += 1;
            match run() {
                Ok(()) => println!("PASS mapped {name}"),
                Err(e) => {
                    println!("FAIL mapped {name} {e}");
                    failures.push(name.to_string());
                }
            }
        }
        assert_eq!(count, 11);
        assert!(failures.is_empty(), "{failures:?}");
    }
}
