use super::*;

pub(super) fn combine(tmp: &Temp, files: &[PathBuf]) -> PathBuf {
    let path = tmp.0.join("batch.inp");
    fs::copy(&files[0], &path).unwrap();
    merge_into(&path, &files[1..]);
    path
}

#[test]
fn several_types_in_one_file_preserve_order_and_restore_the_occupied_parent() {
    for sphere in [false, true] {
        let (tmp, files) = prepare(sphere);
        let parent = start(&tmp);
        let batch = [combine(&tmp, &files)];
        for cells in [false, true] {
            let split = prefix(&tmp, &files, false, cells);
            let mut control = Simulation::restore(&split, &parent).unwrap();
            let model = prefix(&tmp, &batch, false, cells);
            assert_eq!(model.last_iteration(), 20);
            let mut sim = Simulation::restore(&model, &parent).unwrap();
            assert_eq!((sim.surface_bound(), sim.association_count()), (1, 1));
            assert_eq!(
                sim.typed_centers().map(|(_, k, _)| k).collect::<Vec<_>>(),
                [1, 2, 3, 3, 4, 4, 4]
            );
            let path = tmp.0.join("expanded");
            fs::write(&path, sim.snapshot()).unwrap();
            assert!(Simulation::restore(&split, &path).is_err());
            let mut replay = Simulation::restore(&model, &path).unwrap();
            for end in 10..=17 {
                advance(&mut sim, end);
                advance(&mut control, end);
                advance(&mut replay, end);
                assert_eq!(sim.snapshot(), replay.snapshot());
                // The file sequence has its own identity, but these placements
                // need no rejection and consume the same draws.
                let grouped = sim.snapshot();
                let separate = control.snapshot();
                let context = format!("sphere={sphere} cells={cells} step={end}");
                assert_eq!(
                    grouped.split_whitespace().count(),
                    separate.split_whitespace().count(),
                    "{context}"
                );
                for (i, (left, right)) in grouped
                    .split_whitespace()
                    .zip(separate.split_whitespace())
                    .enumerate()
                    .skip(4)
                {
                    assert_eq!(left, right, "{context} token={i}");
                }
            }
        }
    }
}

#[test]
fn batch_import_restores_the_same_placement_stream_once_per_file() {
    for sphere in [false, true] {
        let (tmp, files) = prepare(sphere);
        let parent = start(&tmp);
        for serial in [false, true] {
            for first in 0..=1 {
                let mut edits = files[..first].to_vec();
                edits.push(combine(&tmp, &files[first..]));
                let model = prefix(&tmp, &edits, serial, true);
                let mut sim = Simulation::restore(&model, &parent).unwrap();
                assert_eq!(sim.population(), 7);
                let dir = tmp.0.join(format!("expanded-{first}-{serial}"));
                sim.run_to_with_cpp(12, &dir).unwrap();
                let mut copy = Simulation::import_cpp_with_rng(
                    &model,
                    dir.join("restart.dat"),
                    dir.join("rng_state"),
                )
                .unwrap();
                advance(&mut copy, 17);
                advance(&mut sim, 17);
                compare_serial(&copy.snapshot(), &sim.snapshot(), 7);
                let wrong = prefix(&tmp, &files, serial, true);
                assert!(Simulation::import_cpp_with_rng(
                    &wrong,
                    dir.join("restart.dat"),
                    dir.join("rng_state")
                )
                .is_err());
            }
        }
    }
}

#[test]
fn rate_changes_can_surround_a_batch_with_internal_pairs() {
    for sphere in [false, true] {
        let (tmp, files) = prepare(sphere);
        let parent = start(&tmp);
        let stop = rate_file(&tmp, "stop", AM, "0", "0");
        let batch = combine(&tmp, &files);
        let pulse = rate_file(&tmp, "release", AM, "0", "1e12");
        let edit = rate_file(&tmp, "tips", "B(b) + C(b) <-> B(b!1).C(b!1)", "0", "0");
        let history = [stop, batch, pulse, edit];
        let full = prefix(&tmp, &history, false, true);
        let mut direct = Simulation::restore(&full, &parent).unwrap();
        advance(&mut direct, 14);
        assert_eq!(direct.surface_bound(), 0);
        for n in 1..=4 {
            let prefix = prefix(&tmp, &history[..n], false, n > 1);
            let sim = Simulation::restore(&prefix, &parent).unwrap();
            assert_eq!(sim.surface_bound(), 1);
            let path = tmp.0.join("prefix");
            fs::write(&path, sim.snapshot()).unwrap();
            let mut resumed = Simulation::restore(&full, path).unwrap();
            advance(&mut resumed, 14);
            assert_eq!(direct.snapshot(), resumed.snapshot());
        }
    }
}

