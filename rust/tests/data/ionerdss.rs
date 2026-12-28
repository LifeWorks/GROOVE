use super::{bad, fs, ok, read, Temp};

fn record(stamp: &str, rows: &str) -> String {
    format!("time: {stamp}\ntransition matrix for each mol type: \nA\n{rows}\n")
}

#[test]
fn molecule_labels_separate_each_matrix_and_lifetime_table() {
    let dir = Temp::new();
    // Different widths, reversed lifetime order, and different data for the same size (#652).
    let text = record("0", "1 2\n3 4")
        + "B\n 11\nlifetime for each mol type:\nB\nsize of the cluster:1\n 0.5 1\n"
        + "A\nsize of the cluster:1\n\nsize of the cluster:2\n 0.125\n";
    fs::write(dir.0.join("tr"), text).unwrap();
    for cmd in ["transitions", "lifetimes"] {
        let ambiguous = read(&dir, &[cmd, "tr"]);
        assert!(!ambiguous.status.success() && ambiguous.stdout.is_empty());
        assert!(String::from_utf8_lossy(&ambiguous.stderr).contains("--type"));
        bad(&dir, &[cmd, "--type", "X", "tr"]);
    }
    let matrix = |kind: &str| ok(&dir, &["transitions", "--matrix", "--type", kind, "tr"]);
    assert_eq!(matrix("A"), "to_size,1,2\n1,1,2\n2,3,4\n");
    assert_eq!(matrix("B"), "to_size,1\n1,11\n");
    assert_eq!(
        ok(&dir, &["lifetimes", "--type", "A", "tr"]),
        "size,lifetime_s\n2,0.125\n"
    );
    assert_eq!(
        ok(&dir, &["lifetimes", "--type", "B", "--size", "1", "tr"]),
        "size,lifetime_s\n1,0.5\n1,1\n"
    );
    assert_eq!(
        ok(&dir, &["lifetimes", "--type", "A", "--size", "1", "tr"]),
        "size,lifetime_s\n"
    );
}

#[test]
fn last_record_and_inclusive_window_preserve_printed_time_ties() {
    let dir = Temp::new();
    let data = record("0", "1")
        + &record("1e-6", "2")
        + &record("1e-6", "3 2\n4 1")
        + &record("2e-6", "7 6\n5 2");
    let legacy = data
        .replace("transition matrix", "Transion  matrix")
        .replace("time:", "Time (s):")
        .replace('\n', "\r\n");
    fs::write(dir.0.join("tr"), legacy).unwrap();
    assert_eq!(
        ok(&dir, &["transitions", "--matrix", "tr"]),
        "to_size,1,2\n1,7,6\n2,5,2\n"
    );
    let window = |start: &str, end: &str| {
        ok(
            &dir,
            &["transitions", "--window", start, end, "--matrix", "tr"],
        )
    };
    assert_eq!(window("1e-6", "1e-6"), "to_size,1,2\n1,1,2\n2,4,1\n");
    assert_eq!(window("1e-7", "2e-6"), "to_size,1,2\n1,5,6\n2,5,2\n");
    bad(&dir, &["transitions", "--window", "0", "1e-7", "tr"]);
}

#[test]
fn row_distribution_and_conditional_column_probabilities() {
    let dir = Temp::new();
    // Size 2 has four departures to 1, two to 3 and eight to 4.
    // With equal-partner correction the weights are 2, 2 and 4.
    fs::write(
        dir.0.join("tr"),
        record("0", "6 4 0 0\n0 0 0 0\n0 2 0 0\n0 8 0 0"),
    )
    .unwrap();
    let text = ok(&dir, &["transitions", "--temperature", "2", "tr"]);
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(
        lines[0],
        "size,count,probability,free_energy,growth_prob,shrink_prob"
    );
    let first: Vec<_> = lines[1].split(',').collect();
    assert_eq!(&first[..3], ["1", "10", "0.5"]);
    assert!((first[3].parse::<f64>().unwrap() - 2. * std::f64::consts::LN_2).abs() < 1e-14);
    assert_eq!(&first[4..], ["NaN", "NaN"]);
    assert_eq!(lines[2], "2,0,0,NaN,0.75,0.25");
    let raw = ok(&dir, &["transitions", "--no-symmetry", "tr"]);
    assert_eq!(
        raw.lines().nth(2).unwrap(),
        format!("2,0,0,NaN,{},{}", 10. / 14., 4. / 14.)
    );
    fs::write(dir.0.join("tr"), record("0", "0")).unwrap();
    assert!(ok(&dir, &["transitions", "tr"]).ends_with("\n1,0,0,NaN,NaN,NaN\n"));
}

