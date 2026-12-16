mod common;
use common::Temp;
use std::{
    fs,
    process::{Command, Output},
};

fn read(dir: &Temp, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_nerdss-data"))
        .current_dir(&dir.0)
        .args(args)
        .output()
        .unwrap()
}
fn ok(dir: &Temp, args: &[&str]) -> String {
    let result = read(dir, args);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}
fn bad(dir: &Temp, args: &[&str]) {
    let result = read(dir, args);
    assert!(!result.status.success(), "{args:?}");
    assert!(String::from_utf8_lossy(&result.stderr).starts_with("nerdss-data:"));
}

#[test]
fn combines_rank_rows_without_collapsing_rounded_times() {
    let dir = Temp::new();
    fs::write(
        dir.0.join("a"),
        "Time (s),A,B\r\n0,1,5\r\n1e-05,2,6\r\n1e-05,3,7\r\n",
    )
    .unwrap();
    fs::write(
        dir.0.join("b"),
        "Time (s),A,B\n0,5,3\n1e-05,8,4\n1e-05,11,5",
    )
    .unwrap();
    assert_eq!(
        ok(&dir, &["counts", "a", "b"]),
        "Time (s),A,B\n0,6,8\n1e-05,10,10\n1e-05,14,12\n"
    );
    assert_eq!(
        ok(&dir, &["counts", "--column", "B", "b", "a"]),
        "Time (s),B\n0,8\n1e-05,10\n1e-05,12\n"
    );
    bad(&dir, &["counts", "--column", "C", "a"]);
    bad(&dir, &["counts", "a", "./a"]);
}

#[test]
fn inconsistent_or_invalid_count_tables_fail() {
    let dir = Temp::new();
    fs::write(dir.0.join("a"), "Time (s),A\n0,1\n1,2\n").unwrap();
    for invalid in [
        "",
        "0,2",
        "0,2\n2,3",
        "0,3\n1,-1",
        "0,3,2\n1,1",
        "0,18446744073709551615\n1,2",
        "0,2\n1,",
        "0,2\n1,3\n2,4",
    ] {
        fs::write(dir.0.join("b"), format!("Time (s),A\n{invalid}")).unwrap();
        bad(&dir, &["counts", "a", "b"]);
    }
    fs::write(dir.0.join("b"), "Time (s),B\n0,2\n1,3").unwrap();
    bad(&dir, &["counts", "a", "b"]);
    for invalid in ["NaN,0", "-1,2", "1,3\n0,1", "inf,2"] {
        fs::write(dir.0.join("b"), format!("Time (s),B\n{invalid}")).unwrap();
        bad(&dir, &["counts", "b"]);
    }
}

#[test]
fn combines_exact_compositions_and_handles_empty_frames() {
    let dir = Temp::new();
    fs::write(
        dir.0.join("a"),
        "Time (s): 0\n2\tB: 1. A: 3.\n1 A: 4.\nTime (s): 1\nTime (s): 2\n2 AA: 3.\n",
    )
    .unwrap();
    fs::write(
        dir.0.join("b"),
        "Time (s): 0\n5 A: 3. B: 1.\nTime (s): 1\nTime (s): 2\n1 A: 1.",
    )
    .unwrap();
    assert_eq!(
        ok(&dir, &["histogram", "--composition", "B=1,A=3", "a", "b"]),
        "Time (s),count\n0,7\n1,0\n2,0\n"
    );
    assert_eq!(
        ok(&dir, &["clusters", "--type", "A", "a", "b"]),
        "Time (s),complexes,max_copies\n0,8,4\n1,0,0\n2,1,1\n"
    );
    assert!(ok(&dir, &["histogram", "a", "b"]).contains("7\tA: 3. B: 1."));
    bad(&dir, &["histogram", "--composition", "A=1,A=2", "a"]);
    for row in [
        "1 A: 0.",
        "1 A: 2",
        "-1 A: 1.",
        "1 A: 1. A: 1.",
        "1",
        "Time (s):",
    ] {
        fs::write(dir.0.join("b"), format!("Time (s): 0\n{row}\n")).unwrap();
        bad(&dir, &["histogram", "b"]);
    }
}

#[test]
fn generated_pair_products_match_histogram() {
    let dir = Temp::case("pair");
    dir.replace("short.inp", "nItr = 11", "nItr = 8");
    fs::copy("tests/fixtures/pair/contact.txt", dir.0.join("contact.txt")).unwrap();
    let res = dir
        .cmd()
        .arg("-f")
        .arg(dir.input())
        .args(["-s", "1", "-c", "contact.txt"])
        .output()
        .unwrap();
    assert!(res.status.success());
    let data = ok(&dir, &["counts", "DATA/copy_numbers_time.dat"]);
    assert_eq!(
        data,
        fs::read_to_string(dir.0.join("DATA/copy_numbers_time.dat")).unwrap()
    );
    let selected = ok(
        &dir,
        &[
            "counts",
            "--column",
            "A(a!1).R(r!1)",
            "DATA/copy_numbers_time.dat",
        ],
    );
    let hist = ok(
        &dir,
        &[
            "histogram",
            "--composition",
            "A=1,R=1",
            "DATA/histogram_complexes_time.dat",
        ],
    );
    assert_eq!(
        selected.lines().skip(1).collect::<Vec<_>>(),
        hist.lines().skip(1).collect::<Vec<_>>()
    );
    assert!(hist.lines().any(|r| r.ends_with(",1")));
}

