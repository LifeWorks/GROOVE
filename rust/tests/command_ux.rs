use std::process::Command;

const GROOVE: &str = env!("CARGO_BIN_EXE_groove");
const DATA: &str = env!("CARGO_BIN_EXE_nerdss-data");

fn query(program: &str, args: &[&str]) -> String {
    let output = Command::new(program).args(args).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn version_uses_the_canonical_name_and_preserves_legacy_verbosity() {
    for (binary, canonical) in [
        (GROOVE, "groove"),
        (env!("CARGO_BIN_EXE_nerdss-rs"), "groove"),
        (DATA, "nerdss-data"),
    ] {
        let expected = format!("{canonical} {}\n", env!("CARGO_PKG_VERSION"));
        for flag in ["-V", "--version"] {
            assert_eq!(query(binary, &[flag]), expected);
        }
    }
    let validate = |extra: &[&str]| {
        Command::new(GROOVE)
            .args(extra)
            .args(["-f", "tests/fixtures/pair/short.inp", "--check"])
            .output()
            .unwrap()
    };
    let normal = validate(&[]);
    assert!(normal.status.success());
    assert_eq!(normal.stdout, b"native input valid, last iteration 10\n");
    assert!(String::from_utf8_lossy(&normal.stderr).contains("Experimental point pairs."));
    for flag in ["-v", "-vv", "--verbose"] {
        let verbose = validate(&[flag]);
        assert_eq!(verbose.status, normal.status);
        assert_eq!(verbose.stdout, normal.stdout);
        assert_eq!(verbose.stderr, normal.stderr);
    }
}

#[test]
fn help_covers_restart_and_the_reader_can_show_one_command() {
    let help = query(GROOVE, &["--help"]);
    assert!(help.contains("-r first/restart.rsdat --until 10 --out second"));
    assert!(!help.contains("--distributed"));
    let all = query(DATA, &["--help"]);
    for line in all.lines().filter(|line| line.starts_with("nerdss-data ")) {
        let name = line.split_whitespace().nth(1).unwrap();
        assert_eq!(query(DATA, &[name, "--help"]).trim_end(), line);
    }
    assert!(query(DATA, &["join", "-h"]).starts_with("nerdss-data join counts|"));
    assert!(!Command::new(DATA)
        .args(["unlisted", "--help"])
        .output()
        .unwrap()
        .status
        .success());
}

#[test]
fn studio_keeps_the_default_and_allows_explicit_interface_selection() {
    for name in ["studio", "gui"] {
        let help = query(GROOVE, &[name, "--help"]);
        assert!(help.contains("default uses the optional Python Qt"));
        for flag in ["--qt", "--tk", "--native"] {
            assert!(help.contains(flag));
        }
        assert_eq!(help, query(GROOVE, &[name, "--qt", "-h"]));
        for incompatible in ["--tk", "--native", "--qt"] {
            let out = Command::new(GROOVE)
                .args([name, "--qt", incompatible])
                .output()
                .unwrap();
            assert!(!out.status.success());
            assert!(String::from_utf8_lossy(&out.stderr).contains("Choose one Studio"));
        }
    }
}

#[test]
fn existing_directory_and_missing_parent_give_different_actions() {
    let absent = format!("missing-parent-{}/segment", std::process::id());
    for (path, hint) in [
        (".", "Choose a new --out directory"),
        (absent.as_str(), "Create the parent directory"),
    ] {
        let out = Command::new(GROOVE)
            .args([
                "-f",
                "tests/fixtures/pair/short.inp",
                "-c",
                "tests/fixtures/pair/contact.txt",
                "--until",
                "1",
                "--out",
                path,
            ])
            .output()
            .unwrap();
        assert!(!out.status.success());
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(err.contains(hint), "{err}");
    }
}
