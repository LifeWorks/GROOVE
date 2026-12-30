//! Join receipt-linked native segments in chronological order. A copied
//! project is portable because each restart stages its parent checkpoint.
use crate::{
    project::{Record, default_output, display, filename, relative},
    task::{Result, io},
};
use nerdss_rs::analysis::{Run, SegmentKind, join_segments};
use serde_json::json;
use std::{
    collections::BTreeSet,
    fs,
    io::{BufRead, BufReader, BufWriter, Write},
    path::{Path, PathBuf},
};

fn identical(a: &Path, b: &Path) -> Result<bool> {
    let mut a = BufReader::new(fs::File::open(a).map_err(io)?);
    let mut b = BufReader::new(fs::File::open(b).map_err(io)?);
    loop {
        let x = a.fill_buf().map_err(io)?;
        let y = b.fill_buf().map_err(io)?;
        let n = x.len().min(y.len());
        if n == 0 {
            return Ok(x.is_empty() && y.is_empty());
        }
        if x[..n] != y[..n] {
            return Ok(false);
        }
        a.consume(n);
        b.consume(n);
    }
}

pub(crate) fn lineage(mut r: Record) -> Result<Vec<Record>> {
    if r.receipt["stream"] != "native_checkpoint" {
        return Err("Choose a native continuation to join its preceding segments.".into());
    }
    let base = r.run.path.parent().ok_or("Missing run root")?.to_owned();
    let mut seen = BTreeSet::new();
    let mut records = vec![];
    loop {
        if !seen.insert(r.run.path.clone()) {
            return Err("Cycle in checkpoint lineage.".into());
        }
        if r.state != "completed" {
            return Err(format!(
                "{} did not complete. Review the original outputs.",
                r.label()
            ));
        }
        if r.run.path == base {
            if r.receipt["stream"] != "seed" {
                return Err("The original batch start is missing.".into());
            }
            records.push(r);
            break;
        }
        let original = Path::new(
            r.receipt["directory"]
                .as_str()
                .ok_or("Missing receipt directory")?,
        );
        let saved = Path::new(
            r.receipt["checkpoint"]
                .as_str()
                .ok_or("Missing recorded checkpoint")?,
        );
        let suffix = saved
            .strip_prefix(original.parent().ok_or("Invalid run directory")?)
            .map_err(|_| "The checkpoint belongs to another batch.")?;
        if !suffix.ends_with("DATA/restart.rsdat") {
            return Err("Expected a native parent DATA/restart.rsdat in this batch.".into());
        }
        let part = suffix
            .parent()
            .and_then(Path::parent)
            .ok_or("Missing preceding segment")?;
        if !part.as_os_str().is_empty()
            && (part.components().count() != 1 || part.file_name().is_none())
        {
            return Err("The preceding segment must belong to this replica.".into());
        }
        let dir = base.join(part);
        if !identical(
            &dir.join("DATA/restart.rsdat"),
            &r.run.path.join("restart.rsdat"),
        )? {
            return Err("The staged checkpoint differs from the parent. No outputs joined.".into());
        }
        let prior = Record::read(Run {
            relative: relative(&base, &dir),
            id: filename(&dir),
            path: dir,
        });
        if prior.seed() != r.seed()
            || prior.receipt["profile"] != r.receipt["profile"]
            || prior.receipt["index"] != r.receipt["index"]
        {
            return Err("The selected parts have inconsistent seeds, profiles or indices.".into());
        }
        records.push(r);
        r = prior;
    }
    records.reverse();
    Ok(records)
}

pub fn merge(root: &Path, last: Record) -> Result<Record> {
    let records = lineage(last)?;
    let dest = default_output(&records[0].run.path, "joined");
    let source = records
        .iter()
        .map(|r| json!({"segment":filename(&r.run.path),"receipt":r.receipt}))
        .collect::<Vec<_>>();
    let mut tables = Vec::new();
    for (what, name) in [
        (SegmentKind::Counts, "copy_numbers_time.dat"),
        (SegmentKind::Observables, "observables_time.dat"),
        (SegmentKind::Histogram, "histogram_complexes_time.dat"),
    ] {
        let files: Vec<PathBuf> = records
            .iter()
            .map(|r| r.run.path.join("DATA").join(name))
            .collect();
        if files.iter().all(|p| !p.is_file()) && name != "copy_numbers_time.dat" {
            continue;
        }
        if let Some(p) = files.iter().find(|p| !p.is_file()) {
            return Err(format!(
                "Missing {}. Keep all segments together.",
                display(p)
            ));
        }
        tables.push((
            what,
            name,
            files.iter().map(|p| display(p)).collect::<Vec<_>>(),
        ));
    }
    fs::create_dir(&dest).map_err(io)?;
    let stage = dest.join(".partial");
    fs::create_dir(&stage).map_err(io)?;
    for (what, name, paths) in tables {
        let mut writer = BufWriter::new(fs::File::create_new(stage.join(name)).map_err(io)?);
        join_segments(what, &paths, &mut writer)
            .map_err(|e| format!("{e}. Partial output retained under {}.", display(&dest)))?;
        writer.flush().map_err(io)?;
    }
    let provenance = json!({"format":1,"status":"Joined","stream":"joined","segments":source,"initial_seed":records[0].seed(),"profile":records[0].receipt["profile"]});
    fs::write(
        dest.join("studio-history.json"),
        serde_json::to_vec_pretty(&provenance).map_err(|e| e.to_string())?,
    )
    .map_err(io)?;
    fs::rename(&stage, dest.join("DATA")).map_err(io)?;
    Ok(Record::read(Run {
        relative: relative(root, &dest),
        id: filename(&dest),
        path: dest,
    }))
}
