//! Whole-box snapshots for the distributed solver. Each group is encoded
//! once by its owner. A compact list of stable IDs accompanies its JSON
//! only for the root collection, never in the serial-format output.
use super::{put, take, Exchange, Result};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{self, BufWriter, Write},
    path::Path,
};

pub(super) struct Frame {
    local: BufWriter<File>,
    packet: Option<Vec<u8>>,
    first: bool,
}

impl Frame {
    pub(super) fn group(
        &mut self,
        members: impl ExactSizeIterator<Item = u64>,
        encode: impl FnOnce(&mut Vec<u8>) -> io::Result<()>,
    ) -> io::Result<()> {
        let mut data = Vec::new();
        encode(&mut data)?;
        if let Some(packet) = &mut self.packet {
            put(packet, members.len() as u64);
            for id in members {
                put(packet, id);
            }
            put(packet, data.len() as u64);
            packet.extend_from_slice(&data);
        }
        if !self.first {
            self.local.write_all(b",")?;
        }
        self.first = false;
        self.local.write_all(&data)
    }
}

fn ordered(packets: &[Vec<u8>]) -> Result<BTreeMap<u64, &[u8]>> {
    let mut components = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for (owner, packet) in packets.iter().enumerate() {
        let Some((&status, mut bytes)) = packet.split_first() else {
            return Err(format!("missing bonded frame from rank {owner}"));
        };
        if status != 0 {
            return Err(format!(
                "rank {owner} bonded output failed: {}",
                String::from_utf8_lossy(bytes)
            ));
        }
        while !bytes.is_empty() {
            let count = take(&mut bytes)?;
            if count < 2 {
                return Err("expected a bonded group".into());
            }
            let first = take(&mut bytes)?;
            let mut last = first;
            if !seen.insert(first) {
                return Err(format!("duplicate bonded member {first}"));
            }
            for _ in 1..count {
                let id = take(&mut bytes)?;
                if id <= last || !seen.insert(id) {
                    return Err(format!("unordered or duplicate bonded member {id}"));
                }
                last = id;
            }
            let len =
                usize::try_from(take(&mut bytes)?).map_err(|_| "invalid bonded record length")?;
            let (json, rest) = bytes
                .split_at_checked(len)
                .ok_or("incomplete bonded object")?;
            if !json.starts_with(b"{") || !json.ends_with(b"}") {
                return Err("invalid bonded object".into());
            }
            components.insert(first, json);
            bytes = rest;
        }
    }
    Ok(components)
}

fn publish(dir: &Path, step: u64, packets: &[Vec<u8>]) -> Result<()> {
    let rows = ordered(packets)?;
    let tmp = dir.join(format!("{step}.json.tmp"));
    let path = dir.join(format!("{step}.json"));
    let write = || -> io::Result<()> {
        let mut out = BufWriter::new(File::create_new(&tmp)?);
        out.write_all(b"[")?;
        for (i, group) in rows.values().enumerate() {
            if i != 0 {
                out.write_all(b",")?;
            }
            out.write_all(group)?;
        }
        out.write_all(b"]\n")?;
        out.flush()?;
        drop(out);
        fs::rename(&tmp, &path)
    };
    write().map_err(|e| format!("{}: {e}", path.display()))
}

pub(super) fn write(
    team: &mut dyn Exchange,
    dir: &Path,
    step: u64,
    global: bool,
    emit: impl FnOnce(&mut Frame) -> io::Result<()>,
) -> Result<()> {
    let dir = dir.join("COMPLEXES");
    let local = || -> io::Result<Option<Vec<u8>>> {
        let path = dir.join(format!("{}_{step}.json", team.rank()));
        let mut frame = Frame {
            local: BufWriter::new(File::create_new(path)?),
            packet: global.then(|| vec![0]),
            first: true,
        };
        frame.local.write_all(b"[")?;
        emit(&mut frame)?;
        frame.local.write_all(b"]\n")?;
        frame.local.flush()?;
        Ok(frame.packet)
    };
    let packet = match local() {
        Ok(None) => return Ok(()),
        Ok(Some(packet)) => packet,
        Err(e) if global => {
            let mut packet = vec![1];
            packet.extend_from_slice(e.to_string().as_bytes());
            packet
        }
        Err(e) => return Err(e.to_string()),
    };
    let packets = team.collect_work(packet)?;
    let mut message = Vec::new();
    if team.rank() == 0 {
        if let Err(error) = publish(&dir, step, &packets) {
            message = error.into_bytes();
        }
    }
    let reply = team.broadcast_from(0, message)?;
    if reply.is_empty() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&reply).into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bonded_packets_sort_by_member_and_reject_duplicate_owners() {
        let packet = |ids: [u64; 2]| {
            let mut out = vec![0];
            for value in [2, ids[0], ids[1], 2] {
                put(&mut out, value);
            }
            out.extend_from_slice(b"{}");
            out
        };
        let rows = [packet([4, 5]), vec![0], packet([1, 7])];
        assert_eq!(
            ordered(&rows).unwrap().into_keys().collect::<Vec<_>>(),
            [1, 4]
        );
        assert!(ordered(&[vec![0], vec![0]]).unwrap().is_empty());
        assert!(ordered(&[packet([4, 7]), packet([1, 7])]).is_err());
        assert!(ordered(&[packet([4, 1])]).is_err());
        assert!(ordered(&[vec![1, b'x']]).unwrap_err().contains("rank 0"));
    }
}
