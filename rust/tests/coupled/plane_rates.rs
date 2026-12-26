//! Explicit plane edits through native and serial restart cuts.
use super::*;
use std::path::PathBuf;

const CHANGE: &str = "syn(pi) + pip2(head~U) -> syn(pi) + pip2(head~P)";
const ANCHOR: &str = "pip2(head) + ap2(m2muh) <-> pip2(head!1).ap2(m2muh!1)";
const ARM: &str = "ap2(b2clat) + clat(td1) <-> ap2(b2clat!1).clat(td1!1)";

fn write(tmp: &Temp, name: &str, rows: &str) -> PathBuf {
    let path = tmp.0.join(name);
    fs::write(&path, format!("start reactions\n{rows}\nend reactions\n")).unwrap();
    path
}

fn load(tmp: &Temp, edits: &[&Path]) -> Model {
    Model::load_with_additions(tmp.input(), edits)
        .unwrap()
        .with_serial_neighbors()
        .unwrap()
}

fn start(tmp: &Temp, step: u64) -> PathBuf {
    let m = load(tmp, &[]);
    let out = tmp.0.join("parent");
    let mut sim = Simulation::with_coordinates(&m, 123, tmp.0.join("coords")).unwrap();
    sim.run_to_with_cpp(step, &out).unwrap();
    out
}

fn resume<'a>(model: &'a Model, parent: &Path, out: &Path, step: u64) -> Simulation<'a> {
    let mut run = Simulation::restore(model, parent.join("restart.rsdat")).unwrap();
    let mut imported = Simulation::import_cpp_with_rng(
        model,
        parent.join("restart.dat"),
        parent.join("rng_state"),
    )
    .unwrap();
    run.run_to_with_cpp(step, out).unwrap();
    let other = out.with_extension("serial");
    imported.run_to_with_cpp(step, &other).unwrap();
    for file in [
        "copy_numbers_time.dat",
        "observables_time.dat",
        "trajectory.xyz",
        "rng_state",
    ] {
        assert!(
            fs::read(out.join(file)).unwrap() == fs::read(other.join(file)).unwrap(),
            "{} {file}",
            out.display()
        );
    }
    let cut = Simulation::restore(model, out.join("restart.rsdat")).unwrap();
    assert!(run.snapshot() == cut.snapshot());
    run
}

#[test]
fn explicit_anchor_stays_bound_until_a_new_off_rate_releases_it() {
    for version in [9, 16, 19] {
        let (tmp, pair) = match version {
            9 => {
                let tmp = Temp::case("mem_localization/SmallBox/FastDsol");
                let dir = Path::new(localization::BASE);
                fs::copy(dir.join("fast-mem.inp"), tmp.input()).unwrap();
                fs::copy(dir.join("fast-mem.txt"), tmp.0.join("coords")).unwrap();
                (tmp, "A(m) + M(m) <-> A(m!1).M(m!1)".to_owned())
            }
            16 => (
                explicit_plane::prepare("small_plane_held"),
                ANCHOR.to_owned(),
            ),
            _ => (
                state_plane::prepare("plane"),
                ANCHOR.replace("head", "head~U"),
            ),
        };
        let base = start(&tmp, 1);
        // #330. A first mixed join has no soluble event in bin zero.
        // Keep enforcing the sum of all the populated event classes.
        let original = load(&tmp, &[]);
        let file = base.join("restart.dat");
        let rng = base.join("rng_state");
        let imported = Simulation::import_cpp_with_rng(&original, &file, &rng).unwrap();
        assert_eq!(imported.association_count(), 1);
        if version == 9 {
            let archived = Model::from_cpp_restart(&file, &[] as &[&Path])
                .unwrap()
                .with_serial_neighbors()
                .unwrap();
            let alone = Simulation::import_cpp_with_rng(&archived, &file, &rng).unwrap();
            assert_eq!(alone.association_count(), imported.association_count());
            assert_eq!(alone.population(), imported.population());
            let text = fs::read_to_string(&file).unwrap();
            let (head, rows) = text
                .split_once("#counterArrays.NLoops .nCancels\n")
                .unwrap();
            let mut lines: Vec<_> = rows.lines().collect();
            assert!(lines[2].starts_with("1 "));
            let bad = lines[2].replacen("1 ", "2 ", 1);
            lines[2] = &bad;
            let invalid = tmp.0.join("invalid");
            fs::write(
                &invalid,
                format!(
                    "{head}#counterArrays.NLoops .nCancels\n{}\n",
                    lines.join("\n")
                ),
            )
            .unwrap();
            let err = Simulation::import_cpp_with_rng(&original, invalid, rng)
                .err()
                .unwrap();
            assert!(err.contains("inconsistent assembly event bins"), "{err}");
        }
        let stop = write(
            &tmp,
            "stop",
            &format!("{pair}\nonRate3Dka = 0\noffRatekb = 0"),
        );
        let release = write(
            &tmp,
            "release",
            &format!("{pair}\nonRate3Dka = 0\noffRatekb = 1e10"),
        );
        let inactive = load(&tmp, &[&stop]);
        let changed = load(&tmp, &[&stop, &release]);
        let held = tmp.0.join("held");
        let prior = resume(&inactive, &base, &held, 3);
        assert_eq!(prior.links().count(), 1);
        let result = resume(&changed, &held, &tmp.0.join("free"), 5);
        assert_eq!(result.links().count(), 0);
        assert_eq!(result.association_count(), 1);
        assert!(result
            .snapshot()
            .starts_with(&format!("NERDSS-RS {version} ")));
    }
}

#[test]
fn disabling_an_explicit_conversion_does_not_undo_an_existing_terminal_state() {
    let tmp = state_plane::prepare("switch");
    let stop = write(&tmp, "off", &format!("{CHANGE}\nonRate3Dka = 0"));
    let active = write(&tmp, "fast", &format!("{CHANGE}\nonRate3Dka = 1e7"));
    let disabled = load(&tmp, &[&stop]);
    let enabled = load(&tmp, &[&stop, &active]);
    let base = start(&tmp, 0);
    let inactive = resume(&disabled, &base, &tmp.0.join("inactive"), 1);
    assert_eq!(inactive.particle_states().next().unwrap().1, [0]);
    let ready = tmp.0.join("ready");
    resume(&disabled, &base, &ready, 0);
    let done = tmp.0.join("done");
    let product = resume(&enabled, &ready, &done, 1);
    assert_eq!(product.particle_states().next().unwrap().1, [1]);
    let again = load(&tmp, &[&stop, &active, &stop]);
    let tail = resume(&again, &done, &tmp.0.join("tail"), 10);
    assert_eq!(tail.particle_states().next().unwrap().1, [1]);
    assert_eq!(tail.association_count(), 0);
    for fields in [
        "offRatekb = 1",
        "onRate3Dka = 1\noffRatekb = 0",
        "rate = 1",
        "onRate3Dka = -1",
    ] {
        let bad = write(&tmp, "bad", &format!("{CHANGE}\n{fields}"));
        assert!(Model::load_with_add(tmp.input(), bad).is_err(), "{fields}");
    }
}

#[test]
fn pending_explicit_encounters_retain_the_original_writer_across_two_updates() {
    for (tmp, expr, extra) in [
        (state_plane::prepare("survive"), CHANGE, ""),
        (
            explicit_plane::prepare("small_survive"),
            ARM,
            "\noffRatekb = 0",
        ),
    ] {
        let base = start(&tmp, 1);
        let slow = write(&tmp, "slow", &format!("{expr}\nonRate3Dka = 1{extra}"));
        let fast = write(&tmp, "fast", &format!("{expr}\nonRate3Dka = 1e7{extra}"));
        let once = load(&tmp, &[&slow]);
        let twice = load(&tmp, &[&slow, &fast]);
        let first = tmp.0.join("first");
        let middle = resume(&once, &base, &first, 1);
        assert!(middle.snapshot().starts_with("NERDSS-RS 49 "), "{expr}");
        let second = tmp.0.join("second");
        let staged = resume(&twice, &first, &second, 1);
        let direct = Simulation::restore(&twice, base.join("restart.rsdat")).unwrap();
        assert!(staged.snapshot() == direct.snapshot());
        let tail = resume(&twice, &second, &tmp.0.join("tail"), 6);
        let other = resume(&twice, &base, &tmp.0.join("direct"), 6);
        assert!(tail.snapshot() == other.snapshot());
    }
}

#[test]
fn original_conversion_validates_previous_contact_but_keeps_terminal_state() {
    let tmp = state_plane::prepare("switch");
    let stop = write(&tmp, "off", &format!("{CHANGE}\nonRate3Dka = 0"));
    let fixture = Path::new("tests/fixtures/state_plane");
    let file = fixture.join("converted-1.txt");
    let rng = fixture.join("converted-1.bin");
    let parent = start(&tmp, 1);
    for (index, model) in [load(&tmp, &[]), load(&tmp, &[&stop])]
        .into_iter()
        .enumerate()
    {
        let mut imported = Simulation::import_cpp_with_rng(&model, &file, &rng).unwrap();
        let mut native = Simulation::restore(&model, parent.join("restart.rsdat")).unwrap();
        for t in 1..=10 {
            assert!(imported.snapshot().starts_with("NERDSS-RS 19 "));
            assert_eq!(imported.particle_states().next().unwrap().1, [1]);
            assert_eq!(imported.association_count(), 0);
            assert!(native.particle_states().eq(imported.particle_states()));
            if t < 10 {
                imported.step().unwrap();
                native.step().unwrap();
            }
        }
        let ends = ["original", "native"].map(|s| tmp.0.join(format!("{index}-{s}")));
        imported.run_to_with_cpp(10, &ends[0]).unwrap();
        native.run_to_with_cpp(10, &ends[1]).unwrap();
        for name in [
            "rng_state",
            "final_coords.xyz",
            "copy_numbers_time.dat",
            "observables_time.dat",
        ] {
            assert!(
                fs::read(ends[0].join(name)).unwrap() == fs::read(ends[1].join(name)).unwrap(),
                "{name}"
            );
        }
    }
    let text = fs::read_to_string(file).unwrap();
    let model = load(&tmp, &[]);
    for (old, new) in [
        ("1 0.00647459806210914923", "1 0.5"),
        (
            "\n1 3\n1 0\n1 1\n1 1.00000000000000000000",
            "\n1 3\n1 0\n1 0\n1 1.00000000000000000000",
        ),
    ] {
        let invalid = tmp.0.join("invalid");
        assert!(text.contains(old));
        fs::write(&invalid, text.replacen(old, new, 1)).unwrap();
        assert!(Simulation::import_cpp_with_rng(&model, invalid, &rng).is_err());
    }
}

