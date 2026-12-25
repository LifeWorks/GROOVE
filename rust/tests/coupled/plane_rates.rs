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
