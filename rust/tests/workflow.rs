use nerdss_rs::{editor::Inventory, Model};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

struct Project(PathBuf);
impl Project {
    fn new(fixture: &str, inp: &str) -> Self {
        static ID: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "groove-workflow-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        let dir = Path::new("tests/fixtures").join(fixture);
        fs::copy(dir.join(inp), path.join("parms.inp")).unwrap();
        for item in fs::read_dir(&dir).unwrap() {
            let file = item.unwrap();
            if file.path().extension().is_some_and(|s| s == "mol") {
                fs::copy(file.path(), path.join(file.file_name())).unwrap();
            }
        }
        Self(path)
    }
    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_groove"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }
    fn ok(&self, args: &[&str]) -> String {
        let out = self.run(args);
        assert!(
            out.status.success(),
            "{}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }
    fn text(&self, name: &str) -> String {
        fs::read_to_string(self.0.join(name)).unwrap()
    }
}
impl Drop for Project {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}

#[test]
fn built_in_example_is_the_original_portable_project_in_a_fresh_directory() {
    let p = Project::new("sites/replay", "model.inp");
    let name = "first project β";
    let args = ["model", "example", "--out", name];
    let summary = p.ok(&args);
    let root = Path::new("tests/fixtures/sites/replay");
    let expected = nerdss_rs::ModelProject::capture(
        &root.join("model.inp"),
        Some(&root.join("coords.txt")),
        false,
    )
    .unwrap();
    let example = nerdss_rs::workflow::example_project().unwrap();
    assert_eq!(example.to_json(), expected.to_json());
    for (file, contents) in example.files() {
        assert_eq!(&p.text(&format!("{name}/{file}")), contents);
    }
    let json = p.ok(&[
        "model",
        "pack",
        "first project β/model.inp",
        "--coordinates",
        "first project β/coords.txt",
        "--out",
        "saved.json",
    ]);
    assert_eq!(summary, json);
    assert_eq!(summary, p.ok(&["model", "summary", "saved.json"]));
    let original = p.0.join(name).join("model.inp");
    fs::write(&original, "my edited copy").unwrap();
    let error = p.run(&args);
    assert_eq!(error.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&error.stderr).contains("choose a new directory"));
    assert_eq!(fs::read_to_string(original).unwrap(), "my edited copy");
    assert!(!p.run(&["model", "example"]).status.success());
}

#[test]
fn forward_and_reverse_boundary_changes_match_the_accepted_control() {
    let p = Project::new("sites/replay", "model.inp");
    let original = p.text("parms.inp");
    p.ok(&[
        "model",
        "edit",
        "parms.inp",
        "--set",
        "isSphere=true",
        "--set",
        "sphereR=30",
        "--out",
        "sphere.inp",
    ]);
    assert_eq!(original, p.text("parms.inp"));
    let sphere = p.0.join("sphere.inp");
    assert_eq!(
        p.text("sphere.inp"),
        original.replace(
            "WaterBox = [60, 60, 60]",
            "isSphere = true\n    sphereR = 30"
        )
    );
    assert_eq!(Model::load(&sphere).unwrap().sphere_radius(), Some(30.));
    p.ok(&[
        "model",
        "edit",
        "sphere.inp",
        "--in-place",
        "--set",
        "sphereR=32",
    ]);
    assert_eq!(Model::load(&sphere).unwrap().sphere_radius(), Some(32.));
    p.ok(&[
        "model",
        "edit",
        "sphere.inp",
        "--in-place",
        "--set",
        "WaterBox=[60, 60, 60]",
    ]);
    assert_eq!(p.text("sphere.inp"), original);
    p.ok(&["model", "check", "sphere.inp"]);
}

#[test]
fn scoped_changes_preserve_comments_crlf_and_unselected_reactions() {
    let p = Project::new("flat_free", "states.inp");
    let raw = p.text("parms.inp").replace('\n', "\r\n");
    fs::write(p.0.join("parms.inp"), &raw).unwrap();
    p.ok(&[
        "model",
        "edit",
        "parms.inp",
        "--set",
        "nitr=15",
        "--section",
        "molecules",
        "--set",
        "A=8",
        "--reaction",
        "A(ser~U)->A(ser~P)",
        "--set",
        "rate=25",
        "--in-place",
    ]);
    let expected = raw
        .replace("nItr = 11", "nItr = 15")
        .replace("A:12", "A:8")
        .replace("rate = 3000000", "rate = 25");
    assert_eq!(p.text("parms.inp"), expected);
    assert_eq!(p.ok(&["model", "show", "parms.inp"]), expected);
    let view = p.ok(&["inspect", "--json", "parms.inp"]);
    assert!(
        view.contains("\"reaction\":\"A(ser~U) -> A(ser~P)\",\"name\":\"rate\",\"value\":\"25\"")
    );
    let data = Inventory::read(&p.0.join("parms.inp")).unwrap();
    assert_eq!(data.reactions.len(), 2);
    assert!(p.ok(&["check", "parms.inp"]).contains("last iteration 14"));
}

#[test]
fn reject_invalid_changes_and_never_overwrite_a_destination() {
    let p = Project::new("flat_free", "states.inp");
    let initial = p.text("parms.inp");
    for edit in [
        "nItr=-2",
        "timeStep=-1",
        "A=-1",
        "missing=2",
        "rate=1",
        "nItr=1\nA:3",
        "WaterBox=[-1,1,1]",
        "sphereR=9",
        "isSphere=true",
    ] {
        let out = p.run(&["model", "edit", "parms.inp", "--in-place", "--set", edit]);
        assert!(!out.status.success(), "{edit}");
        assert_eq!(p.text("parms.inp"), initial);
    }
    for args in [
        vec!["--set", "A=2"],
        vec!["--set", "A=3", "--out", "parms.inp"],
        vec!["--set", "A=3", "--set", "a=9", "--in-place"],
    ] {
        let mut cmd = vec!["model", "edit", "parms.inp"];
        cmd.extend(args);
        assert!(!p.run(&cmd).status.success());
    }
    assert_eq!(p.text("parms.inp"), initial);
}

#[test]
fn template_editor_extends_states_and_rejects_unknown_sites() {
    let p = Project::new("flat_free", "states.inp");
    let raw = p.text("A.mol");
    p.ok(&[
        "model",
        "edit",
        "A.mol",
        "--set",
        "D=[25,25,0]",
        "--states",
        "ser=X,Y",
        "--in-place",
    ]);
    let current = raw
        .replace("[20.0,20.0,0.0]", "[25,25,0]")
        .replace("ser~U~P", "ser~U~P~X~Y");
    assert_eq!(p.text("A.mol"), current);
    for state in ["ser=XX", "ser=X", "COM=S", "missing=U", "ser=Z,Z"] {
        assert!(!p
            .run(&["model", "edit", "A.mol", "--states", state, "--in-place"])
            .status
            .success());
        assert_eq!(p.text("A.mol"), current);
    }
    p.ok(&["check", "parms.inp"]);
    let q = Project::new("sites/replay", "model.inp");
    q.ok(&["model", "edit", "A.mol", "--states", "c=U,P", "--in-place"]);
    assert!(q.text("A.mol").ends_with("state = c~U~P\n"));
}

fn replay() -> Project {
    let p = Project::new("sites/replay", "model.inp");
    fs::copy(
        "tests/fixtures/sites/replay/coords.txt",
        p.0.join("coords.pdb"),
    )
    .unwrap();
    p
}

#[test]
fn replicas_match_direct_seeds_in_request_order() {
    let p = replay();
    let raw = p.ok(&[
        "batch",
        "start",
        "parms.inp",
        "--out",
        "batch",
        "--indices",
        "2,1",
        "--jobs",
        "2",
        "-c",
        "coords.pdb",
    ]);
    assert!(raw.starts_with("[{\"index\":2,"));
    assert_eq!(raw.matches("\"status\":\"completed\"").count(), 2);
    for i in ["1", "2"] {
        let folder = format!("direct{i}");
        p.ok(&[
            "run",
            "parms.inp",
            "-c",
            "coords.pdb",
            "-s",
            i,
            "--out",
            &folder,
        ]);
        let receipt = p.text(&format!("batch/{i}/run.json"));
        assert!(receipt.contains(&format!("\"effective_seed\":{i},")));
        assert!(receipt.contains(&format!("\"-s\",\"{i}\"")));
        for file in [
            "restart.rsdat",
            "copy_numbers_time.dat",
            "transition_matrix_time.dat",
            "histogram_complexes_time.dat",
        ] {
            assert_eq!(
                fs::read(p.0.join(&folder).join(file)).unwrap(),
                fs::read(p.0.join(format!("batch/{i}/DATA/{file}"))).unwrap()
            );
        }
    }
    assert_ne!(
        fs::read(p.0.join("direct1/restart.rsdat")).unwrap(),
        fs::read(p.0.join("direct2/restart.rsdat")).unwrap()
    );
    let first = p.text("batch/1/run.json");
    let reattempt = p.run(&[
        "batch",
        "start",
        "parms.inp",
        "--out",
        "batch",
        "--indices",
        "3,1",
    ]);
    assert!(!reattempt.status.success());
    assert!(!p.0.join("batch/3").exists());
    assert_eq!(first, p.text("batch/1/run.json"));
    let status = p.ok(&["batch", "status", "batch"]);
    assert!(status.starts_with("[{\"index\":1,") && status.contains(first.trim()));
    p.ok(&[
        "batch",
        "start",
        "parms.inp",
        "--indices",
        "42",
        "--seeds",
        "2",
        "--out",
        "again",
        "-c",
        "coords.pdb",
    ]);
    assert_eq!(
        fs::read(p.0.join("again/42/DATA/restart.rsdat")).unwrap(),
        fs::read(p.0.join("direct2/restart.rsdat")).unwrap()
    );
}

#[test]
fn failed_validation_creates_no_replicas() {
    let p = replay();
    for extra in [
        vec!["--indices", "2,2"],
        vec!["--indices", "1,2", "--seeds", "0,4357"],
        vec!["--indices", "3,4", "--seeds", "8,8"],
        vec!["--indices", "1,2", "--seeds", "8"],
        vec!["--indices", "1,2", "--seed", "4294967295"],
        vec!["--jobs", "0"],
    ] {
        let mut args = vec!["batch", "start", "parms.inp", "--out", "new"];
        args.extend(extra);
        assert!(!p.run(&args).status.success());
        assert!(!p.0.join("new").exists());
    }
}

#[test]
fn multiple_continuations_use_the_saved_input_and_uninterrupted_rng() {
    let p = replay();
    p.ok(&["-f", "parms.inp", "-c", "coords.pdb", "--out", "full"]);
    p.ok(&[
        "batch",
        "start",
        "parms.inp",
        "--out",
        "study",
        "--until",
        "1",
        "-c",
        "coords.pdb",
    ]);
    fs::write(p.0.join("parms.inp"), "edited later").unwrap();
    assert!(!p
        .run(&["batch", "resume", "study", "--name", "bad", "--seed", "123"])
        .status
        .success());
    assert!(!p.0.join("study/1/bad").exists());
    let result = p.ok(&[
        "batch", "resume", "study", "--name", "middle", "--until", "3",
    ]);
    assert!(result.contains("\"seed\":null"));
    assert!(!result.contains("\"-s\""));
    p.ok(&[
        "batch", "resume", "study", "--name", "end", "--from", "middle",
    ]);
    assert_eq!(
        fs::read(p.0.join("full/restart.rsdat")).unwrap(),
        fs::read(p.0.join("study/1/end/DATA/restart.rsdat")).unwrap()
    );
    let counts = p.ok(&[
        "export",
        "join",
        "counts",
        "study/1/DATA/copy_numbers_time.dat",
        "study/1/middle/DATA/copy_numbers_time.dat",
        "study/1/end/DATA/copy_numbers_time.dat",
    ]);
    assert_eq!(counts, p.text("full/copy_numbers_time.dat"));
    assert_eq!(
        p.ok(&["batch", "status", "study"])
            .matches("\"status\":\"completed\"")
            .count(),
        3
    );
}

#[test]
fn retain_logs_and_return_failure_after_all_replicas_finish() {
    let p = replay();
    fs::write(p.0.join("A.mol"), "not a template").unwrap();
    let output = p.run(&[
        "batch",
        "start",
        "parms.inp",
        "--out",
        "attempts",
        "--indices",
        "1,3",
        "--jobs",
        "2",
    ]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("output.log"));
    for index in [1, 3] {
        let dir = format!("attempts/{index}");
        let journal = p.text(&format!("{dir}/run.json"));
        assert!(journal.contains("\"status\":\"failed\""));
        assert!(!p.text(&format!("{dir}/output.log")).is_empty());
        assert_eq!(p.text(&format!("{dir}/A.mol")), "not a template");
    }
}

#[test]
fn legacy_continuation_stages_the_gsl_companion_and_marks_its_absence() {
    let p = Project::new("flat_free", "states.inp");
    let dir = p.0.join("study/1/DATA");
    fs::create_dir_all(&dir).unwrap();
    fs::copy(
        "tests/fixtures/flat_free/states-5.txt",
        dir.join("restart.dat"),
    )
    .unwrap();
    fs::copy(
        "tests/fixtures/flat_free/states-5.bin",
        dir.join("rng_state"),
    )
    .unwrap();
    p.ok(&["-r", "study/1/DATA/restart.dat", "--out", "direct"]);
    let paired = p.ok(&[
        "batch",
        "resume",
        "study",
        "--name",
        "continued",
        "--legacy-restart",
    ]);
    assert!(paired.contains("\"stream\":\"historical_rng_state\""));
    assert_eq!(
        fs::read(p.0.join("direct/restart.rsdat")).unwrap(),
        fs::read(p.0.join("study/1/continued/DATA/restart.rsdat")).unwrap()
    );
    fs::rename(dir.join("rng_state"), dir.join("saved")).unwrap();
    p.ok(&["-r", "study/1/DATA/restart.dat", "--out", "unpaired"]);
    let fallback = p.ok(&[
        "batch",
        "resume",
        "study",
        "--name",
        "other",
        "--legacy-restart",
    ]);
    assert!(fallback.contains("\"stream\":\"historical_no_companion\""));
    assert_eq!(
        fs::read(p.0.join("unpaired/restart.rsdat")).unwrap(),
        fs::read(p.0.join("study/1/other/DATA/restart.rsdat")).unwrap()
    );
    assert_ne!(
        fs::read(p.0.join("direct/restart.rsdat")).unwrap(),
        fs::read(p.0.join("unpaired/restart.rsdat")).unwrap()
    );
}

#[test]
fn workflow_help_preserves_the_requested_entrypoint() {
    let p = Project::new("sites/replay", "model.inp");
    let help = p.ok(&["help"]);
    for flag in ["-h", "--help"] {
        assert_eq!(help, p.ok(&[flag]));
    }
    assert!(help.contains("First run and restart"));
    for command in [
        "doctor", "check", "run", "restart", "model", "batch", "inspect", "analyze", "export",
        "convert", "plot", "movie", "gui", "studio", "migrate", "study",
    ] {
        assert!(help.contains(&format!("groove {command} ")));
        if command != "study" {
            let page = p.ok(&[command, "--help"]);
            assert!(
                page.lines()
                    .any(|line| line.split_whitespace().take(2).eq(["groove", command])),
                "missing syntax for {command}: {page}"
            );
        }
    }
    assert!(p
        .ok(&["analyze", "counts", "-h"])
        .starts_with("groove analyze counts "));
    assert!(help.contains("studio --native --trajectory RUN"));
    for alias in ["studio", "gui"] {
        assert!(p
            .ok(&[alias, "--help"])
            .contains("--trajectory PATH [--model FILE.inp] [--pdb | --xyz] [--segment]"));
    }
    assert!(p.ok(&["convert", "--help"]).contains("convert simularium"));
    assert!(p.ok(&["inspect", "--help"]).contains("FILE.mol"));
    assert!(p.ok(&["doctor"]).contains("Built in: serial"));
    let failure = p.run(&["analyze", "unknown", "--help"]);
    assert!(!failure.status.success());
    assert!(String::from_utf8_lossy(&failure.stderr).contains("groove analyze --help"));
}

#[test]
fn svg_series_preserve_gaps_quotes_and_original_values() {
    let p = Project::new("sites/replay", "model.inp");
    let table = p.0.join("chart.csv");
    fs::write(
        &table,
        "x,\"a, \"\"b\"\"\",c\r\n0,1,0\r\n1,2,NaN\r\n2,,4\r\n3,3,6\r\n",
    )
    .unwrap();
    let out = p.ok(&[
        "plot",
        "chart.csv",
        "--y",
        "a, \"b\"",
        "--y",
        "c",
        "--xlim",
        "0",
        "4",
        "--ylim",
        "0",
        "7",
        "--title",
        "α < β & γ",
        "--out",
        "-",
    ]);
    assert!(out.contains("α &lt; β &amp; γ"));
    assert!(out.contains("data-series=\"a, &quot;b&quot;\""));
    assert_eq!(out.matches("data-x=").count(), 6);
    assert!(!out.contains("NaN"));
    assert!(out.contains("M110.0000 375.0000L270.0000 325.0000M590.0000 275.0000"));
    assert!(out.contains("M110.0000 425.0000M430.0000 225.0000L590.0000 125.0000"));
    let args = ["plot", "chart.csv", "--y", "c", "--out", "c.svg"];
    p.ok(&args);
    let before = p.text("c.svg");
    assert!(!p.run(&args).status.success());
    assert_eq!(before, p.text("c.svg"));
}

#[test]
fn svg_rejects_ambiguous_headers_bad_values_and_invalid_ranges() {
    let p = Project::new("sites/replay", "model.inp");
    for (csv, reason) in [
        ("x,y,y\n0,1,2", "ambiguous"),
        ("x,b\n0,1", "unknown column"),
        ("x,y\n0,\n1,NaN", "no finite"),
        ("x,y\n0,text", "line 2"),
        ("x,\"y\n", "unterminated"),
    ] {
        fs::write(p.0.join("a.csv"), csv).unwrap();
        let out = p.run(&["plot", "a.csv", "--y", "y", "--out", "a.svg"]);
        assert!(!out.status.success());
        assert!(String::from_utf8_lossy(&out.stderr).contains(reason));
        assert!(!p.0.join("a.svg").exists());
    }
    fs::write(p.0.join("a.csv"), "x,y\n1,5\n").unwrap();
    assert!(p
        .ok(&["plot", "a.csv", "--y", "y", "--out", "-"])
        .contains("data-y=\"5\""));
    assert!(!p
        .run(&["plot", "a.csv", "--y", "y", "--out", "-", "--ylim", "2", "1"])
        .status
        .success());
}

#[cfg(feature = "candidate-search")]
#[test]
fn replica_and_spatial_batch_apis_coexist() {
    use nerdss_rs::batch::{contacts, cpu_contacts, Batch, CandidateSearch, Reference, Site};

    let plan = Batch::new("groove".into(), "examples".into());
    assert_eq!(plan.streams().unwrap(), [Some(1)]);
    let reference: &dyn CandidateSearch = &Reference;
    let sites: &[Site] = &[];
    assert!(contacts(sites, 1., reference).unwrap().is_empty());
    assert!(cpu_contacts(sites, 1., None).unwrap().is_empty());
}

#[test]
fn interactive_drafts_are_lossless_checked_and_recoverable() {
    use nerdss_rs::editor::{check_draft, replace_value, save_draft};
    let p = Project::new("sites/replay", "model.inp");
    let source = p.0.join("parms.inp");
    let base = p.text("parms.inp");
    let original = base
        .replace("nItr = 5", "nItr = 5   # sample")
        .replace('\n', "\r\n");
    fs::write(&source, &original).unwrap();
    let changed = replace_value(&original, false, 2, "7").unwrap();
    assert_eq!(changed, original.replace("5   #", "7   #"));
    let check = check_draft(&source, &changed, false).unwrap();
    assert_eq!(
        (check.last_step, check.types, check.reactions),
        (Some(6), 1, 1)
    );
    let annotated = changed.replace("nItr = 7", "annotation = abc\r\n  nItr = 7");
    let with_note = check_draft(&source, &annotated, false).unwrap();
    assert!(with_note.notes.iter().any(|s| s.contains("annotation")));
    assert_eq!(
        check_draft(&source, &changed, false).unwrap().notes,
        check.notes
    );
    assert!(replace_value(&original, false, 2, "7\n  timeStep=5").is_err());
    assert!(check_draft(&source, &changed.replace("nItr = 7", "nItr = bad"), false).is_err());
    let copied = p.0.join("copy.inp");
    save_draft(&source, Some(&copied), &original, &changed, false).unwrap();
    assert_eq!(p.text("copy.inp"), changed);
    assert_eq!(p.text("parms.inp"), original);
    assert!(save_draft(&source, Some(&copied), &original, &changed, false).is_err());
    let backup = save_draft(&source, None, &original, &changed, false)
        .unwrap()
        .unwrap();
    assert_eq!(fs::read_to_string(backup).unwrap(), original);
    assert!(save_draft(&source, None, &original, &changed, false).is_err());
    assert_eq!(p.text("parms.inp"), changed);
    let template = p.text("A.mol");
    check_draft(&p.0.join("A.mol"), &template, false).unwrap();
}

#[test]
fn typed_preflight_matches_both_fresh_and_continued_runs() {
    use nerdss_rs::analysis::{copy_numbers_until, join_segments, observables_until, SegmentKind};
    use nerdss_rs::batch::{sampled_progress, Batch, Resume, Seeds};
    let p = Project::new("sites/replay", "model.inp");
    let root = p.0.join("experiment");
    let mut b = Batch::new(env!("CARGO_BIN_EXE_groove").into(), root.clone());
    b.input = Some(p.0.join("parms.inp"));
    b.coordinates = Some(fs::canonicalize("tests/fixtures/sites/replay/coords.txt").unwrap());
    b.seeds = Seeds::Explicit(vec![123]);
    b.until = Some(2);
    let one = b.preview().unwrap().remove(0);
    assert!(!root.exists());
    assert_eq!(one.seed, Some(123));
    assert!(one.command.windows(2).any(|a| a == ["-s", "123"]));
    assert_eq!(b.run().unwrap()[0].code, Some(0));
    let counts = one.directory.join("DATA/copy_numbers_time.dat");
    use nerdss_rs::analysis::{sum_columns, transition_history, transition_snapshot, Histogram};
    let data = one.directory.join("DATA");
    let h = Histogram::read(data.join("histogram_complexes_time.dat").to_str().unwrap()).unwrap();
    let bins = h.frequencies(1).unwrap();
    assert_eq!(bins.get(&1), Some(&1));
    assert_eq!(bins.get(&2), Some(&1));
    assert!(h.frequencies(3).is_err());
    let path = data.join("transition_matrix_time.dat");
    let file = path.to_str().unwrap();
    let history = transition_history(file, Some("A")).unwrap();
    let end = transition_snapshot(file, Some("A"), None, true).unwrap();
    assert_eq!(history.last().unwrap().matrix, end.matrix);
    assert_eq!(history.last().unwrap().lifetimes, end.lifetimes);
    let window = Some((0., end.time));
    assert!(transition_snapshot(file, Some("A"), window, true).is_err());
    let delta = transition_snapshot(file, Some("A"), window, false).unwrap();
    assert_eq!(
        delta.matrix,
        nerdss_rs::analysis::difference(&history[0].matrix, end.matrix).unwrap()
    );
    let table = copy_numbers_until(counts.to_str().unwrap(), || false).unwrap();
    assert_eq!(
        sum_columns([&table.columns[0][..], &table.columns[2][..]]).unwrap(),
        [3, 3, 3]
    );
    assert!(sum_columns([&[2][..], &[1, 2][..]]).is_err());
    let progress = sampled_progress(&counts, 0.3, 4).unwrap();
    assert_eq!((progress.sampled_step, progress.percent), (Some(2), 50));
    let path = counts.to_str().unwrap();
    assert!(copy_numbers_until(path, || true).is_err());
    assert_eq!(
        copy_numbers_until(path, || false).unwrap().columns[0],
        [3, 2, 3]
    );
    let mut r = Batch::new(b.executable.clone(), root);
    r.resume = Some(Resume {
        from: None,
        name: "part2".to_owned(),
        legacy: false,
    });
    r.until = Some(4);
    let two = r.preview().unwrap().remove(0);
    assert_eq!((two.seed, two.initial_seed), (None, Some(123)));
    assert!(!two.command.iter().any(|a| a == "-s"));
    assert_eq!(r.run().unwrap()[0].code, Some(0));
    let mut out = vec![];
    join_segments(
        SegmentKind::Counts,
        &[
            path.to_owned(),
            two.directory
                .join("DATA/copy_numbers_time.dat")
                .display()
                .to_string(),
        ],
        &mut out,
    )
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap().lines().count(), 6);
    let obs = p.0.join("obs.dat");
    fs::write(&obs, "Time (s),obs\n0,-1\n0,18446744073709551616\n").unwrap();
    assert_eq!(
        observables_until(obs.to_str().unwrap(), || false)
            .unwrap()
            .columns[0],
        [-1, 18446744073709551616i128]
    );
}
