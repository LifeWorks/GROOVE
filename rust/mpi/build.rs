//! Open MPI uses pointers to exported objects for its predefined handles.
//! Other implementations have different ABIs, even for MPI_COMM_WORLD.
use std::process::Command;

fn show(field: &str) -> String {
    let result = Command::new("mpicc")
        .arg(format!("--showme:{field}"))
        .output()
        .expect("put Open MPI mpicc on PATH");
    assert!(result.status.success(), "mpicc must be from Open MPI");
    String::from_utf8(result.stdout).expect("invalid mpicc output")
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=PATH");
    let version = show("version");
    assert!(
        version.contains("Open MPI 4."),
        "expected Open MPI 4, found {version}"
    );
    for path in show("libdirs").split_whitespace() {
        println!("cargo:rustc-link-search=native={path}");
    }
    println!("cargo:rustc-link-lib=mpi");
}