fn catalysts(case: &str, primary: &str, label: Option<&str>) -> Temp {
    let tmp = state_plane::prepare(case);
    let original = fs::read_to_string(tmp.input()).unwrap();
    let body = fs::read_to_string(tmp.0.join("syn.mol")).unwrap();
    fs::write(tmp.0.join("alt.mol"), body.replace("= syn", "= alt")).unwrap();
    let reactions = original.split_once("### SYN - PIP2 ###").unwrap().1;
    let second = reactions
        .split_once("end reactions")
        .unwrap()
        .0
        .replace("syn(", "alt(")
        .replace(
            "observeLabel = pip2P",
            &label.map_or(String::new(), |l| format!("observeLabel = {l}")),
        );
    let other = if primary == "alt" { "syn" } else { "alt" };
    let input = original
        .replace("syn : 1", &format!("{primary} : 1\n    {other} : 1"))
        .replace("end reactions", &format!("{second}\nend reactions"));
    fs::write(tmp.input(), input).unwrap();
    let coords = tmp.0.join("coords");
    let mut text = fs::read_to_string(&coords)
        .unwrap()
        .replace("  syn ", &format!("  {primary} "));
    text.push_str(&format!(
        "ATOM      5 COM  {other}     5     107.000  75.000  30.000\n"
    ));
    fs::write(coords, text).unwrap();
    tmp
}

fn last_label(dir: &Path, label: &str) -> i64 {
    let data = fs::read_to_string(dir.join("observables_time.dat")).unwrap();
    let column = data
        .lines()
        .next()
        .unwrap()
        .split(',')
        .position(|k| k == label)
        .unwrap();
    data.lines()
        .last()
        .unwrap()
        .split(',')
        .nth(column)
        .unwrap()
        .parse()
        .unwrap()
}

#[test]
fn distinct_catalysts_convert_the_same_free_plane_state() {
    for primary in ["syn", "alt"] {
        for label in [Some("otherP"), Some("pip2P"), None] {
            let tmp = catalysts("switch", primary, label);
            let m = load(&tmp, &[]);
            let cut = start(&tmp, 1);
            let tail = tmp.0.join("tail");
            let run = resume(&m, &cut, &tail, 10);
            assert_eq!(run.particle_states().next().unwrap().1, [1]);
            assert_eq!(run.association_count(), 0);
            assert!(run.snapshot().starts_with("NERDSS-RS 44 "));
            assert_eq!(
                last_label(&tail, "pip2P"),
                i64::from(primary == "syn" || label == Some("pip2P"))
            );
            if label == Some("otherP") {
                assert_eq!(last_label(&tail, "otherP"), i64::from(primary == "alt"));
            }
        }
    }
}

#[test]
fn plane_catalyst_rates_are_independent_after_immediate_saves() {
    let change = CHANGE.replace("syn(", "alt(");
    for primary in ["syn", "alt"] {
        let tmp = catalysts("switch", primary, Some("otherP"));
        let stop = write(&tmp, "stop", &format!("{change}\nonRate3Dka = 0"));
        let go = write(
            &tmp,
            "go",
            &format!("{change}\nonRate3Dka = 1e7\n{CHANGE}\nonRate3Dka = 0"),
        );
        let disabled = load(&tmp, &[&stop]);
        let opened = load(&tmp, &[&stop, &go]);
        let base = start(&tmp, 0);
        let save = tmp.0.join("save");
        resume(&disabled, &base, &save, 0);
        let held = tmp.0.join("held");
        let first = resume(&disabled, &save, &held, 1);
        assert_eq!(
            first.particle_states().next().unwrap().1,
            [usize::from(primary == "syn")]
        );
        let reopened = tmp.0.join("open");
        let second = resume(&opened, &save, &reopened, 1);
        assert_eq!(
            second.particle_states().next().unwrap().1,
            [usize::from(primary == "alt")]
        );
        assert_eq!(last_label(&reopened, "otherP"), i64::from(primary == "alt"));
        assert_eq!(last_label(&reopened, "pip2P"), 0);
    }
}

#[test]
fn extra_plane_catalysts_require_a_distinct_binding_site_and_consistent_labels() {
    let tmp = catalysts("switch", "alt", Some("otherP"));
    let m = load(&tmp, &[]);
    let cut = start(&tmp, 1);
    let path = cut.join("restart.dat");
    let saved = fs::read_to_string(&path).unwrap();
    let changed = saved.replace("otherP 1\n", "otherP 0\n");
    assert_ne!(changed, saved);
    fs::write(&path, changed).unwrap();
    assert!(
        Simulation::import_cpp_with_rng(&m, &path, cut.join("rng_state"))
            .err()
            .unwrap()
            .contains("plane conversion counts")
    );
    let original = fs::read_to_string(tmp.input()).unwrap();
    for bad in [
        original
            .replace("alt(ap)", "alt(pi)")
            .replace("alt(ap!", "alt(pi!"),
        original.replace("alt(pi) + pip2(head~P)", "syn(pi) + pip2(head~P)"),
    ] {
        fs::write(tmp.input(), bad).unwrap();
        assert!(Model::load(tmp.input()).is_err());
    }
}

#[test]
fn missing_plane_catalyst_bond_identifies_the_incomplete_template() {
    let tmp = catalysts("switch", "syn", Some("otherP"));
    let original = fs::read_to_string(tmp.input()).unwrap();
    let (prefix, _) = original.split_once("alt(ap) +").unwrap();
    fs::write(tmp.input(), format!("{prefix}end reactions\n")).unwrap();
    assert!(Model::load(tmp.input())
        .unwrap_err()
        .contains("missing catalyst bond for alt"));
}

#[test]
fn original_multi_catalyst_records_keep_all_change_indices_in_order() {
    let tmp = catalysts("switch", "syn", Some("otherP"));
    let model = load(&tmp, &[]);
    let dir = Path::new("tests/fixtures/state_plane");
    let path = dir.join("catalysts-1.txt");
    let rng = dir.join("catalysts-1.bin");
    let mut sim = Simulation::import_cpp_with_rng(&model, &path, &rng).unwrap();
    assert_eq!(sim.iteration(), 1);
    assert_eq!(sim.particle_states().next().unwrap().1, [1]);
    let out = tmp.0.join("copy");
    sim.run_to_with_cpp(4, &out).unwrap();
    let packed = fs::read_to_string(out.join("restart.dat")).unwrap();
    let row = "2 10 -1 12 -1\n";
    assert_eq!(packed.matches(row).count(), 1);
    assert_eq!(last_label(&out, "pip2P"), 1);
    assert_eq!(last_label(&out, "otherP"), 0);
    let text = fs::read_to_string(&path).unwrap();
    assert_eq!(text.matches(row).count(), 1);
    for replacement in ["1 10 -1\n", "2 12 -1 10 -1\n", "2 10 -1 10 -1\n"] {
        let bad = tmp.0.join("changed.dat");
        fs::write(&bad, text.replace(row, replacement)).unwrap();
        assert!(Simulation::import_cpp_with_rng(&model, &bad, &rng).is_err());
    }
}

#[test]
fn a_later_bond_label_keeps_converted_plane_counts() {
    for (case, catalyst) in [
        ("switch", None),
        ("switch", Some("alt")),
        ("side", Some("alt")),
    ] {
        let tmp = match catalyst {
            Some(first) => catalysts(case, first, Some("pip2P")),
            None => state_plane::prepare(case),
        };
        let source = fs::read_to_string(tmp.input()).unwrap();
        fs::write(
            tmp.input(),
            source.replace("end reactions", "    observeLabel = pip2P\nend reactions"),
        )
        .unwrap();
        let model = load(&tmp, &[]);
        let initial = start(&tmp, 1);
        assert_eq!(last_label(&initial, "pip2P"), 1);
        let encoded = fs::read_to_string(initial.join("restart.dat")).unwrap();
        assert!(encoded.contains("\npip2P 1\n"), "{case} {catalyst:?}");
        let tail = tmp.0.join("tail");
        let run = resume(&model, &initial, &tail, 2);
        if case == "switch" {
            assert_eq!(last_label(&tail, "pip2P"), 1);
            assert_eq!(run.association_count(), 0);
        } else {
            assert_eq!(run.association_count(), 1);
        }
    }
}

#[test]
fn competing_plane_catalysts_use_the_original_sweep_and_only_convert_once() {
    for primary in ["syn", "alt"] {
        let tmp = catalysts("switch", primary, Some("otherP"));
        let text = include_str!("../fixtures/state_plane/contest.txt");
        let coordinates = if primary == "syn" {
            text.to_string()
        } else {
            text.replace("syn", "tmp")
                .replace("alt", "syn")
                .replace("tmp", "alt")
        };
        fs::write(tmp.0.join("coords"), coordinates).unwrap();
        let model = load(&tmp, &[]);
        let cut = start(&tmp, 1);
        let first = last_label(&cut, "otherP") + last_label(&cut, "pip2P");
        assert_eq!(first, 1);
        let tail = tmp.0.join("restart");
        let continued = resume(&model, &cut, &tail, 10);
        assert_eq!(continued.particle_states().next().unwrap().1, [1]);
        assert_eq!(continued.association_count(), 0);
        for name in ["otherP", "pip2P"] {
            assert_eq!(last_label(&cut, name), last_label(&tail, name));
        }
        let mut direct = Simulation::with_coordinates(&model, 123, tmp.0.join("coords")).unwrap();
        for _ in 0..10 {
            direct.step().unwrap();
        }
        assert!(continued.snapshot() == direct.snapshot());
    }
}

fn add_catalysts(tmp: &Temp, names: &[(&str, &str)]) -> PathBuf {
    let original = fs::read_to_string(tmp.input()).unwrap();
    let template = fs::read_to_string(tmp.0.join("syn.mol")).unwrap();
    let (_, tail) = original.split_once("### SYN - PIP2 ###").unwrap();
    let (rules, _) = tail.split_once("end reactions").unwrap();
    let mut batches = String::new();
    let mut products = String::new();
    for &(name, label) in names {
        fs::write(
            tmp.0.join(format!("{name}.mol")),
            template.replace("= syn", &format!("= {name}")),
        )
        .unwrap();
        batches.push_str(&format!("{name} : 1\n"));
        products.push_str(
            &rules
                .replace("syn(", &format!("{name}("))
                .replace("pip2P", label),
        );
    }
    let path = tmp.0.join(format!("{}.add", names[0].0));
    fs::write(
        &path,
        format!(
            "start molecules\n{batches}end molecules\nstart reactions\n{products}\nend reactions\n"
        ),
    )
    .unwrap();
    path
}

