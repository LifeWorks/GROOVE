//! Bounded restart check for one entry of the secondary repository inventory.
//! Run via rust/pbs/secondary.pbs. Some inputs start with over 500,000 bodies.
use nerdss_rs::{Document, Model, Simulation};
use std::{
    env,
    fs::File,
    io::Write,
    path::{Path, PathBuf},
};

fn save(sim: &Simulation<'_>, file: &Path) -> std::io::Result<()> {
    File::create_new(file)?.write_all(sim.snapshot().as_bytes())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let [input, mode, dest]: [String; 3] = env::args()
        .skip(1)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "expected INPUT MODE PRIVATE_DIRECTORY")?;
    let path = Path::new(&input);
    let parent = path.parent().ok_or("missing model directory")?;
    let dest = PathBuf::from(dest);
    let base = dest.join("base.rsdat");
    // The archived inventory used an explicit mapping before #529.
    let pioneer = || {
        if parent.join("pip2.mol").is_file() {
            Model::load(path)
        } else {
            Model::load_with_template(path, "pip2", parent.join("macro/pip2.mol"))
        }
    };
    let model = match mode.as_str() {
        "fresh" => Model::load(path)?,
        "conflicting-rates" => {
            let error = pioneer().unwrap_err();
            if !error.contains("reaction line 184: inconsistent release rates") {
                return Err(error.into());
            }
            println!("blocked {error}");
            return Ok(());
        }
        "rates" => {
            let text = std::fs::read_to_string(path)?;
            let doc = Document::parse_add(&text)?;
            if doc.molecule_count() != 0 || doc.reaction_count() != 9 || Model::load(path).is_ok() {
                return Err("unexpected standalone rate input".into());
            }
            println!("blocked needs a matching base model");
            return Ok(());
        }
        "add" => {
            let original = path.with_file_name("parms.inp");
            let m = Model::load(&original)?;
            let mut sim = Simulation::new(&m, 123)?;
            sim.step()?;
            save(&sim, &base)?;
            Model::load_with_add(original, path)?
        }
        "legacy-clat-8" => Model::load_legacy(path, "clat", 8)?,
        "A_R50" | "A_R65" => {
            Model::load_with_template(path, "A", parent.join(format!("{mode}.mol")))?
        }
        "macro-pip2" => pioneer()?,
        "test-directory" => Model::load_with_template_dir(path, parent.join("test"))?,
        _ => return Err("unknown inventory mode".into()),
    };
    let mut sim = if mode == "add" {
        Simulation::restore(&model, base)?
    } else {
        Simulation::new(&model, 123)?
    };
    let n = sim.population();
    println!("initial={n}");
    let steps = (model.last_iteration() - sim.iteration()).min(2);
    if steps == 0 {
        return Err("no update scheduled in the input".into());
    }
    let split = dest.join("first.rsdat");
    if steps == 2 {
        sim.step()?;
    }
    save(&sim, &split)?;
    sim.step()?;
    let expected = sim.snapshot();
    drop(sim);
    let mut resumed = Simulation::restore(&model, split)?;
    resumed.step()?;
    if resumed.snapshot() != expected {
        return Err("restart differs from continuous run".into());
    }
    println!(
        "passed steps={steps} initial={n} final={} links={}",
        resumed.population(),
        resumed.links().count()
    );
    Ok(())
}
