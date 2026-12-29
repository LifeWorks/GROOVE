use super::{bad, fs, ok, Temp};
use nerdss_rs::analysis::discover;

#[test]
fn depth_is_inclusive_and_data_is_a_leaf() {
    let dir = Temp::new();
    for path in [
        "DATA/ignored/DATA",
        "one/DATA",
        "one/two/DATA",
        "one/two/three/DATA",
        "one/two/three/four/DATA",
        "other/two/DATA",
    ] {
        fs::create_dir_all(dir.0.join(path)).unwrap();
    }
    for (depth, len) in [1, 2, 4, 5, 6].into_iter().enumerate() {
        let runs = discover(&dir.0, depth).unwrap();
        assert_eq!(runs.len(), len);
        assert_eq!(runs[0].relative, ".");
        assert!(runs.iter().all(|s| s.id != "ignored"));
    }
    let json = ok(&dir, &["discover", "--json", "."]);
    assert!(json.contains("\"relative\":\"one/two\""));
    assert!(json.contains("\"relative\":\"other/two\""));
    assert!(!json.contains("four"));
    bad(&dir, &["discover", "missing"]);
    bad(&dir, &["discover", "--depth", "-1", "."]);
}

#[test]
fn cancellation_discards_the_partial_discovery() {
    use nerdss_rs::analysis::discover_until;
    let dir = Temp::new();
    for name in ["a", "b"] {
        fs::create_dir_all(dir.0.join(name).join("DATA")).unwrap();
    }
    let mut calls = 0;
    let error = discover_until(&dir.0, 1, || {
        calls += 1;
        calls == 6
    })
    .unwrap_err();
    assert!(error.to_string().contains("cancelled"));
    assert_eq!(
        discover_until(&dir.0, 1, || false).unwrap(),
        discover(&dir.0, 1).unwrap()
    );
}

#[test]
fn escapes_output_field_names_and_skips_directory_cycles() {
    let dir = Temp::new();
    fs::create_dir_all(dir.0.join("a,\"b/DATA")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&dir.0, dir.0.join("loop")).unwrap();
    assert_eq!(
        ok(&dir, &["discover", "."]),
        "index,id,relative,path\n0,\"a,\"\"b\",\"a,\"\"b\",\"./a,\"\"b\"\n"
    );
    assert_eq!(
        ok(&dir, &["discover", "--json", "."]),
        "[{\"index\":0,\"id\":\"a,\\\"b\",\"relative\":\"a,\\\"b\",\"path\":\"./a,\\\"b\"}]\n"
    );
}

#[test]
fn sample_deviation_is_distinct_from_rank_addition() {
    let dir = Temp::new();
    for (p, n) in [("a", 1), ("b", 3), ("c", 5)] {
        fs::write(
            dir.0.join(p),
            format!("Time (s),X,Y\n0,0,7\n0.1,{n},1\n0.1,6,3\n"),
        )
        .unwrap();
    }
    let table = ok(&dir, &["ensemble", "--column", "X", "a", "b", "c"]);
    assert_eq!(
        table,
        format!(
            "time_s,column,n,mean,sample_sd,sem\n0,X,3,0,0,0\n0.1,X,3,3,2,{}\n0.1,X,3,6,0,0\n",
            2. / 3f64.sqrt()
        )
    );
    let json = ok(
        &dir,
        &["ensemble", "--json", "--column", "X", "a", "b", "c"],
    );
    assert_eq!(json.matches("\"time_s\":0.1").count(), 2);
    assert!(json.contains("\"column\":\"X\",\"n\":3,\"mean\":3,\"sample_sd\":2,"));
    assert_eq!(
        ok(&dir, &["counts", "--column", "X", "a", "b", "c"]),
        "Time (s),X\n0,0\n0.1,9\n0.1,18\n"
    );
}

#[test]
fn ensemble_rejects_nonindependent_files_and_inconsistent_grids() {
    let dir = Temp::new();
    fs::write(dir.0.join("a"), "Time (s),A\n0,1\n1,2\n").unwrap();
    fs::hard_link(dir.0.join("a"), dir.0.join("linked")).unwrap();
    bad(&dir, &["ensemble", "a"]);
    bad(&dir, &["ensemble", "a", "./a"]);
    #[cfg(unix)]
    bad(&dir, &["ensemble", "a", "linked"]);
    for text in [
        "Time (s),B\n0,1\n1,2\n",
        "Time (s),A\n0,1\n2,1\n",
        "Time (s),A\n0,1\n",
        "Time (s),A\n0,1\n1,-2\n",
    ] {
        fs::write(dir.0.join("other"), text).unwrap();
        bad(&dir, &["ensemble", "a", "other"]);
    }
}

#[test]
fn neighboring_counts_remain_distinct_above_the_float_integer_limit() {
    let dir = Temp::new();
    for (p, n) in [("a", 0), ("b", 1), ("c", 2)] {
        fs::write(
            dir.0.join(p),
            format!("Time (s),A\n0,{}\n", (1u64 << 60) + n),
        )
        .unwrap();
    }
    let table = ok(&dir, &["ensemble", "a", "b", "c"]);
    assert_eq!(table.lines().nth(1).unwrap().split(',').nth(4), Some("1"));
}
