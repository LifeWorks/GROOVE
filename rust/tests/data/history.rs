use super::{fs, Temp};
use nerdss_rs::analysis::{
    copy_numbers, difference, statistics, transition_history, Composition, Histogram,
};

#[test]
fn counts_keep_the_order_and_spelling_of_fields() {
    let dir = Temp::new();
    let file = dir.0.join("copy");
    fs::write(&file, "Time (s),B(q),A(c!1).B(q!1)\n0,3,0\n1e-6,1,2\n").unwrap();
    let table = copy_numbers(file.to_str().unwrap()).unwrap();
    assert_eq!(table.fields, ["B(q)", "A(c!1).B(q!1)"]);
    assert_eq!(table.times, [0., 1e-6]);
    assert_eq!(table.columns, [vec![3, 1], vec![0, 2]]);
}

#[test]
fn preserve_empty_frames_and_add_repeated_entries() {
    let dir = Temp::new();
    let file = dir.0.join("hist");
    fs::write(&file,"Time (s): 0\nTime (s): 2\n1\tB: 1. A: 2.\n3\tA: 1.\n2\tA: 2. B: 1.\nTime (s): 2\n1\tA: 1.\n").unwrap();
    let hist = Histogram::read(file.to_str().unwrap()).unwrap();
    let complex = Composition::from([("A".into(), 2), ("B".into(), 1)]);
    let single = Composition::from([("A".into(), 1)]);
    let absent = Composition::from([("X".into(), 1)]);
    assert_eq!(hist.compositions(), [complex.clone(), single.clone()]);
    assert_eq!(
        hist.entries().collect::<Vec<_>>(),
        [(1, 0, 3), (1, 1, 3), (2, 1, 1)]
    );
    assert_eq!(hist.times(), [0., 2., 2.]);
    assert_eq!(
        hist.series(&[single.clone(), absent, complex, single]),
        [vec![0, 3, 1], vec![0; 3], vec![0, 3, 0], vec![0, 3, 1]]
    );
    let (max, avg) = hist.sizes(&[], &[], None).unwrap();
    assert_eq!(max, [0, 3, 1]);
    assert!(avg[0].is_nan());
    assert_eq!(&avg[1..], &[2.5, 1.]);
    let (max, avg) = hist.sizes(&["B".into()], &[], Some(&["A".into()])).unwrap();
    assert_eq!(max, [0, 2, 0]);
    assert!(avg[0].is_nan() && avg[2].is_nan());
    assert_eq!(avg[1], 2.);
    assert_eq!(hist.sizes(&[], &["A".into()], None).unwrap().1, [0.; 3]);
}

#[test]
fn histories_keep_type_identity_and_distinguish_absent_lifetime_sections() {
    let dir = Temp::new();
    let file = dir.0.join("tr");
    fs::write(&file,"time: 0\ntransition matrix for each mol type:\nA\n1\nB\n5\n\
    time: 2\ntransition matrix for each mol type:\nB\n6\nA\n2 3\n4 5\n\
    lifetime for each mol type:\nA\nsize of the cluster:1\n0.2\nsize of the cluster:2\n\nB\nsize of the cluster:1\n0.8\n").unwrap();
    let load = |kind| transition_history(file.to_str().unwrap(), kind);
    assert!(load(None).is_err());
    assert_eq!(load(Some("B")).unwrap()[1].lifetimes, [vec![0.8]]);
    let h = load(Some("A")).unwrap();
    assert_eq!(h.len(), 2);
    assert_eq!(h[1].time, 2.);
    assert!(h[0].lifetimes.is_empty());
    assert_eq!(h[1].lifetimes, [vec![0.2], vec![]]);
    let window = difference(&h[0].matrix, h[1].matrix.clone()).unwrap();
    assert_eq!(window, [vec![1, 3], vec![4, 5]]);
    assert!(difference(&window, vec![vec![0]]).is_err());
    assert!(statistics(&vec![vec![1, 2]], true).is_err());
    let stat = statistics(&window, true).unwrap();
    assert_eq!(stat[1].count, 9);
    assert_eq!(stat[1].probability, 9. / 13.);
    assert_eq!(stat[0].growth_prob, 1.);
}

#[test]
fn disabled_tracking_preserves_other_tables_without_inventing_a_matrix() {
    let dir = Temp::new();
    let file = dir.0.join("transitions");
    let path = file.to_str().unwrap();
    let disabled = "time: 0\ntransition matrix for each mol type: \nlifetime for each mol type: \n";
    let tracked = "time: 0\ntransition matrix for each mol type:\nA\n1\n";
    fs::write(&file, disabled.repeat(2)).unwrap();
    assert!(transition_history(path, None).unwrap().is_empty());
    assert!(transition_history(path, Some("A")).is_err());
    for command in ["transitions", "lifetimes"] {
        super::bad(&dir, &[command, "transitions"]);
    }
    for malformed in [
        "time: 0\ntransition matrix for each mol type:\n".to_string(),
        format!("{disabled}extra\n"),
        format!("{disabled}{tracked}"),
        format!("{tracked}{disabled}"),
        format!("{disabled}time: -1\n"),
    ] {
        fs::write(&file, malformed).unwrap();
        assert!(transition_history(path, None).is_err());
    }
}

#[test]
fn typed_counts_preserve_integer_time_tokens_until_a_fractional_format_occurs() {
    let dir = Temp::new();
    let file = dir.0.join("counts");
    for (raw, integer) in [
        ("0,3\n", Some(vec![0])),
        ("0,3\n1,1\n", Some(vec![0, 1])),
        ("0,3\n9007199254740993,1\n", Some(vec![0, 9007199254740993])),
        ("0.0,3\n", None),
        ("0,3\n1e0,1\n", None),
    ] {
        fs::write(&file, format!("Time (s),A\n{raw}")).unwrap();
        let data = copy_numbers(file.to_str().unwrap()).unwrap();
        assert_eq!(data.integer_times, integer);
        assert_eq!(data.times.len(), raw.lines().count());
    }
}
