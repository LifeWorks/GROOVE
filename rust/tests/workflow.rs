use nerdss_rs::{editor::Inventory, Model};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

struct Project(PathBuf);
impl Project {
    fn new(fixture: &str, inp: &str) -> Self {
        static ID: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "groove-workflow-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        let dir = Path::new("tests/fixtures").join(fixture);
        fs::copy(dir.join(inp), path.join("parms.inp")).unwrap();
        for item in fs::read_dir(&dir).unwrap() {
            let file = item.unwrap();
            if file.path().extension().is_some_and(|s| s == "mol") {
                fs::copy(file.path(), path.join(file.file_name())).unwrap();
            }
        }
        Self(path)
    }
    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_groove"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }
    fn ok(&self, args: &[&str]) -> String {
        let out = self.run(args);
        assert!(
            out.status.success(),
            "{}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }
    fn text(&self, name: &str) -> String {
        fs::read_to_string(self.0.join(name)).unwrap()
    }
}
impl Drop for Project {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}

#[test]
fn forward_and_reverse_boundary_changes_match_the_accepted_control() {
    let p = Project::new("sites/replay", "model.inp");
    let original = p.text("parms.inp");
    p.ok(&[
        "model",
        "edit",
        "parms.inp",
        "--set",
        "isSphere=true",
        "--set",
        "sphereR=30",
        "--out",
        "sphere.inp",
    ]);
    assert_eq!(original, p.text("parms.inp"));
    let sphere = p.0.join("sphere.inp");
    assert_eq!(
        p.text("sphere.inp"),
        original.replace(
            "WaterBox = [60, 60, 60]",
            "isSphere = true\n    sphereR = 30"
        )
    );
    assert_eq!(Model::load(&sphere).unwrap().sphere_radius(), Some(30.));
    p.ok(&[
        "model",
        "edit",
        "sphere.inp",
        "--in-place",
        "--set",
        "sphereR=32",
    ]);
    assert_eq!(Model::load(&sphere).unwrap().sphere_radius(), Some(32.));
    p.ok(&[
        "model",
        "edit",
        "sphere.inp",
        "--in-place",
        "--set",
        "WaterBox=[60, 60, 60]",
    ]);
    assert_eq!(p.text("sphere.inp"), original);
    p.ok(&["model", "check", "sphere.inp"]);
}

#[test]
fn scoped_changes_preserve_comments_crlf_and_unselected_reactions() {
    let p = Project::new("flat_free", "states.inp");
    let raw = p.text("parms.inp").replace('\n', "\r\n");
    fs::write(p.0.join("parms.inp"), &raw).unwrap();
    p.ok(&[
        "model",
        "edit",
        "parms.inp",
        "--set",
        "nitr=15",
        "--section",
        "molecules",
        "--set",
        "A=8",
        "--reaction",
        "A(ser~U)->A(ser~P)",
        "--set",
        "rate=25",
        "--in-place",
    ]);
    let expected = raw
        .replace("nItr = 11", "nItr = 15")
        .replace("A:12", "A:8")
        .replace("rate = 3000000", "rate = 25");
    assert_eq!(p.text("parms.inp"), expected);
    assert_eq!(p.ok(&["model", "show", "parms.inp"]), expected);
    let view = p.ok(&["inspect", "--json", "parms.inp"]);
    assert!(
        view.contains("\"reaction\":\"A(ser~U) -> A(ser~P)\",\"name\":\"rate\",\"value\":\"25\"")
    );
    let data = Inventory::read(&p.0.join("parms.inp")).unwrap();
    assert_eq!(data.reactions.len(), 2);
    assert!(p.ok(&["check", "parms.inp"]).contains("last iteration 14"));
}

#[test]
fn reject_invalid_changes_and_never_overwrite_a_destination() {
    let p = Project::new("flat_free", "states.inp");
    let initial = p.text("parms.inp");
    for edit in [
        "nItr=-2",
        "timeStep=-1",
        "A=-1",
        "missing=2",
        "rate=1",
        "nItr=1\nA:3",
        "WaterBox=[-1,1,1]",
        "sphereR=9",
        "isSphere=true",
    ] {
        let out = p.run(&["model", "edit", "parms.inp", "--in-place", "--set", edit]);
        assert!(!out.status.success(), "{edit}");
        assert_eq!(p.text("parms.inp"), initial);
    }
    for args in [
        vec!["--set", "A=2"],
        vec!["--set", "A=3", "--out", "parms.inp"],
        vec!["--set", "A=3", "--set", "a=9", "--in-place"],
    ] {
        let mut cmd = vec!["model", "edit", "parms.inp"];
        cmd.extend(args);
        assert!(!p.run(&cmd).status.success());
    }
    assert_eq!(p.text("parms.inp"), initial);
}

#[test]
fn template_editor_extends_states_and_rejects_unknown_sites() {
    let p = Project::new("flat_free", "states.inp");
    let raw = p.text("A.mol");
    p.ok(&[
        "model",
        "edit",
        "A.mol",
        "--set",
        "D=[25,25,0]",
        "--states",
        "ser=X,Y",
        "--in-place",
    ]);
    let current = raw
        .replace("[20.0,20.0,0.0]", "[25,25,0]")
        .replace("ser~U~P", "ser~U~P~X~Y");
    assert_eq!(p.text("A.mol"), current);
    for state in ["ser=XX", "ser=X", "COM=S", "missing=U", "ser=Z,Z"] {
        assert!(!p
            .run(&["model", "edit", "A.mol", "--states", state, "--in-place"])
            .status
            .success());
        assert_eq!(p.text("A.mol"), current);
    }
    p.ok(&["check", "parms.inp"]);
    let q = Project::new("sites/replay", "model.inp");
    q.ok(&["model", "edit", "A.mol", "--states", "c=U,P", "--in-place"]);
    assert!(q.text("A.mol").ends_with("state = c~U~P\n"));
}