#[test]
fn new_catalysts_keep_the_original_point_count_across_batches() {
    for label in ["otherP", "pip2P"] {
        let tmp = state_plane::prepare("switch");
        let base = start(&tmp, 1);
        let a = add_catalysts(&tmp, &[("alt", label)]);
        let b = add_catalysts(&tmp, &[("third", "anotherP"), ("last", "pip2P")]);
        let once = load(&tmp, &[&a]);
        let both = load(&tmp, &[&a, &b]);
        let cut = tmp.0.join("added");
        let one = resume(&once, &base, &cut, 1);
        assert_eq!(one.population(), 5);
        assert_eq!(last_label(&cut, "pip2P"), 1);
        let two = tmp.0.join("two");
        let run = resume(&both, &cut, &two, 1);
        assert_eq!(run.population(), 7);
        assert!(run.snapshot().starts_with("NERDSS-RS 44 "));
        let tail = tmp.0.join("tail");
        let staged = resume(&both, &two, &tail, 10);
        let direct = resume(&both, &base, &tmp.0.join("direct"), 10);
        assert!(staged.snapshot() == direct.snapshot());
        assert_eq!(last_label(&tail, "pip2P"), 1);
        assert_eq!(last_label(&tail, "anotherP"), 0);
        if label == "otherP" {
            assert_eq!(last_label(&tail, label), 0);
        }
    }
}

#[test]
fn catalyst_addition_preserves_anchors_and_pending_rate_sources() {
    for case in ["plane", "survive"] {
        let tmp = state_plane::prepare(case);
        let base = start(&tmp, 1);
        let a = add_catalysts(&tmp, &[("alt", "otherP")]);
        let slow = write(&tmp, "slow", &format!("{CHANGE}\nonRate3Dka = 1"));
        let fast = write(&tmp, "fast", &format!("{CHANGE}\nonRate3Dka = 1e7"));
        let changed = load(&tmp, &[&slow]);
        let added = load(&tmp, &[&slow, &a]);
        let final_model = load(&tmp, &[&slow, &a, &fast]);
        let first = tmp.0.join("changed");
        let second = tmp.0.join("added");
        let third = tmp.0.join("active");
        let initial = resume(&changed, &base, &first, 1);
        let middle = resume(&added, &first, &second, 1);
        assert_eq!(middle.links().count(), usize::from(case == "plane"));
        let before = initial.snapshot();
        let layout = before.split_whitespace().nth(1).unwrap();
        assert_eq!(layout, if case == "survive" { "49" } else { "19" });
        let after = middle.snapshot();
        assert!(after.starts_with("NERDSS-RS 44 "));
        assert_eq!(
            after.lines().nth(1).unwrap().split_whitespace().nth(1),
            Some(layout)
        );
        let cut = resume(&final_model, &second, &third, 1);
        let once = Simulation::restore(&final_model, base.join("restart.rsdat")).unwrap();
        assert!(cut.snapshot() == once.snapshot());
        let direct = resume(&final_model, &base, &tmp.0.join("direct"), 10);
        let staged = resume(&final_model, &third, &tmp.0.join("tail"), 10);
        assert!(direct.snapshot() == staged.snapshot());
    }
}

#[test]
fn catalyst_addition_needs_a_new_type_and_both_of_its_products() {
    let tmp = state_plane::prepare("switch");
    let file = add_catalysts(&tmp, &[("alt", "otherP")]);
    let text = fs::read_to_string(&file).unwrap();
    let (before, _) = text.split_once("alt(ap) +").unwrap();
    for invalid in [
        format!("{before}end reactions\n"),
        text.replace("alt(", "syn("),
        text.replace("alt : 1", "alt : 0"),
        text.replace("alt(ap)", "alt(pi)")
            .replace("alt(ap!", "alt(pi!"),
    ] {
        fs::write(&file, invalid).unwrap();
        assert!(Model::load_with_add(tmp.input(), &file).is_err());
    }
}

#[test]
fn added_plane_labels_keep_the_requested_transition_schedule() {
    let tmp = state_plane::prepare("switch");
    tmp.replace(
        "short.inp",
        "start parameters",
        "start parameters\ntransitionWrite = 2",
    );
    let parent = start(&tmp, 1);
    let first = add_catalysts(&tmp, &[("alt", "otherP")]);
    let second = add_catalysts(&tmp, &[("third", "thirdP")]);
    tmp.replace(
        "third.add",
        "start molecules",
        "start parameters\ntransitionWrite = 3\nend parameters\nstart molecules",
    );
    for (edits, expected) in [
        (vec![&first], vec![1, 2, 4, 6, 7]),
        (vec![&first, &second], vec![1, 3, 6, 7]),
    ] {
        let model = Model::load_with_additions(tmp.input(), &edits)
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let dir = tmp.0.join(format!("stage-{}", edits.len()));
        resume(&model, &parent, &dir, 7);
        let file = "transition_matrix_time.dat";
        let text = fs::read_to_string(dir.join(file)).unwrap();
        assert_eq!(
            text,
            fs::read_to_string(dir.with_extension("serial").join(file)).unwrap()
        );
        let steps: Vec<_> = text
            .lines()
            .filter_map(|l| l.strip_prefix("time: "))
            .map(|s| (s.parse::<f64>().unwrap() * 1e7).round() as u64)
            .collect();
        assert_eq!(steps, expected);
    }
}

fn terminal_case(primary: &str, label: Option<&str>) -> Temp {
    let tmp = catalysts("switch", primary, label);
    tmp.replace("pip2.mol", "head~U~P", "head~U~P~Q");
    tmp.replace(
        "short.inp",
        "alt(pi) + pip2(head~P)",
        "alt(pi) + pip2(head~Q)",
    );
    tmp
}

#[test]
fn independent_plane_targets_survive_native_and_serial_round_trips() {
    for (kind, target) in [("syn", 1), ("alt", 2)] {
        for label in [Some("otherQ"), Some("pip2P"), None] {
            let tmp = terminal_case(kind, label);
            let model = load(&tmp, &[]);
            let parent = start(&tmp, 1);
            let out = tmp.0.join("tail");
            let sim = resume(&model, &parent, &out, 10);
            assert_eq!(sim.particle_states().next().unwrap().1, [target]);
            assert_eq!(sim.association_count(), 0);
            let data = fs::read_to_string(out.join("copy_numbers_time.dat")).unwrap();
            assert!(data
                .lines()
                .next()
                .unwrap()
                .starts_with("Time (s),pip2(head~U),pip2(head~P),pip2(head~Q),"));
            for line in data.lines().skip(1) {
                let observed: Vec<_> = line.split(',').skip(1).take(3).collect();
                assert_eq!(
                    observed,
                    if target == 1 {
                        ["0", "1", "0"]
                    } else {
                        ["0", "0", "1"]
                    }
                );
            }
            assert_eq!(
                last_label(&out, "pip2P"),
                i64::from(kind == "syn" || label == Some("pip2P"))
            );
            if label == Some("otherQ") {
                assert_eq!(last_label(&out, "otherQ"), i64::from(kind == "alt"));
            }
        }
    }
}

#[test]
fn multiple_terminal_changes_can_be_suspended_independently() {
    let tmp = terminal_case("alt", Some("otherQ"));
    let change = CHANGE.replace("syn(", "alt(").replace("head~P", "head~Q");
    let stop = write(&tmp, "stop", &format!("{change}\nonRate3Dka = 0"));
    let open = write(
        &tmp,
        "open",
        &format!("{change}\nonRate3Dka = 1e7\n{CHANGE}\nonRate3Dka = 0"),
    );
    let held = load(&tmp, &[&stop]);
    let active = load(&tmp, &[&stop, &open]);
    let first = start(&tmp, 0);
    let before = tmp.0.join("before");
    resume(&held, &first, &before, 0);
    let unchanged = resume(&held, &before, &tmp.0.join("held"), 1);
    assert_eq!(unchanged.particle_states().next().unwrap().1, [0]);
    let release = tmp.0.join("activated");
    let changed = resume(&active, &before, &release, 1);
    assert_eq!(changed.particle_states().next().unwrap().1, [2]);
    assert_eq!(last_label(&release, "otherQ"), 1);
    assert_eq!(last_label(&release, "pip2P"), 0);
    let wrong = write(
        &tmp,
        "wrong",
        &format!("{}\nonRate3Dka = 0", CHANGE.replace("syn(", "alt(")),
    );
    assert!(Model::load_with_add(tmp.input(), wrong).is_err());
}

#[test]
fn added_channel_credits_an_earlier_nonadjacent_terminal_state() {
    let tmp = state_plane::prepare("switch");
    tmp.replace("pip2.mol", "head~U~P", "head~U~P~Q");
    tmp.replace(
        "short.inp",
        "syn(pi) + pip2(head~P)",
        "syn(pi) + pip2(head~Q)",
    );
    let addition = add_catalysts(&tmp, &[("alt", "otherP")]);
    tmp.replace(
        "alt.add",
        "alt(pi) + pip2(head~Q)",
        "alt(pi) + pip2(head~P)",
    );
    let parent = start(&tmp, 1);
    assert_eq!(last_label(&parent, "pip2P"), 1);
    let plain = load(&tmp, &[]);
    let original = resume(&plain, &parent, &tmp.0.join("original"), 5);
    assert_eq!(original.particle_states().next().unwrap().1, [2]);
    let full = load(&tmp, &[&addition]);
    let out = tmp.0.join("expanded");
    let sim = resume(&full, &parent, &out, 10);
    assert_eq!(sim.particle_states().next().unwrap().1, [2]);
    assert_eq!(last_label(&out, "pip2P"), 1);
    assert_eq!(last_label(&out, "otherP"), 0);
}

