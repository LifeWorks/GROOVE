//! The direct and hybrid adapters use Open MPI's predefined handles.
//! Other implementations use the portable rust/rsmpi adapter.
use std::process::Command;

fn show(wrapper: &str, field: &str) -> String {
    let result = Command::new(wrapper)
        .arg(format!("--showme:{field}"))
        .output()
        .unwrap_or_else(|err| panic!("cannot run {wrapper} ({err}). Set MPICC or load Open MPI"));
    assert!(
        result.status.success(),
        "{wrapper} --showme:{field} failed. Select Open MPI 4 or 5, or use rust/rsmpi for MPICH"
    );
    String::from_utf8(result.stdout).expect("invalid mpicc output")
}

fn version(banner: &str) -> Option<&str> {
    let (_, details) = banner.trim().split_once(": Open MPI ")?;
    let release = details.split_whitespace().next()?;
    let mut fields = release.split('.');
    match fields.next()? {
        "4" | "5" => (),
        _ => return None,
    }
    fields.next()?.parse::<u32>().ok()?;
    fields.next()?.parse::<u32>().ok()?;
    fields.next().is_none().then_some(release)
}

fn main() {
    println!("cargo:rerun-if-changed={}", file!());
    for key in ["PATH", "MPICC", "OPAL_PREFIX", "OMPI_CC", "GROOVE_OPENMPI"] {
        println!("cargo:rerun-if-env-changed={key}");
    }
    let wrapper = std::env::var("MPICC").unwrap_or_else(|_| "mpicc".to_owned());
    let banner = show(&wrapper, "version");
    let found = version(&banner)
        .unwrap_or_else(|| panic!("expected Open MPI 4 or 5 from {wrapper}, found {banner}"));
    let requested = std::env::var("GROOVE_OPENMPI").unwrap_or_else(|_| "auto".to_owned());
    assert!(
        requested == "auto" || requested == found[..1],
        "GROOVE_OPENMPI={requested} disagrees with {wrapper} (Open MPI {found})"
    );
    let libs = show(&wrapper, "libs");
    assert!(
        libs.split_whitespace().any(|name| name == "mpi"),
        "{wrapper} did not report libmpi"
    );
    let dirs = show(&wrapper, "libdirs");
    assert!(
        !dirs.trim().is_empty(),
        "{wrapper} reported no MPI library directories"
    );
    for path in dirs.split_whitespace() {
        println!("cargo:rustc-link-search=native={path}");
    }
    println!("cargo:rustc-link-lib=mpi");
}

#[cfg(test)]
mod tests {
    use super::version;

    #[test]
    fn supported_wrappers() {
        for v in ["4.1.8", "5.0.8"] {
            let banner = format!("mpicc: Open MPI {v} (Language: C)\n");
            assert_eq!(version(&banner), Some(v));
        }
        assert_eq!(version("mpicc.openmpi: Open MPI 4.1.4"), Some("4.1.4"));
    }

    #[test]
    fn other_abis_and_ambiguous_versions() {
        for banner in [
            "MPICH Version: 4.1.1",
            "mpicc: Open MPI 3.1.0",
            "mpicc: Open MPI 6.0.0",
            "mpicc: Open MPI 40.1.2",
            "mpicc: Open MPI 5.x",
            "mpicc: Open MPI 5.0.8beta",
            "not Open MPI 4.1.8",
            "",
        ] {
            assert_eq!(version(banner), None, "{banner}");
        }
    }
}
