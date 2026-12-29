//! Preflight and sampled progress for interactive clients.
use super::{resolve_file, snapshot, Batch, Path, PathBuf, Result};
use std::io::{Read, Seek, SeekFrom};

#[derive(Debug, Clone)]
pub struct Preview {
    pub index: u32,
    pub directory: PathBuf,
    pub command: Vec<String>,
    pub seed: Option<u32>,
    pub initial_seed: Option<u32>,
    pub checkpoint: Option<PathBuf>,
    pub input: Option<PathBuf>,
    pub optimized: bool,
}
impl Batch {
    /// Use exactly the same planning rules as run_with_stop, without staging.
    pub fn preview(&self) -> Result<Vec<Preview>> {
        let exe = resolve_file(&self.executable)?;
        Ok(snapshot::plan(self)?
            .into_iter()
            .map(|plan| {
                let input = match (&plan.source, &plan.model) {
                    (Some(file), Some(name)) => {
                        file.parent().and_then(Path::parent).map(|p| p.join(name))
                    }
                    _ => self.input.clone(),
                };
                let mut command = vec![exe.display().to_string()];
                command.extend(plan.args);
                Preview {
                    index: plan.index,
                    directory: plan.dir,
                    command,
                    seed: plan.seed,
                    initial_seed: plan.seed.or(plan.inherited),
                    checkpoint: plan.source,
                    input,
                    optimized: plan.optimized,
                }
            })
            .collect())
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Progress {
    /// Last sample, rounded to a simulation step. Sparse writes and printed time
    /// precision make this an estimate. Final state comes from run.json.
    pub sampled_step: Option<u64>,
    pub percent: u8,
}

pub fn sampled_progress(path: &Path, step_us: f64, target: u64) -> Result<Progress> {
    let mut file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !step_us.is_finite() || step_us <= 0. {
        return Ok(Progress::default());
    }
    let start = file
        .metadata()
        .map_err(|e| e.to_string())?
        .len()
        .saturating_sub(65536);
    let mut bytes = Vec::new();
    file.seek(SeekFrom::Start(start))
        .and_then(|_| file.take(65536).read_to_end(&mut bytes))
        .map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&bytes);
    let mut rows = text.split_inclusive('\n');
    if start > 0 {
        rows.next();
    }
    let mut sample = None;
    for row in rows {
        if row.ends_with('\n') {
            if let Some(t) = row
                .split_once(',')
                .and_then(|(t, _)| t.parse::<f64>().ok())
                .filter(|v| v.is_finite() && *v >= 0.)
            {
                sample = Some(t);
            }
        }
    }
    let duration = target as f64 * step_us * 1e-6;
    Ok(Progress {
        sampled_step: sample.map(|s| (s * 1e6 / step_us).round() as u64),
        percent: if duration > 0. {
            (100. * sample.unwrap_or_default() / duration).clamp(0., 100.) as u8
        } else {
            0
        },
    })
}
