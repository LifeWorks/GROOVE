//! Rate replacement on a running rigid assembly.
mod common;
use common::Temp;
use nerdss_rs::{Model, Simulation};
use std::{
    fs,
    path::{Path, PathBuf},
};

const CONTACT: &str = "A(c) + A(q) <-> A(c!1).A(q!1)";
const COORDS: &str = "tests/fixtures/sites/homoTrimer-cycle.txt";

fn rate(tmp: &Temp, name: &str, expr: &str, on: &str, off: &str) -> PathBuf {
    let p = tmp.0.join(name);
    fs::write(&p,format!("start reactions\n    {expr}\n    onRate3Dka = {on}\n    offRatekb = {off}\nend reactions\n")).unwrap();
    p
}

fn load(tmp: &Temp, changes: &[&Path]) -> Model {
    Model::load_with_additions(tmp.input(), changes)
        .unwrap()
        .with_serial_neighbors()
        .unwrap()
}

fn case(wide: bool, sphere: bool, on: &str) -> Temp {
    let tmp = Temp::case("homoTrimer");
    let mut text = include_str!("fixtures/sites/homoTrimer-cycle.inp")
        .replace("10000000.0", on)
        .replace("1000000000.0", "0");
    if wide {
        let mol = tmp.0.join("A.mol");
        fs::write(
            &mol,
            fs::read_to_string(&mol).unwrap() + "\nx 0.15 0.10 0.05\ny -0.1 0.2 -0.2\n",
        )
        .unwrap();
    }
    if sphere {
        text = text.replace(
            "WaterBox = [321.47, 321.47, 321.47]",
            "isSphere = true\n    sphereR = 100",
        );
    }
    fs::write(tmp.input(), text).unwrap();
    tmp
}

#[test]
fn pending_survival_survives_multiple_updates_without_an_intervening_step() {
    for wide in [true, false] {
        for sphere in [false, true] {
            let tmp = case(wide, sphere, "1");
            let parent = load(&tmp, &[]);
            let mut sim = Simulation::with_coordinates(&parent, 123, COORDS).unwrap();
            let first = tmp.0.join("parent");
            sim.run_to_with_cpp(1, &first).unwrap();
            assert_eq!(sim.links().count(), 0);
            let a = rate(&tmp, "middle", CONTACT, "100", "0");
            let b = rate(&tmp, "active", CONTACT, "1e7", "1e9");
            let once = load(&tmp, &[&a]);
            let twice = load(&tmp, &[&a, &b]);
            let file = first.join("restart.rsdat");
            let mut changed = Simulation::restore(&once, &file).unwrap();
            assert!(changed.snapshot().starts_with("NERDSS-RS 39 "));
            let middle = tmp.0.join("cut");
            changed.run_to_with_cpp(1, &middle).unwrap();
            let mut direct = Simulation::restore(&twice, &file).unwrap();
            let mut staged = Simulation::restore(&twice, middle.join("restart.rsdat")).unwrap();
            assert!(direct.snapshot() == staged.snapshot());
            assert!(Simulation::restore(&parent, middle.join("restart.rsdat")).is_err());
            let mut imported = Simulation::import_cpp_with_rng(
                &twice,
                first.join("restart.dat"),
                first.join("rng_state"),
            )
            .unwrap();
            let mut intervening = Simulation::import_cpp_with_rng(
                &twice,
                middle.join("restart.dat"),
                middle.join("rng_state"),
            )
            .unwrap();
            for _ in 1..10 {
                direct.step().unwrap();
                staged.step().unwrap();
                imported.step().unwrap();
                intervening.step().unwrap();
                assert!(!direct.snapshot().starts_with("NERDSS-RS 39 "));
                assert!(direct.snapshot() == staged.snapshot());
                for other in [&imported, &intervening] {
                    assert_eq!(
                        other.links().collect::<Vec<_>>(),
                        direct.links().collect::<Vec<_>>()
                    );
                }
            }
        }
    }
}

#[test]
fn disabling_a_product_keeps_old_bonds_until_the_new_reverse_rate_releases_them() {
    let tmp = case(true, false, "1e7");
    let base = load(&tmp, &[]);
    let mut sim = Simulation::with_coordinates(&base, 123, COORDS).unwrap();
    let first = tmp.0.join("parent");
    sim.run_to_with_cpp(1, &first).unwrap();
    assert_eq!(sim.links().count(), 1);
    let inactive = rate(&tmp, "stop", CONTACT, "0", "0");
    let release = rate(&tmp, "release", CONTACT, "0", "1e9");
    let hold = load(&tmp, &[&inactive]);
    let mut held = Simulation::restore(&hold, first.join("restart.rsdat")).unwrap();
    let second = tmp.0.join("second");
    held.run_to_with_cpp(3, &second).unwrap();
    assert_eq!(held.links().count(), 1);
    let active = load(&tmp, &[&inactive, &release]);
    let mut split = Simulation::restore(&active, second.join("restart.rsdat")).unwrap();
    let mut from = Simulation::import_cpp_with_rng(
        &active,
        second.join("restart.dat"),
        second.join("rng_state"),
    )
    .unwrap();
    for _ in 3..10 {
        split.step().unwrap();
        from.step().unwrap();
        assert_eq!(split.links().count(), 0);
        assert_eq!(from.links().count(), 0);
    }
    let end = tmp.0.join("after");
    split.run_to_with_cpp(10, &end).unwrap();
    Simulation::import_cpp_with_rng(&active, end.join("restart.dat"), end.join("rng_state"))
        .unwrap();
    let stopped = load(&tmp, &[&inactive, &release, &inactive]);
    let mut closed = Simulation::restore(&stopped, end.join("restart.rsdat")).unwrap();
    let out = tmp.0.join("closed");
    closed.run_to_with_cpp(10, &out).unwrap();
    let loaded =
        Simulation::import_cpp_with_rng(&stopped, out.join("restart.dat"), out.join("rng_state"))
            .unwrap();
    assert_eq!((loaded.association_count(), loaded.links().count()), (1, 0));
    // Strip the writer to exercise an original serial table. The same
    // final rates also occur in a prefix where release was impossible.
    let file = out.join("restart.dat");
    let raw = fs::read_to_string(&file).unwrap();
    let (before, rest) = raw.split_once(" BR1 ").unwrap();
    fs::write(
        &file,
        format!("{before}\n{}", rest.split_once('\n').unwrap().1),
    )
    .unwrap();
    let rejected = Simulation::import_cpp_with_rng(&hold, &file, out.join("rng_state"));
    assert!(rejected
        .err()
        .unwrap()
        .contains("impossible cumulative assembly count"));
    Simulation::import_cpp_with_rng(&stopped, file, out.join("rng_state")).unwrap();
}

#[test]
fn disable_then_enable_drops_the_old_encounter_even_without_a_step() {
    let tmp = case(false, false, "1");
    let parent = load(&tmp, &[]);
    let mut sim = Simulation::with_coordinates(&parent, 123, COORDS).unwrap();
    let first = tmp.0.join("parent");
    sim.run_to_with_cpp(1, &first).unwrap();
    let stop = rate(&tmp, "stop", CONTACT, "0", "0");
    let active = rate(&tmp, "reactivate", CONTACT, "1e7", "0");
    let path = first.join("restart.rsdat");
    let no_stop = load(&tmp, &[&active]);
    let untouched = Simulation::restore(&no_stop, &path).unwrap();
    assert!(untouched.snapshot().starts_with("NERDSS-RS 39 "));
    let disabled = load(&tmp, &[&stop]);
    let intermediate = Simulation::restore(&disabled, &path).unwrap();
    let stopped = tmp.0.join("stopped");
    fs::write(&stopped, intermediate.snapshot()).unwrap();
    let back = load(&tmp, &[&stop, &active]);
    let mut direct = Simulation::restore(&back, &path).unwrap();
    let mut staged = Simulation::restore(&back, &stopped).unwrap();
    assert!(direct.snapshot().starts_with("NERDSS-RS 5 "));
    assert!(direct.snapshot() == staged.snapshot());
    for _ in 1..10 {
        direct.step().unwrap();
        staged.step().unwrap();
        assert!(direct.snapshot() == staged.snapshot());
    }
}

#[test]
fn macro_and_intrinsic_edits_preserve_geometry_and_reject_unknown_or_duplicate_rows() {
    let tmp = case(true, true, "1");
    let macro_rate = rate(&tmp, "macro", CONTACT, "100", "1e6");
    tmp.replace("macro", "onRate3Dka", "onRate3DMacro");
    tmp.replace("macro", "offRatekb", "offRateMacro");
    let active = rate(&tmp, "intrinsic", CONTACT, "1e7", "0");
    load(&tmp, &[&active, &macro_rate]);
    let ok = tmp
        .cmd()
        .args([
            "-f",
            "short.inp",
            "-a",
            "macro",
            "-a",
            "intrinsic",
            "--check",
        ])
        .output()
        .unwrap();
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    let row = fs::read_to_string(&active).unwrap();
    for bad in [
        row.replace("A(c", "A(x"),
        row.replace("offRatekb", "offRateMacro"),
        row.replace("end reactions", "sigma = 1\nend reactions"),
        row.replace(
            "end reactions",
            &format!("{CONTACT}\nonRate3Dka=1\noffRatekb=0\nend reactions"),
        ),
    ] {
        fs::write(&active, &bad).unwrap();
        assert!(Model::load_with_add(tmp.input(), &active).is_err(), "{bad}");
    }
}

const AC: &str = "A(a1,a2) + C(c1,c2) <-> A(a1,a2!1).C(c1!1,c2)";
const CB: &str = "C(c1,c2) + B(b1,b2) <-> C(c1,c2!1).B(b1!1,b2)";
const JOIN: &str = "tests/fixtures/trimers/conditional-join.txt";

fn competing(wide: bool) -> Temp {
    let tmp = Temp::case("trimer");
    fs::copy("tests/fixtures/trimers/conditional-join.inp", tmp.input()).unwrap();
    if wide {
        tmp.replace(
            "A.mol",
            "# bonds",
            "x 0.15 0.10 0.05\ny -0.1 0.2 -0.2\n# bonds",
        );
    }
    tmp
}

fn compact_conditions() -> String {
    let text = include_str!("fixtures/trimers/conditional-join.inp");
    let (first, later) = text.split_once("#Trimer reactions").unwrap();
    let mut result = first.to_owned();
    for line in later.lines() {
        let field = line.split_once('=').map(|(name, _)| name.trim());
        if !matches!(
            field,
            Some("norm1" | "norm2" | "sigma" | "assocAngles" | "bindRadSameCom" | "loopCoopFactor")
        ) {
            result.push_str(line);
            result.push('\n');
        }
    }
    assert_eq!(result.matches("sigma =").count(), 3);
    assert_eq!(result.matches("<->").count(), 9);
    result
}

