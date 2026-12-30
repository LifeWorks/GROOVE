mod common;
#[path = "data/ensemble.rs"]
mod ensemble;
#[path = "data/history.rs"]
mod history;
#[path = "data/ionerdss.rs"]
mod ionerdss;
#[path = "data/trajectory.rs"]
mod trajectory;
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

#[test]
fn mpi_wire_captures_distinguish_local_and_external_bonds() {
    let dir = Temp::new();
    for (name, capture) in [
        ("pair", "1-Left-20"),
        ("partial", "0-Right-20"),
        ("repeat", "0-Right-21"),
        ("conflict", "0-Right-22"),
    ] {
        fs::copy(
            format!("tests/fixtures/mpi_wire/wire-{capture}.bin"),
            dir.0.join(name),
        )
        .unwrap();
    }
    assert_eq!(
        ok(&dir, &["mpi-wire", "--topology", "pair", "partial"]),
        "bytes\tmolecules\tsites\tcomplexes\tmembers\tbonds\texternal_members\texternal_sites\tlipid_sites\tfile\n\
         24879\t62\t62\t61\t62\t1\t0\t0\t0\tpair\n\
         24320\t60\t60\t60\t61\t0\t1\t1\t0\tpartial\n"
    );
    assert_eq!(
        ok(&dir, &["mpi-wire", "repeat", "conflict"]),
        "bytes\tmolecules\tsites\tcomplexes\tmembers\tfile\n\
         26345\t65\t65\t65\t66\trepeat\n25280\t63\t63\t62\t63\tconflict\n"
    );
    for (file, reason) in [
        ("repeat", "repeated complex member 227"),
        ("conflict", "inconsistent partner for molecule 203 site 0"),
    ] {
        let result = read(&dir, &["mpi-wire", "--topology", file]);
        assert!(!result.status.success());
        let error = String::from_utf8(result.stderr).unwrap();
        assert!(error.contains(file) && error.contains(reason), "{error}");
    }
    bad(&dir, &["mpi-wire", "--topology"]);
    bad(&dir, &["mpi-wire", "--merge", "partial"]);
    let merged = ok(&dir, &["mpi-wire", "--merge", "pair", "partial"]);
    assert!(merged.contains("\t62\t61\t1\tpair\n"));
    assert!(merged.ends_with("\t63\t62\t1\tpartial\n"));
}

#[test]
fn mpi_wire_resolves_sites_in_message_order() {
    use nerdss_rs::legacy_wire::{Complex, Interface, Member, Message, Molecule, Partner};
    let site = |partner_id, partner_site| Interface {
        bound: partner_id != -1,
        partner_id,
        partner_site,
        ..Default::default()
    };
    let mut message = Message {
        molecules: vec![
            Molecule {
                id: 8,
                complex_index: 70,
                sites: vec![site(-1, -1), site(0, 0), site(-3, 0)],
                ..Default::default()
            },
            Molecule {
                id: 0,
                complex_index: 70,
                sites: vec![site(8, 1), site(101, 2)],
                ..Default::default()
            },
        ],
        complexes: vec![Complex {
            id: 70,
            members: vec![0, 101, 8],
            ..Default::default()
        }],
    };
    let before = message.encode().unwrap();
    let graph = message.topology().unwrap();
    assert_eq!(graph.complex_by_molecule, [0, 0]);
    assert_eq!(
        graph.members[0],
        [
            Member::Present(1),
            Member::External(101),
            Member::Present(0)
        ]
    );
    assert_eq!(
        graph.partners[0],
        [
            Partner::Free,
            Partner::Explicit {
                molecule: Member::Present(1),
                site: 0
            },
            Partner::ImplicitLipid,
        ]
    );
    assert_eq!(
        graph.partners[1],
        [
            Partner::Explicit {
                molecule: Member::Present(0),
                site: 1
            },
            Partner::Explicit {
                molecule: Member::External(101),
                site: 2
            },
        ]
    );
    assert_eq!(message.encode().unwrap(), before);
    message.molecules[1].sites[1] = site(-1, -1);
    assert!(message
        .topology()
        .unwrap_err()
        .contains("disconnected complex"));
    message.molecules[1].sites[1] = site(101, 2);
    message.molecules[0].sites[0] = site(101, 2);
    assert!(message.topology().is_err());
    message.molecules[0].sites[0] = site(-1, -1);
    message.molecules[1].sites[0].partner_site = 0;
    assert!(message.topology().is_err());
    message.molecules[1].sites[0].partner_site = 1;
    message.molecules[1].complex_index = 0;
    assert!(message.topology().is_err());
}

#[test]
fn mpi_wire_receiver_reconciles_partial_dimers_atomically() {
    use nerdss_rs::legacy_wire::{Member, Message, Neighborhood, Partner};
    let load = |name: &str| {
        let path = format!("tests/fixtures/mpi_wire/wire-{name}.bin");
        Message::decode(&fs::read(path).unwrap()).unwrap()
    };
    let pair = load("1-Left-20");
    let partial = load("0-Right-20");
    let mut view = Neighborhood::default();
    assert!(view
        .apply(&partial)
        .unwrap_err()
        .contains("missing resident molecule 0"));
    assert!(view.molecules().is_empty());
    view.apply(&pair).unwrap();
    let slot = |id| view.molecules().iter().position(|m| m.id == id).unwrap();
    let (zero, other) = (slot(0), slot(203));
    view.apply(&partial).unwrap();
    assert_eq!(view.molecules()[zero].id, 0);
    assert_eq!(view.molecules()[other].id, 203);
    assert_eq!(
        view.topology().partners[other][0],
        Partner::Explicit {
            molecule: Member::Present(zero),
            site: 0
        }
    );
    let saved = view.clone();
    for name in ["0-Right-21", "0-Right-22"] {
        assert!(view.apply(&load(name)).is_err());
        assert_eq!(view.topology(), saved.topology());
        assert_eq!(view.molecules(), saved.molecules());
    }
    let mut inconsistent = partial.clone();
    inconsistent
        .molecules
        .iter_mut()
        .find(|m| m.id == 203)
        .unwrap()
        .sites[0]
        .partner_site = 1;
    assert!(inconsistent.topology().is_ok());
    assert!(view.apply(&inconsistent).is_err());
    assert_eq!(view.topology(), saved.topology());
    view.retain_complexes(|group| group.id == 0).unwrap();
    assert_eq!(view.molecules().len(), 2);
    assert_eq!(view.topology().complex_by_molecule, [0, 0]);
    view.apply(&Message::default()).unwrap();
    assert_eq!(view.complexes().len(), 1);
    view.retain_complexes(|_| false).unwrap();
    assert!(view.molecules().is_empty());
}

#[test]
fn mpi_wire_receiver_handles_join_split_and_slot_reuse() {
    use nerdss_rs::legacy_wire::{Complex, Interface, Member, Message, Molecule, Neighborhood};
    let singles = Message {
        molecules: [20, 21, 22]
            .map(|id| Molecule {
                id,
                complex_index: id,
                sites: vec![Interface {
                    partner_id: -1,
                    ..Default::default()
                }],
                ..Default::default()
            })
            .to_vec(),
        complexes: [20, 21, 22]
            .map(|id| Complex {
                id,
                members: vec![id],
                ..Default::default()
            })
            .to_vec(),
    };
    let mut join = singles.clone();
    join.molecules.pop();
    join.molecules.reverse();
    for m in &mut join.molecules {
        m.complex_index = 20;
        m.sites[0].bound = true;
        m.sites[0].partner_id = 41 - m.id;
    }
    join.complexes.truncate(1);
    join.complexes[0].members.push(21);
    let mut view = Neighborhood::default();
    view.apply(&singles).unwrap();
    view.apply(&join).unwrap();
    view.apply(&join).unwrap();
    assert_eq!(view.topology().complex_by_molecule, [0, 0, 1]);
    assert_eq!(
        view.topology().members[0],
        [Member::Present(0), Member::Present(1)]
    );
    let mut truncated = singles.clone();
    truncated.molecules.truncate(1);
    truncated.complexes.truncate(1);
    assert!(view.apply(&truncated).is_err());
    assert_eq!(view.complexes().len(), 2);
    view.apply(&singles).unwrap();
    assert_eq!(view.topology().complex_by_molecule, [0, 2, 1]);
    view.retain_complexes(|g| g.id != 20).unwrap();
    assert_eq!(view.molecules()[0].id, 21);
    assert_eq!(view.topology().members[1], [Member::Present(0)]);
}