#[test]
fn xyz_rows_can_change_between_frames() {
    let dir = Temp::new();
    let path = dir.0.join("trajectory.xyz");
    fs::write(&path,"2\niteration: 1\n   A   1 2 -3.25\nB\t1.1  2 0\n0\niteration: 2\n1\niteration: 4\nC 1 1 1\n").unwrap();
    assert_eq!(
        ok(&dir, &["xyz", "trajectory.xyz"]),
        "iteration,row,type,x,y,z\n1,0,A,1,2,-3.25\n1,1,B,1.1,2,0\n4,0,C,1,1,1\n"
    );
    for invalid in [
        "1\niteration: 1\n",
        "0\niteration: 1\n0\niteration: 1",
        "1\niteration: 1\nA 1 NaN 3",
        "1\niter: 0\nA 1 2 3",
    ] {
        fs::write(&path, invalid).unwrap();
        bad(&dir, &["xyz", "trajectory.xyz"]);
    }
}

fn cif(rank: usize, step: u64, rows: &str) -> String {
    format!("data_{rank}_{step}\n#\n_cell.length_a 12\n_cell.length_b 14\n_cell.length_c 9\n_cell.angle_alpha 90\n_cell.angle_beta 90\n_cell.angle_gamma 90\n_cell.entry_id {rank}_{step}\n#\nloop_\n_atom_site.group_PDB\n_atom_site.id\n_atom_site.type_symbol\n_atom_site.label_atom_id\n_atom_site.label_comp_id\n_atom_site.label_entity_id\n_atom_site.label_seq_id\n_atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n_atom_site.occupancy\n_atom_site.B_iso_or_equiv\n{rows}#\n")
}

#[test]
fn center_ids_survive_migration_empty_ranks_and_numeric_step_sorting() {
    let dir = Temp::new();
    let row="ATOM 1 CL COM abc 17 ? 1.000 2.000 3.000 0.00 0.00\nATOM 2 CL x abc 17 ? 1.000 2.200 3.000 0.00 0.00\n";
    for (rank, step, data) in [(0, 12, ""), (1, 12, row), (0, 2, row), (1, 2, "")] {
        fs::write(
            dir.0.join(format!("{rank}_{step}.cif")),
            cif(rank, step, data),
        )
        .unwrap();
    }
    let args = ["centers", "--ranks", "2", "--id", "17", "."];
    assert_eq!(
        ok(&dir, &args),
        "iteration,id,type,x,y,z\n2,17,abc,1,2,3\n12,17,abc,1,2,3\n"
    );
    bad(&dir, &["centers", "--ranks", "3", "."]);
    for invalid in [
        cif(1, 2, row),
        cif(0, 2, ""),
        cif(1, 2, "").replace("length_a 12", "length_a 16"),
        cif(1, 2, "").trim_end_matches("#\n").to_string(),
        cif(1, 2, &row.replace("COM", "s")),
    ] {
        fs::write(dir.0.join("1_2.cif"), invalid).unwrap();
        bad(&dir, &args);
        let rejected = read(&dir, &["merge-cif", "--ranks", "2", "--step", "2", "."]);
        assert!(!rejected.status.success());
        assert!(rejected.stdout.is_empty());
    }
}

#[test]
fn joins_native_restart_outputs_without_changing_bytes() {
    let dir = Temp::case("pair");
    dir.replace("short.inp", "nItr = 11", "nItr = 8");
    for (name, args) in [
        ("whole", vec!["-s", "123"]),
        ("first", vec!["-s", "123", "--until", "3"]),
        ("middle", vec!["-r", "first/restart.rsdat", "--until", "5"]),
        ("last", vec!["-r", "middle/restart.rsdat"]),
    ] {
        let res = dir
            .cmd()
            .arg("-f")
            .arg(dir.input())
            .args(args)
            .args(["--out", name])
            .output()
            .unwrap();
        assert!(
            res.status.success(),
            "{}",
            String::from_utf8_lossy(&res.stderr)
        );
    }
    for (mode, path) in [
        ("counts", "copy_numbers_time.dat"),
        ("histogram", "histogram_complexes_time.dat"),
        ("xyz", "trajectory.xyz"),
    ] {
        let text = ok(
            &dir,
            &[
                "join",
                mode,
                &format!("first/{path}"),
                &format!("middle/{path}"),
                &format!("last/{path}"),
            ],
        );
        assert_eq!(
            text,
            fs::read_to_string(dir.0.join("whole").join(path)).unwrap()
        );
        bad(
            &dir,
            &[
                "join",
                mode,
                &format!("first/{path}"),
                &format!("last/{path}"),
            ],
        );
    }
}

