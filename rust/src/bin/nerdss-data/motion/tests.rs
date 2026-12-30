use super::*;
use std::{
    cell::Cell as Counter,
    sync::atomic::{AtomicUsize, Ordering},
};
struct Folder(PathBuf);
impl Folder {
    fn new() -> Self {
        static N: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "groove frames β {} {}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
    fn open(&self, f: Format, l: Option<Layout>) -> Result<Catalog> {
        Catalog::open(&self.0, f, l, || false)
    }
    fn write(&self, name: &str, s: &str) {
        fs::write(self.0.join(name), s).unwrap()
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn layout() -> Layout {
    Layout::from(&Model::load("tests/fixtures/sites/replay/model.inp").unwrap())
}
const XYZ:&str="3\niteration: 3\n  A -1.25 2.125 0\nA 3 4 5\nA 6 7 8\n0\niteration: 41\n3\niteration: 139\nA -2 3 0\nA 3 4 5\nA 6 7 9";
#[test]
fn seek_sparse_xyz_out_of_order_matches_shared_center_reader() {
    let d = Folder::new();
    d.write("trajectory.xyz", &XYZ.replace('\n', "\r\n"));
    let l = layout();
    assert_eq!(l.step_us, 0.3);
    let c = d.open(Format::Xyz, Some(l)).unwrap();
    assert_eq!(c.steps().collect::<Vec<_>>(), [3, 41, 139]);
    let last = c.read(2, || false).unwrap();
    assert_eq!(last.molecules[0].sites[1], ("q".into(), [6., 7., 9.]));
    let first = c.read(0, || false).unwrap();
    assert_eq!(first.molecules[0].center, [-1.25, 2.125, 0.]);
    assert!(c.read(1, || false).unwrap().molecules.is_empty());
    assert!(c.read(3, || false).is_err());
    let mut stream = saved::SavedXyz::open(
        c.path(0).unwrap().to_str().unwrap().to_owned(),
        c.xyz.clone(),
    )
    .unwrap();
    for i in 0..3 {
        let frm = c.read(i, || false).unwrap();
        assert_eq!(
            Some((
                frm.step,
                frm.molecules
                    .into_iter()
                    .map(|p| (p.name, p.center))
                    .collect()
            )),
            stream.next_frame().unwrap()
        );
    }
    assert_eq!(stream.next_frame().unwrap(), None);
}
#[test]
fn sparse_pdb_is_centered_and_retains_the_saved_group() {
    let d = Folder::new();
    let pdb="TITLE  PDB TIMESTEP 2\nCRYST160       60       60       90     90     90      P 1\nATOM      1 COM    A     1        30.5    30.0    30.0   1.0     8           A\nATOM      2 c      A     1        29.4    31.2    29.6   1.0     8           A\nATOM      3 q      A     1        28.9    30.3    29.9   1.0     8           A\nEND\n";
    d.write("2.pdb", pdb);
    d.write("11.pdb", &pdb.replace("TIMESTEP 2", "TIMESTEP 11"));
    let c = d.open(Format::Pdb, Some(layout())).unwrap();
    assert_eq!(c.steps().collect::<Vec<_>>(), [2, 11]);
    let f = c.read(1, || false).unwrap();
    assert_eq!(f.molecules[0].center, [0.5, 0., 0.]);
    assert_eq!(f.molecules[0].sites[0].0, "c");
    assert_eq!(f.molecules[0].group, Some(8));
    assert_eq!(
        d.open(Format::Pdb, None)
            .unwrap()
            .read(1, || false)
            .unwrap(),
        f
    );
    d.write("2.pdb", &pdb.replace("END\n", ""));
    assert!(c.read(0, || false).is_err());
    d.write("02.pdb", pdb);
    assert!(d.open(Format::Pdb, None).is_err());
}
#[test]
fn xyz_requires_complete_unambiguous_templates_and_valid_steps() {
    let d = Folder::new();
    d.write("trajectory.xyz", XYZ);
    assert!(d.open(Format::Xyz, None).is_err());
    let mut l = layout();
    l.kinds.push(l.kinds[0].clone());
    assert!(d.open(Format::Xyz, Some(l)).is_err());
    for s in [
        "0\niteration: 5\n0\niteration: 5",
        "1\niteration: 1\n",
        "4\nstep: 1\n",
        "0\niteration: 4\n0\niteration: 2\n",
    ] {
        d.write("trajectory.xyz", s);
        assert!(d.open(Format::Xyz, Some(layout())).is_err());
    }
    for s in [
        "1\niteration: 0\nA 0 0 0",
        "1\niteration: 0\nB 0 1 2",
        "3\niteration: 0\nA 0 0 1\nB 3 4 5\nA 6 7 8",
        "3\niteration: 0\nA NaN 2 3\nA 3 4 5\nA 6 7 8",
    ] {
        d.write("trajectory.xyz", s);
        assert!(d
            .open(Format::Xyz, Some(layout()))
            .unwrap()
            .read(0, || false)
            .is_err());
    }
}
#[test]
fn cancel_index_and_reject_changed_file_at_seek() {
    let d = Folder::new();
    d.write("trajectory.xyz", XYZ);
    let checks = Counter::new(0);
    assert!(Catalog::open(&d.0, Format::Xyz, Some(layout()), || {
        checks.set(checks.get() + 1);
        checks.get() > 2
    })
    .is_err());
    let c = d.open(Format::Xyz, Some(layout())).unwrap();
    assert!(c.read(0, || true).is_err());
    d.write("trajectory.xyz", &XYZ.replace("139", "140"));
    assert!(c.read(2, || false).is_err());
}

#[test]
fn checkpoint_uses_the_saved_step_ids_and_template_state_names() {
    let d = Folder::new();
    let m = Model::load("tests/fixtures/flat_free/states.inp").unwrap();
    let mut s = crate::Simulation::new(&m, 123).unwrap();
    s.step().unwrap();
    let path = d.0.join("restart.rsdat");
    d.write("restart.rsdat", &s.snapshot());
    let before = fs::read(&path).unwrap();
    let data = Checkpoint::read(&m, &path).unwrap();
    assert_eq!(data.step, s.iteration());
    assert_eq!(data.seconds, s.time_seconds());
    assert_eq!(data.particles.len(), 12);
    for (p, (id, state)) in data.particles.iter().zip(s.particle_states()) {
        assert_eq!(p.id, id.0);
        assert_eq!(p.states, [("ser".into(), ["U", "P"][state[0]].into())]);
    }
    assert!(data.links.is_empty());
    assert_eq!(before, fs::read(path).unwrap());
}
