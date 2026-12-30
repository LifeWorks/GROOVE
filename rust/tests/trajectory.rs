//! Keep the generated PDB dialect consistent with the display API.
mod common;
use nerdss_rs::{analysis::saved_atoms, Model};
use std::fs;

#[test]
fn adjacent_pdb_coordinates_survive_the_native_writer() {
    let tmp = common::Temp::new();
    let model = tmp.0.join("large.inp");
    fs::write(
        &model,
        include_str!("fixtures/flat_free/free.inp").replace("[50,50,20]", "[50,200000,20]"),
    )
    .unwrap();
    fs::write(
        tmp.0.join("A.mol"),
        include_str!("fixtures/flat_free/A.mol"),
    )
    .unwrap();
    let layout = Model::load(model).unwrap();
    let path = tmp.0.join("7.pdb");
    let rows = [("A".to_owned(), [0.; 3]), ("A".to_owned(), [0.; 3])];
    layout
        .write_xyz_pdb(7, &rows, &mut fs::File::create(&path).unwrap())
        .unwrap();
    println!("{}", fs::read_to_string(&path).unwrap());
    let atoms = saved_atoms(&path).unwrap();
    assert_eq!(atoms.len(), 2);
    assert_eq!(
        atoms[0],
        ("A".to_owned(), "COM".to_owned(), [25., 100000., 10.])
    );
    assert_eq!(
        atoms[1],
        ("A".to_owned(), "ser".to_owned(), [25., 100000., 10.])
    );
}
#[test]
fn compact_atoms_still_reject_missing_or_nonfinite_fields() {
    let tmp = common::Temp::new();
    let p = tmp.0.join("compact.pdb");
    fs::write(&p, "ATOM 1 COM A 1 -0.5 22.3 3.0\n").unwrap();
    assert_eq!(saved_atoms(&p).unwrap()[0].2, [-0.5, 22.3, 3.]);
    for row in ["HETATM 1 q R 2 1 2", "ATOM 1 COM A 1 NaN 2 3"] {
        fs::write(&p, row).unwrap();
        assert!(saved_atoms(&p).is_err());
    }
}