#[test]
fn terminal_counts_cannot_move_to_a_label_for_another_target() {
    let tmp = terminal_case("alt", Some("otherQ"));
    let model = load(&tmp, &[]);
    let parent = start(&tmp, 1);
    let file = parent.join("restart.dat");
    let saved = fs::read_to_string(&file).unwrap();
    let changed = saved
        .replace("otherQ 1\n", "otherQ 0\n")
        .replace("pip2P 0\n", "pip2P 1\n");
    assert_ne!(changed, saved);
    fs::write(&file, changed).unwrap();
    let error = Simulation::import_cpp_with_rng(&model, &file, parent.join("rng_state"))
        .err()
        .unwrap();
    assert!(error.contains("plane conversion counts"), "{error}");
    tmp.replace(
        "short.inp",
        "alt(pi) + pip2(head~Q)",
        "alt(pi) + pip2(head~U)",
    );
    assert!(Model::load(tmp.input()).is_err());
}

#[test]
fn terminal_observables_need_a_joint_assignment_to_converted_points() {
    // Two real contacts from 9mi. The other two catalysts are far from
    // the membrane and supply additional reaction labels for P and Q.
    let tmp = terminal_case("syn", Some("otherQ"));
    tmp.replace("short.inp", "pip2 : 1", "pip2 : 2");
    tmp.replace(
        "short.inp",
        "alt : 1",
        "alt : 1\n    trio : 1\n    last : 1",
    );
    let template = fs::read_to_string(tmp.0.join("syn.mol")).unwrap();
    for name in ["trio", "last"] {
        fs::write(
            tmp.0.join(format!("{name}.mol")),
            template.replace("= syn", &format!("= {name}")),
        )
        .unwrap();
    }
    let text = fs::read_to_string(tmp.input()).unwrap();
    let extra = text
        .split_once("### SYN - PIP2 ###")
        .unwrap()
        .1
        .split_once("end reactions")
        .unwrap()
        .0
        .replace("syn(", "trio(")
        .replace("alt(", "last(")
        .replace("pip2P", "thirdP")
        .replace("otherQ", "lastQ");
    tmp.replace(
        "short.inp",
        "end reactions",
        &format!("{extra}\nend reactions"),
    );
    fs::write(
        tmp.0.join("coords"),
        concat!(
            "ATOM      1 COM  pip2    1     -40.000   0.000-247.000\n",
            "ATOM      2 COM  pip2    2      40.000   0.000-247.000\n",
            "ATOM      3 COM  ap2     3      80.000   0.000   0.000\n",
            "ATOM      4 COM  clat    4     145.000   0.000   0.000\n",
            "ATOM      5 COM  syn     5     -40.353  -0.178-246.302\n",
            "ATOM      6 COM  alt     6      39.872   0.439-246.197\n",
            "ATOM      7 COM  trio    7    -120.000  10.000  10.000\n",
            "ATOM      8 COM  last    8    -170.000  10.000  10.000\n",
        ),
    )
    .unwrap();
    let model = load(&tmp, &[]);
    let cut = start(&tmp, 1);
    let actual = resume(&model, &cut, &tmp.0.join("correct"), 4);
    assert_eq!(
        actual
            .particle_states()
            .take(2)
            .map(|(_, s)| s[0])
            .collect::<Vec<_>>(),
        [1, 2]
    );
    let path = cut.join("restart.dat");
    let saved = fs::read_to_string(&path).unwrap();
    assert!(saved.contains("thirdP 0\n") && saved.contains("otherQ 1\n"));
    fs::write(
        &path,
        saved
            .replace("thirdP 0\n", "thirdP 1\n")
            .replace("otherQ 1\n", "otherQ 0\n"),
    )
    .unwrap();
    let restored = Simulation::import_cpp_with_rng(&model, &path, cut.join("rng_state"));
    assert!(matches!(restored, Err(e) if e.contains("plane conversion counts")));
}

#[test]
fn plane_first_conversions_keep_the_declared_partner_and_state_order() {
    for (first, target) in [("alt", 2), ("syn", 1)] {
        for reverse_both in [false, true] {
            let tmp = terminal_case(first, Some("otherQ"));
            let rule = "pip2(head~U) + alt(pi) -> pip2(head~Q) + alt(pi)";
            tmp.replace(
                "short.inp",
                "alt(pi) + pip2(head~U) -> alt(pi) + pip2(head~Q)",
                rule,
            );
            if reverse_both {
                tmp.replace(
                    "short.inp",
                    CHANGE,
                    "pip2(head~U) + syn(pi) -> pip2(head~P) + syn(pi)",
                );
            }
            let active = write(&tmp, "new", &format!("{rule}\nonRate3Dka = 1e7"));
            let model = load(&tmp, &[&active]);
            let cut = start(&tmp, 1);
            let out = tmp.0.join("resumed");
            let sim = resume(&model, &cut, &out, 10);
            assert_eq!(sim.particle_states().next().unwrap().1, [target]);
            assert_eq!(last_label(&out, "otherQ"), i64::from(first == "alt"));
            assert_eq!(last_label(&out, "pip2P"), i64::from(first == "syn"));
            assert_eq!(sim.association_count(), 0);
            tmp.replace(
                "short.inp",
                rule,
                "pip2(head~U) + alt(pi) -> pip2(head~Q) + syn(pi)",
            );
            assert!(Model::load(tmp.input()).is_err());
        }
    }
}

#[test]
fn original_plane_first_table_uses_two_consistent_endpoint_orders() {
    let tmp = terminal_case("syn", Some("otherQ"));
    let rule = "pip2(head~U) + alt(pi) -> pip2(head~Q) + alt(pi)";
    tmp.replace(
        "short.inp",
        "alt(pi) + pip2(head~U) -> alt(pi) + pip2(head~Q)",
        rule,
    );
    let edit = write(&tmp, "edit", &format!("{rule}\nonRate3Dka = 0"));
    let model = load(&tmp, &[&edit]);
    let cut = start(&tmp, 1);
    let file = cut.join("restart.dat");
    let original = fs::read_to_string(&file).unwrap();
    // Original program 316507, step 1 of 347461/syn-contest-distinct-123.
    // Both product details remain plane first.
    let lists = "2 0 15\n2 2 15\n";
    let details = "2\n0\nhead 0 0\nU 0\n4\npi 15 1\n\0 0\n";
    let classic_lists = "2 15 0\n2 15 2\n";
    let classic_details = "2\n4\npi 15 1\n\0 0\n0\nhead 0 0\nU 0\n";
    let current = format!("{lists}{details}");
    assert_eq!(original.matches(&current).count(), 1);
    for mixed in [
        format!("{classic_lists}{details}"),
        format!("{lists}{classic_details}"),
        format!("2 15 0\n2 15 1\n{classic_details}"),
    ] {
        fs::write(&file, original.replace(&current, &mixed)).unwrap();
        let result = Simulation::import_cpp_with_rng(&model, &file, cut.join("rng_state"));
        assert!(matches!(result, Err(e) if e.contains("binary reaction mismatch")));
    }
    let classic = format!("{classic_lists}{classic_details}");
    fs::write(&file, original.replace(&current, &classic)).unwrap();
    let tail = resume(&model, &cut, &tmp.0.join("tail"), 10);
    assert_eq!(tail.particle_states().next().unwrap().1, [1]);
}

fn cascade_case(label: Option<&str>) -> Temp {
    let tmp = terminal_case("syn", label);
    tmp.replace(
        "short.inp",
        "alt(pi) + pip2(head~U)",
        "alt(pi) + pip2(head~P)",
    );
    tmp
}

#[test]
fn plane_conversion_paths_must_be_reachable_and_unambiguous() {
    let tmp = cascade_case(Some("otherQ"));
    assert!(Model::load(tmp.input()).is_ok());
    tmp.replace("pip2.mol", "head~U~P~Q", "head~U~P~Q~R");
    tmp.replace(
        "short.inp",
        "alt(pi) + pip2(head~P)",
        "alt(pi) + pip2(head~R)",
    );
    assert!(Model::load(tmp.input()).is_err());
    tmp.replace(
        "short.inp",
        "alt(pi) + pip2(head~R)",
        "alt(pi) + pip2(head~P)",
    );
    tmp.replace(
        "short.inp",
        "syn(pi) + pip2(head~U)",
        "syn(pi) + pip2(head~Q)",
    );
    assert!(Model::load(tmp.input()).is_err());
    tmp.replace(
        "short.inp",
        "syn(pi) + pip2(head~Q)",
        "syn(pi) + pip2(head~U)",
    );
    tmp.replace(
        "short.inp",
        "alt(pi) + pip2(head~Q)",
        "alt(pi) + pip2(head~P)",
    );
    assert!(Model::load(tmp.input()).is_err());
}

fn cascade_contacts(tmp: &Temp) {
    // Place the second catalyst at the predicted position of the point
    // on the next step, using its free move in a distant trial.
    let model = load(tmp, &[]);
    let coordinates = tmp.0.join("coords");
    let trial = tmp.0.join("trial");
    let mut sim = Simulation::with_coordinates(&model, 123, &coordinates).unwrap();
    sim.run_to_with_cpp(1, &trial).unwrap();
    let xyz = fs::read_to_string(trial.join("final_coords.xyz")).unwrap();
    let values: Vec<Vec<f64>> = xyz
        .lines()
        .skip(2)
        .map(|line| {
            line.split_whitespace()
                .skip(1)
                .map(|n| n.parse().unwrap())
                .collect()
        })
        .collect();
    assert_eq!(values.len(), 19);
    let mut center = [107., 75., 30.];
    for (d, x) in center.iter_mut().enumerate() {
        *x += values[1][d] - values[18][d];
    }
    center[2] += 1.005;
    let [x, y, z] = center;
    tmp.replace(
        "coords",
        " 107.000  75.000  30.000",
        &format!("{x:8.3}{y:8.3}{z:8.3}"),
    );
}

#[test]
fn two_catalysts_act_on_consecutive_steps_and_both_counts_survive() {
    for label in [Some("otherQ"), Some("pip2P"), None] {
        let tmp = cascade_case(label);
        cascade_contacts(&tmp);
        let model = load(&tmp, &[]);
        let first = start(&tmp, 1);
        assert_eq!(last_label(&first, "pip2P"), 1);
        let second = tmp.0.join("second");
        let run = resume(&model, &first, &second, 2);
        assert_eq!(run.particle_states().next().unwrap().1, [2]);
        let tail = tmp.0.join("tail");
        let done = resume(&model, &second, &tail, 10);
        assert_eq!(done.particle_states().next().unwrap().1, [2]);
        assert_eq!(
            last_label(&tail, "pip2P"),
            if label == Some("pip2P") { 2 } else { 1 }
        );
        if label == Some("otherQ") {
            assert_eq!(last_label(&tail, "otherQ"), 1);
        }
        let direct = resume(&model, &first, &tmp.0.join("direct"), 10);
        assert!(direct.snapshot() == done.snapshot());
        let hold = write(
            &tmp,
            "hold",
            "alt(pi) + pip2(head~P) -> alt(pi) + pip2(head~Q)\nonRate3Dka = 0",
        );
        let paused = load(&tmp, &[&hold]);
        let unchanged = resume(&paused, &first, &tmp.0.join("paused"), 2);
        assert_eq!(unchanged.particle_states().next().unwrap().1, [1]);
    }
}