#[test]
fn join_preserves_rounded_times_and_checks_the_complete_overlap() {
    let dir = Temp::new();
    for (mode, head, past, seam, future, wrong) in [
        ("counts", "Time (s),X\n", "1,2\n", "1,3\n", "1,3\n", "1,4\n"),
        (
            "histogram",
            "",
            "Time (s): 1\n",
            "Time (s): 1\n4 X: 2. \n",
            "Time (s): 1\n",
            "Time (s): 1\n3 X: 2. \n",
        ),
        (
            "xyz",
            "",
            "0\niteration: 1\n",
            "1\niteration: 2\n A  1 2 3\n",
            "0\niteration: 3\n",
            "1\niteration: 2\n A  1 2 4\n",
        ),
    ] {
        fs::write(dir.0.join("a"), format!("{head}{past}{seam}")).unwrap();
        fs::write(dir.0.join("b"), format!("{head}{seam}{future}")).unwrap();
        assert_eq!(
            ok(&dir, &["join", mode, "a", "b"]),
            format!("{head}{past}{seam}{future}")
        );
        fs::write(dir.0.join("b"), format!("{head}{wrong}{future}")).unwrap();
        bad(&dir, &["join", mode, "a", "b"]);
        fs::write(dir.0.join("b"), head).unwrap();
        bad(&dir, &["join", mode, "a", "b"]);
        bad(&dir, &["join", mode, "a", "a"]);
        bad(&dir, &["join", mode, "a"]);
    }
}

#[test]
fn join_rejects_invalid_later_records() {
    let dir = Temp::new();
    for (mode, first, second) in [
        ("counts", "Time (s),A\n1,1", "Time (s),B\n1,1"),
        ("counts", "Time (s),A\n1,1", "Time (s),A\n1,1\n0,0"),
        ("counts", "Time (s),A\n1,1", "Time (s),A\n1,1\n2,-1"),
        (
            "histogram",
            "Time (s): 0",
            "Time (s): 0\nTime (s): 1\n1 A: 2",
        ),
        ("xyz", "0\niteration: 0", "0\niteration: 0\n1\niteration: 1"),
        ("xyz", "0\niteration: 0", "0\niteration: 0\n0\niteration: 0"),
        (
            "xyz",
            "0\niteration: 0",
            "0\niteration: 0\n1\niteration: 1\nA inf 2 3",
        ),
    ] {
        fs::write(dir.0.join("a"), first).unwrap();
        fs::write(dir.0.join("b"), second).unwrap();
        bad(&dir, &["join", mode, "a", "b"]);
    }
}

#[test]
fn merge_frame_preserves_sites_and_entity_ids_and_renumbers_atoms() {
    let dir = Temp::new();
    let first = "ATOM 1 CL COM B 70 ? 1.000 2.000 3.000 0.00 0.00\nATOM 2 CL yz B 70 ? 1.000 2.200 3.000 0.00 0.00\n";
    let last = "ATOM 1 CL COM A 2 ? -0.000 3.001 0.124 0.00 0.00\n";
    for (rank, rows) in [(0, first), (1, ""), (2, last)] {
        fs::write(dir.0.join(format!("{rank}_12.cif")), cif(rank, 12, rows)).unwrap();
    }
    fs::write(dir.0.join("0_2.cif"), cif(0, 2, "")).unwrap();
    let args = ["merge-cif", "--ranks", "3", "--step", "12", "."];
    let output = ok(&dir, &args);
    let expected = format!("{first}{}", last.replace("ATOM 1", "ATOM 3"));
    assert_eq!(output, cif(0, 12, &expected));
    let merged = Temp::new();
    fs::write(merged.0.join("0_12.cif"), output).unwrap();
    assert_eq!(
        ok(&merged, &["centers", "--ranks", "1", "."]),
        "iteration,id,type,x,y,z\n12,2,A,-0,3.001,0.124\n12,70,B,1,2,3\n"
    );
    for (n, step) in [
        ("0", "12"),
        ("2", "12"),
        ("4", "12"),
        ("3", "2"),
        ("3", "8"),
    ] {
        bad(&dir, &["merge-cif", "--ranks", n, "--step", step, "."]);
    }
    assert_eq!(
        ok(&dir, &["merge-cif", "--ranks", "1", "--step", "2", "."]),
        cif(0, 2, "")
    );
    fs::write(dir.0.join("02_12.cif"), cif(2, 12, last)).unwrap();
    bad(&dir, &args);
}
