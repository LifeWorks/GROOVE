//! Save exactly the files needed to rerun or continue a local replica.
use super::{fs, Batch, Path, PathBuf, Result};
use crate::{editor::Inventory, read};
use std::{collections::BTreeMap, path::Component};

#[derive(Clone)]
pub(super) struct Plan {
    pub index: u32,
    pub dir: PathBuf,
    pub seed: Option<u32>,
    pub inherited: Option<u32>,
    pub model: Option<String>,
    pub optimized: bool,
    pub args: Vec<String>,
    pub source: Option<PathBuf>,
    pub stream: &'static str,
    files: BTreeMap<PathBuf, PathBuf>,
}

fn simple(name: &Path) -> Result<String> {
    let text = name.to_str().ok_or("expected UTF-8 paths")?;
    if name.file_name() != Some(name.as_os_str()) || text.contains(['\n', '\r']) {
        return Err(format!("expected a single file name, got {text}"));
    }
    Ok(text.to_owned())
}

fn file_name(path: &Path) -> Result<String> {
    simple(Path::new(
        path.file_name().ok_or("missing input file name")?,
    ))
}

fn required(path: &Path) -> Result<()> {
    if !path.is_file() {
        return Err(format!("missing input file {}", path.display()));
    }
    Ok(())
}

fn inputs(path: &Path) -> Result<BTreeMap<PathBuf, PathBuf>> {
    required(path)?;
    let dir = path.parent().ok_or("model has no directory")?;
    let mut files = BTreeMap::from([(PathBuf::from(file_name(path)?), path.to_owned())]);
    // Mirror the historical project layout and keep nested molFiles mappings.
    for file in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let file = file.map_err(|e| e.to_string())?;
        let target = file.path();
        if target.is_file()
            && target
                .extension()
                .and_then(|s| s.to_str())
                .is_some_and(|s| matches!(s.to_ascii_lowercase().as_str(), "inp" | "mol" | "pdb"))
        {
            files.insert(file.file_name().into(), target);
        }
    }
    for field in Inventory::read(path)?.fields {
        if field.section != "molfiles" {
            continue;
        }
        let name = PathBuf::from(&field.value);
        if !name
            .components()
            .all(|c| matches!(c, Component::CurDir | Component::Normal(_)))
        {
            return Err(format!(
                "line {}: use project-relative molFiles paths inside the input directory",
                field.line
            ));
        }
        let src = dir.join(&name);
        required(&src)?;
        files.insert(name, src);
    }
    Ok(files)
}

impl Plan {
    fn new(batch: &Batch, root: &Path, index: u32, seed: Option<u32>) -> Result<Self> {
        let base = root.join(index.to_string());
        let mut plan = Self {
            index,
            dir: base.clone(),
            seed,
            inherited: None,
            model: None,
            optimized: batch.optimized,
            args: Vec::new(),
            source: None,
            stream: "seed",
            files: BTreeMap::new(),
        };
        if let Some(restart) = &batch.resume {
            let prior = restart
                .from
                .as_ref()
                .map_or_else(|| base.clone(), |s| base.join(s));
            let checkpoint = if restart.legacy {
                "restart.dat"
            } else {
                "restart.rsdat"
            };
            let file = prior.join("DATA").join(checkpoint);
            required(&file)?;
            plan.dir = base.join(&restart.name);
            if restart.legacy {
                // Serial -r looks up rng_state beside restart.dat. A historical
                // input without that file starts a new stream, which is not a
                // trajectory continuation. Keep that distinction in the receipt.
                let rng = file.with_file_name("rng_state");
                if rng.try_exists().map_err(|e| e.to_string())? {
                    required(&rng)?;
                    plan.files.insert("rng_state".into(), rng);
                    plan.stream = "historical_rng_state";
                } else {
                    plan.stream = "historical_no_companion";
                    eprintln!(
                        "Replica {index}: no companion rng_state. GROOVE will start a new stream."
                    );
                }
            } else {
                plan.stream = "native_checkpoint";
                let config = read(&prior.join("groove.input"))?;
                let mut fields = config.lines();
                let model = simple(Path::new(fields.next().ok_or("missing saved input name")?))?;
                plan.optimized = fields
                    .next()
                    .and_then(|s| s.parse::<bool>().ok())
                    .ok_or("missing saved profile")?;
                plan.inherited = Some(
                    fields
                        .next()
                        .and_then(|s| s.parse().ok())
                        .ok_or("missing initial seed")?,
                );
                plan.files = inputs(&prior.join(&model))?;
                plan.args.extend(["-f".to_owned(), model.clone()]);
                plan.model = Some(model);
            }
            plan.source = Some(file.clone());
            plan.files.insert(checkpoint.into(), file);
            plan.args.extend(["-r".to_owned(), checkpoint.to_owned()]);
        } else {
            let input = batch
                .input
                .as_ref()
                .ok_or("batch start requires a model file")?;
            let input = std::path::absolute(input).map_err(|e| e.to_string())?;
            plan.files = inputs(&input)?;
            let model = file_name(&input)?;
            plan.args.extend([
                "-f".to_owned(),
                model.clone(),
                "-s".to_owned(),
                seed.unwrap().to_string(),
            ]);
            plan.model = Some(model);
            if let Some(coords) = &batch.coordinates {
                required(coords)?;
                let file = file_name(coords)?;
                let key = PathBuf::from(&file);
                if let Some(existing) = plan.files.get(&key) {
                    if existing.canonicalize().map_err(|e| e.to_string())?
                        != coords.canonicalize().map_err(|e| e.to_string())?
                    {
                        return Err(format!(
                            "coordinate file name conflicts with {file} in the project"
                        ));
                    }
                }
                plan.files.insert(key, coords.clone());
                plan.args.extend(["-c".to_owned(), file]);
            }
        }
        if let Some(until) = batch.until {
            plan.args.extend(["--until".to_owned(), until.to_string()]);
        }
        if plan.optimized {
            plan.args.push("--nerdss-1.4".to_owned());
        }
        if plan.dir.try_exists().map_err(|e| e.to_string())? {
            return Err(format!(
                "{} already exists. Choose a fresh output, index or continuation name",
                plan.dir.display()
            ));
        }
        for path in plan.files.keys() {
            if let Some(Component::Normal(name)) = path.components().next() {
                if matches!(
                    name.to_str(),
                    Some("groove.input" | "run.json" | ".run.json" | "output.log" | "DATA")
                ) {
                    return Err(format!("reserved batch path {}", path.display()));
                }
            }
        }
        Ok(plan)
    }
    pub fn stage(&self) -> Result<()> {
        fs::create_dir(&self.dir).map_err(|e| format!("{}: {e}", self.dir.display()))?;
        for (name, source) in &self.files {
            let dest = self.dir.join(name);
            fs::create_dir_all(dest.parent().unwrap()).map_err(|e| e.to_string())?;
            fs::copy(source, dest).map_err(|e| format!("{}: {e}", source.display()))?;
        }
        if let (Some(model), Some(initial)) = (&self.model, self.seed.or(self.inherited)) {
            fs::write(
                self.dir.join("groove.input"),
                format!("{model}\n{}\n{initial}\n", self.optimized),
            )
            .map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

pub(super) fn plan(batch: &Batch) -> Result<Vec<Plan>> {
    let seeds = batch.streams()?;
    let root = std::path::absolute(&batch.output).map_err(|e| e.to_string())?;
    batch
        .indices
        .iter()
        .zip(seeds)
        .map(|(&i, s)| Plan::new(batch, &root, i, s))
        .collect()
}
