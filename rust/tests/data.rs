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

fn rigid_dir() -> Temp {
    let dir = Temp::new();
    for file in ["A.mol", "B.mol", "short.inp"] {
        fs::copy(
            std::path::Path::new("tests/fixtures/rigid").join(file),
            dir.0.join(file),
        )
        .unwrap();
    }
    dir
}

#[test]
fn selected_pdb_frame_matches_mixed_site_output_except_component_ids() {
    let dir = rigid_dir();
    let model = nerdss_rs::Model::load(dir.input()).unwrap();
    let mut sim = nerdss_rs::Simulation::new(&model, 123).unwrap();
    sim.load_links("tests/fixtures/rigid/pairs.links").unwrap();
    sim.run_to(10, dir.0.join("out")).unwrap();
    for step in ["0", "10"] {
        let args = [
            "xyz-pdb",
            "--model",
            "short.inp",
            "--step",
            step,
            "out/trajectory.xyz",
        ];
        let actual = ok(&dir, &args);
        let reference = fs::read_to_string(dir.0.join(format!("out/PDB/{step}.pdb"))).unwrap();
        let mut expected = String::new();
        for row in reference.lines() {
            let mut line = row.to_string();
            if line.starts_with("ATOM") {
                line.replace_range(60..66, "      ");
            }
            expected.push_str(&line);
            expected.push('\n');
        }
        assert_eq!(actual, expected);
    }
}

#[test]
fn converted_trajectory_can_change_population_or_be_empty() {
    let dir = rigid_dir();
    fs::write(
        dir.0.join("frames"),
        "0\niteration: 2\n2\niteration: 4\n B 0 0 -100\n B 0 0 -99.5\n",
    )
    .unwrap();
    let extract = |step| {
        ok(
            &dir,
            &["xyz-pdb", "--model", "short.inp", "--step", step, "frames"],
        )
    };
    let empty = extract("2");
    assert_eq!(empty.lines().count(), 3);
    assert!(empty.ends_with("END\n"));
    let body = extract("4");
    let lines: Vec<_> = body.lines().collect();
    assert_eq!(&lines[2][12..16], "COM ");
    assert_eq!(&lines[3][12..16], "z   ");
    assert_eq!(&lines[3][30..54], "   100.0   100.0     0.5");
}

#[test]
fn pdb_conversion_rejects_unreadable_frames_and_ambiguous_names() {
    let dir = rigid_dir();
    let reject = |text: &str| {
        fs::write(dir.0.join("frames"), text).unwrap();
        bad(
            &dir,
            &["xyz-pdb", "--model", "short.inp", "--step", "4", "frames"],
        );
    };
    for text in [
        "0\niteration: 5\n",
        "2\niteration: 4\nB 0 0 0\n",
        "1\niteration: 4\nB 0 0 0\n",
        "2\niteration: 4\nB 0 0 0\nA 0 0 0\n",
        "2\niteration: 4\nB 0 0 0\nB nan 0 0\n",
        "2\niteration: 4\nB 0 0 0\nB -100500 0 0\n",
        "2\niteration: 4\nC 0 0 0\nC 0 0 0\n",
    ] {
        reject(text);
    }
    for name in ["A", "B"] {
        let full = format!("same{name}");
        dir.replace("short.inp", &format!("{name}:"), &format!("{full}:"));
        let file = format!("{name}.mol");
        dir.replace(&file, &format!("Name = {name}"), &format!("Name = {full}"));
        fs::rename(dir.0.join(file), dir.0.join(format!("{full}.mol"))).unwrap();
    }
    nerdss_rs::Model::load(dir.input()).unwrap();
    reject("2\niteration: 4\nsame 0 0 0\nsame 0 0 0\n");
}

#[test]
fn selected_columns_keep_order_across_ranks_and_repeated_times() {
    let dir = Temp::new();
    fs::write(dir.0.join("x"), "Time (s),A,B,C\n0,2,4,6\n0,1,1,1\n").unwrap();
    fs::write(dir.0.join("y"), "Time (s),A,B,C\n0,3,5,7\n0,1,2,3\n").unwrap();
    assert_eq!(
        ok(
            &dir,
            &["counts", "--column", "C", "--column", "A", "x", "y"]
        ),
        "Time (s),C,A\n0,13,5\n0,4,2\n"
    );
    for name in ["A", "absent", ""] {
        bad(&dir, &["counts", "--column", "A", "--column", name, "x"]);
    }
    fs::write(dir.0.join("x"), "Time (s),A,B,B\n0,1,2,3\n").unwrap();
    bad(&dir, &["counts", "--column", "A", "--column", "B", "x"]);
}

