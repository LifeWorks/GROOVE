//! Read-only installation inventory. A missing optional program never blocks serial use.
use super::program;
use crate::{fields::json, Result};
use std::{collections::BTreeMap, env, path::Path, process::Command};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const HELP: &str = "groove doctor [--json]
List the package revision, installed commands, interpreter, Python distributions, display and MPI launcher.
Set GROOVE_PYTHON to the interpreter that owns the wheel.
Only reads metadata and version strings. Use groove study doctor for package checks.";

const PACKAGES: &[&str] = &[
    "groove-nerdss",
    "ionerdss",
    "numpy",
    "pandas",
    "scipy",
    "matplotlib",
    "seaborn",
    "nbclient",
    "ipykernel",
    "nbformat",
    "PyQt6",
    "pyqtgraph",
    "PyOpenGL",
    "Pillow",
    "imageio-ffmpeg",
    "simulariumio",
    "MDAnalysis",
    "ovito",
    "pymol-open-source",
];

const PYTHON: &str = r#"import importlib.metadata as meta
import importlib.util as util
import platform
import sys
print("interpreter", sys.executable, sep="\t")
print("version", platform.python_version(), sep="\t")
print("tkinter", "available" if util.find_spec("tkinter") and util.find_spec("_tkinter") else "", sep="\t")
for name in sys.argv[1:]:
    try:
        print(name, meta.version(name), sep="\t")
    except meta.PackageNotFoundError:
        pass
"#;

type Inventory = BTreeMap<&'static str, Option<String>>;

fn python() -> Inventory {
    let selected = env::var_os("GROOVE_PYTHON").unwrap_or_else(|| "python3".into());
    let mut found: Inventory = PACKAGES
        .iter()
        .copied()
        .chain(["interpreter", "version", "tkinter"])
        .map(|name| (name, None))
        .collect();
    found.insert("requested", Some(selected.to_string_lossy().into_owned()));
    let Ok(output) = Command::new(selected)
        .args(["-IB", "-c", PYTHON])
        .args(PACKAGES)
        .output()
    else {
        return found;
    };
    if output.status.success() {
        for line in String::from_utf8_lossy(&output.stdout).lines() {
            if let Some((name, value)) = line.split_once('\t') {
                if let Some(slot) = found.get_mut(name) {
                    *slot = (!value.is_empty()).then(|| value.to_owned());
                }
            }
        }
    }
    found
}

fn launcher_version(path: &str) -> Option<String> {
    let out = Command::new(Path::new(path))
        .arg("--version")
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let mut lines = text.lines().map(str::trim).filter(|s| !s.is_empty());
    let first = lines.next()?;
    if first.contains("HYDRA") {
        let version = lines.find(|s| s.starts_with("Version"))?;
        return Some(format!("{first} {version}"));
    }
    ["Open MPI", "OpenRTE", "MPICH", "Intel(R) MPI", "MVAPICH"]
        .iter()
        .any(|implementation| {
            first.contains(implementation) && first.chars().any(|c| c.is_ascii_digit())
        })
        .then(|| first.to_owned())
}

fn hints(python: &Inventory, tools: &Inventory, mpi_identified: bool) -> Vec<&'static str> {
    let mut advice = Vec::new();
    if python["version"].is_none() {
        advice.push(
            "For optional Python commands, set GROOVE_PYTHON to a CPython 3.10+ interpreter.",
        );
    } else if python["groove-nerdss"].is_none() {
        advice.push(
            "For the Python interface, install the matching groove-nerdss wheel in the selected interpreter.",
        );
    } else {
        if python["groove-nerdss"].as_deref() != Some(VERSION) {
            advice.push("Use a wheel matching this GROOVE version.");
        }
        if python["ionerdss"].as_deref().is_some_and(|v| v != "2.2.5") {
            advice.push("Use a separate environment with ioNERDSS 2.2.5 for original objects.");
        }
        for (names, hint) in [
            (
                &["numpy", "pandas", "scipy"][..],
                "For Analyzer, install the analysis profile.",
            ),
            (
                &["matplotlib", "seaborn"][..],
                "For scientific plots, install the plots profile.",
            ),
            (
                &["ipykernel", "nbclient", "nbformat"][..],
                "For Jupyter, install the notebook profile.",
            ),
            (
                &["PyQt6", "PyOpenGL", "pyqtgraph", "matplotlib", "numpy"][..],
                "For the Qt interface, install the desktop profile.",
            ),
            (
                &["Pillow", "imageio-ffmpeg"][..],
                "For movies, install the movie profile.",
            ),
            (
                &["simulariumio", "MDAnalysis"][..],
                "For trajectory exchange, install the simularium profile.",
            ),
            (
                &["ionerdss"][..],
                "For original ioNERDSS objects, install the compat profile.",
            ),
        ] {
            if names.iter().any(|p| python[p].is_none()) {
                advice.push(hint);
            }
        }
    }
    if !mpi_identified || tools["groove-mpi"].is_none() {
        advice.push("For MPI, load the runtime matching the installed GROOVE MPI package.");
    }
    advice
}