#[test]
fn serial_plane_pose_keeps_the_absolute_sites_at_both_encounters() {
    // The original C++ step-one and step-two coordinates are recorded
    // at 17-digit precision in reports/9mr/poses.tsv (#359).
    for (seed, syn, alt, expected) in [
        (
            17,
            "  -0.465   0.148-245.884",
            "   1.330   3.166-246.834",
            [
                [0.34038026437389096, -0.4445770705372108],
                [-0.38295630932470537, 0.8679919862909921],
            ],
        ),
        (
            832,
            "  -0.208   0.419-245.818",
            "   1.357   2.519-245.414",
            [
                [0.692345113854896, -0.015886828230508496],
                [-0.03847343317339835, 0.4782893632645535],
            ],
        ),
    ] {
        let tmp = cascade_case(Some("otherP"));
        tmp.replace("coords", "  -0.471   0.132-245.891", syn);
        tmp.replace("coords", " 107.000  75.000  30.000", alt);
        let model = load(&tmp, &[]);
        let mut sim = Simulation::with_coordinates(&model, seed, tmp.0.join("coords")).unwrap();
        for (index, xy) in expected.into_iter().enumerate() {
            sim.step().unwrap();
            assert_eq!(sim.particle_states().next().unwrap().1, [index + 1]);
            let (_, center) = sim.particle_centers().next().unwrap();
            for (actual, wanted) in center[..2].iter().zip(xy) {
                assert!(
                    (actual - wanted).abs() < 1e-10,
                    "{seed} {index} {actual} {wanted}"
                );
            }
        }
    }
}

#[test]
fn plane_paths_can_branch_and_rejoin_after_an_addition() {
    let tmp = state_plane::prepare("switch");
    tmp.replace("pip2.mol", "head~U~P", "head~U~P~Q~R");
    let add = add_catalysts(&tmp, &[("alt", "aQ"), ("next", "bR")]);
    for (name, target) in [("alt", "Q"), ("next", "R")] {
        tmp.replace(
            "alt.add",
            &CHANGE.replace("syn(", &format!("{name}(")),
            &format!("{name}(pi) + pip2(head~P) -> {name}(pi) + pip2(head~{target})"),
        );
    }
    let cut = start(&tmp, 1);
    let model = load(&tmp, &[&add]);
    let save = tmp.0.join("branch");
    let sim = resume(&model, &cut, &save, 1);
    assert_eq!(sim.particle_states().next().unwrap().1, [1]);
    assert_eq!(last_label(&save, "pip2P"), 1);
    assert_eq!(last_label(&save, "aQ"), 0);
    assert_eq!(last_label(&save, "bR"), 0);
    tmp.replace(
        "alt.add",
        "next(pi) + pip2(head~P) -> next(pi) + pip2(head~R)",
        "next(pi) + pip2(head~U) -> next(pi) + pip2(head~Q)",
    );
    let joined = load(&tmp, &[&add]);
    let merged = tmp.0.join("merge");
    let sim = resume(&joined, &cut, &merged, 1);
    assert_eq!(sim.particle_states().next().unwrap().1, [1]);
    assert_eq!(last_label(&merged, "pip2P"), 1);
    assert_eq!(last_label(&merged, "aQ"), 0);
    assert_eq!(last_label(&merged, "bR"), 0);
}

fn one_catalyst_path(label: Option<&str>, plane_first: bool) -> Temp {
    let tmp = state_plane::prepare("switch");
    tmp.replace("pip2.mol", "head~U~P", "head~U~P~Q");
    let original = fs::read_to_string(tmp.input()).unwrap();
    let (before, tail) = original.split_once("### SYN - AP2 ###").unwrap();
    let (_, template) = before.split_once("### SYN - PIP2 ###").unwrap();
    let second = if plane_first {
        "pip2(head~P) + syn(pi) -> pip2(head~Q) + syn(pi)"
    } else {
        "syn(pi) + pip2(head~P) -> syn(pi) + pip2(head~Q)"
    };
    let rule = template.replace(CHANGE, second).replace(
        "observeLabel = pip2P",
        &label.map_or_else(String::new, |s| format!("observeLabel = {s}")),
    );
    fs::write(
        tmp.input(),
        format!("{before}{rule}### SYN - AP2 ###{tail}"),
    )
    .unwrap();
    tmp
}

#[test]
fn a_resident_catalyst_can_gain_a_second_conversion() {
    let tmp = state_plane::prepare("switch");
    tmp.replace("pip2.mol", "head~U~P", "head~U~P~Q");
    let text = fs::read_to_string(tmp.input()).unwrap();
    let (_, tail) = text.split_once("### SYN - PIP2 ###").unwrap();
    let (first, _) = tail.split_once("### SYN - AP2 ###").unwrap();
    let second = "syn(pi) + pip2(head~P) -> syn(pi) + pip2(head~Q)";
    let branch = first
        .replace(CHANGE, second)
        .replace("observeLabel = pip2P", "observeLabel = next");
    let add = write(&tmp, "next.add", &branch);
    let hold = write(&tmp, "hold", &format!("{second}\nonRate3Dka = 0"));
    let go = write(&tmp, "go", &format!("{second}\nonRate3Dka = 1e7"));
    let cut = start(&tmp, 1);
    assert_eq!(last_label(&cut, "pip2P"), 1);
    let added = load(&tmp, &[&add]);
    let immediate = tmp.0.join("immediate");
    let held = resume(&added, &cut, &immediate, 1);
    assert_eq!(held.population(), 4);
    assert_eq!(held.particle_states().next().unwrap().1, [1]);
    assert_eq!(last_label(&immediate, "pip2P"), 1);
    assert_eq!(last_label(&immediate, "next"), 0);
    assert_eq!(
        fs::read(cut.join("rng_state")).unwrap(),
        fs::read(immediate.join("rng_state")).unwrap()
    );
    let stopped = tmp.0.join("stopped");
    let paused = load(&tmp, &[&add, &hold]);
    resume(&paused, &immediate, &stopped, 1);
    let inactive = resume(&paused, &stopped, &tmp.0.join("inactive"), 2);
    assert_eq!(inactive.particle_states().next().unwrap().1, [1]);
    let model = load(&tmp, &[&add, &hold, &go]);
    let end = tmp.0.join("end");
    let active = resume(&model, &stopped, &end, 2);
    assert_eq!(active.particle_states().next().unwrap().1, [2]);
    assert_eq!(last_label(&end, "pip2P"), 1);
    assert_eq!(last_label(&end, "next"), 1);
    let mut direct = Simulation::restore(&model, cut.join("restart.rsdat")).unwrap();
    direct.step().unwrap();
    assert!(direct.snapshot() == active.snapshot());
    assert!(Model::load_with_additions(tmp.input(), &[&add, &add]).is_err());
}

#[test]
fn one_catalyst_can_convert_two_successive_substrates() {
    for (label, plane_first) in [
        (Some("another"), false),
        (Some("pip2P"), true),
        (None, false),
    ] {
        let tmp = one_catalyst_path(label, plane_first);
        let expr = if plane_first {
            "pip2(head~P) + syn(pi) -> pip2(head~Q) + syn(pi)"
        } else {
            "syn(pi) + pip2(head~P) -> syn(pi) + pip2(head~Q)"
        };
        let hold = write(&tmp, "pause", &format!("{expr}\nonRate3Dka = 0"));
        let go = write(&tmp, "go", &format!("{expr}\nonRate3Dka = 1e7"));
        let cut = start(&tmp, 1);
        // The original trajectory remains in P after the first encounter.
        // A disabled second channel retires that contact before resuming.
        let original = load(&tmp, &[]);
        let unedited = resume(&original, &cut, &tmp.0.join("unedited"), 10);
        assert_eq!(unedited.particle_states().next().unwrap().1, [1]);
        let model = load(&tmp, &[&hold, &go]);
        let ambiguous =
            Simulation::import_cpp_with_rng(&model, cut.join("restart.dat"), cut.join("rng_state"));
        assert!(matches!(ambiguous, Err(e) if e.contains("--cpp-stage")));
        assert_eq!(last_label(&cut, "pip2P"), 1);
        let stopped = tmp.0.join("stopped");
        let paused = load(&tmp, &[&hold]);
        resume(&paused, &cut, &stopped, 1);
        let next = tmp.0.join("next");
        let run = resume(&model, &stopped, &next, 2);
        assert_eq!(run.particle_states().next().unwrap().1, [2]);
        assert_eq!(run.association_count(), 0);
        let end = tmp.0.join("done");
        let full = resume(&model, &next, &end, 10);
        assert_eq!(
            last_label(&end, "pip2P"),
            if label == Some("pip2P") { 2 } else { 1 }
        );
        if label == Some("another") {
            assert_eq!(last_label(&end, "another"), 1);
        }
        let mut direct = Simulation::restore(&model, cut.join("restart.rsdat")).unwrap();
        direct.run_to_with_cpp(10, tmp.0.join("direct")).unwrap();
        assert!(direct.snapshot() == full.snapshot());
    }
}

#[test]
fn a_rate_edit_can_hold_just_the_second_conversion_on_one_catalyst() {
    let tmp = one_catalyst_path(Some("another"), false);
    let hold = write(
        &tmp,
        "hold",
        "syn(pi) + pip2(head~P) -> syn(pi) + pip2(head~Q)\nonRate3Dka = 0",
    );
    let cut = start(&tmp, 1);
    let model = load(&tmp, &[&hold]);
    let out = tmp.0.join("held");
    let held = resume(&model, &cut, &out, 3);
    assert_eq!(held.particle_states().next().unwrap().1, [1]);
    assert_eq!(last_label(&out, "another"), 0);
    assert_eq!(last_label(&out, "pip2P"), 1);
}