#[test]
fn labeled_compositions_match_whole_complexes_in_one_pass() {
    let dir = Temp::new();
    fs::write(dir.0.join("x"), "Time (s): 0\n3 B: 1. A: 1.\n4 A: 1. B: 1. M: 2.\n1 AA: 1.\nTime (s): 1\nTime (s): 1\n2 A: 1.\n").unwrap();
    fs::write(
        dir.0.join("y"),
        "Time (s): 0\n1 A: 1. B: 1.\n2 A: 1. B: 1. M: 1.\nTime (s): 1\nTime (s): 1\n",
    )
    .unwrap();
    assert_eq!(
        ok(
            &dir,
            &[
                "histogram",
                "--composition",
                "MABM:A=1,B=1,M=2",
                "--composition",
                "AB:B=1,A=1",
                "--composition",
                "A:A=1",
                "--composition",
                "ABM:A=1,B=1,M=1",
                "x",
                "y"
            ]
        ),
        "Time (s),MABM,AB,A,ABM\n0,4,4,0,2\n1,0,0,0,0\n1,0,0,2,0\n"
    );
    assert_eq!(
        ok(&dir, &["histogram", "--composition", "free_A:A=1", "x"]),
        "Time (s),free_A\n0,0\n1,0\n1,2\n"
    );
}

#[test]
fn reject_ambiguous_histogram_fields_before_writing() {
    let dir = Temp::new();
    fs::write(dir.0.join("x"), "Time (s): 0\n1 A: 1.\n").unwrap();
    for bad_query in [
        "A=1",
        ":A=1",
        "a,b:A=1",
        "a\nb:A=1",
        "AB:M=1",
        "repeat:B=1,A=1",
        "missing:",
        "invalid:A=0",
    ] {
        let result = read(
            &dir,
            &[
                "histogram",
                "--composition",
                "AB:A=1,B=1",
                "--composition",
                bad_query,
                "x",
            ],
        );
        assert!(
            !result.status.success() && result.stdout.is_empty(),
            "{bad_query}"
        );
    }
    bad(
        &dir,
        &["histogram", "--composition", "A=1", "--column", "x"],
    );
    bad(&dir, &["clusters", "--type", "A", "--type", "B", "x"]);
}

#[test]
fn eight_series_from_legacy_time_table() {
    let dir = Temp::new();
    let mut input = String::from("Time (s): 0\n");
    for (i, key) in [
        "A: 1. B: 1. M: 2.",
        "A: 1. B: 1.",
        "A: 1. M: 1.",
        "B: 1. M: 1.",
        "A: 1.",
        "B: 1.",
        "A: 1. B: 1. M: 1.",
        "M: 1.",
    ]
    .iter()
    .enumerate()
    {
        input.push_str(&format!("{}\t{key} \n", i + 11));
    }
    input.push_str("Time (s): 1\n");
    fs::write(dir.0.join("all"), input).unwrap();
    // Captured from helper_scripts/pull_complex_allMABM_time.py at 8159fc9.
    // Only the field separator and time header differ.
    assert_eq!(
        ok(
            &dir,
            &[
                "histogram",
                "--composition",
                "MABM:A=1,B=1,M=2",
                "--composition",
                "AB:A=1,B=1",
                "--composition",
                "AM:A=1,M=1",
                "--composition",
                "BM:B=1,M=1",
                "--composition",
                "A:A=1",
                "--composition",
                "B:B=1",
                "--composition",
                "ABM:A=1,B=1,M=1",
                "--composition",
                "M:M=1",
                "all"
            ]
        ),
        "Time (s),MABM,AB,AM,BM,A,B,ABM,M\n0,11,12,13,14,15,16,17,18\n1,0,0,0,0,0,0,0,0\n"
    );
}