#[test]
fn specific_contact_beats_default_before_and_after_a_rate_edit() {
    let tmp = case(true, false, "0");
    let specific = "A(c,x) + A(q,y) <-> A(c!1,x).A(q!1,y)";
    let text = fs::read_to_string(tmp.input())
        .unwrap()
        .replace("offRatekb = 0", "offRatekb = 1e9")
        .replace(
            "end reactions",
            &format!("{specific}\n    onRate3Dka = 1e7\n    offRatekb = 1e9\nend reactions"),
        );
    fs::write(tmp.input(), &text).unwrap();
    let base = load(&tmp, &[]);
    let mut sim = Simulation::with_coordinates(&base, 17, COORDS).unwrap();
    let cut = tmp.0.join("cut");
    sim.run_to_with_cpp(1, &cut).unwrap();
    assert_eq!(sim.links().count(), 1);
    let stop = rate(&tmp, "off", specific, "0", "1e9");
    let edited = load(&tmp, &[&stop]);
    let mut native = Simulation::restore(&edited, cut.join("restart.rsdat")).unwrap();
    let mut imported =
        Simulation::import_cpp_with_rng(&edited, cut.join("restart.dat"), cut.join("rng_state"))
            .unwrap();
    // The C++ writer emits absolute site coordinates. Check that exact
    // operation at the cut, then compare only the reconstructed offsets
    // numerically. All other payload fields, including MT, must agree.
    for step in 1..=3 {
        let expected = native.snapshot();
        let actual = imported.snapshot();
        let mut a = expected.lines();
        let mut b = actual.lines();
        let layout = |h: &str| h.rsplit_once(' ').unwrap().0.to_owned();
        assert_eq!(layout(a.next().unwrap()), layout(b.next().unwrap()));
        assert_eq!(a.next(), b.next());
        assert_eq!(a.next(), b.next());
        for _ in 0..2 {
            let fields = |line: &str| {
                line.split_whitespace()
                    .map(String::from)
                    .collect::<Vec<_>>()
            };
            let left = fields(a.next().unwrap());
            let right = fields(b.next().unwrap());
            assert_eq!(left[..5], right[..5]);
            assert_eq!(left[17..], right[17..]);
            for j in 5..17 {
                let x: f64 = left[j].parse().unwrap();
                let y: f64 = right[j].parse().unwrap();
                if step == 1 {
                    let center: f64 = left[2 + (j - 5) % 3].parse().unwrap();
                    assert_eq!(y, (center + x) - center);
                }
                assert!((x - y).abs() <= 1e-14, "offset {x} vs {y}");
            }
        }
        assert!(a.eq(b));
        if step == 3 {
            break;
        }
        sim.step().unwrap();
        let n = tmp.0.join(format!("native-{step}"));
        let i = tmp.0.join(format!("import-{step}"));
        native.run_to_with_cpp(step + 1, &n).unwrap();
        imported.run_to_with_cpp(step + 1, &i).unwrap();
        for file in [
            "copy_numbers_time.dat",
            "trajectory.xyz",
            "final_coords.xyz",
            "rng_state",
        ] {
            assert!(
                fs::read(n.join(file)).unwrap() == fs::read(i.join(file)).unwrap(),
                "{file}"
            );
        }
        for (current, dir) in [(&native, n), (&imported, i)] {
            let split = Simulation::restore(&edited, dir.join("restart.rsdat")).unwrap();
            assert!(split.snapshot() == current.snapshot());
            assert_eq!(current.links().count(), 0);
        }
    }
    assert_eq!(sim.links().count(), 1);

    // Exact duplicates still do not define two separate rate channels.
    fs::write(tmp.input(), text.replace(specific, CONTACT)).unwrap();
    assert!(Model::load(tmp.input())
        .unwrap_err()
        .contains("ambiguous site conditions"));
}

