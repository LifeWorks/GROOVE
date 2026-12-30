//! Keep the generated PDB dialect consistent with the display API.
use super::Temp;
use nerdss_rs::{analysis::saved_atoms, Model};
use std::fs;

#[test]
fn adjacent_pdb_coordinates_survive_the_native_writer() {
    let tmp = Temp::new();
    let model = tmp.0.join("large.inp");
    fs::write(
        &model,
        include_str!("../fixtures/flat_free/free.inp").replace("[50,50,20]", "[50,200000,20]"),
    )
    .unwrap();
    fs::write(
        tmp.0.join("A.mol"),
        include_str!("../fixtures/flat_free/A.mol"),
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
fn cell_header_preserves_adjacent_native_dimensions() {
    use nerdss_rs::analysis::motion::{Catalog, Format, Layout};
    let tmp = Temp::new();
    let deck = tmp.0.join("cell.inp");
    fs::write(
        tmp.0.join("A.mol"),
        include_str!("../fixtures/flat_free/A.mol"),
    )
    .unwrap();
    let rows = [("A".to_owned(), [0.; 3]), ("A".to_owned(), [0.; 3])];
    for a in [123.45678, 123.456789] {
        fs::write(
            &deck,
            include_str!("../fixtures/flat_free/free.inp")
                .replace("[50,50,20]", &format!("[{a},50,20]")),
        )
        .unwrap();
        let model = Model::load(&deck).unwrap();
        let path = tmp.0.join("7.pdb");
        model
            .write_xyz_pdb(7, &rows, &mut fs::File::create(&path).unwrap())
            .unwrap();
        println!("{}", fs::read_to_string(&path).unwrap());
        let read = |layout| {
            Catalog::open(&tmp.0, Format::Pdb, layout, || false)
                .unwrap()
                .read(0, || false)
        };
        let plain = read(None);
        if a == 123.45678 {
            assert_eq!(plain.unwrap().cell.lengths, [a, 50., 20.]);
        } else {
            assert!(plain.unwrap_err().to_string().contains("Ambiguous CRYST1"));
        }
        let layout = Layout::from(&model);
        let frame = read(Some(layout.clone())).unwrap();
        assert_eq!(frame.cell.lengths, [a, 50., 20.]);
        // The generated file stores x=61.7 at 0.1 nm precision.
        assert_eq!(frame.molecules[0].center, [61.7 - a * 0.5, 0., 0.]);
        let mut wrong = layout;
        wrong.cell.lengths[1] = 51.;
        assert!(read(Some(wrong)).is_err());
    }
}

#[test]
fn compact_atoms_still_reject_missing_or_nonfinite_fields() {
    let tmp = Temp::new();
    let p = tmp.0.join("compact.pdb");
    fs::write(&p, "ATOM 1 COM A 1 -0.5 22.3 3.0\n").unwrap();
    assert_eq!(saved_atoms(&p).unwrap()[0].2, [-0.5, 22.3, 3.]);
    for row in ["HETATM 1 q R 2 1 2", "ATOM 1 COM A 1 NaN 2 3"] {
        fs::write(&p, row).unwrap();
        assert!(saved_atoms(&p).is_err());
    }
}