#[test]
fn mpi_wire_routing_keeps_complete_groups_and_rejects_duplicate_producers() {
    use nerdss_rs::{
        distributed::Exchange,
        legacy_wire::{Message, Neighborhood},
    };
    struct Routes {
        rank: usize,
        incoming: Vec<Vec<u8>>,
        sent: Vec<Vec<u8>>,
    }
    impl Exchange for Routes {
        fn size(&self) -> usize {
            3
        }
        fn rank(&self) -> usize {
            self.rank
        }
        fn gather(&mut self, _: &[u8]) -> Result<Vec<Vec<u8>>, String> {
            unreachable!()
        }
        fn route(&mut self, outgoing: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>, String> {
            self.sent = outgoing;
            Ok(self.incoming.clone())
        }
    }
    let pair = Message::decode(include_bytes!("fixtures/mpi_wire/wire-1-Left-20.bin")).unwrap();
    let mut view = Neighborhood::default();
    view.apply(&pair).unwrap();
    view.retain_complexes(|group| group.id == 0).unwrap();
    let mut moved = view.records().clone();
    moved.complexes[0].members.reverse();
    for mol in &mut moved.molecules {
        mol.center[0] = if mol.id == 0 { 5.5 } else { -5.5 };
    }
    view.apply(&moved).unwrap();
    let mut world = Routes {
        rank: 1,
        incoming: vec![vec![]; 3],
        sent: vec![],
    };
    let departed = view.redistribute(12, 12., &mut world).unwrap();
    assert!(departed.owned.molecules().is_empty() && departed.ghosts.molecules().is_empty());
    assert_eq!(world.sent[0], world.sent[2]);
    assert!(world.sent[1].is_empty());
    world.incoming[1] = world.sent[0].clone();
    for rank in [0, 2] {
        world.rank = rank;
        let fresh = Neighborhood::default()
            .redistribute(12, 12., &mut world)
            .unwrap();
        assert_eq!(fresh.owned.molecules().len(), if rank == 2 { 2 } else { 0 });
        assert_eq!(
            fresh.ghosts.molecules().len(),
            if rank == 0 { 2 } else { 0 }
        );
    }
    world.rank = 1;
    assert!(view
        .redistribute(12, 12., &mut world)
        .unwrap_err()
        .contains("unrelated slab"));
    world.rank = 0;
    world.incoming[2] = world.incoming[1].clone();
    assert!(view
        .redistribute(12, 12., &mut world)
        .unwrap_err()
        .contains("duplicate"));
}

#[test]
fn mpi_wire_reactions_consume_whole_inputs_once() {
    use nerdss_rs::{
        distributed::Exchange,
        legacy_wire::{Message, Neighborhood, RankNeighborhood},
    };
    struct Loopback {
        duplicate: bool,
    }
    impl Exchange for Loopback {
        fn size(&self) -> usize {
            2
        }
        fn rank(&self) -> usize {
            0
        }
        fn gather(&mut self, _: &[u8]) -> Result<Vec<Vec<u8>>, String> {
            unreachable!()
        }
        fn route(&mut self, mut outgoing: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>, String> {
            if self.duplicate {
                outgoing[1] = outgoing[0].clone();
            }
            Ok(outgoing)
        }
    }
    let mut view = RankNeighborhood {
        owned: Neighborhood::default(),
        ghosts: Neighborhood::default(),
    };
    let pair = Message::decode(include_bytes!("fixtures/mpi_wire/wire-1-Left-20.bin")).unwrap();
    view.owned.apply(&pair).unwrap();
    view.owned.retain_complexes(|g| g.id == 0).unwrap();
    let mut joined = view.owned.records().clone();
    for m in &mut joined.molecules {
        m.center[0] = -4.;
    }
    view.owned.apply(&joined).unwrap();
    let mut split = joined.clone();
    split.complexes.clear();
    for m in &mut split.molecules {
        m.complex_index = m.id;
        m.sites[0].bound = false;
        m.sites[0].partner_id = -1;
        split.complexes.push(nerdss_rs::legacy_wire::Complex {
            id: m.id,
            members: vec![m.id],
            ..Default::default()
        });
    }
    let run = |v: &RankNeighborhood, events: &[Message], duplicate| {
        v.react_and_redistribute(events, 16, 16., &mut Loopback { duplicate })
    };
    let mut partial = split.clone();
    partial.molecules.pop();
    partial.complexes.pop();
    assert!(run(&view, &[partial], false)
        .unwrap_err()
        .contains("incomplete reaction"));
    assert!(run(&view, &[split.clone(), split.clone()], false)
        .unwrap_err()
        .contains("competing reaction"));
    assert!(run(&view, &[split.clone()], true)
        .unwrap_err()
        .contains("competing claims"));
    let singles = run(&view, &[split], false).unwrap();
    assert_eq!(singles.owned.complexes().len(), 2);
    let back = run(&singles, &[joined], false).unwrap();
    assert_eq!(back.owned.complexes(), view.owned.complexes());
    assert_eq!(back.owned.molecules().len(), 2);
    assert!(back.ghosts.molecules().is_empty());
}

#[test]
fn cpp_class_fields_follow_the_last_record_only_on_explicit_round_trip() {
    use nerdss_rs::legacy_wire::{Message, Neighborhood};
    let mut view = Neighborhood::default();
    for bytes in [
        &include_bytes!("fixtures/mpi_wire/wire-1-Left-20.bin")[..],
        &include_bytes!("fixtures/mpi_wire/wire-0-Right-20.bin")[..],
    ] {
        view.apply(&Message::decode(bytes).unwrap()).unwrap();
    }
    let records = view.records();
    let mut replay = Message::decode(&records.encode().unwrap()).unwrap();
    assert_eq!(&replay, records);
    assert_eq!(
        records
            .molecules
            .iter()
            .filter(|m| m.molecule_count == 100)
            .count(),
        3
    );
    replay.apply_cpp_class_fields();
    assert!(replay.molecules.iter().all(|m| m.molecule_count == 99));
    assert_ne!(&replay, records);
    replay.molecules.last_mut().unwrap().molecule_count = 103;
    let group = replay.complexes.last_mut().unwrap();
    group.complex_count = 42;
    group.molecule_types = 3;
    group.complex_types = 2;
    group.observations = vec![4, 7];
    replay.apply_cpp_class_fields();
    assert!(replay.molecules.iter().all(|m| m.molecule_count == 103));
    assert!(replay
        .complexes
        .iter()
        .all(
            |g| (g.complex_count, g.molecule_types, g.complex_types) == (42, 3, 2)
                && g.observations == [4, 7]
        ));
    let once = replay.clone();
    replay.apply_cpp_class_fields();
    assert_eq!(replay, once);
}

const LEGACY: &[&str] = &[
    "legacy-xyz",
    "--model",
    "short.inp",
    "--counts",
    "counts",
    "raw",
];

#[test]
fn legacy_xyz_uses_site_totals_and_retains_raw_rows() {
    let dir = Temp::new();
    fs::copy("tests/fixtures/gui/A.mol", dir.0.join("A.mol")).unwrap();
    fs::copy("tests/fixtures/gui/sink.inp", dir.input()).unwrap();
    let raw = dir.0.join("raw");
    let counts = dir.0.join("counts");
    let first = "4\niteration: 4\n   A 0  0 -0.000000\nA 0 0 0\nA 0 1 0\nA 0 1 0\n";
    let last = "4\niteration: 5\n   A 1 2.25 3\nA 1 2.25 3\n";
    let text = format!("{first}{last}{last}");
    let normalized = format!("{first}2{}", &last[1..]);
    fs::write(&raw, &text).unwrap();
    bad(&dir, &["xyz", "raw"]);
    for data in [
        "Time (s),A(s)\n4e-07,2\n5e-07,1\n5e-07,1\n",
        "Itr,A(s)\n4,2\n5,1\n",
    ] {
        fs::write(&counts, data).unwrap();
        assert_eq!(ok(&dir, LEGACY), normalized);
    }
    for data in [
        "Itr,A(s)\n4,2\n5,0\n",
        "Itr,A(s)\n4,2\n6,1\n",
        "Itr,A(x)\n4,2\n5,1\n",
        "Itr,A(s)\n4,2\n5,1\n5,2\n",
        "Itr,A(s)\n4,2\n5,1\n5,1\n5,1\n",
    ] {
        fs::write(&counts, data).unwrap();
        bad(&dir, LEGACY);
    }
    fs::write(&counts, "Itr,A(s)\n4,2\n5,1\n").unwrap();
    for malformed in [
        format!("{first}{last}{}", last.replace("2.25", "2.26")),
        format!("{first}{first}{last}"),
        format!("{first}3{}", &last[1..]),
        format!("{first}1{}", &last[1..]),
        format!("{first}{last}A 1 2 3\n"),
        format!("{first}4\niteration: 5\nA 1 2 3\n"),
        format!("{first}4\niteration: 5\nA 1 2 3\nB 1 2 3\n"),
    ] {
        fs::write(&raw, malformed).unwrap();
        bad(&dir, LEGACY);
    }
    fs::write(&raw, format!("{first}2\niteration: 5\n")).unwrap();
    fs::write(&counts, "Itr,A(s)\n4,2\n5,0\n").unwrap();
    assert_eq!(ok(&dir, LEGACY), format!("{first}0\niteration: 5\n"));
}

#[test]
fn legacy_xyz_recognizes_only_whole_particle_permutations_after_removal() {
    let dir = Temp::new();
    fs::copy("tests/fixtures/gui/A.mol", dir.0.join("A.mol")).unwrap();
    fs::copy("tests/fixtures/gui/sink.inp", dir.input()).unwrap();
    let raw = dir.0.join("raw");
    fs::write(dir.0.join("counts"), "Itr,A(s)\n5,3\n5,3\n").unwrap();
    let a = "A 0 0 0\nA 0 1 0\n";
    let b = "A 1 0 0\nA 1 1 0\n";
    let scheduled = format!("8\niteration: 5\n{a}{b}{a}");
    let last = format!("6\niteration: 5\n{a}{a}{b}");
    let expected = format!("6\niteration: 5\n{a}{b}{a}");
    fs::write(&raw, format!("{scheduled}{last}")).unwrap();
    assert_eq!(ok(&dir, LEGACY), expected);
    for malformed in [
        // No evidence of any retired slots in the scheduled frame.
        format!("{expected}{last}"),
        format!("{scheduled}{last}{last}"),
        format!("{scheduled}6\niteration: 5\n{b}{a}{b}"),
        // Same individual XYZ rows, different center and site grouping.
        format!("{scheduled}6\niteration: 5\n{a}A 0 0 0\nA 1 1 0\nA 1 0 0\nA 0 1 0\n"),
    ] {
        fs::write(&raw, malformed).unwrap();
        bad(&dir, LEGACY);
    }
}

#[test]
fn legacy_xyz_counts_both_ends_of_a_homodimer_and_matches_dense_observations() {
    let dir = Temp::case("symmetric");
    let frame = "4\niteration: 0\nA 0 0 0\nA 0 0 0\nA 2 0 0\nA 2 0 0\n";
    let raw = format!("{frame}{}", frame.replace("iteration: 0", "iteration: 2"));
    let counts = "Time (s),A(a),A(a!1).A(a!1)\n0,2,0\n1e-07,2,0\n2e-07,0,1\n";
    fs::write(dir.0.join("counts"), counts).unwrap();
    fs::write(dir.0.join("raw"), &raw).unwrap();
    assert_eq!(ok(&dir, LEGACY), raw);
    fs::write(dir.0.join("counts"), counts.replace("1e-07", "2e-07")).unwrap();
    bad(&dir, LEGACY);
    fs::write(dir.0.join("counts"), counts).unwrap();
    fs::write(
        dir.0.join("raw"),
        raw.replace("4\niteration: 2", "6\niteration: 2"),
    )
    .unwrap();
    bad(&dir, LEGACY);
}

#[test]
fn legacy_xyz_reconciles_each_site_of_a_rigid_particle() {
    let dir = rigid_dir();
    let counts = "Time (s),A(x),A(y),B(z)\n0,1,1,1\n";
    let frame = "5\niteration: 0\nA 0 0 0\nA 1 0 0\nA 0 1 0\nB 1 1 1\nB 1 1 2\n";
    fs::write(dir.0.join("counts"), counts).unwrap();
    fs::write(dir.0.join("raw"), frame).unwrap();
    assert_eq!(ok(&dir, LEGACY), frame);
    fs::write(dir.0.join("counts"), counts.replace("0,1,1,1", "0,1,0,1")).unwrap();
    bad(&dir, LEGACY);
}

#[test]
fn legacy_xyz_restart_requires_an_explicit_count_at_the_split() {
    let dir = Temp::new();
    fs::copy("tests/fixtures/gui/A.mol", dir.0.join("A.mol")).unwrap();
    fs::copy("tests/fixtures/gui/sink.inp", dir.input()).unwrap();
    let args = [
        "legacy-xyz",
        "--model",
        "short.inp",
        "--counts",
        "counts",
        "--restart-step",
        "4",
        "raw",
    ];
    let frame = "2\niteration: 5\n A 2 3 4\n A 2 3 4\n";
    fs::write(dir.0.join("counts"), "Itr,A(s)\n4,2\n5,1\n5,1\n").unwrap();
    fs::write(dir.0.join("raw"), format!("4{}{frame}", &frame[1..])).unwrap();
    bad(&dir, LEGACY);
    assert_eq!(ok(&dir, &args), frame);
    let mut shifted = args[..7].to_vec();
    shifted.extend(["--restart-time", "2e-5", "raw"]);
    bad(&dir, &shifted);
    fs::write(
        dir.0.join("counts"),
        "Time (s),A(s)\n2e-05,2\n2.01e-05,1\n2.01e-05,1\n",
    )
    .unwrap();
    bad(&dir, &args);
    assert_eq!(ok(&dir, &shifted), frame);
    fs::write(dir.0.join("counts"), "Itr,A(s)\n5,1\n5,1\n").unwrap();
    bad(&dir, &args);
    fs::write(dir.0.join("counts"), "Itr,A(s)\n4,2\n5,1\n").unwrap();
    fs::write(dir.0.join("raw"), "0\niteration: 4\n").unwrap();
    bad(&dir, &args);
}

#[test]
fn rigid_frame_and_site_changes_follow_a_migrating_trimer() {
    let dir = Temp::new();
    fs::create_dir(dir.0.join("DATA")).unwrap();
    let poses = "step\tid\tkind\tx\ty\tz\tcomplex\tsites\n";
    let events="step\tparticles\tcomplexes\tbonds\tregions\tassociations\tcross\treleases\tmigrated\tmigrated_linked\treplays\n";
    let a = "7\t0\t0\t1\t0\t0\t0\t1,0,0,0,1,1|0,1,0,1,-,-\n";
    let b = "7\t1\t0\t3\t0\t0\t0\t1,0,0,1,-,-|0,1,0,0,0,0\n";
    let c = "7\t2\t0\t5\t0\t0\t2\t1,0,0,0,-,-|0,1,0,0,-,-\n";
    let tail = format!(
        "{}{}{}",
        a.replace("7\t", "9\t"),
        b.replace("7\t", "9\t").replace("1,-,-", "1,2,1"),
        c.replace("7\t", "9\t")
            .replace("\t2\t1,", "\t0\t1,")
            .replace("0,1,0,0,-,-", "0,1,0,0,1,0")
    );
    let first = dir.0.join("particles-0.tsv");
    let second = dir.0.join("particles-1.tsv");
    fs::write(&first, format!("{poses}{b}{a}")).unwrap();
    fs::write(&second, format!("{poses}{c}{tail}")).unwrap();
    fs::write(dir.0.join("events-0.tsv"),format!("{events}7\t2\t1\t1\t0\t0\t0\t0\t0\t0\t0\n8\t3\t1\t2\t1\t1\t1\t0\t0\t0\t0\n9\t0\t0\t0\t1\t0\t0\t0\t1\t1\t0\n")).unwrap();
    fs::write(dir.0.join("events-1.tsv"),format!("{events}7\t1\t1\t0\t0\t0\t0\t0\t0\t0\t0\n8\t0\t0\t0\t0\t0\t0\t0\t0\t0\t0\n9\t3\t1\t2\t0\t0\t0\t0\t0\t0\t0\n")).unwrap();
    let bond = "ITR:8,BOND,A,1,0,A,2,1\n";
    let edits = dir.0.join("DATA/assoc_dissoc_time_0.dat");
    fs::write(&edits, bond).unwrap();
    fs::write(dir.0.join("DATA/assoc_dissoc_time_1.dat"), "").unwrap();
    let domains = ["domains", "--ranks", "2", "."];
    let changes = ["changes", "--ranks", "2", "."];
    assert_eq!(ok(&dir, &domains), format!("{poses}{a}{b}{c}{tail}"));
    assert_eq!(ok(&dir, &changes), bond);
    fs::write(&edits, bond.replace("A,1,0", "A,1,1")).unwrap();
    bad(&dir, &changes);
    fs::write(
        &second,
        format!("{poses}{c}{}", tail.replace("1,2,1", "1,-,-")),
    )
    .unwrap();
    bad(&dir, &domains);
}

#[test]
fn merge_spatial_changes_across_sparse_restarted_frames() {
    let dir = Temp::new();
    fs::create_dir(dir.0.join("DATA")).unwrap();
    let args = ["changes", "--ranks", "2", "."];
    let events = "step\tparticles\tdimers\tghosts\tproposals\tassociations\tcross\treleases\tmigrated_dimers\n";
    let particles = "step\tid\tkind\tx\ty\tz\tpartner\n";
    let initial = "7\t0\t0\t0\t0\t0\t3\n7\t3\t1\t0\t0\t0\t0\n";
    let file = |rank| dir.0.join(format!("DATA/assoc_dissoc_time_{rank}.dat"));
    let poses = |rank| dir.0.join(format!("particles-{rank}.tsv"));
    fs::write(
        poses(0),
        format!(
            "{particles}{initial}9\t0\t0\t0\t0\t0\t-\n9\t1\t0\t0\t0\t0\t2\n9\t2\t1\t0\t0\t0\t1\n"
        ),
    )
    .unwrap();
    fs::write(
        poses(1),
        format!("{particles}7\t1\t0\t0\t0\t0\t-\n7\t2\t1\t0\t0\t0\t-\n9\t3\t1\t0\t0\t0\t-\n"),
    )
    .unwrap();
    let counts = |rank| dir.0.join(format!("events-{rank}.tsv"));
    let first = "7\t2\t1\t2\t0\t0\t0\t0\t0\n8\t3\t1\t1\t0\t0\t0\t1\t0\n9\t3\t1\t1\t0\t0\t0\t0\t0\n";
    let other = "7\t2\t0\t2\t0\t0\t0\t0\t0\n8\t1\t0\t3\t1\t1\t0\t0\t1\n9\t1\t0\t3\t0\t0\t0\t0\t0\n";
    fs::write(counts(0), format!("{events}{first}")).unwrap();
    fs::write(counts(1), format!("{events}{other}")).unwrap();
    let bond = "ITR:8,BOND,R,2,0,A,1,0\n";
    let release = "ITR:8,BREAK,R,3,0,A,0,0\n";
    fs::write(file(0), release).unwrap();
    fs::write(file(1), bond).unwrap();
    assert_eq!(ok(&dir, &args), format!("{bond}{release}"));
    assert_eq!(
        ok(&dir, &["domains", "--ranks", "2", "."]).lines().count(),
        9
    );
    for row in [
        "".to_owned(),
        format!("{bond}{bond}"),
        bond.replace("ITR:8", "ITR:9"),
        bond.replace("BOND", "BREAK"),
        bond.replace("R,2", "R,3"),
        bond.replace("A,1,0", "A,1,1"),
    ] {
        fs::write(file(1), row).unwrap();
        bad(&dir, &args);
    }
    fs::write(file(1), bond).unwrap();
    for wrong in ["8\t3\t0", "8\t4\t1"] {
        fs::write(
            counts(0),
            format!("{events}{}", first.replace("8\t3\t1", wrong)),
        )
        .unwrap();
        bad(&dir, &args);
    }
    fs::write(counts(0), format!("{events}{first}")).unwrap();
    fs::write(
        poses(0),
        format!(
            "{particles}{initial}9\t0\t0\t0\t0\t0\t2\n9\t1\t0\t0\t0\t0\t-\n9\t2\t1\t0\t0\t0\t0\n"
        ),
    )
    .unwrap();
    bad(&dir, &args);
    bad(&dir, &["changes", "--ranks", "1", "."]);
}

#[test]
fn observations_before_the_first_sample_keep_the_header_without_inventing_a_row() {
    let dir = Temp::new();
    let header = "Time (s),CT,DJ\n";
    for path in ["left", "right"] {
        fs::write(dir.0.join(path), header).unwrap();
    }
    let initial = format!("{header}1e-07,1,1\n2e-07,1,0\n");
    fs::write(dir.0.join("sample"), &initial).unwrap();
    fs::write(
        dir.0.join("tail"),
        format!("{header}2e-07,1,0\n3e-07,0,0\n"),
    )
    .unwrap();
    fs::write(dir.0.join("other"), "Time (s),DJ,CT\n").unwrap();
    fs::write(dir.0.join("blank"), "").unwrap();
    assert_eq!(ok(&dir, &["observables", "left", "right"]), header);
    assert_eq!(
        ok(&dir, &["observables", "--column", "DJ", "left", "right"]),
        "Time (s),DJ\n"
    );
    assert_eq!(ok(&dir, &["join", "observables", "left", "right"]), header);
    assert_eq!(
        ok(
            &dir,
            &["join", "observables", "left", "right", "sample", "tail"]
        ),
        format!("{initial}3e-07,0,0\n")
    );
    for other in ["sample", "other", "blank"] {
        bad(&dir, &["observables", "left", other]);
    }
    bad(&dir, &["observables", "--column", "missing", "left"]);
    bad(&dir, &["counts", "left", "right"]);
    bad(&dir, &["join", "counts", "left", "sample"]);
    bad(&dir, &["join", "observables", "sample", "left"]);
    bad(&dir, &["join", "observables", "left", "other"]);
}

#[test]
fn observations_allow_negative_rank_contributions_and_signed_restart_rows() {
    let dir = Temp::new();
    let left = "Time (s),net,edits\n0,0,1\n1,-2,3\n1,-1,4\n";
    let right = "Time (s),net,edits\n0,0,0\n1,1,3\n1,1,-2\n";
    let joint = "Time (s),net,edits\n0,0,1\n1,-1,6\n1,0,2\n";
    fs::write(dir.0.join("left"), left).unwrap();
    fs::write(dir.0.join("right"), right).unwrap();
    assert_eq!(ok(&dir, &["observables", "left", "right"]), joint);
    assert_eq!(
        ok(&dir, &["observables", "--column", "net", "right", "left"]),
        "Time (s),net\n0,0\n1,-1\n1,0\n"
    );
    bad(&dir, &["counts", "left", "right"]);
    fs::write(dir.0.join("after"), "Time (s),net,edits\n1,-1,4\n2,-3,6\n").unwrap();
    assert_eq!(
        ok(&dir, &["join", "observables", "left", "after"]),
        format!("{left}2,-3,6\n")
    );
    bad(&dir, &["join", "observables", "right", "after"]);
    bad(&dir, &["join", "counts", "left", "after"]);
    for row in ["0,0", "0,1.5,2", "1,-1,3", "0,-1,3,7"] {
        fs::write(
            dir.0.join("after"),
            format!("Time (s),net,edits\n{row}\n1,1,1\n1,1,1\n"),
        )
        .unwrap();
        bad(&dir, &["observables", "left", "after"]);
    }
}

#[test]
fn distributed_edit_lists_reconstruct_ids_through_unsampled_steps() {
    let dir = Temp::new();
    let input = ["domains", "--ranks", "1", "."];
    fs::write(
        dir.0.join("particles-0.tsv"),
        "step\tid\tkind\tx\ty\tz\tpartner\n4\t2\t0\t0\t0\t0\t-\n6\t4\t0\t1\t1\t1\t-\n",
    )
    .unwrap();
    let events = "step\tparticles\tdimers\tghosts\tproposals\tassociations\tcross\treleases\tmigrated_dimers\tallocated\tcreated_ids\tremoved_ids
4\t1\t0\t0\t0\t0\t0\t0\t0\t3\t-\t-
5\t1\t0\t0\t0\t0\t0\t0\t0\t4\t3\t2
6\t1\t0\t0\t0\t0\t0\t0\t0\t5\t4\t3
";
    let path = dir.0.join("events-0.tsv");
    fs::write(&path, events).unwrap();
    assert_eq!(ok(&dir, &input).lines().count(), 3);
    for bad_edits in ["4\t-\t2", "4\t1\t2", "4\t3\t1", "4\t3,3\t2", "5\t3\t2"] {
        fs::write(&path, events.replace("4\t3\t2", bad_edits)).unwrap();
        bad(&dir, &input);
    }
}

#[test]
fn merge_rigid_turnover_from_sparse_cuts_through_empty_and_replacement_steps() {
    let dir = Temp::new();
    fs::create_dir(dir.0.join("DATA")).unwrap();
    let poses = "step\tid\tkind\tx\ty\tz\tcomplex\tsites\n";
    let header = "step\tparticles\tcomplexes\tbonds\tregions\tassociations\tcross\treleases\tmigrated\tmigrated_linked\treplays\tsites\tallocated\tcreated_ids\tremoved_ids\n";
    let initial = "7\t2\t0\t1\t0\t0\t2\t1,0,0,0,-,-|0,1,0,0,-,-\n";
    let left = "11\t5\t0\t0\t0\t0\t5\t1,0,0,0,6,1|0,1,0,0,-,-\n";
    let right = "11\t6\t0\t2\t0\t0\t5\t1,0,0,0,-,-|0,1,0,0,5,0\n";
    let events = format!(
        "{header}7\t1\t1\t0\t0\t0\t0\t0\t0\t0\t0\t2\t5\t-\t-\n\
        8\t0\t0\t0\t0\t0\t0\t0\t0\t0\t0\t2\t5\t-\t2\n\
        9\t2\t2\t0\t2\t0\t0\t0\t0\t0\t0\t2\t7\t5,6\t-\n\
        10\t2\t1\t1\t1\t1\t0\t0\t0\t0\t0\t2\t7\t-\t-\n\
        11\t2\t1\t1\t1\t0\t0\t0\t0\t0\t0\t2\t7\t-\t-\n"
    );
    let bond = "ITR:10,BOND,A,5,0,A,6,1\n";
    let edits = dir.0.join("events-0.tsv");
    let actions = dir.0.join("DATA/assoc_dissoc_time_0.dat");
    fs::write(
        dir.0.join("particles-0.tsv"),
        format!("{poses}{initial}{right}{left}"),
    )
    .unwrap();
    fs::write(&edits, &events).unwrap();
    fs::write(&actions, bond).unwrap();
    let domains = ["domains", "--ranks", "1", "."];
    let changes = ["changes", "--ranks", "1", "."];
    assert_eq!(ok(&dir, &domains), format!("{poses}{initial}{left}{right}"));
    assert_eq!(ok(&dir, &changes), bond);
    for invalid in [
        events.replace("5,6", "2,6"),
        events.replace("5\t-\t2\n", "5\t-\t4\n"),
        events.replace("2\t7\t5,6", "3\t7\t5,6"),
    ] {
        fs::write(&edits, invalid).unwrap();
        bad(&dir, &domains);
        bad(&dir, &changes);
    }
    fs::write(&edits, events).unwrap();
    fs::write(&actions, bond.replace("A,5,0", "A,2,0")).unwrap();
    bad(&dir, &changes);
}

#[test]
fn multiple_rigid_sources_follow_created_ids_between_samples() {
    let dir = Temp::new();
    fs::create_dir(dir.0.join("DATA")).unwrap();
    let poses = "step\tid\tkind\tx\ty\tz\tcomplex\tsites\n";
    let sites = "1,0,0,0,-,-|0,1,0,0,-,-";
    let a = format!("7\t0\t0\t0\t0\t0\t0\t{sites}\n");
    let fixed = a.replacen("7\t", "9\t", 1);
    let last = format!("9\t2\t1\t2\t0\t0\t2\t{sites}\n");
    let header = "step\tparticles\tcomplexes\tbonds\tregions\tassociations\tcross\treleases\tmigrated\tmigrated_linked\treplays\tsources\tsinks\tbirth_counts\tallocated\tcreated_ids\tremoved_ids\n";
    let events = |rank: usize| {
        let n = usize::from(rank == 0);
        let (created, removed) = if rank == 0 { ("2", "-") } else { ("1", "1") };
        format!(
            "{header}7\t{n}\t{n}\t0\t0\t0\t0\t0\t0\t0\t0\t2:3,1:2\t2:3\t0,0\t1\t-\t-\n\
            8\t{}\t{}\t0\t0\t0\t0\t0\t0\t0\t0\t2:3,1:2\t2:3\t1,1\t3\t{created}\t-\n\
            9\t1\t1\t0\t0\t0\t0\t0\t0\t0\t0\t2:3,1:2\t2:3\t0,0\t3\t-\t{removed}\n",
            n + 1,
            n + 1
        )
    };
    for rank in 0..2 {
        fs::write(dir.0.join(format!("DATA/assoc_dissoc_time_{rank}.dat")), "").unwrap();
        fs::write(dir.0.join(format!("events-{rank}.tsv")), events(rank)).unwrap();
    }
    fs::write(dir.0.join("particles-0.tsv"), format!("{poses}{a}{fixed}")).unwrap();
    fs::write(dir.0.join("particles-1.tsv"), format!("{poses}{last}")).unwrap();
    let domains = ["domains", "--ranks", "2", "."];
    let changes = ["changes", "--ranks", "2", "."];
    assert_eq!(ok(&dir, &domains), format!("{poses}{a}{fixed}{last}"));
    assert_eq!(ok(&dir, &changes), "");
    let second = events(1);
    for altered in [
        second.replace("2:3,1:2", "1:2,2:3"),
        second.replace("2:3,1:2", "2:3,2:3"),
        second.replace("1,1\t3", "0,2\t3"),
        second.replace("2:3\t0,0", "2:2\t0,0"),
    ] {
        fs::write(dir.0.join("events-1.tsv"), altered).unwrap();
        bad(&dir, &domains);
        bad(&dir, &changes);
    }
    for count in ["1,0", "1,2", "0,2"] {
        for rank in 0..2 {
            fs::write(
                dir.0.join(format!("events-{rank}.tsv")),
                events(rank).replace("1,1\t3", &format!("{count}\t3")),
            )
            .unwrap();
        }
        bad(&dir, &domains);
        bad(&dir, &changes);
    }
}

#[test]
fn merge_several_body_sinks_tracks_the_remaining_fixed_template() {
    let dir = Temp::new();
    fs::create_dir(dir.0.join("DATA")).unwrap();
    fs::write(dir.0.join("DATA/assoc_dissoc_time_0.dat"), "").unwrap();
    let poses = "step\tid\tkind\tx\ty\tz\tcomplex\tsites\n";
    let sites = "1,0,0,0,-,-|0,1,0,0,-,-";
    let extra = "|0,0,1,0,-,-";
    let fixed = format!("7\t0\t0\t0\t0\t0\t0\t{sites}\n");
    let b = format!("7\t1\t1\t1\t0\t0\t1\t{sites}\n");
    let c = format!("7\t2\t2\t2\t0\t0\t2\t{sites}{extra}\n");
    let last = fixed.replace("7\t", "9\t");
    let newborn = format!("9\t3\t2\t3\t0\t0\t3\t{sites}{extra}\n");
    let trajectory = format!("{poses}{fixed}{b}{c}{last}{newborn}");
    let header = "step\tparticles\tcomplexes\tbonds\tregions\tassociations\tcross\treleases\tmigrated\tmigrated_linked\treplays\tsource_kind\tsource_sites\tsinks\tallocated\tcreated_ids\tremoved_ids\n";
    let events = format!(
        "{header}7\t3\t3\t0\t0\t0\t0\t0\t0\t0\t0\t2\t3\t1:2,2:3\t3\t-\t-\n\
        8\t2\t2\t0\t0\t0\t0\t0\t0\t0\t0\t2\t3\t1:2,2:3\t3\t-\t1\n\
        9\t2\t2\t0\t0\t0\t0\t0\t0\t0\t0\t2\t3\t1:2,2:3\t4\t3\t2\n"
    );
    let edits = dir.0.join("events-0.tsv");
    let domains = ["domains", "--ranks", "1", "."];
    let changes = ["changes", "--ranks", "1", "."];
    fs::write(dir.0.join("particles-0.tsv"), &trajectory).unwrap();
    fs::write(&edits, &events).unwrap();
    assert_eq!(ok(&dir, &domains), trajectory);
    assert_eq!(ok(&dir, &changes), "");
    // A different declaration order is valid if every step agrees.
    fs::write(&edits, events.replace("1:2,2:3", "2:3,1:2")).unwrap();
    assert_eq!(ok(&dir, &domains), trajectory);
    assert_eq!(ok(&dir, &changes), "");
    for wrong in [
        events.replace("1:2,2:3", "0:2,2:3"),
        events.replace("1:2,2:3", "1:3,2:3"),
        events.replace("1:2,2:3", "1:2,2:2"),
        events.replace("1:2,2:3", "1:2,1:2"),
        events.replace("1:2,2:3\t4", "2:3,1:2\t4"),
        events.replace("\t2\t3\t1:2,2:3", "\t-\t-\t1:2,2:3"),
    ] {
        fs::write(&edits, wrong).unwrap();
        bad(&dir, &domains);
        bad(&dir, &changes);
    }
    let no_source = events
        .replace("\t2\t3\t1:2,2:3", "\t-\t-\t1:2,2:3")
        .replace("9\t2\t2\t", "9\t1\t1\t")
        .replace("1:2,2:3\t4\t3\t2", "1:2,2:3\t3\t-\t2");
    let trajectory = format!("{poses}{fixed}{b}{c}{last}");
    fs::write(dir.0.join("particles-0.tsv"), &trajectory).unwrap();
    fs::write(&edits, no_source).unwrap();
    assert_eq!(ok(&dir, &domains), trajectory);
    assert_eq!(ok(&dir, &changes), "");
}

#[test]
fn merge_independent_rigid_edits_tracks_both_site_counts() {
    let dir = Temp::new();
    fs::create_dir(dir.0.join("DATA")).unwrap();
    fs::write(dir.0.join("DATA/assoc_dissoc_time_0.dat"), "").unwrap();
    let poses = "step\tid\tkind\tx\ty\tz\tcomplex\tsites\n";
    let sites = "1,0,0,0,-,-|0,1,0,0,-,-";
    let extra = "|0,0,1,0,-,-";
    let fixed = format!("7\t0\t0\t0\t0\t0\t0\t{sites}\n");
    let b = format!("7\t1\t1\t1\t0\t0\t1\t{sites}\n");
    let c = format!("7\t2\t2\t2\t0\t0\t2\t{sites}{extra}\n");
    let last = format!("{fixed}{c}").replace("7\t", "9\t");
    let newborn = format!("9\t3\t2\t3\t0\t0\t3\t{sites}{extra}\n");
    let trajectory = format!("{poses}{fixed}{b}{c}{last}{newborn}");
    let header = "step\tparticles\tcomplexes\tbonds\tregions\tassociations\tcross\treleases\tmigrated\tmigrated_linked\treplays\tsource_kind\tsource_sites\tsink_kind\tsink_sites\tallocated\tcreated_ids\tremoved_ids\n";
    let events = format!(
        "{header}7\t3\t3\t0\t0\t0\t0\t0\t0\t0\t0\t2\t3\t1\t2\t3\t-\t-\n\
        8\t2\t2\t0\t0\t0\t0\t0\t0\t0\t0\t2\t3\t1\t2\t3\t-\t1\n\
        9\t3\t3\t0\t0\t0\t0\t0\t0\t0\t0\t2\t3\t1\t2\t4\t3\t-\n"
    );
    let edits = dir.0.join("events-0.tsv");
    let domains = ["domains", "--ranks", "1", "."];
    let changes = ["changes", "--ranks", "1", "."];
    fs::write(dir.0.join("particles-0.tsv"), &trajectory).unwrap();
    fs::write(&edits, &events).unwrap();
    assert_eq!(ok(&dir, &domains), trajectory);
    assert_eq!(ok(&dir, &changes), "");
    for wrong in [
        events.replace("\t2\t3\t1\t2\t", "\t2\t3\t0\t2\t"),
        events.replace("\t2\t3\t1\t2\t", "\t2\t2\t1\t2\t"),
        events.replace("\t2\t3\t1\t2\t", "\t2\t3\t1\t3\t"),
        events.replace("\t2\t3\t1\t2\t4", "\t1\t2\t2\t3\t4"),
        events.replace("\t2\t3\t1\t2\t", "\t2\t3\t2\t3\t"),
    ] {
        fs::write(&edits, wrong).unwrap();
        bad(&dir, &domains);
        bad(&dir, &changes);
    }
}

#[test]
fn merge_mixed_rigid_edits_keeps_fixed_types_between_sparse_samples() {
    let dir = Temp::new();
    fs::create_dir(dir.0.join("DATA")).unwrap();
    fs::write(dir.0.join("DATA/assoc_dissoc_time_0.dat"), "").unwrap();
    let poses = "step\tid\tkind\tx\ty\tz\tcomplex\tsites\n";
    let sites = "1,0,0,0,-,-|0,1,0,0,-,-";
    let a = format!("7\t0\t0\t0\t0\t0\t0\t{sites}\n");
    let b = format!("7\t4\t1\t2\t0\t0\t4\t{sites}|0,0,1,0,-,-\n");
    let c = format!("7\t2\t2\t4\t0\t0\t2\t{sites}\n");
    let last = format!("{a}{c}").replace("7\t", "9\t");
    let newborn = "9\t5\t1\t3\t0\t0\t5\t";
    let trajectory = format!("{poses}{a}{c}{b}{last}{newborn}{sites}|0,0,1,0,-,-\n");
    let header = "step\tparticles\tcomplexes\tbonds\tregions\tassociations\tcross\treleases\tmigrated\tmigrated_linked\treplays\tedit_kind\tsites\tallocated\tcreated_ids\tremoved_ids\n";
    let events = format!(
        "{header}7\t3\t3\t0\t0\t0\t0\t0\t0\t0\t0\t1\t3\t5\t-\t-\n\
        8\t2\t2\t0\t0\t0\t0\t0\t0\t0\t0\t1\t3\t5\t-\t4\n\
        9\t3\t3\t0\t0\t0\t0\t0\t0\t0\t0\t1\t3\t6\t5\t-\n"
    );
    let particles = dir.0.join("particles-0.tsv");
    let edits = dir.0.join("events-0.tsv");
    let domains = ["domains", "--ranks", "1", "."];
    let changes = ["changes", "--ranks", "1", "."];
    fs::write(&particles, &trajectory).unwrap();
    fs::write(&edits, &events).unwrap();
    assert_eq!(ok(&dir, &domains), trajectory);
    assert_eq!(ok(&dir, &changes), "");
    for invalid in [
        events.replace("\t1\t3\t6\t5\t-", "\t2\t3\t6\t5\t-"),
        events.replace("\t1\t3\t5\t-", "\t1\t2\t5\t-"),
        events.replace("5\t-\t4\n", "5\t-\t2\n"),
    ] {
        fs::write(&edits, invalid).unwrap();
        bad(&dir, &domains);
        bad(&dir, &changes);
    }
    fs::write(&edits, events).unwrap();
    for altered in [
        trajectory.replace(newborn, "9\t5\t2\t3\t0\t0\t5\t"),
        trajectory.replace("9\t2\t2\t4\t", "9\t2\t1\t4\t"),
        trajectory.replace("|0,0,1,0,-,-", ""),
    ] {
        fs::write(&particles, altered).unwrap();
        bad(&dir, &domains);
        bad(&dir, &changes);
    }
}

#[test]
fn merge_rigid_compartment_passages_across_sparse_frames_and_migration() {
    let dir = Temp::new();
    fs::create_dir(dir.0.join("DATA")).unwrap();
    let header = "step\tid\tkind\tx\ty\tz\tcomplex\tsites\n";
    let events = "step\tparticles\tcomplexes\tbonds\tregions\tassociations\tcross\treleases\tmigrated\tmigrated_linked\treplays\tpassages\ttransfers\n";
    let paths = "2:1:1:1:0,3:4:1:1:1";
    let start = "3\t0\t2\t-20\t0\t0\t0\t0,0,0,0,-,-\n";
    let end = "5\t0\t1\t10\t0\t0\t0\t0,0,0,0,-,-\n";
    let a = format!(
        "{events}3\t1\t1\t0\t0\t0\t0\t0\t0\t0\t0\t{paths}\t-\n\
        4\t0\t0\t0\t1\t0\t0\t0\t1\t0\t0\t{paths}\t0:2:1\n\
        5\t0\t0\t0\t0\t0\t0\t0\t0\t0\t0\t{paths}\t-\n"
    );
    let b = format!(
        "{events}3\t0\t0\t0\t0\t0\t0\t0\t0\t0\t0\t{paths}\t-\n\
        4\t1\t1\t0\t0\t0\t0\t0\t0\t0\t0\t{paths}\t-\n\
        5\t1\t1\t0\t1\t0\t0\t0\t0\t0\t0\t{paths}\t-\n"
    );
    for (rank, (frames, table)) in [(start, &a), (end, &b)].into_iter().enumerate() {
        fs::write(
            dir.0.join(format!("particles-{rank}.tsv")),
            format!("{header}{frames}"),
        )
        .unwrap();
        fs::write(dir.0.join(format!("events-{rank}.tsv")), table).unwrap();
        fs::write(dir.0.join(format!("DATA/assoc_dissoc_time_{rank}.dat")), "").unwrap();
    }
    let domains = ["domains", "--ranks", "2", "."];
    let changes = ["changes", "--ranks", "2", "."];
    assert_eq!(ok(&dir, &domains), format!("{header}{start}{end}"));
    assert_eq!(ok(&dir, &changes), "");
    for wrong in ["-", "0:2:4", "0:1:2", "1:2:1", "0:2:1,0:2:1"] {
        fs::write(dir.0.join("events-0.tsv"), a.replace("0:2:1", wrong)).unwrap();
        bad(&dir, &domains);
        bad(&dir, &changes);
    }
    for invalid in ["2:1:1:0:1", "2:1:1:1:1,1:4:1:1:1", "2:1:2:1:1"] {
        for (rank, table) in [&a, &b].into_iter().enumerate() {
            fs::write(
                dir.0.join(format!("events-{rank}.tsv")),
                table.replace(paths, invalid),
            )
            .unwrap();
        }
        bad(&dir, &domains);
    }
}

#[test]
fn mpi_wire_paired_slabs_refresh_primary_only_and_keep_transport_roles() {
    use nerdss_rs::{
        distributed::Exchange,
        legacy_wire::{Message, Neighborhood, PairedSlabs, RankNeighborhood},
    };

    struct Team {
        rank: usize,
        size: usize,
        reply: Vec<u8>,
        phase: usize,
        changed: bool,
    }

    impl Exchange for Team {
        fn rank(&self) -> usize {
            self.rank
        }
        fn size(&self) -> usize {
            self.size
        }
        fn gather(&mut self, _: &[u8]) -> Result<Vec<Vec<u8>>, String> {
            unreachable!()
        }
        fn route(&mut self, outbound: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>, String> {
            assert_eq!(outbound.len(), 4);
            let mut packets = vec![vec![]; 4];
            match self.phase {
                0 => {
                    assert!(outbound[..3].iter().all(Vec::is_empty));
                    let mut m = Message::decode(&outbound[3])?;
                    assert_eq!(m.molecules.len(), 2);
                    m.apply_cpp_class_fields();
                    for p in &mut m.molecules {
                        p.center[0] += 12.;
                        for site in &mut p.sites {
                            site.position[0] += 12.;
                        }
                    }
                    m.complexes[0].center[0] += 12.;
                    m.complexes[0].temporary_center[0] += 12.;
                    m.complexes[0].owner = if self.changed { 2 } else { 3 };
                    self.reply = m.encode()?;
                }
                1 => {
                    assert!(outbound.iter().all(Vec::is_empty));
                    packets[3] = std::mem::take(&mut self.reply);
                }
                2 => {
                    assert!(outbound[2..].iter().all(Vec::is_empty));
                    packets[0] = vec![7];
                    packets[1] = outbound[1].clone();
                }
                _ => unreachable!(),
            }
            self.phase += 1;
            Ok(packets)
        }
    }

    let mut initial = Neighborhood::default();
    initial
        .apply(&Message::decode(include_bytes!("fixtures/mpi_wire/wire-1-Left-20.bin")).unwrap())
        .unwrap();
    let mut owned = initial.clone();
    owned.retain_complexes(|g| g.id == 0).unwrap();
    initial.retain_complexes(|g| g.id != 0).unwrap();
    assert!(!initial.molecules().is_empty());
    let state = RankNeighborhood {
        owned,
        ghosts: initial,
    };
    let mut mock = Team {
        rank: 1,
        size: 3,
        reply: vec![],
        phase: 0,
        changed: false,
    };
    assert!(PairedSlabs::new(&mut mock).is_err());
    mock.size = 4;
    let mut slabs = PairedSlabs::new(&mut mock).unwrap();
    assert_eq!((slabs.rank(), slabs.size()), (1, 2));
    let moved = slabs.exchange_poses(&state).unwrap();
    assert_eq!(moved.topology(), state.owned.topology());
    assert_eq!(moved.complexes()[0].owner, 3);
    assert_eq!(
        moved.molecules()[0].center[0],
        state.owned.molecules()[0].center[0] + 12.
    );
    assert_eq!(slabs.gather(&[8]).unwrap(), [vec![7], vec![8]]);
    mock.phase = 0;
    mock.changed = true;
    let mut slabs = PairedSlabs::new(&mut mock).unwrap();
    assert!(slabs
        .exchange_poses(&state)
        .unwrap_err()
        .contains("outside the pose update"));
}

#[test]
fn mpi_wire_diffusion_follows_ids_and_keeps_the_slab_stream_across_a_cut() {
    use nerdss_rs::legacy_wire::{Message, Neighborhood, RankNeighborhood, SlabDiffusion};
    let mut owned = Neighborhood::default();
    for name in ["1-Left-20", "0-Right-20"] {
        let path = format!("tests/fixtures/mpi_wire/wire-{name}.bin");
        owned
            .apply(&Message::decode(&fs::read(path).unwrap()).unwrap())
            .unwrap();
    }
    let mut initial = owned.records().clone();
    for g in &mut initial.complexes {
        g.diffusion = [2., 0., 1.];
    }
    owned.apply(&initial).unwrap();
    let state = RankNeighborhood {
        owned: owned.clone(),
        ghosts: Neighborhood::default(),
    };
    let mut stream = SlabDiffusion::new(123);
    let untouched = stream.gsl_state();
    let empty = RankNeighborhood {
        owned: Neighborhood::default(),
        ghosts: owned.clone(),
    };
    let next = stream.translate(&empty, 0.5, 7).unwrap();
    assert!(next.molecules().is_empty());
    assert_eq!(empty.ghosts.records(), &initial);
    assert_eq!(stream.gsl_state(), untouched);
    let next = stream.translate(&state, 0.5, 7).unwrap();
    assert_ne!(stream.gsl_state(), untouched);
    let mut resumed = SlabDiffusion::from_gsl(&stream.gsl_state()).unwrap();
    assert_eq!(state.owned.records(), &initial);
    assert_eq!(next.topology(), state.owned.topology());
    for (m, moved) in state.owned.molecules().iter().zip(next.molecules()) {
        let g = initial
            .complexes
            .iter()
            .position(|g| g.id == m.complex_index)
            .unwrap();
        assert_eq!(m.center[1], moved.center[1]);
        assert_ne!(m.center[0], moved.center[0]);
        assert_eq!(next.complexes()[g].owner, 7);
        for axis in 0..3 {
            let d = next.complexes()[g].center[axis] - initial.complexes[g].center[axis];
            assert!((moved.center[axis] - m.center[axis] - d).abs() < 1e-10);
            for (a, b) in m.sites.iter().zip(&moved.sites) {
                assert!((b.position[axis] - a.position[axis] - d).abs() < 1e-10);
            }
        }
    }
    let mut reverse = next.records().clone();
    reverse.complexes.reverse();
    reverse.molecules.reverse();
    let mut shuffled = Neighborhood::default();
    shuffled.apply(&reverse).unwrap();
    let a = RankNeighborhood {
        owned: next,
        ghosts: Neighborhood::default(),
    };
    let b = RankNeighborhood {
        owned: shuffled,
        ghosts: Neighborhood::default(),
    };
    let end = stream.translate(&a, 0.5, 0).unwrap();
    let repeated = resumed.translate(&b, 0.5, 0).unwrap();
    let mut canonical = repeated.records().clone();
    canonical.complexes.reverse();
    canonical.molecules.reverse();
    assert_eq!(end.records(), &canonical);
    assert_eq!(stream.gsl_state(), resumed.gsl_state());
}

#[test]
fn mpi_wire_rigid_motion_turns_unequal_members_and_all_sites_about_the_mass_center() {
    use nerdss_rs::legacy_wire::{Message, Neighborhood, RankNeighborhood, SlabDiffusion};
    let mut owned = Neighborhood::default();
    for name in ["1-Left-20", "0-Right-20"] {
        let path = format!("tests/fixtures/mpi_wire/wire-{name}.bin");
        owned
            .apply(&Message::decode(&fs::read(path).unwrap()).unwrap())
            .unwrap();
    }
    owned.retain_complexes(|g| g.id == 0).unwrap();
    let mut data = owned.records().clone();
    assert_eq!(data.molecules.len(), 2);
    let g = &mut data.complexes[0];
    g.center = [2., 0., 1.];
    g.diffusion = [0.; 3];
    g.rotation = [0., 0., 0.5];
    g.mass = 4.;
    for (i, m) in data.molecules.iter_mut().enumerate() {
        m.mass = [1., 3.][i];
        m.center = [[-1., 0., 1.], [3., 0., 1.]][i];
        for site in &mut m.sites {
            site.position = [m.center[0], 1., 3.];
        }
    }
    owned.apply(&data).unwrap();
    let state = RankNeighborhood {
        owned,
        ghosts: Neighborhood::default(),
    };
    let mut stream = SlabDiffusion::new(123);
    let mut trial = stream.clone();
    let moved = stream.rigid_motion(&state, 0.5, 2).unwrap();
    assert_eq!(moved.topology(), state.owned.topology());
    assert_eq!(state.owned.records(), &data);
    let center = moved.complexes()[0].center;
    assert!((center[0] - 2.).abs() < 1e-12 && center[1].abs() < 1e-12 && center[2] == 1.);
    let [x, y, z] = moved.molecules()[1].center;
    let (a, b) = (x - 2., y);
    assert_eq!(z, 1.);
    assert!(b.abs() > 1e-4 && (a * a + b * b - 1.).abs() < 1e-12);
    for (i, m) in moved.molecules().iter().enumerate() {
        let d = [-3., 1.][i];
        assert!((m.center[0] - 2. - d * a).abs() < 1e-12);
        assert!((m.center[1] - d * b).abs() < 1e-12);
        for s in &m.sites {
            assert!((s.position[0] - m.center[0] + b).abs() < 1e-12);
            assert!((s.position[1] - m.center[1] - a).abs() < 1e-12);
            assert_eq!(s.position[2], 3.);
        }
    }
    let mut invalid = RankNeighborhood {
        owned: state.owned.clone(),
        ghosts: Neighborhood::default(),
    };
    data.complexes[0].rotation[0] = -1.;
    invalid.owned.apply(&data).unwrap();
    assert!(trial.rigid_motion(&invalid, 0.5, 2).is_err());
    assert_eq!(
        trial.rigid_motion(&state, 0.5, 2).unwrap().records(),
        moved.records()
    );
    assert_eq!(stream.gsl_state(), trial.gsl_state());
}

#[test]
fn dimer_classes_merge_after_migration_and_an_unsampled_release() {
    let dir = Temp::new();
    let input = ["dimer-events", "--ranks", "2", "."];
    let poses = "step\tid\tkind\tx\ty\tz\tpartner\n";
    let header = format!("step\tparticles\tdimers\tghosts\tproposals\tassociations\tcross\treleases\tmigrated_dimers{}\n",
        nerdss_rs::distributed::space::Events::CLASS_COLUMNS);
    let rows = [
        ("4 0 0 0 0 0 1\n4 1 1 1 0 0 0\n6 2 2 3 0 0 3\n6 3 3 4 0 0 2\n",
         "4 2 1 0 0 0 0 0 0 0 0 0 0 0 0\n5 2 0 0 0 0 0 1 0 0 0 0 0 1 0\n6 2 1 0 0 0 0 0 1 0 0 0 0 0 0\n"),
        ("4 2 2 3 0 0 -\n4 3 3 5 0 0 -\n6 0 0 0 0 0 1\n6 1 1 1 0 0 0\n",
         "4 2 0 0 0 0 0 0 0 0 0 0 0 0 0\n5 2 1 0 1 1 0 0 0 0 0 1 0 0 0\n6 2 1 0 1 1 1 0 0 0 1 0 0 0 0\n"),
    ];
    for (i, (points, events)) in rows.iter().enumerate() {
        fs::write(
            dir.0.join(format!("particles-{i}.tsv")),
            format!("{poses}{}", points.replace(' ', "\t")),
        )
        .unwrap();
        fs::write(
            dir.0.join(format!("events-{i}.tsv")),
            format!("{header}{}", events.replace(' ', "\t")),
        )
        .unwrap();
    }
    assert_eq!(
        ok(&dir, &["domains", "--ranks", "2", "."]).lines().count(),
        9
    );
    let merged = ok(&dir, &input);
    assert_eq!(
        merged.lines().skip(1).collect::<Vec<_>>(),
        [
            "4\t1\t0\t0\t0\t0\t0\t0\t0\t0",
            "5\t1\t1\t1\t0\t0\t1\t0\t1\t0",
            "6\t2\t1\t0\t0\t1\t0\t0\t0\t0"
        ]
    );
    let path = dir.0.join("events-0.tsv");
    let original = fs::read_to_string(&path).unwrap();
    for wrong in [
        original.replace("formed_mixed", "formed_other"),
        original.replace("5\t2\t0", "5\t2\t1"),
        original.replace("4\t2\t1", "4\t2\t0"),
        original.replace("0\t1\t0\n", "0\t0\t0\n"),
    ] {
        assert_ne!(wrong, original);
        fs::write(&path, wrong).unwrap();
        bad(&dir, &input);
    }
}

#[test]
fn restart_edit_selects_only_free_states_and_remaps_both_tables() {
    let dir = Temp::new();
    let original = include_str!("fixtures/flat_free/states-5.txt");
    fs::write(dir.0.join("restart.dat"), original).unwrap();
    let args = [
        "restart-edit",
        "--remove-free",
        "A:U",
        "--out",
        "edit",
        "restart.dat",
    ];
    assert_eq!(ok(&dir, &args), "108\n");
    let get = |name: &str| fs::read_to_string(dir.0.join("edit").join(name)).unwrap();
    let molecules = original
        .split_once("#All Molecules and coordinates\n12 12\n")
        .unwrap()
        .1;
    let (particles, complexes) = molecules
        .split_once("#All Complexes and their components\n12 12\n")
        .unwrap();
    assert_eq!(get("crds.inp"), particles);
    assert_eq!(
        get("complex1.inp"),
        complexes.split_once("#Observables").unwrap().0
    );
    assert_eq!(get("complex.inp").lines().count(), 108);
    for path in [
        "Original_ReducedMolecule.dat",
        "Original_thenReducedComplex.dat",
    ] {
        assert_eq!(get(path), "1 0\n5 1\n8 2\n");
    }
    let edited = get("new_restart.inp");
    assert!(edited.contains("numComplexs = 3\nnumTotalUnits = 6\nnumLipids = 3\n"));
    assert!(edited.contains("#MolTemplates\n1 3\n2 0 0\n2\n0 A\n3 "));
    assert_eq!(edited.matches(" P 0\n").count(), 3);
    assert!(!edited.contains(" U 0\n"));
    assert!(edited.contains(&get("UPDATED_RENUM_cleancrds.dat")));
    assert_eq!(
        edited.split_once("#Observables").unwrap().1,
        original.split_once("#Observables").unwrap().1
    );
    bad(&dir, &args);
    assert_eq!(
        fs::read_to_string(dir.0.join("restart.dat")).unwrap(),
        original
    );
    assert_eq!(get("new_restart.inp"), edited);
    bad(
        &dir,
        &[
            "restart-edit",
            "--remove-free",
            "Unknown:U",
            "--out",
            "bad",
            "restart.dat",
        ],
    );
    assert!(!dir.0.join("bad").exists());
}

#[test]
fn restart_edit_keeps_bound_labels_contacts_and_reverse_order() {
    let dir = Temp::new();
    let original = include_str!("fixtures/labeled_pair/bound.txt");
    fs::write(dir.0.join("pair.dat"), original).unwrap();
    assert_eq!(
        ok(
            &dir,
            &[
                "restart-edit",
                "--remove-free",
                "U",
                "--out",
                "edit",
                "pair.dat"
            ]
        ),
        "9\n"
    );
    let get = |name: &str| fs::read_to_string(dir.0.join("edit").join(name)).unwrap();
    assert_eq!(get("Original_ReducedMolecule.dat"), "0 0\n1 1\n");
    assert_eq!(get("Original_thenReducedComplex.dat"), "0 0\n");
    let edited = get("new_restart.inp");
    assert!(edited.split_whitespace().eq(original.split_whitespace()));
}

#[test]
fn histogram_state_labels_keep_interface_order_and_internal_commas() {
    let dir = Temp::new();
    for (name, n) in [("x", 2), ("y", 3)] {
        fs::write(
            dir.0.join(name),
            format!("Time (s): 0\n{n} A(s~P,t~U): 1. A(s~U,t~P): 1. B: 1.\n1 A(s~U,t~U): 2.\n"),
        )
        .unwrap();
    }
    assert_eq!(
        ok(
            &dir,
            &[
                "histogram",
                "--composition",
                "pair:A(s~U,t~P)=1,B=1,A(s~P,t~U)=1",
                "--composition",
                "free:A(s~U,t~U)=2",
                "x",
                "y"
            ]
        ),
        "Time (s),pair,free\n0,5,2\n"
    );
    assert_eq!(
        ok(&dir, &["clusters", "--type", "A(s~U,t~U)", "x", "y"]),
        "Time (s),complexes,max_copies\n0,2,2\n"
    );
    for query in [
        "A(s~P,t~U=1",
        "A(s~P,t)=1",
        "A(s~P,,t~U)=1",
        "A=1,",
        "A,B=1",
    ] {
        bad(&dir, &["histogram", "--composition", query, "x"]);
    }
}