#[test]
fn rate_only_conditions_share_the_product_across_partner_order_and_edits() {
    for wide in [false, true] {
        let full = competing(wide);
        let short = competing(wide);
        fs::write(short.input(), compact_conditions()).unwrap();
        for seed in [17, 123] {
            for tmp in [&full, &short] {
                let base = load(tmp, &[]);
                let mut sim = Simulation::with_coordinates(&base, seed, JOIN).unwrap();
                let cut = tmp.0.join(format!("{seed}-cut"));
                sim.run_to_with_cpp(1, &cut).unwrap();
                let a = rate(tmp, "stop-ac", AC, "0", "0");
                let b = rate(tmp, "reopen-ac", AC, "100", "0");
                let model = load(tmp, &[&a, &b]);
                let mut restored = Simulation::restore(&model, cut.join("restart.rsdat")).unwrap();
                let mut exported = Simulation::import_cpp_with_rng(
                    &model,
                    cut.join("restart.dat"),
                    cut.join("rng_state"),
                )
                .unwrap();
                assert!(restored.links().eq(exported.links()));
                // The original input does not set RNGwrite. Request the
                // paired generator explicitly for every comparison (#323).
                for (tag, state) in [
                    ("resumed", &mut restored),
                    ("imported", &mut exported),
                    ("direct", &mut sim),
                ] {
                    state
                        .run_to_with_cpp(10, tmp.0.join(format!("{seed}-{tag}")))
                        .unwrap();
                }
            }
            for suffix in ["cut", "resumed", "imported", "direct"] {
                for name in [
                    "copy_numbers_time.dat",
                    "trajectory.xyz",
                    "final_coords.xyz",
                    "rng_state",
                ] {
                    let path = PathBuf::from(format!("{seed}-{suffix}")).join(name);
                    assert!(
                        fs::read(full.0.join(&path)).unwrap()
                            == fs::read(short.0.join(&path)).unwrap(),
                        "{wide} {seed} {suffix} {name}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_two_site_shorthand_requires_the_same_active_pair_and_complete_rate_fields() {
    let tmp = competing(false);
    let compact = compact_conditions();
    let branch = "A(a1!*,a2) + C(c1) <-> A(a1!*,a2!1).C(c1!1)";
    for (from, to) in [
        (branch, "A(a1!*,a2) + C(c2) <-> A(a1!*,a2!1).C(c2!1)"),
        (branch, &format!("{branch}\n    sigma = 1.0")),
        (branch, &format!("{branch}\n    offRatekb = 1")),
    ] {
        let changed = compact.replacen(from, to, 1);
        assert_ne!(changed, compact);
        fs::write(tmp.input(), changed).unwrap();
        assert!(Model::load(tmp.input()).is_err(), "{to}");
    }
}

#[test]
fn an_appended_binding_condition_can_activate_a_disabled_product() {
    // Reuse the contact in specific_contact_beats_default_before_and_after_a_rate_edit.
    let tmp = case(true, false, "0");
    tmp.replace(
        "short.inp",
        "offRatekb = 0",
        "offRatekb = 1e9\n    observeLabel = hits",
    );
    let specific = "A(c,x) + A(q,y) <-> A(c!1,x).A(q!1,y)";
    let add = rate(&tmp, "on", specific, "1e7", "1e9");
    let stop = rate(&tmp, "off", specific, "0", "1e9");
    let base = load(&tmp, &[]);
    let mut initial = Simulation::with_coordinates(&base, 17, COORDS).unwrap();
    let before = tmp.0.join("before");
    initial.run_to_with_cpp(0, &before).unwrap();
    let active = load(&tmp, &[&add]);
    let cut = tmp.0.join("cut");
    let at_zero = continue_batches(&active, &before, &cut, 0);
    assert_eq!(at_zero.links().count(), 0);
    let after = tmp.0.join("after");
    let bound = continue_batches(&active, &cut, &after, 1);
    assert_eq!(bound.links().count(), 1);
    let disabled = load(&tmp, &[&add, &stop]);
    let free = continue_batches(&disabled, &cut, &tmp.0.join("free"), 1);
    assert_eq!(free.links().count(), 0);
    let reactivated = load(&tmp, &[&add, &stop, &add]);
    let again = tmp.0.join("again");
    let restored = continue_batches(&reactivated, &cut, &again, 1);
    assert!(restored.links().eq(bound.links()));
    compare_added_outputs(&after, &again);
}

#[test]
fn append_a_condition_to_an_existing_product_at_a_competing_join() {
    let tmp = competing(false);
    let condition = "A(a1!*,a2) + C(c1) <-> A(a1!*,a2!1).C(c1!1)";
    let compact = compact_conditions();
    let (base, _) = compact.split_once("#AB + C").unwrap();
    let base = base.replacen("offRatekb = 0", "offRatekb = 0\n    observeLabel = old", 1);
    fs::write(tmp.input(), format!("{base}end reactions\n")).unwrap();
    let parent = load(&tmp, &[]);
    let mut sim = Simulation::with_coordinates(&parent, 123, JOIN).unwrap();
    let start = tmp.0.join("before");
    sim.run_to_with_cpp(1, &start).unwrap();
    assert_eq!(sim.links().count(), 1);
    let add = rate(&tmp, "branch", condition, "1e7", "0");
    let stop = rate(&tmp, "stop", condition, "0", "0");
    let model = load(&tmp, &[&add]);
    let cut = tmp.0.join("cut");
    let held = continue_batches(&model, &start, &cut, 1);
    assert!(held.links().eq(sim.links()));
    assert!(held.typed_centers().eq(sim.typed_centers()));
    assert_eq!(
        fs::read(start.join("rng_state")).unwrap(),
        fs::read(cut.join("rng_state")).unwrap()
    );
    let off = load(&tmp, &[&add, &stop]);
    let paused = continue_batches(&off, &cut, &tmp.0.join("paused"), 3);
    assert_eq!(paused.links().count(), 1);
    let resumed = load(&tmp, &[&add, &stop, &add]);
    let active = tmp.0.join("active");
    let direct = continue_batches(&model, &start, &active, 3);
    let after = tmp.0.join("after");
    let staged = continue_batches(&resumed, &cut, &after, 3);
    // Stock 367652 keeps only A-B through step ten, both with the
    // condition present initially and with it added at step one.
    assert!(direct.links().eq(sim.links()));
    assert!(staged.links().eq(direct.links()));
    compare_added_outputs(&active, &after);

    // The original free A-C rate is the only eligible one before A-B
    // binds. The extra condition can be present from the start here.
    let full = tmp.0.join("full.inp");
    let branch = fs::read_to_string(&add).unwrap();
    fs::write(
        &full,
        format!("{base}{}", branch.strip_prefix("start reactions").unwrap()),
    )
    .unwrap();
    let original = Model::load(full).unwrap().with_serial_neighbors().unwrap();
    let mut reference = Simulation::with_coordinates(&original, 123, JOIN).unwrap();
    reference
        .run_to_with_cpp(1, tmp.0.join("original"))
        .unwrap();
    let unchanged = tmp.0.join("unchanged");
    reference.run_to_with_cpp(3, &unchanged).unwrap();
    assert!(reference.links().eq(direct.links()));
    compare_added_outputs(&active, &unchanged);

    // A batch can introduce both a template and the condition. The
    // pending A-C contact still belongs to the original writer.
    let new_body = fs::read_to_string(append_body(&tmp, "D")).unwrap();
    let copies = new_body.split_once("start reactions").unwrap().0;
    let both = tmp.0.join("both.add");
    fs::write(&both, format!("{copies}{branch}")).unwrap();
    let combined = load(&tmp, &[&both]);
    let mid = tmp.0.join("mid");
    let saved = continue_batches(&combined, &start, &mid, 1);
    assert!(saved.links().eq(sim.links()));
    assert_eq!(saved.population(), 6);
    let joint = tmp.0.join("joint");
    let direct = continue_batches(&combined, &start, &joint, 3);
    let tail = tmp.0.join("tail");
    let reread = continue_batches(&combined, &mid, &tail, 3);
    assert!(direct.snapshot() == reread.snapshot());
    compare_added_outputs(&joint, &tail);
    let only = tmp.0.join("only.add");
    fs::write(&only, copies).unwrap();
    let separate = load(&tmp, &[&add, &only]);
    let control = tmp.0.join("control");
    let split = continue_batches(&separate, &start, &control, 3);
    assert!(split.links().eq(direct.links()));
    compare_added_outputs(&control, &joint);

    for invalid in [
        rate(&tmp, "inconsistent", condition, "1e7", "3"),
        rate(
            &tmp,
            "other",
            "A(a1) + C(c2) <-> A(a1!1).C(c2!1)",
            "1e7",
            "0",
        ),
        rate(
            &tmp,
            "duplicate",
            "C(c1,c2) + A(a1,a2) <-> C(c1!1,c2).A(a1,a2!1)",
            "1",
            "0",
        ),
    ] {
        assert!(Model::load_with_add(tmp.input(), invalid).is_err());
    }
}

#[test]
fn stop_uses_the_conditions_that_made_the_survivor_before_the_competing_join() {
    for wide in [false, true] {
        let tmp = competing(wide);
        let base = load(&tmp, &[]);
        let mut sim = Simulation::with_coordinates(&base, 123, JOIN).unwrap();
        let dir = tmp.0.join("parent");
        sim.run_to_with_cpp(1, &dir).unwrap();
        assert_eq!(sim.links().count(), 1);
        let a = rate(&tmp, "stop-ac", AC, "0", "0");
        let b = rate(&tmp, "stop-cb", CB, "0", "0");
        let partial = load(&tmp, &[&a]);
        let path = dir.join("restart.rsdat");
        let mut first = Simulation::restore(&partial, &path).unwrap();
        assert!(first.snapshot().starts_with("NERDSS-RS 39 "));
        let save = tmp.0.join("partial");
        first.run_to_with_cpp(1, &save).unwrap();
        let model = load(&tmp, &[&a, &b]);
        let direct = Simulation::restore(&model, &path).unwrap();
        let expected = if wide { 7 } else { 6 };
        assert!(
            direct
                .snapshot()
                .starts_with(&format!("NERDSS-RS {expected} ")),
            "{}",
            direct.snapshot().lines().next().unwrap()
        );
        let staged = Simulation::restore(&model, save.join("restart.rsdat")).unwrap();
        assert!(staged.snapshot() == direct.snapshot());
        let from = Simulation::import_cpp_with_rng(
            &model,
            save.join("restart.dat"),
            save.join("rng_state"),
        )
        .unwrap();
        assert!(from
            .snapshot()
            .starts_with(&format!("NERDSS-RS {expected} ")));
    }
}

#[test]
fn serial_parent_must_not_revive_a_stopped_condition_when_the_rate_returns_to_its_old_value() {
    let tmp = competing(false);
    let original = load(&tmp, &[]);
    let stop = rate(&tmp, "stop-ac", AC, "0", "0");
    let reopen = rate(&tmp, "reopen-ac", AC, "1", "0");
    let model = load(&tmp, &[&stop, &reopen]);
    let bring = |m| {
        Simulation::import_cpp_with_rng(
            m,
            "tests/fixtures/serial_assembly/conditional-1.txt",
            "tests/fixtures/serial_assembly/conditional-1.bin",
        )
    };
    let file = tmp.0.join("parent");
    fs::write(&file, bring(&original).unwrap().snapshot()).unwrap();
    let mut direct = Simulation::restore(&model, &file).unwrap();
    let error = bring(&model).err().unwrap();
    assert!(error.contains("--cpp-stage"), "{error}");
    let marked = tmp.0.join("marked");
    direct.run_to_with_cpp(1, &marked).unwrap();
    let mut reread = Simulation::import_cpp_with_rng(
        &model,
        marked.join("restart.dat"),
        marked.join("rng_state"),
    )
    .unwrap();
    assert!(reread.snapshot().starts_with("NERDSS-RS 39 "));
    let text = fs::read_to_string(marked.join("restart.dat")).unwrap();
    let tag = text.lines().find_map(|l| l.split_once(" BR1 ")).unwrap().1;
    for bad in [
        "unknown 5".to_owned(),
        format!("{} 0", tag.split_once(' ').unwrap().0),
        tag.to_owned() + " extra",
    ] {
        let path = tmp.0.join("broken.dat");
        fs::write(&path, text.replace(tag, &bad)).unwrap();
        assert!(Simulation::import_cpp(&model, &path, 1).is_err());
    }
    direct.step().unwrap();
    reread.step().unwrap();
    assert_eq!(direct.links().count(), 2);
    assert_eq!(reread.links().count(), 2);
    let fixture = Path::new("tests/fixtures/serial_assembly");
    for ext in ["txt", "bin"] {
        let name = format!("conditional-1.{ext}");
        fs::copy(fixture.join(&name), tmp.0.join(&name)).unwrap();
    }
    fs::write(
        tmp.0.join("schedule"),
        "start parameters\n    timeWrite = 1\nend parameters\n",
    )
    .unwrap();
    let invoke = |path: &str, stage: &str, folder: &str| {
        tmp.cmd()
            .args([
                "-f",
                "short.inp",
                "--serial-neighbors",
                "-a",
                "stop-ac",
                "-a",
                "schedule",
                "-a",
                "reopen-ac",
                "--import-cpp",
                path,
                "--cpp-rng",
                "conditional-1.bin",
                "--cpp-stage",
                stage,
                "--until",
                "2",
                "--out",
                folder,
            ])
            .output()
            .unwrap()
    };
    let known = invoke("conditional-1.txt", "0", "known");
    assert!(
        known.status.success(),
        "{}",
        String::from_utf8_lossy(&known.stderr)
    );
    assert!(fs::read_to_string(tmp.0.join("known/restart.rsdat")).unwrap() == direct.snapshot());
    for n in ["1", "3", "invalid"] {
        assert!(!invoke("conditional-1.txt", n, "bad").status.success());
    }
    let conflict = invoke("marked/restart.dat", "0", "conflict");
    assert!(!conflict.status.success());
    assert!(String::from_utf8_lossy(&conflict.stderr).contains("BR1"));
    assert!(invoke("marked/restart.dat", "2", "matching")
        .status
        .success());
    assert!(!tmp
        .cmd()
        .args(["-f", "short.inp", "--cpp-stage", "0", "--until", "0"])
        .output()
        .unwrap()
        .status
        .success());
}

const AD: &str = "A(a2) + D(b2,x~P,y~P) <-> A(a2!1).D(b2!1,x~P,y~P)";

fn append_body(tmp: &Temp, kind: &str) -> PathBuf {
    let template = fs::read_to_string(tmp.0.join("B.mol")).unwrap();
    let extra = if kind == "D" {
        ""
    } else {
        "z 0.3 0.3 0.3\nw 0.05 0.2 0.15\nv -0.4 -0.1 0.2\n"
    };
    let mol = template
        .replace("Name = B", &format!("Name = {kind}"))
        .replace(
            "# bonds",
            &format!("x 0.15 0.1 0.05\ny -0.1 0.2 -0.2\n{extra}# bonds"),
        );
    fs::write(
        tmp.0.join(format!("{kind}.mol")),
        mol + "\nstate = x~U~P\nstate = y~U~P\n",
    )
    .unwrap();
    let input = tmp.0.join(format!("{kind}.add"));
    let pair = AD.replace("D(", &format!("{kind}("));
    fs::write(
        &input,
        format!(
            "start molecules
    {kind} : 3(x~U,y~P)
end molecules
start reactions
    {pair}
    onRate3Dka = 100
    offRatekb = 0
    norm1 = [0, 4.17774579, -6.75973469]
    norm2 = [0, 4.17774579, -6.75973469]
    sigma = 1.0
    assocAngles = [2.58801829,2.58801829,0,0,0]
    bindRadSameCom = 1.5
    loopCoopFactor = 1.0
    {kind}(x~U) -> {kind}(x~P)
    rate = 1e10
end reactions\n"
        ),
    )
    .unwrap();
    input
}

#[test]
fn edited_encounter_survives_new_wide_templates_and_rate_edits_at_every_prefix() {
    for sphere in [false, true] {
        let tmp = competing(false);
        if sphere {
            tmp.replace(
                "short.inp",
                "WaterBox = [118.41,118.41,118.41]",
                "isSphere = true\n    sphereR = 100",
            );
        }
        let base = load(&tmp, &[]);
        let mut sim = Simulation::with_coordinates(&base, 123, JOIN).unwrap();
        let directory = tmp.0.join("parent");
        sim.run_to_with_cpp(1, &directory).unwrap();
        let parent = directory.join("restart.rsdat");
        let change = rate(&tmp, "ac", AC, "1e4", "0");
        let d = append_body(&tmp, "D");
        let ad = rate(&tmp, "ad", AD, "1e7", "1e8");
        let e = append_body(&tmp, "E");
        let b = rate(&tmp, "cb", CB, "0", "0");
        let sequence: [&Path; 5] = [&change, &d, &ad, &e, &b];
        let model = load(&tmp, &sequence);
        let mut direct = Simulation::restore(&model, &parent).unwrap();
        assert_eq!(direct.population(), 9);
        assert_eq!(direct.links().count(), 1);
        let expected = direct.snapshot();
        assert!(expected.starts_with("NERDSS-RS 39 "));
        let end = tmp.0.join("direct");
        direct.run_to_with_cpp(10, &end).unwrap();
        let mut checkpoint = parent;
        for n in 1..=sequence.len() {
            let prefix = load(&tmp, &sequence[..n]);
            let mut stage = Simulation::restore(&prefix, checkpoint).unwrap();
            let folder = tmp.0.join(format!("p{n}"));
            stage.run_to_with_cpp(1, &folder).unwrap();
            checkpoint = folder.join("restart.rsdat");
            let mut native = Simulation::restore(&model, &checkpoint).unwrap();
            assert!(expected == native.snapshot(), "native stage {n}");
            native.run_to(10, tmp.0.join(format!("n{n}"))).unwrap();
            assert!(native.snapshot() == direct.snapshot());
            let mut imported = Simulation::import_cpp_with_rng(
                &model,
                folder.join("restart.dat"),
                folder.join("rng_state"),
            )
            .unwrap();
            let out = tmp.0.join(format!("cpp{n}"));
            imported.run_to_with_cpp(10, &out).unwrap();
            for name in [
                "copy_numbers_time.dat",
                "transition_matrix_time.dat",
                "trajectory.xyz",
                "rng_state",
            ] {
                assert!(
                    fs::read(out.join(name)).unwrap() == fs::read(end.join(name)).unwrap(),
                    "prefix {n} {name}"
                );
            }
        }
        let reordered = load(&tmp, &[&d, &change, &ad, &e, &b]);
        assert!(Simulation::restore(&reordered, checkpoint).is_err());
    }
}

fn crowded(seed: u32, sphere: bool) -> (Temp, Model, PathBuf) {
    let tmp = competing(false);
    if sphere {
        tmp.replace(
            "short.inp",
            "WaterBox = [118.41,118.41,118.41]",
            "isSphere = true\n    sphereR = 25",
        );
    } else {
        tmp.replace("short.inp", "118.41,118.41,118.41", "45.0,45.0,45.0");
    }
    let base = load(&tmp, &[]);
    let mut sim = Simulation::with_coordinates(&base, seed, JOIN).unwrap();
    sim.step().unwrap();
    let file = tmp.0.join("parent");
    fs::write(&file, sim.snapshot()).unwrap();
    let ac = rate(&tmp, "ac", AC, "1e4", "0");
    let d = append_body(&tmp, "D");
    let ad = rate(&tmp, "ad", AD, "1e7", "1e8");
    let e = append_body(&tmp, "E");
    let b = rate(&tmp, "cb", CB, "0", "0");
    for name in ["D.add", "E.add"] {
        tmp.replace(name, " : 3(", " : 12(");
    }
    tmp.replace("E.add", "onRate3Dka = 100", "onRate3Dka = 1e7");
    tmp.replace("E.add", "rate = 1e10", "rate = 1e6");
    let model = load(&tmp, &[&ac, &d, &ad, &e, &b]);
    (tmp, model, file)
}

#[test]
fn mixed_width_dimer_is_reflected_at_the_upper_wall() {
    let (tmp, model, parent) = crowded(17, false);
    let mut sim = Simulation::restore(&model, parent).unwrap();
    let out = tmp.0.join("step3");
    sim.run_to_with_cpp(3, &out).unwrap();
    let links: Vec<_> = sim
        .links()
        .map(|(a, b)| (a.particle.0, b.particle.0))
        .collect();
    assert_eq!(links, [(0, 12)]);
    // Independent C++ step 3 after the original slot-12 selection.
    let xyz = fs::read_to_string(out.join("final_coords.xyz")).unwrap();
    for row in [
        "A    -0.120473    20.287607    -0.197657",
        "A    -2.205024    22.175042     3.086312",
        "D     2.078688    15.938641     6.589421",
        "D    -0.849544    16.706603     3.502690",
    ] {
        assert!(xyz.contains(row), "{row}");
    }
}

#[test]
fn spectator_can_bind_while_its_neighbor_releases_a_different_partner() {
    let (tmp, model, file) = crowded(123, false);
    let mut run = Simulation::restore(&model, &file).unwrap();
    let start = tmp.0.join("start");
    run.run_to_with_cpp(5, &start).unwrap();
    let mut imported =
        Simulation::import_cpp_with_rng(&model, start.join("restart.dat"), start.join("rng_state"))
            .unwrap();
    let mut native = Simulation::restore(&model, start.join("restart.rsdat")).unwrap();
    for sim in [&mut run, &mut imported, &mut native] {
        assert_eq!(sim.links().count(), 2);
        sim.step().unwrap();
        let pairs: Vec<_> = sim
            .links()
            .map(|(a, b)| {
                let mut pair = [a.particle.0, b.particle.0];
                pair.sort_unstable();
                pair
            })
            .collect();
        assert_eq!(pairs, [[0, 1], [1, 2]]);
        sim.step().unwrap();
        assert_eq!(sim.links().count(), 3);
    }
    assert!(run.snapshot() == native.snapshot());
}

#[test]
fn mixed_width_sphere_rejects_external_overlap_and_allows_next_clean_pose() {
    let (tmp, model, parent) = crowded(123, true);
    let mut sim = Simulation::restore(&model, parent).unwrap();
    for _ in 1..8 {
        sim.step().unwrap();
    }
    assert_eq!(sim.links().count(), 1);
    let cut = tmp.0.join("nine");
    sim.run_to_with_cpp(9, &cut).unwrap();
    assert_eq!(sim.links().count(), 1);
    let text = fs::read_to_string(cut.join("restart.dat")).unwrap();
    let counters = text
        .split_once("#counterArrays.NLoops .nCancels\n")
        .unwrap()
        .1;
    assert_eq!(counters.lines().next().unwrap(), "0 0 2 0 0 0 0 2 20");
    let native = Simulation::restore(&model, cut.join("restart.rsdat")).unwrap();
    let serial =
        Simulation::import_cpp_with_rng(&model, cut.join("restart.dat"), cut.join("rng_state"))
            .unwrap();
    for mut next in [sim, native, serial] {
        next.step().unwrap();
        assert_eq!(next.links().count(), 2);
        assert_eq!(next.association_count(), 3);
    }
}

#[test]
fn population_edits_keep_prior_encounters_and_the_removal_order() {
    for sphere in [false, true] {
        for ordered in [false, true] {
            let tmp = case(true, sphere, "1");
            let file = tmp.input();
            let mut model = fs::read_to_string(&file).unwrap();
            let mut molecule = "A(c,q,x,y)";
            if ordered {
                let mol = tmp.0.join("A.mol");
                fs::write(&mol, fs::read_to_string(&mol).unwrap() + "state = y~U~P\n").unwrap();
                model = model.replace("A : 2", "A : 2(y~U)");
                molecule = "A(c,q,x,y~U)";
            }
            let source = format!("0 -> {molecule}\n    rate = 0.2\n    observeLabel = added");
            let sink = format!("{molecule} -> 0\n    rate = 2e5\n    observeLabel = lost");
            fs::write(
                &file,
                model.replace(
                    "end reactions",
                    &format!("{source}\n    {sink}\nend reactions"),
                ),
            )
            .unwrap();
            let parent = load(&tmp, &[]);
            let mut sim = Simulation::with_coordinates(&parent, 123, COORDS).unwrap();
            let first = tmp.0.join("parent");
            sim.run_to_with_cpp(1, &first).unwrap();
            let a = rate(&tmp, "middle", CONTACT, "100", "0");
            let b = rate(&tmp, "active", CONTACT, "1e7", "1e9");
            let once = load(&tmp, &[&a]);
            let twice = load(&tmp, &[&a, &b]);
            let saved = first.join("restart.rsdat");
            let mut changed = Simulation::restore(&once, &saved).unwrap();
            let snap = changed.snapshot();
            assert!(snap.starts_with("NERDSS-RS 44 "));
            assert_eq!(snap.split_whitespace().nth(4), Some("45"));
            let middle = tmp.0.join("cut");
            changed.run_to_with_cpp(1, &middle).unwrap();
            let text = fs::read_to_string(middle.join("restart.dat")).unwrap();
            assert!(text.contains(" BR1 "));
            let mut direct = Simulation::restore(&twice, &saved).unwrap();
            let mut staged = Simulation::restore(&twice, middle.join("restart.rsdat")).unwrap();
            assert!(direct.snapshot() == staged.snapshot());
            let mut imported = Simulation::import_cpp_with_rng(
                &twice,
                middle.join("restart.dat"),
                middle.join("rng_state"),
            )
            .unwrap();
            for _ in 1..10 {
                direct.step().unwrap();
                staged.step().unwrap();
                imported.step().unwrap();
                assert!(direct.snapshot() == staged.snapshot());
                assert_eq!(direct.population(), imported.population());
                assert_eq!(
                    direct.links().collect::<Vec<_>>(),
                    imported.links().collect::<Vec<_>>()
                );
            }
            assert_eq!(
                direct.snapshot().split_whitespace().nth(4),
                Some(if ordered { "24" } else { "18" })
            );
            let bad = rate(&tmp, "invalid", &format!("0 -> {molecule}"), "1", "0");
            assert!(Model::load_with_add(&file, bad).is_err());
        }
    }
}

#[test]
fn rigid_source_and_sink_restart_through_an_empty_population() {
    for sphere in [false, true] {
        for ordered in [false, true] {
            let tmp = case(true, sphere, "0");
            let site = if ordered { "y~U" } else { "y" };
            let body = format!("A(c,q,x,{site})");
            let mut original = fs::read_to_string(tmp.input()).unwrap();
            if ordered {
                let mol = tmp.0.join("A.mol");
                fs::write(&mol, fs::read_to_string(&mol).unwrap() + "state = y~U~P\n").unwrap();
                original = original.replace("A : 2", "A : 2(y~U)");
            }
            let source = format!("0 -> {body}");
            let sink = format!("{body} -> 0");
            let rules = format!(
                "    {source}\n    onRate3Dka = 0\n    observeLabel = net\n    {sink}\n    rate = 0\n    observeLabel = net\nend reactions"
            );
            fs::write(tmp.input(), original.replace("end reactions", &rules)).unwrap();
            let remove = tmp.0.join("clear");
            fs::write(
                &remove,
                format!("start reactions\n    {sink}\n    rate = 1e12\nend reactions\n"),
            )
            .unwrap();
            let replace = tmp.0.join("replace");
            fs::write(&replace, format!(
                "start reactions\n    {sink}\n    rate = 0\n    {source}\n    rate = 20\nend reactions\n"
            )).unwrap();
            let base = load(&tmp, &[]);
            let clear = load(&tmp, &[&remove]);
            let repopulate = load(&tmp, &[&remove, &replace]);
            let mut original = Simulation::with_coordinates(&base, 17, COORDS).unwrap();
            let first = tmp.0.join("first");
            original.run_to_with_cpp(1, &first).unwrap();
            assert_eq!(original.population(), 2);
            let mut reduced = Simulation::restore(&clear, first.join("restart.rsdat")).unwrap();
            assert_eq!(reduced.population(), 2);
            let empty = tmp.0.join("empty");
            reduced.run_to_with_cpp(2, &empty).unwrap();
            assert_eq!(reduced.population(), 0);
            let mut new = Simulation::restore(&repopulate, empty.join("restart.rsdat")).unwrap();
            let mut serial = Simulation::import_cpp_with_rng(
                &repopulate,
                empty.join("restart.dat"),
                empty.join("rng_state"),
            )
            .unwrap();
            assert_eq!(new.population(), 0);
            new.step().unwrap();
            serial.step().unwrap();
            assert!(new.population() > 0);
            assert!(new.particle_states().all(|(id, _)| id.0 >= 2));
            assert_eq!(new.snapshot(), serial.snapshot());
            // Stop the source without advancing. All current IDs were
            // created in the previous stage, after the original pair left.
            let grown = tmp.0.join("grown");
            new.run_to_with_cpp(3, &grown).unwrap();
            let stop = tmp.0.join("stop");
            fs::write(
                &stop,
                format!("start reactions\n    {source}\n    rate = 0\nend reactions\n"),
            )
            .unwrap();
            let stopped = load(&tmp, &[&remove, &replace, &stop]);
            let mut paused = Simulation::restore(&stopped, grown.join("restart.rsdat")).unwrap();
            let saved = tmp.0.join("paused");
            paused.run_to_with_cpp(3, &saved).unwrap();
            let mut back = Simulation::import_cpp_with_rng(
                &stopped,
                saved.join("restart.dat"),
                saved.join("rng_state"),
            )
            .unwrap();
            assert!(paused.particle_states().eq(back.particle_states()));
            let native = tmp.0.join("native-next");
            let returned = tmp.0.join("serial-next");
            paused.run_to_with_cpp(4, &native).unwrap();
            back.run_to_with_cpp(4, &returned).unwrap();
            assert!(paused.particle_states().eq(back.particle_states()));
            for name in [
                "copy_numbers_time.dat",
                "observables_time.dat",
                "trajectory.xyz",
                "rng_state",
            ] {
                assert_eq!(
                    fs::read(native.join(name)).unwrap(),
                    fs::read(returned.join(name)).unwrap()
                );
            }
            let text = fs::read_to_string(saved.join("restart.dat")).unwrap();
            let (prefix, metadata) = text.split_once(" RX1 ").unwrap();
            let (_, suffix) = metadata.split_once(" BR1 ").unwrap();
            let unmarked = saved.join("no-ids.dat");
            fs::write(&unmarked, format!("{prefix} BR1 {suffix}")).unwrap();
            assert!(
                Simulation::import_cpp_with_rng(&stopped, &unmarked, saved.join("rng_state"))
                    .is_err()
            );
        }
    }
}

#[test]
fn changing_a_free_site_rate_preserves_labels_and_does_not_advance_time() {
    let tmp = case(true, false, "1");
    let mol = tmp.0.join("A.mol");
    fs::write(&mol, fs::read_to_string(&mol).unwrap() + "state = y~U~P\n").unwrap();
    let switch = "A(y~U) -> A(y~P)";
    let original = fs::read_to_string(tmp.input())
        .unwrap()
        .replace("A : 2", "A : 2(y~U)");
    fs::write(
        tmp.input(),
        original.replace(
            "end reactions",
            &format!("    {switch}\n    rate = 0\n    observeLabel = activated\nend reactions"),
        ),
    )
    .unwrap();
    let edit = |name: &str, rows: &str| {
        let file = tmp.0.join(name);
        fs::write(
            &file,
            format!("start reactions\n    {rows}\nend reactions\n"),
        )
        .unwrap();
        file
    };
    let on = edit(
        "on",
        &format!("{switch}\n    rate = 1e10\n    {CONTACT}\n    onRate3Dka = 0\n    offRatekb = 0"),
    );
    let off = edit("off", &format!("{switch}\n    rate = 0"));
    let initial = load(&tmp, &[]);
    let enabled = load(&tmp, &[&on]);
    let disabled = load(&tmp, &[&on, &off]);
    let mut start = Simulation::with_coordinates(&initial, 17, COORDS).unwrap();
    let first = tmp.0.join("first");
    start.run_to_with_cpp(1, &first).unwrap();
    let mut active = Simulation::restore(&enabled, first.join("restart.rsdat")).unwrap();
    assert!(active.particle_states().all(|(_, s)| s[3] == 0));
    let saved = tmp.0.join("saved");
    active.run_to_with_cpp(1, &saved).unwrap();
    let mut paused = Simulation::restore(&disabled, saved.join("restart.rsdat")).unwrap();
    let mut imported = Simulation::import_cpp_with_rng(
        &disabled,
        saved.join("restart.dat"),
        saved.join("rng_state"),
    )
    .unwrap();
    paused.step().unwrap();
    imported.step().unwrap();
    assert!(paused.particle_states().all(|(_, s)| s[3] == 0));
    assert_eq!(
        paused.particle_states().collect::<Vec<_>>(),
        imported.particle_states().collect::<Vec<_>>()
    );
    let out = tmp.0.join("active");
    active.run_to_with_cpp(2, &out).unwrap();
    assert!(active.particle_states().all(|(_, s)| s[3] == 1));
    let observations = fs::read_to_string(out.join("observables_time.dat")).unwrap();
    assert!(observations.lines().next().unwrap().contains("activated"));
    assert!(observations
        .lines()
        .last()
        .unwrap()
        .trim_end()
        .ends_with(",2"));
    for rows in [
        format!("{switch}\n    rate = -1"),
        format!("{switch}\n    rate = 1\n    observeLabel = other"),
        format!("{switch}\n    rate = 1\n    {switch}\n    rate = 2"),
        format!("{switch}\n    onRate3Dka = 1\n    offRatekb = 1"),
        "A(y~P) -> A(y~U)\n    rate = -1".into(),
    ] {
        let bad = edit("bad", &rows);
        assert!(Model::load_with_add(tmp.input(), bad).is_err(), "{rows}");
    }
    // An unseen reverse expression is a new transition, not a request
    // to replace the forward rate. Its own next declaration is an edit.
    let back = edit("back", "A(y~P) -> A(y~U)\n    rate = 1");
    let fast = edit("fast", "A(y~P) -> A(y~U)\n    rate = 1e10");
    let added = load(&tmp, &[&on, &back]);
    let cut = tmp.0.join("back-cut");
    let held = continue_batches(&added, &out, &cut, 2);
    assert!(held.particle_states().all(|(_, s)| s[3] == 1));
    assert_eq!(
        fs::read(cut.join("rng_state")).unwrap(),
        fs::read(out.join("rng_state")).unwrap()
    );
    let later = load(&tmp, &[&on, &back, &fast]);
    let dir = tmp.0.join("returned");
    let returned = continue_batches(&later, &cut, &dir, 3);
    assert!(returned.particle_states().all(|(_, s)| s[3] == 0));
    assert!(fs::read_to_string(dir.join("observables_time.dat"))
        .unwrap()
        .lines()
        .last()
        .unwrap()
        .trim_end()
        .ends_with(",2"));
}

#[test]
fn rigid_catalytic_rate_edits_retain_the_site_and_observation_label() {
    for site in ["c", "q"] {
        let tmp = case(false, false, "1e7");
        let mol = tmp.0.join("A.mol");
        fs::write(
            &mol,
            fs::read_to_string(&mol).unwrap() + "\nstate = c~U~P\nstate = q~U~P\n",
        )
        .unwrap();
        let pair = "A(c~U) + A(q~U) <-> A(c~U!1).A(q~U!1)";
        let input = fs::read_to_string(tmp.input()).unwrap()
            .replace(CONTACT, pair)
            .replace("A : 2", "A : 2(c~U,q~U)")
            .replace("offRatekb = 0", "offRatekb = 0\n    kcat = 1e9\n    coupledRxnLabel = switch")
            .replace("end reactions", &format!("A({site}~U) -> A({site}~P)\n    rate = 0\n    rxnLabel = switch\n    observeLabel = active\nend reactions"));
        fs::write(tmp.input(), input).unwrap();
        let base = load(&tmp, &[]);
        let mut start = Simulation::with_coordinates(&base, 123, COORDS).unwrap();
        start.step().unwrap();
        assert_eq!(start.links().count(), 1);
        let path = tmp.0.join("first");
        fs::write(&path, start.snapshot()).unwrap();
        let edit = |file: &str, rate: &str| {
            let name = tmp.0.join(file);
            fs::write(
                &name,
                format!("start reactions\n{pair}\nkcat = {rate}\nend reactions\n"),
            )
            .unwrap();
            name
        };
        let pause = edit("pause", "1e-10");
        let resume = edit("resume", "1e10");
        let paused = load(&tmp, &[&pause]);
        let mut hold = Simulation::restore(&paused, &path).unwrap();
        let dir = tmp.0.join("hold");
        hold.run_to_with_cpp(3, &dir).unwrap();
        assert_eq!(hold.links().count(), 1);
        let active = load(&tmp, &[&pause, &resume]);
        let mut direct = Simulation::restore(&active, dir.join("restart.rsdat")).unwrap();
        let mut imported = Simulation::import_cpp_with_rng(
            &active,
            dir.join("restart.dat"),
            dir.join("rng_state"),
        )
        .unwrap();
        for (name, sim) in [("native", &mut direct), ("imported", &mut imported)] {
            let out = tmp.0.join(name);
            sim.run_to_with_cpp(4, &out).unwrap();
            assert_eq!(sim.links().count(), 0);
            let counts = fs::read_to_string(out.join("copy_numbers_time.dat")).unwrap();
            let values: Vec<_> = counts.lines().last().unwrap().split(',').skip(1).collect();
            let expected = if site == "c" {
                ["1", "1", "2", "0", "0"]
            } else {
                ["2", "0", "1", "1", "0"]
            };
            assert_eq!(values, expected);
            let labels = fs::read_to_string(out.join("observables_time.dat")).unwrap();
            assert!(
                labels.starts_with("Time (s),active\n")
                    && labels.lines().last().unwrap().ends_with(",1")
            );
        }
    }
}

const NEW_POPULATION: &str = "0 -> D(b1,b2,x~P,y~P)
    rate = 4.1
    observeLabel = addedD
    0 -> E(b1,b2,x~P,y~P,z,w,v)
    rate = 6.4
    observeLabel = addedE
    B(b1,b2) -> 0
    rate = 1e12
    observeLabel = leftB
    C(c1,c2) -> 0
    rate = 1e12
    observeLabel = leftC
    E(b1,b2,x~U,y~P,z,w,v) -> 0
    rate = 1e12
    observeLabel = leftE";

fn population_change(tmp: &Temp, bound: bool, sphere: bool) -> [PathBuf; 6] {
    if !bound {
        tmp.replace("short.inp", "onRate3Dka = 1e7", "onRate3Dka = 0");
    }
    if sphere {
        tmp.replace(
            "short.inp",
            "WaterBox = [118.41,118.41,118.41]",
            "isSphere = true\n    sphereR = 100",
        );
    }
    for name in ["A", "B", "C"] {
        tmp.replace(
            &format!("{name}.mol"),
            "countTransition = true",
            "countTransition = false",
        );
    }
    let change = rate(tmp, "ac", AC, "1e4", "0");
    let d = append_body(tmp, "D");
    let ad = rate(tmp, "ad", AD, "1e7", "1e8");
    let e = append_body(tmp, "E");
    tmp.replace("E.add", "rate = 1e10", "rate = 0");
    tmp.replace(
        "E.add",
        "end reactions",
        &format!("{NEW_POPULATION}\nend reactions"),
    );
    let b = rate(tmp, "cb", CB, "0", "0");
    let stop = tmp.0.join("stop");
    fs::write(
        &stop,
        "start reactions
    0 -> D(b1,b2,x~P,y~P)
    rate = 0
    0 -> E(b1,b2,x~P,y~P,z,w,v)
    rate = 0
end reactions\n",
    )
    .unwrap();
    [change, d, ad, e, b, stop]
}

fn compare_added_outputs(a: &Path, b: &Path) {
    for name in [
        "copy_numbers_time.dat",
        "observables_time.dat",
        "trajectory.xyz",
        "final_coords.xyz",
        "rng_state",
    ] {
        assert!(
            fs::read(a.join(name)).unwrap() == fs::read(b.join(name)).unwrap(),
            "{} vs {} {name}",
            a.display(),
            b.display()
        );
    }
}

#[test]
fn population_rules_enter_at_a_rigid_addition_and_survive_prefixes_and_rate_stops() {
    for sphere in [false, true] {
        for bound in [false, true] {
            let tmp = competing(false);
            let files = population_change(&tmp, bound, sphere);
            let sequence = files.each_ref().map(|p| p.as_path());
            let base = load(&tmp, &[]);
            let mut sim = Simulation::with_coordinates(&base, 123, JOIN).unwrap();
            let parent = tmp.0.join("parent");
            sim.run_to_with_cpp(1, &parent).unwrap();
            assert_eq!(sim.links().count(), usize::from(bound));
            let model = load(&tmp, &sequence[..5]);
            let mut direct = Simulation::restore(&model, parent.join("restart.rsdat")).unwrap();
            assert!(direct.particle_ids().map(|p| p.0).eq(0..9));
            let expected = direct.snapshot();
            direct.step().unwrap();
            let ids: Vec<_> = direct
                .particle_ids()
                .map(|p| p.0)
                .filter(|&id| id < 9)
                .collect();
            assert_eq!(
                ids,
                if bound {
                    vec![0, 1, 3, 4, 5]
                } else {
                    vec![0, 3, 4, 5]
                }
            );
            let end = tmp.0.join("direct");
            direct.run_to_with_cpp(4, &end).unwrap();
            for width in [4, 7] {
                assert!(direct
                    .particle_states()
                    .any(|(id, s)| id.0 >= 9 && s.len() == width));
            }
            for (id, s) in direct.particle_states().filter(|(p, _)| p.0 >= 3) {
                assert_eq!(&s[2..4], &[1, 1], "{id:?}");
            }
            let mut stage = parent;
            for n in 0..=5 {
                if n > 0 {
                    let prefix = load(&tmp, &sequence[..n]);
                    let mut saved =
                        Simulation::restore(&prefix, stage.join("restart.rsdat")).unwrap();
                    stage = tmp.0.join(format!("p{n}"));
                    saved.run_to_with_cpp(1, &stage).unwrap();
                }
                let mut native = Simulation::restore(&model, stage.join("restart.rsdat")).unwrap();
                assert!(native.snapshot() == expected, "prefix {n}");
                native
                    .run_to_with_cpp(4, tmp.0.join(format!("n{n}")))
                    .unwrap();
                assert!(
                    native.snapshot() == direct.snapshot(),
                    "step 4 after prefix {n}"
                );
                let mut imported = Simulation::import_cpp_with_rng(
                    &model,
                    stage.join("restart.dat"),
                    stage.join("rng_state"),
                )
                .unwrap();
                let out = tmp.0.join(format!("cpp{n}"));
                imported.run_to_with_cpp(4, &out).unwrap();
                let native_out = tmp.0.join(format!("n{n}"));
                compare_added_outputs(&out, &native_out);
            }
            let stopped = load(&tmp, &sequence);
            let ids: Vec<_> = direct.particle_ids().collect();
            let mut a = Simulation::restore(&stopped, end.join("restart.rsdat")).unwrap();
            let mut b = Simulation::import_cpp_with_rng(
                &stopped,
                end.join("restart.dat"),
                end.join("rng_state"),
            )
            .unwrap();
            let out = tmp.0.join("stop-native");
            let other = tmp.0.join("stop-import");
            a.run_to_with_cpp(9, &out).unwrap();
            b.run_to_with_cpp(9, &other).unwrap();
            assert!(a.particle_ids().eq(ids));
            compare_added_outputs(&out, &other);
        }
    }
}

#[test]
fn new_population_rules_reject_duplicate_templates_and_transition_tables() {
    for (extra, message) in [
        ("0 -> D(b1,b2,x~P,y~P)\n rate = 1", "multiple body sources"),
        ("B(b2,b1) -> 0\n rate = 1", "multiple body removals"),
        ("", "without transition tables"),
    ] {
        let tmp = competing(false);
        let files = population_change(&tmp, true, false);
        if extra.is_empty() {
            tmp.replace("A.mol", "countTransition = false", "countTransition = true");
        } else {
            tmp.replace("E.add", "end reactions", &format!("{extra}\nend reactions"));
        }
        let error = Model::load_with_additions(tmp.input(), &files)
            .err()
            .unwrap();
        assert!(error.contains(message), "{error}");
    }
}

fn continue_batches<'a>(model: &'a Model, from: &Path, to: &Path, step: u64) -> Simulation<'a> {
    let mut native = Simulation::restore(model, from.join("restart.rsdat")).unwrap();
    let mut serial =
        Simulation::import_cpp_with_rng(model, from.join("restart.dat"), from.join("rng_state"))
            .unwrap();
    assert!(native.particle_ids().eq(serial.particle_ids()));
    assert!(native.particle_states().eq(serial.particle_states()));
    assert!(native.links().eq(serial.links()));
    let other = to.with_extension("rx");
    native.run_to_with_cpp(step, to).unwrap();
    serial.run_to_with_cpp(step, &other).unwrap();
    compare_added_outputs(to, &other);
    let reloaded = Simulation::restore(model, to.join("restart.rsdat")).unwrap();
    assert!(native.snapshot() == reloaded.snapshot());
    native
}

#[test]
fn births_before_two_template_batches_keep_their_ids_after_stops_and_losses() {
    for sphere in [false, true] {
        let tmp = competing(false);
        let files = population_change(&tmp, true, sphere);
        let mut list = files.each_ref().map(|p| p.as_path()).to_vec();
        let base = load(&tmp, &[]);
        let mut sim = Simulation::with_coordinates(&base, 123, JOIN).unwrap();
        let parent = tmp.0.join("parent");
        sim.run_to_with_cpp(1, &parent).unwrap();
        let active = load(&tmp, &list[..5]);
        let first = tmp.0.join("first");
        let born = continue_batches(&active, &parent, &first, 4);
        let left = born.particle_ids().map(|id| id.0).max().unwrap() + 1;
        assert!(left > 9);
        let f = append_body(&tmp, "F");
        tmp.replace(
            "F.add",
            "end reactions",
            "0 -> F(b1,b2,x~P,y~P,z,w,v)
    rate = 6.4
    observeLabel = fresh
    D(b1,b2,x~P,y~P) -> 0
    rate = 1e12
    observeLabel = leftD
end reactions",
        );
        list.push(&f);
        let expanded = load(&tmp, &list);
        let saved = tmp.0.join("f");
        let now = continue_batches(&expanded, &first, &saved, 4);
        assert!(now
            .particle_ids()
            .map(|p| p.0)
            .eq(born.particle_ids().map(|p| p.0).chain(left..left + 3)));
        assert_eq!(now.links().count(), 1);
        assert!(now.snapshot().starts_with("NERDSS-RS 48 "));
        let active_f = tmp.0.join("active-f");
        let grown = continue_batches(&expanded, &saved, &active_f, 6);
        assert!(grown.particle_ids().all(|p| p.0 < 3 || p.0 > 5));
        let right = grown.particle_ids().map(|id| id.0).max().unwrap() + 1;
        assert!(right > left + 3);
        let freeze = tmp.0.join("freeze");
        fs::write(
            &freeze,
            "start reactions\n0 -> F(b1,b2,x~P,y~P,z,w,v)\nrate = 0\nend reactions\n",
        )
        .unwrap();
        let g = append_body(&tmp, "G");
        tmp.replace("G.add", "rate = 1e10", "rate = 0");
        tmp.replace(
            "G.add",
            "end reactions",
            "G(b1,b2,x~U,y~P,z,w,v) -> 0
    rate = 1e12
    observeLabel = gone
    F(b1,b2,x~P,y~P,z,w,v) -> 0
    rate = 1e12
    observeLabel = gone
end reactions",
        );
        list.extend([freeze.as_path(), g.as_path()]);
        let stopped = load(&tmp, &list);
        let cut = tmp.0.join("stopped");
        let retired = continue_batches(&stopped, &active_f, &cut, 8);
        assert!(retired.particle_ids().all(|p| p.0 < left));
        let payload = retired.snapshot();
        let starts: Vec<_> = payload
            .lines()
            .nth(1)
            .unwrap()
            .split_whitespace()
            .skip(2)
            .take(2)
            .collect();
        assert_eq!(starts, [left.to_string(), right.to_string()]);
        let text = fs::read_to_string(cut.join("restart.dat")).unwrap();
        assert!(text.contains(&format!(" RA1 {left} {right}")));
        let restart = tmp.0.join("again");
        fs::write(&restart,"start reactions\n0 -> F(b1,b2,x~P,y~P,z,w,v)\nrate = 8\nF(b1,b2,x~P,y~P,z,w,v) -> 0\nrate = 0\nend reactions\n").unwrap();
        list.push(&restart);
        let restored = load(&tmp, &list);
        let result = continue_batches(&restored, &cut, &tmp.0.join("after"), 10);
        assert_eq!(
            result.particle_ids().map(|p| p.0).find(|&id| id >= left),
            Some(right + 3)
        );
        assert!(Simulation::restore(&expanded, cut.join("restart.rsdat")).is_err());
        assert!(Simulation::import_cpp_with_rng(
            &expanded,
            cut.join("restart.dat"),
            cut.join("rng_state")
        )
        .is_err());
    }
}

#[test]
fn an_empty_rigid_parent_accepts_two_new_types_in_one_batch() {
    for sphere in [false, true] {
        let tmp = case(false, sphere, "0");
        let text = fs::read_to_string(tmp.input()).unwrap();
        let binding = text
            .split_once(CONTACT)
            .unwrap()
            .1
            .split_once("end reactions")
            .unwrap()
            .0;
        tmp.replace(
            "short.inp",
            "end reactions",
            "A(c,q) -> 0\n    rate = 1e12\nend reactions",
        );
        for name in ["B", "C"] {
            let mol = fs::read_to_string(tmp.0.join("A.mol")).unwrap();
            fs::write(
                tmp.0.join(format!("{name}.mol")),
                mol.replace("Name  = A", &format!("Name  = {name}")),
            )
            .unwrap();
        }
        let add = tmp.0.join("bulk.add");
        fs::write(
            &add,
            format!(
                "start molecules\nB : 2\nC : 3\nend molecules
start reactions
    B(c) + C(q) <-> B(c!1).C(q!1)
    {binding}
    0 -> C(c,q)
    rate = 0
end reactions\n"
            ),
        )
        .unwrap();
        let old = load(&tmp, &[]);
        let mut base = Simulation::with_coordinates(&old, 17, COORDS).unwrap();
        let parent = tmp.0.join("empty");
        base.run_to_with_cpp(2, &parent).unwrap();
        assert_eq!(base.population(), 0);
        let new = load(&tmp, &[&add]);
        let fresh = tmp.0.join("fresh");
        let placed = continue_batches(&new, &parent, &fresh, 2);
        assert!(placed.particle_ids().map(|id| id.0).eq(2..7));
        let out = tmp.0.join("continued");
        let end = continue_batches(&new, &fresh, &out, 5);
        assert!(end.particle_ids().map(|id| id.0).eq(2..7));

        // The declared copies start at ID 2 even though no A remains.
        // Exercise the range checks independently of the file digests.
        let digest = |data: &str| {
            data.bytes().fold(0xcbf29ce484222325u64, |h, b| {
                (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
            })
        };
        let snapshot = end.snapshot();
        let (_, body) = snapshot.split_once('\n').unwrap();
        let prefix = body.split(' ').take(2).collect::<Vec<_>>().join(" ");
        let rest = body.strip_prefix(&format!("{prefix} 2 ")).unwrap();
        let wrong = tmp.0.join("wrong.rsdat");
        for start in [1, 3] {
            let changed = format!("{prefix} {start} {rest}");
            fs::write(
                &wrong,
                format!("NERDSS-RS 48 {:016x}\n{changed}", digest(&changed)),
            )
            .unwrap();
            assert!(Simulation::restore(&new, &wrong).is_err());
        }
        let serial = fs::read_to_string(out.join("restart.dat")).unwrap();
        let (header, record) = serial.split_once(" RX1 ").unwrap();
        let (line, tail) = record.split_once('\n').unwrap();
        let (_, original) = line.split_once(' ').unwrap();
        let ids = original.strip_suffix(" RA1 2").unwrap();
        let broken = tmp.0.join("wrong.dat");
        for extra in ["", " RA1 1", " RA1 3", " RA1 2 7"] {
            let changed = format!("{ids}{extra}");
            fs::write(
                &broken,
                format!("{header} RX1 {} {changed}\n{tail}", digest(&changed)),
            )
            .unwrap();
            assert!(Simulation::import_cpp_with_rng(&new, &broken, out.join("rng_state")).is_err());
        }
    }
}

fn shared_catalyst(sphere: bool) -> Temp {
    let tmp = Temp::case("hetTrimer");
    let mol = tmp.0.join("A.mol");
    fs::write(
        &mol,
        fs::read_to_string(&mol).unwrap() + "\nstate = a1~U~P\nstate = a2~U~P\n",
    )
    .unwrap();
    let mut input = include_str!("fixtures/trimers/shared-cycle.inp")
        .replace("A : 1", "A : 1(a1~U,a2~U)")
        .replace("A(a1)", "A(a1~U)")
        .replace("A(a1!1)", "A(a1~U!1)")
        .replace("offRatekb = 1e9", "offRatekb = 0\n    kcat = 1e-8\n    coupledRxnLabel = activate\n    observeLabel = bound")
        .replace("end reactions", "A(a1~U) -> A(a1~P)\n    rate = 0\n    rxnLabel = activate\n    observeLabel = changed\nend reactions");
    if sphere {
        input = input.replace(
            "WaterBox = [321.47, 321.47, 321.47]",
            "isSphere = true\n    sphereR = 100",
        );
    }
    fs::write(tmp.input(), input).unwrap();
    tmp
}

fn add_catalyst(tmp: &Temp, kind: &str) -> PathBuf {
    let mol = fs::read_to_string(tmp.0.join("B.mol")).unwrap();
    fs::write(
        tmp.0.join(format!("{kind}.mol")),
        mol.replace("Name = B", &format!("Name = {kind}")),
    )
    .unwrap();
    let path = tmp.0.join(format!("{kind}.inp"));
    fs::write(
        &path,
        format!(
            "start molecules
    {kind} : 2
end molecules
start reactions
    A(a1~U,a2~U) + {kind}(b2) <-> A(a1~U!1,a2~U).{kind}(b2!1)
    onRate3Dka = 1e7
    offRatekb = 0
    kcat = 1e8
    coupledRxnLabel = activate
    observeLabel = bound
    norm1 = [0, 4.17774579, -6.75973469]
    norm2 = [0, 4.17774579, -6.75973469]
    sigma = 1
    assocAngles = [2.58801829,2.58801829,0,0,0]
    bindRadSameCom = 1.5
    loopCoopFactor = 0
    {kind}(b2) + A(a1~U,a2~P) <-> {kind}(b2!1).A(a1~U!1,a2~P)
    onRate3Dka = 100
    offRatekb = 0
    kcat = 1e8
    coupledRxnLabel = activate
end reactions\n"
        ),
    )
    .unwrap();
    path
}

#[test]
fn added_rigid_partners_share_one_existing_catalytic_action_across_all_prefixes() {
    for sphere in [false, true] {
        let tmp = shared_catalyst(sphere);
        let parent = load(&tmp, &[]);
        let mut sim =
            Simulation::with_coordinates(&parent, 123, "tests/fixtures/trimers/shared-both.txt")
                .unwrap();
        let start = tmp.0.join("parent");
        sim.run_to_with_cpp(1, &start).unwrap();
        assert_eq!(sim.links().count(), 1);
        let slow = tmp.0.join("slow");
        fs::write(
            &slow,
            "start reactions\nA(a1~U) -> A(a1~P)\nrate = 1e-8\nend reactions\n",
        )
        .unwrap();
        let d = add_catalyst(&tmp, "D");
        let e = add_catalyst(&tmp, "E");
        let release = tmp.0.join("release");
        fs::write(
            &release,
            "start reactions
C(c1) + A(a1~U) <-> C(c1!1).A(a1~U!1)
kcat = 1e10
A(a1~U) + B(b2) <-> A(a1~U!1).B(b2!1)
kcat = 1e10
end reactions\n",
        )
        .unwrap();
        let edits: [&Path; 4] = [&slow, &d, &e, &release];
        let complete = load(&tmp, &edits);
        let dest = tmp.0.join("direct");
        let direct = continue_batches(&complete, &start, &dest, 10);
        assert_eq!(direct.population(), 7);
        assert_eq!(direct.links().count(), 0);
        let observed = fs::read_to_string(dest.join("observables_time.dat")).unwrap();
        assert!(observed.starts_with("Time (s),bound,changed\n"));
        assert!(observed.lines().nth(1).unwrap().ends_with(",1,0"));
        assert!(observed.lines().skip(2).all(|line| line.ends_with(",0,1")));
        let mut previous = start;
        for n in 1..=edits.len() {
            let prefix = load(&tmp, &edits[..n]);
            let cut = tmp.0.join(format!("cut{n}"));
            let current = continue_batches(&prefix, &previous, &cut, 1);
            assert_eq!(current.links().count(), 1);
            let out = tmp.0.join(format!("resume{n}"));
            let staged = continue_batches(&complete, &cut, &out, 10);
            assert!(staged.snapshot() == direct.snapshot());
            compare_added_outputs(&dest, &out);
            previous = cut;
        }
    }
}

#[test]
fn added_rigid_references_must_resolve_the_declared_source_exactly_once() {
    let tmp = shared_catalyst(false);
    let d = add_catalyst(&tmp, "D");
    let source = fs::read_to_string(&d).unwrap();
    Model::load_with_add(tmp.input(), &d).unwrap();
    // Give the new partner its own valid switch. Its label must neither
    // shadow the parent's declaration nor remain unreferenced.
    let mol = tmp.0.join("D.mol");
    fs::write(
        &mol,
        fs::read_to_string(&mol).unwrap() + "\nstate = b1~U~P\n",
    )
    .unwrap();
    let source = source.replace("D : 2", "D : 2(b1~U)");
    for (model, reason) in [
        (
            source.replace("activate", "other"),
            "unknown state change label",
        ),
        (
            source.replace("a1~U", "a1~P"),
            "coupled transition must select a distinct reactant",
        ),
        (
            source.replace(
                "end reactions",
                "D(b1~U) -> D(b1~P)\nrate = 0\nrxnLabel = activate\nend reactions",
            ),
            "ambiguous state change label",
        ),
        (
            source.replace(
                "end reactions",
                "D(b1~U) -> D(b1~P)\nrate = 0\nrxnLabel = other\nend reactions",
            ),
            "unreferenced assembly state change label",
        ),
        // The new declaration now addresses the parent's A-B product
        // with a different catalytic rate in the same release pool.
        (
            source.replace("D(b2", "B(b2"),
            "inconsistent release rates for one product",
        ),
    ] {
        fs::write(&d, model).unwrap();
        let err = Model::load_with_add(tmp.input(), &d).err().unwrap();
        assert!(err.contains(reason), "{reason}: {err}");
    }
}

#[test]
fn new_switches_on_a_bound_parent_start_only_after_their_own_addition() {
    for sphere in [false, true] {
        let tmp = shared_catalyst(sphere);
        let parent = load(&tmp, &[]);
        let mut sim =
            Simulation::with_coordinates(&parent, 123, "tests/fixtures/trimers/shared-both.txt")
                .unwrap();
        let start = tmp.0.join("parent");
        sim.run_to_with_cpp(1, &start).unwrap();
        assert_eq!(sim.links().count(), 1);
        let d = add_catalyst(&tmp, "D");
        let e = add_catalyst(&tmp, "E");
        tmp.replace(
            "D.inp",
            "end reactions",
            "A(a2~U) -> A(a2~P)\nrate = 1e10\nobserveLabel = gate\nend reactions",
        );
        tmp.replace(
            "E.inp",
            "end reactions",
            "A(a2~P) -> A(a2~U)\nrate = 1e10\nobserveLabel = reset\nend reactions",
        );
        let stop = tmp.0.join("stop");
        fs::write(
            &stop,
            "start reactions\nA(a2~U) -> A(a2~P)\nrate = 0\nend reactions\n",
        )
        .unwrap();
        let forward = load(&tmp, &[&d]);
        let reverse = load(&tmp, &[&d, &e]);
        let stopped = load(&tmp, &[&d, &e, &stop]);
        let first = tmp.0.join("d");
        let second = tmp.0.join("e");
        let last = tmp.0.join("last");
        let check = |s: &Simulation, gate: usize| {
            assert_eq!(s.links().count(), 1);
            assert_eq!(s.particle_states().next().unwrap().1, [0, gate]);
        };
        check(&sim, 0);
        check(&continue_batches(&forward, &start, &first, 3), 1);
        check(&continue_batches(&reverse, &first, &second, 5), 1);
        let final_state = continue_batches(&stopped, &second, &last, 10);
        check(&final_state, 0);
        let observed = fs::read_to_string(last.join("observables_time.dat")).unwrap();
        assert!(observed.starts_with("Time (s),bound,changed,gate,reset\n"));
        // Two forward successes, one previous reverse and the reverse
        // declaration's initial copy. Only the reverse is still enabled.
        assert!(observed.lines().nth(1).unwrap().ends_with(",1,0,2,2"));
        assert!(observed
            .lines()
            .skip(2)
            .all(|line| line.ends_with(",1,0,2,3")));
        let prefix = tmp.0.join("stop-at-five");
        check(&continue_batches(&stopped, &second, &prefix, 5), 1);
        let replay = continue_batches(&stopped, &prefix, &tmp.0.join("tail"), 10);
        assert!(final_state.snapshot() == replay.snapshot());
    }
}

#[test]
fn add_a_rigid_switch_without_a_new_template_or_binding_then_edit_it() {
    let tmp = case(true, false, "1");
    let mol = tmp.0.join("A.mol");
    fs::write(
        &mol,
        fs::read_to_string(&mol).unwrap() + "\nstate = x~U~P\nstate = y~U~P\n",
    )
    .unwrap();
    let parent = load(&tmp, &[]);
    let mut sim = Simulation::with_coordinates(&parent, 123, COORDS).unwrap();
    let cut = tmp.0.join("one");
    sim.run_to_with_cpp(1, &cut).unwrap();
    assert_eq!(sim.links().count(), 0);
    let rule = "A(x~U,y~U) -> A(x~P,y~U)";
    let add = tmp.0.join("new.inp");
    fs::write(
        &add,
        format!("start reactions\n{rule}\nrate=0\nobserveLabel=changed\nend reactions\n"),
    )
    .unwrap();
    let change = tmp.0.join("active.inp");
    fs::write(
        &change,
        format!("start reactions\n{rule}\nrate=1e10\nend reactions\n"),
    )
    .unwrap();
    let zero = load(&tmp, &[&add]);
    let staged_cut = tmp.0.join("added");
    let mut held = continue_batches(&zero, &cut, &staged_cut, 1);
    assert_eq!(
        fs::read(cut.join("rng_state")).unwrap(),
        fs::read(staged_cut.join("rng_state")).unwrap()
    );
    held.step().unwrap();
    assert!(held.particle_states().all(|(_, s)| s[2] == 0));
    let active = load(&tmp, &[&add, &change]);
    let out = tmp.0.join("two");
    let direct = continue_batches(&active, &cut, &out, 2);
    let after = continue_batches(&active, &staged_cut, &tmp.0.join("edited"), 2);
    assert!(direct.snapshot() == after.snapshot());
    assert!(after.particle_states().all(|(_, s)| s[2] == 1));
    let observed = fs::read_to_string(out.join("observables_time.dat")).unwrap();
    assert!(
        observed.lines().nth(1).unwrap().ends_with(",0"),
        "{observed}"
    );
    assert!(
        observed.lines().last().unwrap().ends_with(",2"),
        "{observed}"
    );
}

#[test]
fn rigid_additions_reject_competing_parent_switches_across_batches() {
    let tmp = shared_catalyst(false);
    let d = add_catalyst(&tmp, "D");
    let e = add_catalyst(&tmp, "E");
    tmp.replace(
        "D.inp",
        "end reactions",
        "A(a2~U) -> A(a2~P)\nrate = 1e8\nend reactions",
    );
    let source = fs::read_to_string(&e).unwrap();
    for expr in ["A(a1~U) -> A(a1~P)", "A(a2~U) -> A(a2~P)"] {
        fs::write(
            &e,
            source.replace("end reactions", &format!("{expr}\nrate = 1\nend reactions")),
        )
        .unwrap();
        let err = Model::load_with_additions(tmp.input(), &[&d, &e])
            .err()
            .unwrap();
        assert!(err.contains("competing state changes"), "{err}");
    }

    // #465. A different ancillary list adds a rate to the existing
    // switch. The matching final rate replaces the unconditional trial.
    fs::write(
        &e,
        source.replace(
            "end reactions",
            "A(a2~U,a1~U) -> A(a1~U,a2~P)\nrate = 1\nend reactions",
        ),
    )
    .unwrap();
    let parent = load(&tmp, &[]);
    let first = load(&tmp, &[&d]);
    let both = load(&tmp, &[&d, &e]);
    let mut sim =
        Simulation::with_coordinates(&parent, 123, "tests/fixtures/trimers/shared-both.txt")
            .unwrap();
    let start = tmp.0.join("before");
    sim.run_to_with_cpp(0, &start).unwrap();
    let cut = tmp.0.join("after-d");
    let mut only_d = continue_batches(&first, &start, &cut, 0);
    only_d.step().unwrap();
    assert_eq!(only_d.particle_states().next().unwrap().1[1], 1);
    let staged = continue_batches(&both, &cut, &tmp.0.join("after-e"), 1);
    assert_eq!(staged.particle_states().next().unwrap().1[1], 0);
    let direct = continue_batches(&both, &start, &tmp.0.join("direct"), 1);
    assert!(staged.snapshot() == direct.snapshot());
}

#[test]
fn retrying_motion_preserves_the_switch_that_was_counted_on_a_free_site() {
    // #328. The eighth step redraws the pose of A after a P -> U change.
    let tmp = shared_catalyst(true);
    tmp.replace("short.inp", "sphereR = 100", "sphereR = 24");
    tmp.replace("short.inp", "a1~U,a2~U", "a1~U,a2~P");
    tmp.replace("short.inp", "onRate3Dka = 1e7", "onRate3Dka = 1e-10");
    let base = load(&tmp, &[]);
    let mut source =
        Simulation::with_coordinates(&base, 17, "tests/fixtures/trimers/shared-both.txt").unwrap();
    let parent = tmp.0.join("base");
    source.run_to_with_cpp(1, &parent).unwrap();
    for (kind, on, other, switch, label) in [
        ("D", "1e7", "0", "A(a2~U) -> A(a2~P)", "gate"),
        ("E", "0", "1e7", "A(a2~P) -> A(a2~U)", "reset"),
    ] {
        let path = add_catalyst(&tmp, kind);
        let input = fs::read_to_string(&path)
            .unwrap()
            .replace(" : 2", " : 24")
            .replace("kcat = 1e8", "kcat = 1e9")
            .replace("onRate3Dka = 1e7", &format!("onRate3Dka = {on}"))
            .replace("onRate3Dka = 100", &format!("onRate3Dka = {other}"))
            .replace(
                "end reactions",
                &format!("{switch}\nrate = 1e10\nobserveLabel = {label}\nend reactions"),
            );
        fs::write(path, input).unwrap();
    }
    let model = load(&tmp, &[&tmp.0.join("D.inp"), &tmp.0.join("E.inp")]);
    let mut sim = Simulation::restore(&model, parent.join("restart.rsdat")).unwrap();
    for step in 2..=8 {
        let prior = sim.particle_centers().next().unwrap();
        sim.step().unwrap();
        assert_eq!(sim.links().count(), 0);
        // #329. Redraw the incoming competitor, not the switched monomer.
        assert_eq!(sim.particle_centers().next().unwrap(), prior, "step {step}");
        assert_eq!(
            sim.particle_states().next().unwrap().1,
            [0, step % 2],
            "step {step}"
        );
    }
    let cut = tmp.0.join("eight");
    sim.run_to_with_cpp(8, &cut).unwrap();
    let observed = fs::read_to_string(cut.join("observables_time.dat")).unwrap();
    assert!(observed.lines().last().unwrap().ends_with(",0,0,3,5"));
    let resumed = continue_batches(&model, &cut, &tmp.0.join("restored"), 10);
    sim.run_to_with_cpp(10, tmp.0.join("direct")).unwrap();
    assert!(sim.snapshot() == resumed.snapshot());
}

fn split_existing_products(tmp: &Temp, sphere: bool) -> (PathBuf, PathBuf, PathBuf) {
    let mut text = compact_conditions();
    if sphere {
        text = text.replace(
            "WaterBox = [118.41,118.41,118.41]",
            "isSphere = true\n    sphereR = 100",
        );
    }
    let mut blocks = [String::new(), String::new(), String::new()];
    let (header, tail) = text.split_once("start reactions").unwrap();
    let mut active = 0;
    for line in tail.split_once("end reactions").unwrap().0.lines() {
        if let Some((reactants, _)) = line.split_once("<->") {
            active = if !reactants.contains("C(") {
                0
            } else if reactants.contains("A(") {
                1
            } else {
                2
            };
        }
        blocks[active].push_str(line);
        blocks[active].push('\n');
    }
    let write = |path: PathBuf, prefix: &str, group: &str| {
        fs::write(
            &path,
            format!("{prefix}start reactions\n{group}end reactions\n"),
        )
        .unwrap();
        path
    };
    write(tmp.input(), header, &blocks[0]);
    let ac = write(tmp.0.join("ac.add"), "", &blocks[1]);
    let cb = write(tmp.0.join("cb.add"), "", &blocks[2]);
    let both = write(
        tmp.0.join("both.add"),
        "",
        &(blocks[1].clone() + &blocks[2]),
    );
    write(tmp.0.join("original.inp"), header, &blocks.concat());
    (ac, cb, both)
}

#[test]
fn new_rigid_bindings_on_existing_templates_match_the_initial_declarations() {
    for sphere in [false, true] {
        for wide in [false, true] {
            let tmp = competing(wide);
            let (ac, cb, both) = split_existing_products(&tmp, sphere);
            let original = Model::load(tmp.0.join("original.inp"))
                .unwrap()
                .with_serial_neighbors()
                .unwrap();
            let parent = load(&tmp, &[]);
            let edited = load(&tmp, &[&ac, &cb]);
            let together = load(&tmp, &[&both]);
            let mut base = Simulation::with_coordinates(&parent, 123, JOIN).unwrap();
            let mut full = Simulation::with_coordinates(&original, 123, JOIN).unwrap();
            let dir = tmp.0.join("initial");
            base.run_to_with_cpp(0, &dir).unwrap();
            let mut separate = Simulation::restore(&edited, dir.join("restart.rsdat")).unwrap();
            let mut joint = Simulation::restore(&together, dir.join("restart.rsdat")).unwrap();
            for _ in 1..=10 {
                full.step().unwrap();
                for sim in [&mut separate, &mut joint] {
                    sim.step().unwrap();
                    assert!(sim.links().eq(full.links()));
                    assert!(sim.typed_centers().eq(full.typed_centers()));
                }
            }
        }
    }
}

fn resident_and_new_copies(joint: bool) {
    let tmp = competing(false);
    let (ac, _, _) = split_existing_products(&tmp, false);
    let input = fs::read_to_string(tmp.input()).unwrap();
    fs::write(
        tmp.input(),
        input.replacen("offRatekb = 0", "offRatekb = 0\n    observeLabel = old", 1),
    )
    .unwrap();
    let d = append_body(&tmp, "D");
    let new_type = tmp.0.join("copies.add");
    let partner = tmp.0.join("partner.add");
    let additions = fs::read_to_string(d).unwrap();
    let (molecules, reaction) = additions.split_once("start reactions").unwrap();
    fs::write(&new_type, molecules).unwrap();
    fs::write(&partner, format!("start reactions{reaction}")).unwrap();
    let combined = tmp.0.join("combined.add");
    fs::write(
        &combined,
        format!("{molecules}{}", fs::read_to_string(&ac).unwrap()),
    )
    .unwrap();
    let parent = load(&tmp, &[]);
    let mut sim = Simulation::with_coordinates(&parent, 123, JOIN).unwrap();
    let start = tmp.0.join("before");
    sim.run_to_with_cpp(1, &start).unwrap();
    assert_eq!(sim.links().count(), 1);

    let first = if joint { &combined } else { &new_type };
    let model = load(&tmp, &[first]);
    let cut = tmp.0.join("cut");
    let held = continue_batches(&model, &start, &cut, 1);
    assert_eq!(held.population(), 6);
    assert!(held.links().eq(sim.links()));
    assert!(held.typed_centers().take(3).eq(sim.typed_centers()));
    assert!(held.particle_ids().map(|p| p.0).eq(0..6));
    for (_, states) in held.particle_states().skip(3) {
        assert_eq!(&states[2..], &[0, 1]);
    }

    let adjust = rate(&tmp, "revised", AC, "1e7", "0");
    let active = if joint {
        load(&tmp, &[&combined, &partner, &adjust])
    } else {
        load(&tmp, &[&new_type, &ac, &partner, &adjust])
    };
    let after = tmp.0.join("after");
    let direct = continue_batches(&active, &start, &after, 10);
    let staged = tmp.0.join("staged");
    let resumed = continue_batches(&active, &cut, &staged, 10);
    assert!(direct.snapshot() == resumed.snapshot());
    compare_added_outputs(&after, &staged);
    // Declaring the resident product before adding the copies preserves
    // both product order and the placement stream.
    let ordered = load(&tmp, &[&ac, &new_type, &partner, &adjust]);
    let control = tmp.0.join("control");
    let split = continue_batches(&ordered, &start, &control, 10);
    assert!(direct.particle_ids().eq(split.particle_ids()));
    assert!(direct.links().eq(split.links()));
    compare_added_outputs(&after, &control);
}

#[test]
fn add_a_template_together_with_a_resident_binding() {
    resident_and_new_copies(true);
}

#[test]
fn add_a_template_before_declaring_its_partner() {
    resident_and_new_copies(false);
}

#[test]
fn existing_rigid_partners_keep_bonds_across_new_products_and_rate_edits() {
    for sphere in [false, true] {
        let tmp = competing(true);
        let (ac, cb, _) = split_existing_products(&tmp, sphere);
        let parent = load(&tmp, &[]);
        let mut sim = Simulation::with_coordinates(&parent, 123, JOIN).unwrap();
        let work = tmp.0.join("before");
        sim.run_to_with_cpp(1, &work).unwrap();
        assert_eq!(sim.links().count(), 1);
        let off = rate(&tmp, "pause", AC, "0", "0");
        let on = rate(&tmp, "active", AC, "1", "0");
        let current = load(&tmp, &[&ac, &off, &cb, &on]);
        let mut next = Simulation::restore(&current, work.join("restart.rsdat")).unwrap();
        assert!(next.links().eq(sim.links()));
        assert!(next.typed_centers().eq(sim.typed_centers()));
        let cut = tmp.0.join("after");
        next.run_to_with_cpp(1, &cut).unwrap();
        let mut text = Simulation::import_cpp_with_rng(
            &current,
            cut.join("restart.dat"),
            cut.join("rng_state"),
        )
        .unwrap();
        for _ in 2..=10 {
            next.step().unwrap();
            text.step().unwrap();
            assert!(next.links().eq(text.links()));
        }
        assert!(Model::load_with_additions(tmp.input(), &[&ac, &ac]).is_err());
    }
}

#[test]
fn add_bindings_between_residents_after_births_and_removals() {
    for sphere in [false, true] {
        let tmp = competing(false);
        let (ac, cb, both) = split_existing_products(&tmp, sphere);
        for name in ["A", "B", "C"] {
            tmp.replace(
                &format!("{name}.mol"),
                "countTransition = true",
                "countTransition = false",
            );
        }
        tmp.replace(
            "short.inp",
            "end reactions",
            "0 -> C(c1,c2)
    rate = 6.4
    observeLabel = fresh
    C(c1,c2) -> 0
    rate = 2e6
    observeLabel = lost
end reactions",
        );
        let base = load(&tmp, &[]);
        let mut sim = Simulation::with_coordinates(&base, 123, JOIN).unwrap();
        let parent = tmp.0.join("parent");
        sim.run_to_with_cpp(5, &parent).unwrap();
        assert_eq!(sim.links().count(), 1);
        assert!(sim.particle_ids().any(|id| id.0 > 2));
        assert!(sim.particle_ids().all(|id| id.0 != 2));

        let one = load(&tmp, &[&ac]);
        let middle = tmp.0.join("middle");
        let partial = continue_batches(&one, &parent, &middle, 5);
        assert!(sim.particle_ids().eq(partial.particle_ids()));
        assert!(sim.links().eq(partial.links()));
        let two = load(&tmp, &[&ac, &cb]);
        let two_path = tmp.0.join("separate");
        let split = continue_batches(&two, &middle, &two_path, 10);
        let joint = load(&tmp, &[&both]);
        let joint_path = tmp.0.join("joint");
        let together = continue_batches(&joint, &parent, &joint_path, 10);
        assert!(split.particle_ids().eq(together.particle_ids()));
        compare_added_outputs(&two_path, &joint_path);
    }
}

#[test]
fn new_binding_preserves_single_template_turnover_sequence() {
    for sphere in [false, true] {
        let tmp = case(true, sphere, "1");
        let text = fs::read_to_string(tmp.input()).unwrap();
        let (_, reactions) = text.split_once("start reactions").unwrap();
        let pair = reactions
            .split_once("end reactions")
            .unwrap()
            .0
            .replace(CONTACT, "A(x) + A(y) <-> A(x!1).A(y!1)");
        let addition = tmp.0.join("extra.add");
        fs::write(&addition, format!("start reactions\n{pair}end reactions\n")).unwrap();
        let parent = text.replace(
            "end reactions",
            "0 -> A(c,q,x,y)
    rate = 0.8
    observeLabel = added
    A(c,q,x,y) -> 0
    rate = 8e5
    observeLabel = lost
end reactions",
        );
        fs::write(tmp.input(), &parent).unwrap();
        let base = load(&tmp, &[]);
        let edited = load(&tmp, &[&addition]);
        fs::write(
            tmp.input(),
            parent.replace("end reactions", &format!("{pair}end reactions")),
        )
        .unwrap();
        let full = load(&tmp, &[]);
        let mut before = Simulation::with_coordinates(&base, 123, COORDS).unwrap();
        let start = tmp.0.join("initial");
        before.run_to_with_cpp(0, &start).unwrap();
        let edited_path = tmp.0.join("edited");
        let after = continue_batches(&edited, &start, &edited_path, 10);
        let mut fresh = Simulation::with_coordinates(&full, 123, COORDS).unwrap();
        let full_path = tmp.0.join("full");
        fresh.run_to_with_cpp(10, &full_path).unwrap();
        assert!(after.particle_ids().eq(fresh.particle_ids()));
        compare_added_outputs(&edited_path, &full_path);
    }
}

#[test]
fn fixed_two_site_archives_preserve_symmetry_cluster_mode_and_unused_types() {
    for name in ["symmetric", "cluster", "vacant"] {
        let tmp = Temp::case("homoTrimer");
        let mut input = include_str!("fixtures/sites/homoTrimer-cycle.inp").to_owned();
        let coords = tmp.0.join("coords");
        fs::copy(COORDS, &coords).unwrap();
        let (key, wrong) = match name {
            "symmetric" => {
                input = input.replace("A(q", "A(c");
                // Put the rotated c sites 0.732 nm apart (seed 123).
                tmp.replace("coords", "-1.363   1.496   0.791", "-1.105   2.472   0.451");
                ("1 1 0 0\n0  A(c!1).A(c!1)", "1 0 0 0\n0  A(c!1).A(c!1)")
            }
            "cluster" => {
                input = input.replace("end parameters", "clusterOverlapCheck=true\nend parameters");
                ("clusterOverlapCheck = 1", "clusterOverlapCheck = 0")
            }
            _ => {
                input = input.replace("A : 2", "A : 2\n    B : 0");
                let a = fs::read_to_string(tmp.0.join("A.mol")).unwrap();
                fs::write(tmp.0.join("B.mol"), a.replace("Name  = A", "Name  = B")).unwrap();
                ("#MolTemplates\n2 2 0\n", "#MolTemplates\n2 1 1\n")
            }
        };
        fs::write(tmp.input(), input).unwrap();
        let model = load(&tmp, &[]);
        let mut direct = Simulation::with_coordinates(&model, 123, &coords).unwrap();
        for step in [1, 2] {
            let out = tmp.0.join(format!("cut{step}"));
            direct.run_to_with_cpp(step, &out).unwrap();
            assert_eq!(direct.links().count(), usize::from(step == 1), "{name}");
            let archived = out.join("restart.dat");
            let rng = out.join("rng_state");
            let mut loaded = Simulation::import_cpp_with_rng(&model, &archived, &rng).unwrap();
            let native = Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
            let reference = direct.snapshot();
            assert_eq!(native.snapshot(), reference);
            let serial = loaded.snapshot();
            let mut a = reference.lines();
            let mut b = serial.lines();
            // The checksum covers the payload, including any reconstructed offsets.
            assert_eq!(
                a.next().unwrap().rsplit_once(' ').unwrap().0,
                b.next().unwrap().rsplit_once(' ').unwrap().0
            );
            assert_eq!(a.next(), b.next());
            assert_eq!(a.next(), b.next());
            for _ in 0..2 {
                let left: Vec<_> = a.next().unwrap().split_whitespace().collect();
                let right: Vec<_> = b.next().unwrap().split_whitespace().collect();
                assert_eq!(left[..5], right[..5]);
                assert_eq!(left[11..], right[11..]);
                for j in 5..11 {
                    let center: f64 = left[2 + (j - 5) % 3].parse().unwrap();
                    let offset: f64 = left[j].parse().unwrap();
                    let absolute: f64 = format!("{:.20}", center + offset).parse().unwrap();
                    assert_eq!(
                        absolute - center,
                        right[j].parse::<f64>().unwrap(),
                        "{name} {step} {j}"
                    );
                }
            }
            assert!(a.eq(b));
            let mut next = direct.clone();
            let expected = out.join("from-native");
            let resumed = out.join("from-text");
            next.run_to_with_cpp(step + 1, &expected).unwrap();
            loaded.run_to_with_cpp(step + 1, &resumed).unwrap();
            for file in [
                "copy_numbers_time.dat",
                "trajectory.xyz",
                "final_coords.xyz",
                "rng_state",
                "event_counters_time.dat",
            ] {
                assert!(
                    fs::read(expected.join(file)).unwrap() == fs::read(resumed.join(file)).unwrap(),
                    "{name} {step} {file}"
                );
            }
            let recovered = Simulation::restore(&model, resumed.join("restart.rsdat")).unwrap();
            assert_eq!(recovered.snapshot(), loaded.snapshot());
            let text = fs::read_to_string(&archived).unwrap();
            assert!(text.contains(key));
            fs::write(&archived, text.replacen(key, wrong, 1)).unwrap();
            assert!(
                Simulation::import_cpp_with_rng(&model, &archived, &rng).is_err(),
                "{name}"
            );
        }
    }
}