#[test]
fn one_catalyst_site_requires_distinct_sources_even_in_reverse_order() {
    for plane_first in [false, true] {
        let tmp = one_catalyst_path(Some("another"), plane_first);
        let source = if plane_first {
            "pip2(head~P) + syn(pi)"
        } else {
            "syn(pi) + pip2(head~P) ->"
        };
        tmp.replace("short.inp", source, &source.replace("head~P", "head~U"));
        assert!(
            matches!(Model::load(tmp.input()), Err(e) if e.contains("distinct explicit surface reactions"))
        );
    }
}

#[test]
fn changing_substrate_keeps_the_probability_from_the_previous_reaction() {
    for (rate, state) in [(10, 2), (10000, 1)] {
        let tmp = one_catalyst_path(Some("another"), false);
        let original = fs::read_to_string(tmp.input()).unwrap();
        let expr = "syn(pi) + pip2(head~P) -> syn(pi) + pip2(head~Q)";
        let (before, rule) = original.split_once(expr).unwrap();
        let rule = rule.replacen("10000000", &rate.to_string(), 1);
        fs::write(tmp.input(), format!("{before}{expr}{rule}")).unwrap();
        let model = load(&tmp, &[]);
        let cut = start(&tmp, 1);
        let text = fs::read_to_string(cut.join("restart.rsdat")).unwrap();
        let words: Vec<_> = text.split_whitespace().collect();
        assert_eq!(words[1], "44");
        assert_eq!(words[4..6], ["50", "19"]);
        let tail = resume(&model, &cut, &tmp.0.join("tail"), 10);
        assert_eq!(tail.particle_states().next().unwrap().1, [state]);
        let mut direct = Simulation::with_coordinates(&model, 123, tmp.0.join("coords")).unwrap();
        direct.run_to_with_cpp(10, tmp.0.join("full")).unwrap();
        assert!(tail.snapshot() == direct.snapshot());
    }
}

fn state_anchors(case: &str, states: &str) -> Temp {
    let tmp = state_plane::prepare(case);
    let text = fs::read_to_string(tmp.input()).unwrap();
    let begin = text.find(&ANCHOR.replace("head", "head~U")).unwrap();
    let end = text[begin..].find("#### AP2").unwrap() + begin;
    let row = &text[begin..end];
    let blocks = states
        .chars()
        .map(|s| {
            row.replace("head~U", &format!("head~{s}"))
                .replace("ap2Mem", &format!("attach{s}"))
        })
        .collect::<String>();
    fs::write(
        tmp.input(),
        format!("{}{}{}", &text[..begin], blocks, &text[end..]),
    )
    .unwrap();
    tmp
}

#[test]
fn a_converted_site_anchor_cannot_capture_an_initial_point() {
    let tmp = state_anchors("plane", "P");
    let parent = start(&tmp, 0);
    let model = load(&tmp, &[]);
    let dir = tmp.0.join("unconverted");
    let sim = resume(&model, &parent, &dir, 1);
    assert_eq!(sim.links().count(), 0);
    assert_eq!(sim.particle_states().next().unwrap().1, [0]);
    assert_eq!(last_label(&dir, "attachP"), 0);
}

#[test]
fn state_specific_anchors_keep_their_own_reverse_rate_and_label() {
    for order in ["UP", "PU"] {
        let tmp = state_anchors("plane", order);
        let parent = start(&tmp, 0);
        let original = load(&tmp, &[]);
        let dir = tmp.0.join("held");
        let sim = resume(&original, &parent, &dir, 1);
        assert_eq!(sim.links().count(), 1);
        assert_eq!(last_label(&dir, "attachU"), 1);
        assert_eq!(last_label(&dir, "attachP"), 0);
        let off = |state| {
            format!(
                "{}\nonRate3Dka = 0\noffRatekb = 1e9",
                ANCHOR.replace("head", &format!("head~{state}"))
            )
        };
        let other = write(&tmp, "other", &off('P'));
        let current = write(&tmp, "current", &off('U'));
        let edit = load(&tmp, &[&other]);
        let cut = tmp.0.join("cut");
        assert_eq!(resume(&edit, &dir, &cut, 2).links().count(), 1);
        let changed = load(&tmp, &[&other, &current]);
        let tail = tmp.0.join("tail");
        let free = resume(&changed, &cut, &tail, 3);
        assert_eq!(free.links().count(), 0);
        assert_eq!(free.particle_states().next().unwrap().1, [0]);
        assert_eq!(last_label(&tail, "attachU"), 0);
        assert_eq!(last_label(&tail, "attachP"), 0);
    }
}

#[test]
fn anchor_variants_need_distinct_plane_states_and_a_common_attachment_site() {
    for states in ["UU", "PP", "UPP"] {
        assert!(Model::load(state_anchors("plane", states).input()).is_err());
    }
    let tmp = state_anchors("plane", "UP");
    let text = fs::read_to_string(tmp.input()).unwrap();
    fs::write(tmp.input(), text.replacen("m2muh", "sy", 2)).unwrap();
    assert!(Model::load(tmp.input()).is_err());
}

#[test]
fn explicit_displacement_bins_keep_serial_order_through_native_and_rate_cuts() {
    // The restart lists 2D, 3D, mixed, span. Pair output starts with span.
    for (tmp, observed) in [
        (state_plane::prepare("switch"), false),
        (one_catalyst_path(Some("second"), false), true),
    ] {
        let parent = start(&tmp, 1);
        let model = load(&tmp, &[]);
        let file = parent.join("restart.dat");
        let rng = parent.join("rng_state");
        let raw = fs::read_to_string(&file).unwrap();
        let (header, rest) = raw.split_once("#counterArrays.NLoops .nCancels\n").unwrap();
        let (_, rest) = rest.split_once('\n').unwrap();
        let rewrite = |fields: &str| {
            fs::write(
                &file,
                format!("{header}#counterArrays.NLoops .nCancels\n{fields}\n{rest}"),
            )
            .unwrap();
        };
        for bad in [
            "0 0 0 -1 0 0 0 0 20",
            "0 0 0 0 0 5 0 0 20",
            "0 0 0 0 0 2147483648 0 0 20",
        ] {
            rewrite(bad);
            assert!(Simulation::import_cpp_with_rng(&model, &file, &rng).is_err());
        }
        rewrite("0 0 0 1 2 3 0 0 20");
        let mut sim = Simulation::import_cpp_with_rng(&model, &file, &rng).unwrap();
        let text = sim.snapshot();
        if observed {
            assert!(text.starts_with("NERDSS-RS 44 "));
            assert_eq!(text.split_whitespace().nth(4), Some("51"));
        } else {
            assert!(text.starts_with("NERDSS-RS 51 "));
        }
        let saved = tmp.0.join("converted");
        sim.run_to_with_cpp(1, &saved).unwrap();
        let serialized = fs::read_to_string(saved.join("restart.dat")).unwrap();
        assert!(serialized.contains("#counterArrays.NLoops .nCancels\n0 0 0 1 2 3 0 0 20\n"));
        let restored = Simulation::restore(&model, saved.join("restart.rsdat")).unwrap();
        assert!(restored.snapshot() == text);
        let off = write(&tmp, "off", &format!("{CHANGE}\nonRate3Dka = 0"));
        let changed = load(&tmp, &[&off]);
        let tail = tmp.0.join("tail");
        resume(&changed, &saved, &tail, 2);
        let counts = fs::read_to_string(tail.join("bound_pair_time.dat")).unwrap();
        assert!(
            counts.lines().last().unwrap().ends_with("\t0\t1\t2\t3\t0"),
            "{counts}"
        );
    }
}

#[test]
fn releasing_the_converted_anchor_restores_the_product_without_recounting_it() {
    for order in ["UP", "PU"] {
        let tmp = state_anchors("switch", order);
        let anchor = |s| ANCHOR.replace("head", &format!("head~{s}"));
        let mut input = fs::read_to_string(tmp.input()).unwrap();
        for (state, rate) in [('U', "0"), ('P', "1e7")] {
            let key = anchor(state);
            let (before, after) = input.split_once(&key).unwrap();
            let changed = after.replacen("onRate3Dka = 10\n", &format!("onRate3Dka = {rate}\n"), 1);
            assert_ne!(after, changed);
            input = format!("{before}{key}{changed}");
        }
        fs::write(tmp.input(), input).unwrap();
        // 9nr, D = 1, upward approach. Conversion at step one puts
        // the new state close enough to capture its partner at two.
        let path = tmp.0.join("ap2.mol");
        let ap = fs::read_to_string(&path)
            .unwrap()
            .replace("[25.0,25.0,25.0]", "[1,1,1]")
            .replace("[0.5,0.5,0.5]", "[0.0001,0.0001,0.0001]");
        fs::write(path, ap).unwrap();
        let path = tmp.0.join("coords");
        let supplied = fs::read_to_string(&path)
            .unwrap()
            .replace(" -60.000   0.000   0.000", "   0.886   1.866-245.698");
        fs::write(path, supplied).unwrap();
        let parent = start(&tmp, 1);
        let initial = load(&tmp, &[]);
        let held = tmp.0.join("held");
        let bonded = resume(&initial, &parent, &held, 2);
        assert_eq!(bonded.links().count(), 1);
        assert_eq!(last_label(&held, "attachP"), 1);
        let off = |state| format!("{}\nonRate3Dka = 0\noffRatekb = 1e9", anchor(state));
        let u = write(&tmp, "release_u", &off('U'));
        let p = write(&tmp, "release_p", &off('P'));
        let untouched = load(&tmp, &[&u]);
        let retained = tmp.0.join("retained");
        let still = resume(&untouched, &held, &retained, 3);
        assert_eq!(still.links().count(), 1);
        let changed = load(&tmp, &[&u, &p]);
        let tail = tmp.0.join("released");
        let free = resume(&changed, &retained, &tail, 4);
        assert_eq!(free.links().count(), 0);
        assert_eq!(free.particle_states().next().unwrap().1, [1]);
        for out in [&parent, &held, &retained, &tail] {
            assert_eq!(last_label(out, "pip2P"), 1);
            assert_eq!(last_label(out, "attachU"), 0);
        }
        assert_eq!(last_label(&retained, "attachP"), 1);
        assert_eq!(last_label(&tail, "attachP"), 0);
    }
}