fn value(s: &Option<String>) -> String {
    s.as_deref().map(json).unwrap_or_else(|| "null".into())
}

fn object(record: &Inventory) -> String {
    let entries = record
        .iter()
        .map(|(key, v)| format!("{}:{}", json(key), value(v)))
        .collect::<Vec<_>>()
        .join(",");
    format!("{{{entries}}}")
}

/// A distribution may include a build receipt next to its bin directory.
/// A manually copied binary has no such requirement.
pub(crate) fn package_revision(executable: &Path) -> Option<String> {
    let bin = executable.parent()?;
    if bin.file_name()? != "bin" {
        return None;
    }
    let record = std::fs::read_to_string(bin.parent()?.join("BUILD.txt")).ok()?;
    let source = record
        .lines()
        .find_map(|line| line.strip_prefix("Source revision "))?;
    (source.len() == 40 && source.bytes().all(|b| b.is_ascii_hexdigit())).then(|| source.into())
}

pub(super) fn run(args: &[String]) -> Result<()> {
    if matches!(args,[s] if s=="-h"||s=="--help") {
        println!("{HELP}");
        return Ok(());
    }
    let machine = matches!(args, [arg] if arg=="--json");
    if !args.is_empty() && !machine {
        return Err(HELP.into());
    }
    let here = env::current_exe().map_err(|e| e.to_string())?;
    let revision = package_revision(&here);
    let platform = format!("{}-{}", env::consts::ARCH, env::consts::OS);
    let tools: Inventory = [
        "nerdss-data",
        "groove-study",
        "groove-rayon",
        "groove-mpi",
        "groove-hybrid",
        "groove-mpi-native",
        "groove-hybrid-native",
        "groove-studio",
        "mpiexec",
        "mpirun",
        "python3",
        "pymol",
        "ovito",
        "ffmpeg",
        "qstat",
        "qsub",
    ]
    .into_iter()
    .map(|name| (name, program(name).map(|p| p.display().to_string())))
    .collect();
    let mpi = tools["mpiexec"]
        .as_ref()
        .or(tools["mpirun"].as_ref())
        .and_then(|path| launcher_version(path));
    let python = python();
    let mut tips = hints(&python, &tools, mpi.is_some());
    let display = ["DISPLAY", "WAYLAND_DISPLAY"]
        .into_iter()
        .find(|key| env::var_os(key).is_some_and(|v| !v.is_empty()));
    let studio = if tools["groove-studio"].is_some() {
        "native"
    } else {
        "qt-fallback"
    };
    if let Some(path) = &tools["groove-studio"] {
        if Path::new(path).parent() != here.parent() {
            tips.push("Studio was found on PATH. Check that groove studio --version matches groove --version.");
        }
        if cfg!(target_os = "linux") && env::var_os("DISPLAY").is_none_or(|v| v.is_empty()) {
            tips.push("Native Studio needs X11 and OpenGL. Use a graphical login or run groove check and groove run here.");
        }
    } else if python["groove-nerdss"].is_none() || python["PyQt6"].is_none() {
        tips.push("For a desktop, install the native Studio package or the optional Qt profile. Serial commands are ready.");
    }
    if machine {
        let advice = tips.iter().map(|t| json(t)).collect::<Vec<_>>().join(",");
        println!(
            concat!(
                r#"{{"version":{},"platform":{},"executable":{},"serial":true,"#,
                r#""package_revision":{},"studio_route":{},"programs":{},"python":{},"mpi_launcher_version":{},"display_variable":{},"advice":[{}]}}"#
            ),
            json(VERSION),
            json(&platform),
            json(&here.to_string_lossy()),
            value(&revision),
            json(studio),
            object(&tools),
            object(&python),
            value(&mpi),
            value(&display.map(str::to_string)),
            advice
        );
    } else {
        println!("groove {VERSION} ({platform}) {}", here.display());
        if let Some(revision) = revision {
            println!("Package source: {revision}");
        }
        println!("Built in: serial simulation, batch, model, analysis, SVG");
        println!("First run: groove model example --out my-example");
        println!("Studio route: {studio} (groove gui keeps Qt)");
        for (label, record) in [("Optional", tools), ("Python", python)] {
            for (key, value) in record {
                println!("{label} {key}: {}", value.as_deref().unwrap_or("not found"));
            }
        }
        println!("MPI launcher: {}", mpi.as_deref().unwrap_or("unavailable"));
        println!("Display variable: {}", display.unwrap_or("not set"));
        for tip in tips {
            println!("  {tip}");
        }
    }
    Ok(())
}