#[test]
fn every_batch_member_requires_its_own_attachment_and_compatible_template() {
    for (from, to) in [
        ("C : 2", "B : 2"),
        ("C : 2", "C : 0"),
        ("C(m)", "C(b)"),
        ("C(m) + M(m)", "D(m) + M(m)"),
    ] {
        let (tmp, files) = prepare(false);
        let batch = combine(&tmp, &files);
        tmp.replace("batch.inp", from, to);
        assert!(Model::load_with_add(tmp.input(), batch).is_err());
    }
    let (tmp, files) = prepare(false);
    let batch = combine(&tmp, &files);
    tmp.replace("D.mol", "-0.1000", "-0.2000");
    assert!(Model::load_with_add(tmp.input(), batch).is_err());
}

#[test]
fn the_first_batch_never_repositions_the_existing_surface_carrier() {
    for sphere in [false, true] {
        let (tmp, files) = prepare(sphere);
        let parent = start(&tmp);
        let before = fs::read_to_string(&parent).unwrap();
        let batch = [combine(&tmp, &files)];
        for edits in [&files[..1], &files[..], &batch[..]] {
            for serial in [false, true] {
                let model = prefix(&tmp, edits, serial, true);
                let sim = Simulation::restore(&model, &parent).unwrap();
                let after = sim.snapshot();
                assert!(after.starts_with("NERDSS-RS 41 "));
                assert_eq!(
                    before.lines().rev().take(2).collect::<Vec<_>>(),
                    after.lines().rev().take(2).collect::<Vec<_>>(),
                    "sphere={sphere} reuse={serial} files={}",
                    edits.len()
                );
            }
        }
    }
}

#[test]
fn current_serial_placement_uses_the_whole_box_and_the_original_stream() {
    for sphere in [false, true] {
        let (tmp, files) = prepare(sphere);
        let parent = start(&tmp);
        let batch = [combine(&tmp, &files)];
        let plain = prefix(&tmp, &batch, false, true);
        let old = prefix(&tmp, &batch, true, true);
        let current = prefix(&tmp, &batch, false, true)
            .with_current_serial_add()
            .unwrap();
        let ordinary = Simulation::restore(&plain, &parent).unwrap();
        let legacy = Simulation::restore(&old, &parent).unwrap();
        let mut sim = Simulation::restore(&current, &parent).unwrap();
        assert!(sim.typed_centers().eq(ordinary.typed_centers()));
        assert!(sim.typed_centers().skip(1).any(|(_, _, c)| c[0] != 0.));
        assert_eq!(sim.typed_centers().eq(legacy.typed_centers()), sphere);
        let before = fs::read_to_string(&parent).unwrap();
        assert_eq!(
            sim.snapshot().split_whitespace().nth(7),
            before.split_whitespace().nth(6)
        );
        let out = tmp.0.join("full-width");
        sim.run_to_with_cpp(13, &out).unwrap();
        let saved = out.join("restart.rsdat");
        let mut resumed = Simulation::restore(&current, &saved).unwrap();
        assert!(Simulation::restore(&old, &saved).is_err());
        assert!(Simulation::restore(&plain, &saved).is_err());
        let mut imported = Simulation::import_cpp_with_rng(
            &current,
            out.join("restart.dat"),
            out.join("rng_state"),
        )
        .unwrap();
        advance(&mut sim, 17);
        advance(&mut resumed, 17);
        advance(&mut imported, 17);
        assert_eq!(sim.snapshot(), resumed.snapshot());
        compare_serial(&imported.snapshot(), &sim.snapshot(), 7);
        assert!(current.with_serial_add().is_err());
    }
}

#[test]
fn cli_serial_placement_modes_are_distinct_across_files() {
    let (tmp, files) = prepare(false);
    let parent = start(&tmp);
    combine(&tmp, &files[1..]);
    for (name, valid, flags) in [
        ("now", true, vec!["--serial-add-current"]),
        ("both", false, vec!["--serial-add-current", "--serial-add"]),
        (
            "twice",
            false,
            vec!["--serial-add-current", "--serial-add-current"],
        ),
    ] {
        let out = tmp
            .cmd()
            .args(["-f", "short.inp", "-r"])
            .arg(&parent)
            .args([
                "-a",
                "B.inp",
                "-a",
                "batch.inp",
                "--serial-neighbors",
                "--until",
                "10",
                "--out",
                name,
            ])
            .args(flags)
            .output()
            .unwrap();
        assert_eq!(
            out.status.success(),
            valid,
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let edits = [files[0].clone(), tmp.0.join("batch.inp")];
    let model = prefix(&tmp, &edits, false, true)
        .with_current_serial_add()
        .unwrap();
    let single = prefix(&tmp, &edits[..1], false, true)
        .with_current_serial_add()
        .unwrap();
    let cut = tmp.0.join("first");
    fs::write(
        &cut,
        Simulation::restore(&single, parent).unwrap().snapshot(),
    )
    .unwrap();
    let resumed = Simulation::restore(&model, cut).unwrap();
    assert_eq!(
        resumed.snapshot(),
        fs::read_to_string(tmp.0.join("now/restart.rsdat")).unwrap()
    );
}