#[test]
fn initially_active_anchors_dont_count_a_conversion() {
    for order in ["UP", "PU"] {
        let tmp = state_anchors("plane", order);
        tmp.replace("short.inp", "pip2 : 1", "pip2 : 1(head~P)");
        let model = load(&tmp, &[]);
        let initial = start(&tmp, 0);
        let bound = tmp.0.join("bound");
        let sim = resume(&model, &initial, &bound, 1);
        assert_eq!(sim.links().count(), 1);
        assert_eq!(sim.particle_states().next().unwrap().1, [1]);
        assert_eq!(last_label(&bound, "attachP"), 1);
        assert_eq!(last_label(&bound, "attachU"), 0);
        assert_eq!(last_label(&bound, "pip2P"), 0);
        let end = tmp.0.join("end");
        resume(&model, &bound, &end, 10);
        assert_eq!(last_label(&end, "pip2P"), 0);
    }
}

#[test]
fn starting_on_an_intermediate_state_credits_only_the_later_step() {
    for first in [false, true] {
        let tmp = one_catalyst_path(Some("otherQ"), first);
        tmp.replace("short.inp", "pip2 : 1", "pip2 : 1(head~P)");
        let model = load(&tmp, &[]);
        let initial = start(&tmp, 0);
        let done = tmp.0.join("done");
        let sim = resume(&model, &initial, &done, 1);
        assert_eq!(sim.particle_states().next().unwrap().1, [2]);
        assert_eq!(last_label(&done, "pip2P"), 0);
        assert_eq!(last_label(&done, "otherQ"), 1);
        let end = tmp.0.join("end");
        resume(&model, &done, &end, 10);
        assert_eq!(last_label(&end, "otherQ"), 1);
    }
}

#[test]
fn mixed_plane_origins_keep_the_declared_id_order_through_both_writers() {
    let tmp = one_catalyst_path(Some("otherQ"), false);
    tmp.replace(
        "short.inp",
        "pip2 : 1",
        "pip2 : 2(head~P),2(head~U),1(head~Q)",
    );
    let model = load(&tmp, &[]);
    let mut sim = Simulation::new(&model, 123).unwrap();
    let labels = |sim: &Simulation<'_>| {
        sim.particle_states()
            .take(5)
            .map(|(_, state)| state[0])
            .collect::<Vec<_>>()
    };
    assert_eq!(labels(&sim), [1, 1, 0, 0, 2]);
    let initial = tmp.0.join("initial");
    sim.run_to_with_cpp(0, &initial).unwrap();
    let end = tmp.0.join("end");
    let continued = resume(&model, &initial, &end, 10);
    sim.run_to_with_cpp(10, tmp.0.join("direct")).unwrap();
    assert!(continued.snapshot() == sim.snapshot());
    let states = labels(&continued);
    assert_eq!(
        last_label(&end, "pip2P"),
        states[2..4].iter().filter(|&&v| v > 0).count() as i64
    );
    assert_eq!(
        last_label(&end, "otherQ"),
        states[..4].iter().filter(|&&v| v == 2).count() as i64
    );
}

#[test]
fn a_disjoint_plane_path_requires_a_populated_substrate() {
    let tmp = cascade_case(Some("otherQ"));
    tmp.replace("pip2.mol", "head~U~P~Q", "head~U~P~Q~R");
    tmp.replace(
        "short.inp",
        "alt(pi) + pip2(head~P)",
        "alt(pi) + pip2(head~R)",
    );
    assert!(Model::load(tmp.input()).is_err());
    tmp.replace("short.inp", "pip2 : 1", "pip2 : 1(head~U),1(head~R)");
    let model = load(&tmp, &[]);
    let mut sim = Simulation::new(&model, 123).unwrap();
    let initial = tmp.0.join("initial");
    sim.run_to_with_cpp(0, &initial).unwrap();
    let end = tmp.0.join("end");
    resume(&model, &initial, &end, 10);
}

#[test]
fn the_first_declared_state_can_be_a_conversion_product() {
    for (states, p, q) in [("P~U~Q", 0, 2), ("Q~P~U", 1, 0)] {
        let tmp = one_catalyst_path(Some("otherQ"), false);
        tmp.replace("pip2.mol", "head~U~P~Q", &format!("head~{states}"));
        tmp.replace("short.inp", "pip2 : 1", "pip2 : 1(head~U)");
        let change = "syn(pi) + pip2(head~P) -> syn(pi) + pip2(head~Q)";
        let hold = write(&tmp, "pause", &format!("{change}\nonRate3Dka = 0"));
        let go = write(&tmp, "go", &format!("{change}\nonRate3Dka = 1e7"));
        let cut = start(&tmp, 1);
        let paused = load(&tmp, &[&hold]);
        let stopped = tmp.0.join("stopped");
        let mid = resume(&paused, &cut, &stopped, 1);
        assert_eq!(mid.particle_states().next().unwrap().1, [p]);
        assert_eq!(last_label(&stopped, "pip2P"), 1);
        assert_eq!(last_label(&stopped, "otherQ"), 0);
        let model = load(&tmp, &[&hold, &go]);
        let second = tmp.0.join("second");
        let converted = resume(&model, &stopped, &second, 2);
        assert_eq!(converted.particle_states().next().unwrap().1, [q]);
        let end = tmp.0.join("done");
        resume(&model, &second, &end, 10);
        assert_eq!(last_label(&end, "pip2P"), 1);
        assert_eq!(last_label(&end, "otherQ"), 1);
    }
}

fn cycle_case(label: Option<&str>) -> Temp {
    let tmp = cascade_case(label);
    tmp.replace(
        "short.inp",
        "-> alt(pi) + pip2(head~Q)",
        "-> alt(pi) + pip2(head~U)",
    );
    cascade_contacts(&tmp);
    tmp
}

#[test]
fn a_return_to_the_initial_plane_state_credits_both_changes() {
    for label in [Some("back"), Some("pip2P"), None] {
        let tmp = cycle_case(label);
        let model = load(&tmp, &[]);
        let first = start(&tmp, 1);
        let second = tmp.0.join("second");
        let run = resume(&model, &first, &second, 2);
        assert_eq!(run.particle_states().next().unwrap().1, [0]);
        assert_eq!(run.association_count(), 0);
        assert_eq!(
            last_label(&second, "pip2P"),
            if label == Some("pip2P") { 2 } else { 1 }
        );
        if label == Some("back") {
            assert_eq!(last_label(&second, "back"), 1);
        }
        let tail = resume(&model, &second, &tmp.0.join("tail"), 10);
        let direct = resume(&model, &first, &tmp.0.join("direct"), 10);
        assert!(tail.snapshot() == direct.snapshot());
    }
}

#[test]
fn the_cycle_count_is_limited_by_elapsed_steps_and_label_eligibility() {
    let tmp = cycle_case(Some("back"));
    let model = load(&tmp, &[]);
    let second = start(&tmp, 2);
    let file = second.join("restart.dat");
    let original = fs::read_to_string(&file).unwrap();
    for (there, back) in [(2, 2), (0, 2), (1, 0)] {
        let text = original
            .replace("pip2P 1\n", &format!("pip2P {there}\n"))
            .replace("back 1\n", &format!("back {back}\n"));
        assert_ne!(original, text);
        fs::write(&file, text).unwrap();
        let err = Simulation::import_cpp_with_rng(&model, &file, second.join("rng_state"))
            .err()
            .unwrap();
        assert!(err.contains("plane conversion counts"), "{err}");
    }
}

#[test]
fn one_catalyst_can_resume_a_cycle_after_an_inactive_return_step() {
    let tmp = one_catalyst_path(Some("back"), false);
    tmp.replace(
        "short.inp",
        "-> syn(pi) + pip2(head~Q)",
        "-> syn(pi) + pip2(head~U)",
    );
    let expr = "syn(pi) + pip2(head~P) -> syn(pi) + pip2(head~U)";
    let off = write(&tmp, "hold", &format!("{expr}\nonRate3Dka = 0"));
    let on = write(&tmp, "go", &format!("{expr}\nonRate3Dka = 1e7"));
    let parent = start(&tmp, 1);
    let held = load(&tmp, &[&off]);
    let cut = tmp.0.join("held");
    let initial = resume(&held, &parent, &cut, 1);
    assert_eq!(initial.particle_states().next().unwrap().1, [1]);
    let model = load(&tmp, &[&off, &on]);
    let second = tmp.0.join("second");
    let run = resume(&model, &cut, &second, 2);
    assert_eq!(run.particle_states().next().unwrap().1, [0]);
    assert_eq!(last_label(&second, "pip2P"), 1);
    assert_eq!(last_label(&second, "back"), 1);
    let tail = resume(&model, &second, &tmp.0.join("tail"), 10);
    let mut direct = Simulation::restore(&model, parent.join("restart.rsdat")).unwrap();
    direct.run_to_with_cpp(10, tmp.0.join("direct")).unwrap();
    assert!(direct.snapshot() == tail.snapshot());
}

#[test]
fn a_cycle_with_an_exit_still_requires_a_distinct_history() {
    let tmp = state_plane::prepare("switch");
    tmp.replace("pip2.mol", "head~U~P", "head~U~P~Q");
    let add = add_catalysts(&tmp, &[("alt", "back"), ("third", "exit")]);
    tmp.replace(
        "alt.add",
        &CHANGE.replace("syn(", "alt("),
        "alt(pi) + pip2(head~P) -> alt(pi) + pip2(head~U)",
    );
    tmp.replace(
        "alt.add",
        "-> third(pi) + pip2(head~P)",
        "-> third(pi) + pip2(head~Q)",
    );
    assert!(
        matches!(Model::load_with_add(tmp.input(), add), Err(e) if e.contains("branched plane conversion cycle"))
    );
}

fn converging(first: &str, label: Option<&str>) -> Temp {
    let kind = if first == "U" { "syn" } else { "alt" };
    let tmp = catalysts("switch", kind, label);
    let order = if first == "U" { "Q~P~U" } else { "U~P~Q" };
    tmp.replace("pip2.mol", "head~U~P", &format!("head~{order}"));
    tmp.replace("short.inp", "pip2 : 1", &format!("pip2 : 1(head~{first})"));
    tmp.replace(
        "short.inp",
        "alt(pi) + pip2(head~U)",
        "alt(pi) + pip2(head~Q)",
    );
    tmp
}

