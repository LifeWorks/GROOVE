//! Independent local replicas. Each job has its own input snapshot, log,
//! receipt and output. Multi-rank and cross-configuration studies continue
//! to use groove-study. No MPI runtime is needed here.
mod execute;
mod preview;
pub use preview::{sampled_progress, Preview, Progress};
mod snapshot;

use crate::Result;
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::{Path, PathBuf},
};

// Keep the original public paths for clients of the optional spatial API.
#[cfg(feature = "candidate-search")]
pub use crate::spatial::batch::{contacts, cpu_contacts, CandidateSearch, Reference, Site};
pub use execute::{status, Outcome};

#[derive(Debug, Clone, Default)]
pub enum Seeds {
    /// Index 1 gives the historical seed 1, including when run alone.
    #[default]
    ByIndex,
    First(u32),
    Explicit(Vec<u32>),
}

#[derive(Debug, Clone)]
pub struct Resume {
    /// A prior named continuation, or None for the original replica.
    pub from: Option<String>,
    pub name: String,
    pub legacy: bool,
}

#[derive(Debug, Clone)]
pub struct Batch {
    pub executable: PathBuf,
    pub input: Option<PathBuf>,
    pub output: PathBuf,
    pub indices: Vec<u32>,
    pub seeds: Seeds,
    pub jobs: usize,
    pub coordinates: Option<PathBuf>,
    pub until: Option<u64>,
    pub optimized: bool,
    pub resume: Option<Resume>,
    pub environment: BTreeMap<String, String>,
}

impl Batch {
    pub fn new(executable: PathBuf, output: PathBuf) -> Self {
        Self {
            executable,
            input: None,
            output,
            indices: vec![1],
            seeds: Seeds::default(),
            jobs: 1,
            coordinates: None,
            until: None,
            optimized: false,
            resume: None,
            environment: BTreeMap::new(),
        }
    }

    /// Validate the entire selection before any process or run directory is created.
    pub fn streams(&self) -> Result<Vec<Option<u32>>> {
        if self.jobs == 0 || self.indices.is_empty() {
            return Err("provide at least one index and a positive job limit".into());
        }
        if self.indices.iter().collect::<BTreeSet<_>>().len() != self.indices.len() {
            return Err("duplicate simulation index".into());
        }
        if let Some(resume) = &self.resume {
            for name in std::iter::once(&resume.name).chain(resume.from.iter()) {
                if name.is_empty()
                    || name == "."
                    || name == ".."
                    || name == "DATA"
                    || name.contains(['/', '\\', '\n', '\r'])
                {
                    return Err(
                        "a continuation name must be a single directory name other than DATA"
                            .into(),
                    );
                }
            }
            if !matches!(self.seeds, Seeds::ByIndex)
                || self.input.is_some()
                || self.coordinates.is_some()
                || self.optimized
            {
                return Err("restart uses the saved input and stream. Omit the model, seed, coordinates and profile".into());
            }
            return Ok(vec![None; self.indices.len()]);
        }
        if let Seeds::Explicit(seeds) = &self.seeds {
            if seeds.len() != self.indices.len() {
                return Err("provide one seed per index".into());
            }
        }
        let mut seen = BTreeSet::new();
        self.indices.iter().enumerate().map(|(i,&id)|{
            let seed=match &self.seeds{
                Seeds::ByIndex=>id,
                Seeds::First(start)=>start.checked_add(u32::try_from(i).map_err(|_|"too many indices")?).ok_or("seed series exceeds u32")?,
                Seeds::Explicit(list)=>list[i],
            };
            if !seen.insert(effective(seed)){
                return Err(format!("duplicate effective seed {}. Seeds 0 and 4357 select the same GROOVE stream",effective(seed)))
            }
            Ok(Some(seed))
        }).collect()
    }
}

// Keep this mapping in step with Rng::new. Never transform the seed passed
// to the solver. The mapping is only used for validation and reporting.
pub(crate) fn effective(seed: u32) -> u32 {
    if seed == 0 {
        4357
    } else {
        seed
    }
}

fn executable(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn resolve_file(path: &Path) -> Result<PathBuf> {
    if !executable(path) {
        return Err(format!("{}: expected an executable file", path.display()));
    }
    path.canonicalize()
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// Resolve an exact file, a package prefix or a command on PATH. Legacy
/// executables are only candidates for an explicitly requested lookup.
pub fn resolve(program: Option<&Path>, prefix: Option<&Path>, legacy: bool) -> Result<PathBuf> {
    let names = if legacy {
        &["groove", "nerdss-rs", "nerdss", "nerdss_mpi"][..]
    } else {
        &["groove", "nerdss-rs"][..]
    };
    let search = |dir: &Path| {
        names
            .iter()
            .flat_map(|name| [dir.join(name), dir.join("bin").join(name)])
            .find(|p| executable(p))
    };
    let path = env::var_os("PATH").unwrap_or_default();
    let on_path = |name: &Path| {
        env::split_paths(&path)
            .map(|dir| dir.join(name))
            .find(|p| executable(p))
    };
    if let Some(p) = program {
        if p.is_dir() {
            return search(p)
                .ok_or_else(|| {
                    format!(
                        "no {} executable in {} or its bin directory",
                        names.join(" or "),
                        p.display()
                    )
                })
                .and_then(|p| resolve_file(&p));
        }
        if p.is_file() || p.components().count() != 1 {
            return resolve_file(p);
        }
        return on_path(p)
            .ok_or_else(|| format!("{} not found on PATH", p.display()))
            .and_then(|p| resolve_file(&p));
    }
    prefix
        .and_then(search)
        .or_else(|| names.iter().find_map(|name| on_path(Path::new(name))))
        .ok_or_else(|| {
            "no GROOVE executable. Set the path to a binary or package directory".to_owned()
        })
        .and_then(|p| resolve_file(&p))
}