#[test]
fn lifetimes_report_the_final_cumulative_list_once() {
    let dir = Temp::new();
    let block = |s: &str, values: &str| {
        record(s, "0")
            + &format!("lifetime for each mol type: \nA\nsize of the cluster: 1\n{values}\n")
    };
    fs::write(
        dir.0.join("tr"),
        block("0", "0.5") + &block("1", "0.5 0.5 1e-3"),
    )
    .unwrap();
    assert_eq!(
        ok(&dir, &["lifetimes", "tr"]),
        "size,lifetime_s\n1,0.5\n1,0.5\n1,0.001\n"
    );
}

#[test]
fn uncertain_or_inconsistent_observations_do_not_produce_statistics() {
    let dir = Temp::new();
    for data in [
        String::new(),
        record("1", "2 3"),
        record("1", "1 2\n3"),
        record("0", "-1"),
        record("0", "0") + "A\n2\n",
        record("1", "0") + &record("0", "1"),
        record("NaN", "0"),
    ] {
        fs::write(dir.0.join("tr"), data).unwrap();
        bad(&dir, &["transitions", "tr"]);
    }
    fs::write(dir.0.join("tr"), record("0", "3") + &record("1", "2")).unwrap();
    for args in [
        &["transitions", "--window", "0", "1", "tr"][..],
        &["transitions", "--window", "2", "1", "tr"],
        &["transitions", "--temperature", "NaN", "tr"],
        &["transitions", "--matrix", "--no-symmetry", "tr"],
        &["transitions", "--type", "A", "--type", "B", "tr"],
        &["transitions", "tr", "tr"],
        &["lifetimes", "tr"],
        &["lifetimes", "--size", "0", "tr"],
    ] {
        bad(&dir, args);
    }
    for event in ["NaN", "-1", "invalid"] {
        let bad_times = record("0", "0")
            + &format!("lifetime for each mol type:\nA\nsize of the cluster:1\n{event}\n");
        fs::write(dir.0.join("tr"), bad_times).unwrap();
        bad(&dir, &["lifetimes", "tr"]);
    }
}

#[test]
fn filtered_size_series_uses_mass_and_preserves_each_observation() {
    let dir = Temp::new();
    let a = "Time (s): 0\n3 A: 1.\nTime (s): 1\n2 A: 2. B: 1.\n2 B: 1.\nTime (s): 1\n5 A: 1.\n";
    let b = "Time (s): 0\n1 A: 1.\nTime (s): 1\n1 B: 1. A: 2.\nTime (s): 1\n1 C: 2.\n";
    fs::write(dir.0.join("a"), a).unwrap();
    fs::write(dir.0.join("b"), b).unwrap();
    let header = "Time (s),largest_size,mass_weighted_average\n";
    assert_eq!(
        ok(&dir, &["sizes", "a", "b"]),
        format!("{header}0,1,1\n1,3,{}\n1,2,{}\n", 29. / 11., 9. / 7.)
    );
    assert_eq!(
        ok(
            &dir,
            &[
                "sizes",
                "--include",
                "A",
                "--include",
                "B",
                "--count",
                "A",
                "a",
                "b"
            ]
        ),
        format!("{header}0,0,NaN\n1,2,2\n1,0,NaN\n")
    );
    assert_eq!(
        ok(&dir, &["sizes", "--exclude", "A", "a", "b"]),
        format!("{header}0,0,NaN\n1,1,1\n1,2,2\n")
    );
    assert_eq!(
        ok(&dir, &["sizes", "--include", "Z", "a", "b"]),
        format!("{header}0,0,0\n1,0,0\n1,0,0\n")
    );
    assert_eq!(
        ok(&dir, &["sizes", "--include", "B", "--count", "Z", "a", "b"]),
        format!("{header}0,0,NaN\n1,0,NaN\n1,0,NaN\n")
    );
    bad(&dir, &["sizes", "--include", "B", "--exclude", "B", "a"]);
    bad(&dir, &["sizes", "--count", "B", "--count", "B", "b"]);
    bad(&dir, &["sizes", "a", "a"]);
}

#[test]
fn zero_populations_and_state_labels_in_size_series() {
    let dir = Temp::new();
    fs::write(
        dir.0.join("hist"),
        "Time (s): 0\n0 A(s~P,t~U): 3.\nTime (s): 1\n2 A(s~P,t~U): 1. B: 1.\nTime (s): 2\n",
    )
    .unwrap();
    let csv = ok(
        &dir,
        &["sizes", "--count", "A(s~P,t~U)", "--count", "B", "hist"],
    );
    assert_eq!(
        csv,
        "Time (s),largest_size,mass_weighted_average\n0,0,NaN\n1,2,2\n2,0,NaN\n"
    );
}
