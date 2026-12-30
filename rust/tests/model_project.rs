use nerdss_rs::{
    editor::{Edit, Geometry, Scope},
    Model, ModelProject,
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

struct Scratch(PathBuf);
impl Scratch {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("groove {name} β {}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
}
const FIX: &str = "tests/fixtures/sites/replay";

fn capture() -> ModelProject {
    let root = Path::new(FIX);
    ModelProject::capture(
        &root.join("model.inp"),
        Some(&root.join("coords.txt")),
        false,
    )
    .unwrap()
}

#[test]
fn local_geometry_and_immutable_edits() {
    let src = capture();
    let standalone = Geometry::from_mol(&src.files()["A.mol"]).unwrap();
    let geo = &src.geometry()[0];
    assert_eq!(geo.copies, 3);
    assert_eq!(geo.sites, standalone.sites);
    assert_eq!(geo.sites[1].name, "q");
    assert_eq!(geo.sites[0].offset, [-1.515335, 0.333180, 0.701461]);
    assert_eq!(src.reaction_count(), 1);
    assert_eq!(src.step_us(), 0.3);
    let new = src
        .edited(
            "model.inp",
            &[Edit::Set {
                scope: Scope::Section("parameters".into()),
                name: "nItr".into(),
                value: "7".into(),
            }],
        )
        .unwrap();
    assert_eq!(new.last_iteration(), src.last_iteration() + 2);
    assert_eq!(
        new.files()["model.inp"],
        src.files()["model.inp"].replace("nItr = 5", "nItr = 7")
    );
    assert!(new
        .edited("model.inp", &[Edit::set("timestep", "0")])
        .is_err());
    assert!(new.edited("A.mol", &[Edit::set("Name", "B")]).is_err());
    assert!(new.with_text("coords.txt", "bad input".into()).is_err());
    assert!(new.with_text("missing", "".into()).is_err());
    assert!(new.inventory("coords.txt").is_err());
    let edited = new
        .edited("A.mol", &[Edit::set("q", "-0.8 1.1 0.78")])
        .unwrap();
    assert_eq!(edited.geometry()[0].sites[1].offset, [-0.8, 1.1, 0.78]);
    assert_eq!(
        new.geometry()[0].sites[1].offset,
        [-0.810468, 1.126829, 0.785970]
    );
}

#[test]
fn mapped_templates_preserve_text_and_are_independent_of_original_files() {
    let root = Scratch::new("paths");
    let temp = root.0.join("original");
    fs::create_dir_all(temp.join("types")).unwrap();
    let deck = fs::read_to_string(Path::new(FIX).join("model.inp")).unwrap();
    let deck = format!(
        "# µs · \\\"sample\\\" 😃\nstart molFiles\nA = ./types/A.mol\nend molFiles\n{deck}"
    )
    .replace('\n', "\r\n");
    let file = temp.join("input α.inp");
    fs::write(&file, &deck).unwrap();
    fs::copy(Path::new(FIX).join("A.mol"), temp.join("types/A.mol")).unwrap();
    let model = ModelProject::capture(&file, None, false).unwrap();
    let src = model.to_json();
    fs::rename(&temp, root.0.join("offline")).unwrap();
    assert!(!file.exists());
    let loaded = ModelProject::from_json(&src).unwrap();
    assert_eq!(loaded.to_json(), src);
    assert_eq!(loaded.coordinates(), None);
    assert_eq!(loaded.files()["input α.inp"], deck);
    assert_eq!(loaded.files().len(), 2);
    assert_eq!(loaded.geometry()[0].file.as_deref(), Some("types/A.mol"));
    let output = root.0.join("restored");
    let path = loaded.export(&output).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), deck);
    assert_eq!(
        Model::load(path).unwrap().last_iteration(),
        model.last_iteration()
    );
    assert!(loaded.export(&output).is_err());
    let snapshot = root.0.join("snapshot.json");
    loaded.save(&snapshot).unwrap();
    assert!(loaded.save(&snapshot).is_err());
    assert_eq!(fs::read_to_string(snapshot).unwrap(), src);
}

#[test]
fn no_implicit_sources_or_extras() {
    let json = capture().to_json();
    let bad = [
        json.replace("groove-model/1", "groove-model/2"),
        json.replace("model.inp", "../model.inp"),
        json.replace("model.inp", "/model.inp"),
        json.replace("A.mol", "B.mol"),
        json.replace("coords.txt", "model.inp"),
        json.replace("coords.txt", "a.MOL"),
        json.replace("coords.txt", r#"C:\\coords.txt"#),
        json.replacen('{', r#"{"input":"model.inp","#, 1),
        json.replacen("\"files\":{", r#""files":{"other.txt":"extra","#, 1),
        json.replacen('{', r#"{"unknown":true,"#, 1),
        r#"{"metadata":{},"registries":{}}"#.to_owned(),
    ];
    for (i, data) in bad.iter().enumerate() {
        assert!(ModelProject::from_json(data).is_err(), "case {i}");
    }
}

#[test]
fn keep_optimized_profile() {
    let input = Path::new("../sample_inputs/VALIDATE_SUITE/unimolecular_reverse/uni_reverse.inp");
    let model = ModelProject::capture(input, None, true).unwrap();
    let copy = ModelProject::from_json(&model.to_json()).unwrap();
    assert!(copy.optimized());
    assert_eq!(
        copy.last_iteration(),
        Model::load_optimized(input).unwrap().last_iteration()
    );
}

#[test]
fn command_round_trip() {
    let root = Scratch::new("command");
    let cli = |args: &[&str], pass: bool| {
        let out = Command::new(env!("CARGO_BIN_EXE_groove"))
            .current_dir(&root.0)
            .arg("model")
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.success(), pass, "{args:?} {out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    let input = Path::new(FIX).canonicalize().unwrap();
    let file = input.join("model.inp");
    let coords = input.join("coords.txt");
    let summary = cli(
        &[
            "pack",
            file.to_str().unwrap(),
            "--coordinates",
            coords.to_str().unwrap(),
            "--out",
            "a.json",
        ],
        true,
    );
    assert_eq!(cli(&["summary", "a.json"], true), summary);
    assert!(summary.contains(r#""coordinates":"coords.txt""#));
    cli(
        &[
            "edit",
            "a.json",
            "--section",
            "parameters",
            "--set",
            "nItr=12",
            "--out",
            "b.json",
        ],
        true,
    );
    cli(
        &[
            "edit",
            "b.json",
            "--file",
            "A.mol",
            "--set",
            "q=-0.8 1.1 0.78",
            "--out",
            "c.json",
        ],
        true,
    );
    cli(&["edit", "a.json", "--in-place", "--set", "nItr=8"], false);
    cli(&["unpack", "c.json", "--out", "copy"], true);
    cli(&["unpack", "a.json", "--out", "copy"], false);
    assert!(fs::read_to_string(root.0.join("copy/model.inp"))
        .unwrap()
        .contains("nItr = 12"));
    assert!(fs::read_to_string(root.0.join("copy/A.mol"))
        .unwrap()
        .contains("q -0.8 1.1 0.78"));
    assert_eq!(
        fs::read(root.0.join("copy/coords.txt")).unwrap(),
        fs::read(coords).unwrap()
    );
}
