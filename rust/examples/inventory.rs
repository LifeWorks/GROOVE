//! Generate the secondary input inventory without allocating any populations.
use nerdss_rs::{Document, Model};
use std::{
    fmt::Write,
    fs,
    path::{Path, PathBuf},
};

fn inputs(dir: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for item in fs::read_dir(dir)? {
        let file = item?;
        if file.file_name() == ".ipynb_checkpoints" || file.file_name() == "VALIDATE_SUITE" {
            continue;
        }
        if file.file_type()?.is_dir() {
            inputs(&file.path(), files)?;
        } else if file.path().extension().is_some_and(|e| e == "inp") {
            files.push(file.path());
        }
    }
    Ok(())
}

/// Keep add files in the list, marked separately from fresh simulations.
pub fn inventory() -> std::io::Result<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = Vec::new();
    for directory in ["sample_inputs", "run_code_tests"] {
        inputs(&root.join(directory), &mut files)?;
    }
    files.sort();
    let mut report = String::from("input\tmode\tmolecules\treactions\tmodel validation\n");
    for path in files {
        let relative = path.strip_prefix(root).unwrap();
        let text = fs::read_to_string(&path)?;
        // A reaction-only add file without a companion base model cannot
        // be counted as a validated simulation.
        if let Ok(doc) = Document::parse_add(&text) {
            if doc.molecule_count() == 0 && doc.reaction_count() > 0 {
                writeln!(
                    report,
                    "{}\trates\t0\t{}\tneeds a matching base model",
                    relative.display(),
                    doc.reaction_count()
                )
                .unwrap();
                continue;
            }
        }
        if let Ok((name, doc)) = Document::parse_legacy(&text) {
            writeln!(
                report,
                "{}\tlegacy\t1\t{}\tneeds --legacy-copies {name}=N",
                relative.display(),
                doc.reaction_count()
            )
            .unwrap();
            continue;
        }
        let mode = if relative.ends_with("add.inp") {
            "add"
        } else {
            "fresh"
        };
        let counts = Document::parse(&text)
            .map(|d| format!("{}\t{}", d.molecule_count(), d.reaction_count()))
            .unwrap_or_else(|_| "-\t-".into());
        let model = if mode == "add" {
            Model::load_with_add(path.with_file_name("parms.inp"), &path)
        } else {
            Model::load(&path)
        };
        let result = match model {
            Ok(_) => "ok".to_owned(),
            Err(e) => {
                let message = e.replace(&format!("{}/", path.parent().unwrap().display()), "");
                // Avoid OS-specific text for missing external templates.
                if let Some((file, _)) = message
                    .split_once(": ")
                    .filter(|(f, _)| f.ends_with(".mol") && !path.with_file_name(f).exists())
                {
                    format!("missing template {file}")
                } else {
                    message
                }
            }
        };
        writeln!(report, "{}\t{mode}\t{counts}\t{result}", relative.display()).unwrap();
    }
    Ok(report)
}
#[cfg(not(test))]
fn main() -> std::io::Result<()> {
    print!("{}", inventory()?);
    Ok(())
}