#[test]
fn independent_substrates_can_converge_with_distinct_shared_or_silent_channels() {
    for first in ["U", "Q"] {
        for label in [Some("otherP"), Some("pip2P"), None] {
            let tmp = converging(first, label);
            let model = load(&tmp, &[]);
            let parent = start(&tmp, 1);
            let dir = tmp.0.join("tail");
            let run = resume(&model, &parent, &dir, 10);
            assert_eq!(run.particle_states().next().unwrap().1, [1]);
            assert_eq!(
                last_label(&dir, "pip2P"),
                i64::from(first == "U" || label == Some("pip2P"))
            );
            if label == Some("otherP") {
                assert_eq!(last_label(&dir, "otherP"), i64::from(first == "Q"));
            }
            let mut direct =
                Simulation::with_coordinates(&model, 123, tmp.0.join("coords")).unwrap();
            direct.run_to_with_cpp(10, tmp.0.join("direct")).unwrap();
            assert!(run.snapshot() == direct.snapshot());
        }
    }
}

#[test]
fn converging_labels_reject_credit_for_another_start_with_the_same_product() {
    let tmp = converging("Q", Some("otherP"));
    let model = load(&tmp, &[]);
    let parent = start(&tmp, 1);
    let restart = parent.join("restart.dat");
    let data = fs::read_to_string(&restart).unwrap();
    let wrong = data
        .replace("otherP 1\n", "otherP 0\n")
        .replace("pip2P 0\n", "pip2P 1\n");
    assert_ne!(wrong, data);
    fs::write(&restart, wrong).unwrap();
    let rejected = Simulation::import_cpp_with_rng(&model, &restart, parent.join("rng_state"));
    assert!(matches!(rejected, Err(e) if e.contains("plane conversion counts")));
}

#[test]
fn two_populated_roots_and_an_initial_sink_do_not_credit_unvisited_edges() {
    let tmp = converging("Q", Some("otherP"));
    tmp.replace("short.inp", "1(head~Q)", "2(head~Q),2(head~U),1(head~P)");
    let model = load(&tmp, &[]);
    let mut sim = Simulation::new(&model, 123).unwrap();
    let first = tmp.0.join("initial");
    sim.run_to_with_cpp(0, &first).unwrap();
    let end = tmp.0.join("end");
    let run = resume(&model, &first, &end, 10);
    let points: Vec<_> = run.particle_states().take(5).map(|(_, s)| s[0]).collect();
    assert_eq!(points[4], 1);
    for (group, label) in [(&points[..2], "otherP"), (&points[2..4], "pip2P")] {
        assert_eq!(
            last_label(&end, label),
            group.iter().filter(|&&v| v == 1).count() as i64
        );
    }
}

#[test]
fn one_catalyst_recovers_the_incoming_edge_before_a_common_next_conversion() {
    let tmp = one_catalyst_path(Some("afterP"), false);
    tmp.replace("pip2.mol", "head~U~P~Q", "head~U~P~Q~R");
    tmp.replace("short.inp", "pip2 : 1", "pip2 : 1(head~R)");
    let original = fs::read_to_string(tmp.input()).unwrap();
    let before = original.split_once("### SYN - PIP2 ###").unwrap().1;
    let (first, _) = before.split_once("syn(pi) + pip2(head~P) ->").unwrap();
    let conversion = first.replace("head~U", "head~R").replace("pip2P", "fromR");
    tmp.replace(
        "short.inp",
        "### SYN - AP2 ###",
        &format!("{conversion}### SYN - AP2 ###"),
    );
    let step = "syn(pi) + pip2(head~P) -> syn(pi) + pip2(head~Q)";
    let off = write(&tmp, "off", &format!("{step}\nonRate3Dka = 0"));
    let on = write(&tmp, "on", &format!("{step}\nonRate3Dka = 1e7"));
    let parent = start(&tmp, 1);
    let held = load(&tmp, &[&off]);
    let cut = tmp.0.join("held");
    let initial = resume(&held, &parent, &cut, 1);
    assert_eq!(initial.particle_states().next().unwrap().1, [1]);
    let model = load(&tmp, &[&off, &on]);
    let end = tmp.0.join("end");
    let run = resume(&model, &cut, &end, 2);
    assert_eq!(run.particle_states().next().unwrap().1, [2]);
    for (label, n) in [("fromR", 1), ("pip2P", 0), ("afterP", 1)] {
        assert_eq!(last_label(&end, label), n);
    }
}

fn forked_plane(direct: bool, shared: bool, reverse_order: bool) -> Temp {
    let via = if shared { "pip2P" } else { "viaP" };
    let shortcut = if shared { "pip2P" } else { "shortcut" };
    let tmp = if direct {
        terminal_case("alt", Some(shortcut))
    } else {
        let t = cascade_case(Some(via));
        cascade_contacts(&t);
        t
    };
    let text = fs::read_to_string(tmp.input()).unwrap();
    let from = text.find("alt(pi) + pip2(head~").unwrap();
    let to = from + text[from..].find("### SYN - AP2 ###").unwrap();
    let original = &text[from..to];
    let extra = if direct {
        original.replace("head~U", "head~P").replace(shortcut, via)
    } else {
        // Suppress the shortcut so the closer catalyst cannot win the
        // first step. It is still a possible route in the model graph.
        original
            .replace("head~P", "head~U")
            .replace(via, shortcut)
            .replace("onRate3Dka = 10000000", "onRate3Dka = 0")
    };
    let combined = if reverse_order {
        format!("{extra}{original}")
    } else {
        format!("{original}{extra}")
    };
    fs::write(
        tmp.input(),
        format!("{}{combined}{}", &text[..from], &text[to..]),
    )
    .unwrap();
    tmp
}

fn calibrate_shortcut(tmp: &Temp) {
    // #397. Even at rate zero an additional eligible substrate changes
    // the first-step visit list and secondary pose, as in stock. Use
    // the full three-channel input for the local placement probe.
    let model = load(tmp, &[]);
    let coords = tmp.0.join("coords");
    let mut sim = Simulation::with_coordinates(&model, 123, &coords).unwrap();
    let probe = tmp.0.join("local");
    sim.run_to_with_cpp(1, &probe).unwrap();
    let text = fs::read_to_string(probe.join("final_coords.xyz")).unwrap();
    let xyz = |i: usize| -> Vec<f64> {
        text.lines()
            .nth(i + 2)
            .unwrap()
            .split_whitespace()
            .skip(1)
            .map(|v| v.parse().unwrap())
            .collect()
    };
    let (point, tip) = (xyz(1), xyz(18));
    let distance = point
        .iter()
        .zip(&tip)
        .map(|(u, v)| (u - v).powi(2))
        .sum::<f64>()
        .sqrt();
    assert!((distance - 1.63864846).abs() < 1e-5, "{distance}");
    let positions = fs::read_to_string(&coords).unwrap();
    let row = positions.lines().last().unwrap();
    let mut new = row[..30].to_owned();
    for i in 0..3 {
        let start: f64 = row[30 + 8 * i..38 + 8 * i].trim().parse().unwrap();
        let value = start + point[i] - tip[i] + if i == 2 { 1.005 } else { 0. };
        new.push_str(&format!("{value:8.3}"));
    }
    tmp.replace("coords", row, &new);
}

#[test]
fn the_uncalibrated_shortcut_agrees_with_the_stock_intermediate_state() {
    let tmp = forked_plane(false, false, false);
    let model = load(&tmp, &[]);
    let cut = start(&tmp, 1);
    let run = resume(&model, &cut, &tmp.0.join("at-two"), 2);
    assert_eq!(run.particle_states().next().unwrap().1, [1]);
    for (name, expected) in [("pip2P", 1), ("viaP", 0), ("shortcut", 0)] {
        assert_eq!(last_label(&cut, name), expected);
        assert_eq!(last_label(&tmp.0.join("at-two"), name), expected);
    }
}

#[test]
fn the_same_plane_substrate_can_reach_one_product_directly_or_through_a_second_state() {
    for direct in [false, true] {
        for shared in [false, true] {
            for reverse_order in [false, true] {
                let tmp = forked_plane(direct, shared, reverse_order);
                if !direct {
                    calibrate_shortcut(&tmp);
                }
                let model = load(&tmp, &[]);
                let first = start(&tmp, 1);
                let second = tmp.0.join("second");
                let run = resume(&model, &first, &second, 2);
                assert_eq!(run.particle_states().next().unwrap().1, [2]);
                assert_eq!(run.association_count(), 0);
                if shared {
                    assert_eq!(last_label(&second, "pip2P"), if direct { 1 } else { 2 });
                } else {
                    assert_eq!(last_label(&second, "pip2P"), i64::from(!direct));
                    assert_eq!(last_label(&second, "viaP"), i64::from(!direct));
                    assert_eq!(last_label(&second, "shortcut"), i64::from(direct));
                }
                let tail = resume(&model, &second, &tmp.0.join("tail"), 10);
                let full = resume(&model, &first, &tmp.0.join("full"), 10);
                assert!(tail.snapshot() == full.snapshot());
            }
        }
    }
}

#[test]
fn one_step_is_too_early_to_report_both_legs_of_the_plane_detour() {
    let tmp = forked_plane(true, false, false);
    let model = load(&tmp, &[]);
    let first = start(&tmp, 1);
    let file = first.join("restart.dat");
    let original = fs::read_to_string(&file).unwrap();
    let changed = original
        .replace("pip2P 0\n", "pip2P 1\n")
        .replace("viaP 0\n", "viaP 1\n")
        .replace("shortcut 1\n", "shortcut 0\n");
    assert_ne!(original, changed);
    fs::write(&file, changed).unwrap();
    let result = Simulation::import_cpp_with_rng(&model, &file, first.join("rng_state"));
    assert!(matches!(result, Err(e) if e.contains("inconsistent plane conversion counts")));
}

#[test]
fn a_third_plane_route_requires_another_independent_count() {
    let tmp = state_plane::prepare("switch");
    tmp.replace("pip2.mol", "head~U~P", "head~U~P~Q~R");
    let add = add_catalysts(
        &tmp,
        &[
            ("alt", "viaP"),
            ("direct", "shortcut"),
            ("out", "viaR"),
            ("finish", "last"),
        ],
    );
    for (name, start, end) in [
        ("alt", "P", "Q"),
        ("direct", "U", "Q"),
        ("out", "U", "R"),
        ("finish", "R", "Q"),
    ] {
        tmp.replace(
            "alt.add",
            &CHANGE.replace("syn(", &format!("{name}(")),
            &format!("{name}(pi) + pip2(head~{start}) -> {name}(pi) + pip2(head~{end})"),
        );
    }
    let result = Model::load_with_add(tmp.input(), add);
    assert!(matches!(result, Err(e) if e.contains("more than two routes to a plane state")));
}
