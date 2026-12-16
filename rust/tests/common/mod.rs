use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

pub struct Temp(pub PathBuf);
impl Temp {
    pub fn new() -> Self {
        static ID: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "nerdss-test-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    pub fn case(name: &str) -> Self {
        let dir = Self::new();
        let root = if matches!(name, "pair" | "symmetric") {
            Path::new("tests/fixtures").join(name)
        } else if name.starts_with("testAdd")
            || name.starts_with("membrane_rev_localization/")
            || name.starts_with("clathrin_coat/")
        {
            Path::new("../sample_inputs").join(name)
        } else if name.starts_with("PropagationOnSphereTest/") {
            Path::new("../run_code_tests").join(name)
        } else {
            Path::new("../sample_inputs/VALIDATE_SUITE").join(name)
        };
        for file in fs::read_dir(&root).unwrap() {
            let file = file.unwrap();
            if file.path().extension().is_some_and(|e| e == "mol") {
                fs::copy(file.path(), dir.0.join(file.file_name())).unwrap();
            }
        }
        fs::copy(
            match name {
                "clathrin_coat/flat_clat.dir" => root.join("parms_rev.inp"),
                "clathrin_coat/puckered_clat.dir" | "clathrin_coat/cooperative_flat_clat.dir" => {
                    root.join("parms.inp")
                }
                path if path.starts_with("testAdd")
                    || path.starts_with("membrane_rev_localization/") =>
                {
                    root.join("parms.inp")
                }
                "michaelis_menten" => root.join("michaelis.inp"),
                "bimolecular_reversible/rev_2D" => root.join("parms2D.inp"),
                "bimolecular_reversible/rev_3Dto2D" => root.join("parms3dto2d.inp"),
                "homoTrimer" | "closed_homoTrimer" => root.join("parmTri6.inp"),
                "hetTrimer" | "trimer" => root.join("parm_autodiff_hetTri.inp"),
                path if path.starts_with("mem_localization/")
                    || path.starts_with("PropagationOnSphereTest/") =>
                {
                    root.join("parms.inp")
                }
                "sphere" => root.join("parms_sphere.inp"),
                "implicit_lipid" => root.join("parms.inp"),
                "clathrin" => root.join("parms_clath_kon1uM.inp"),
                "hexamer" => root.join("parms_phex.inp"),
                "clock_model" => root.join("clock_model.inp"),
                _ => Path::new("tests/fixtures").join(name).join("short.inp"),
            },
            dir.0.join("short.inp"),
        )
        .unwrap();
        dir
    }
    pub fn input(&self) -> PathBuf {
        self.0.join("short.inp")
    }
    pub fn replace(&self, file: &str, old: &str, new: &str) {
        let path = self.0.join(file);
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains(old));
        fs::write(path, text.replace(old, new)).unwrap()
    }
    pub fn cmd(&self) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_nerdss-rs"));
        cmd.current_dir(&self.0);
        cmd
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}
