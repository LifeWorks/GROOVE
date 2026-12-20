"""Map reference sources to review locations. No inferred parity scores."""
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
BASE = "8159fc9"
CANDIDATE = "0b7e177bda64"
AREAS = {
    "EXEs": "main cli simulation",
    "include": "lib input simulation",
    "classes": "complex rigid simulation",
    "boundary_conditions": "rigid sphere compartment",
    "debug": "cli output",
    "error": "lib cli",
    "io": "output events transitions",
    "io_mpi": "distributed output",
    "math": "math gsl",
    "mpi": "distributed",
    "parser": "input reaction site_rules",
    "system_setup": "placement coordinates spatial",
    "trajectory_functions": "rigid simulation assembly/cluster",
    "reactions": "reaction assembly site_rules",
}


def sources(commit):
    lines = subprocess.check_output(
        ["git", "ls-tree", "-r", commit, "EXEs", "src", "include"], cwd=ROOT,
        text=True,
    )
    result = {}
    for line in lines.splitlines():
        details, path = line.split("\t")
        result[path] = details.split()[2]
    return result


def review(path):
    family = path.split("/")[1 if path.startswith("src/") else 0]
    name = Path(path).stem.lower()
    if name == "nerdss_mpi" or family in ("mpi", "io_mpi"):
        return "distributed output", "MPI wire format and per-rank outputs"
    if family == "io" and "restart" in name:
        return "checkpoint legacy export", "serial exchange and TX1"
    if family in ("reactions", "trajectory_functions"):
        if "fiber" in name or "1d" in name:
            return "input pair", "fiber geometry and 1D kinetics"
        if "transmission" in name or "compartment" in name:
            return "compartment", "crossings and boundary rejection"
        if "sweep" in name:
            return "assembly/cluster rigid", "sweep ordering and rollback"
        if "sphere" in name or "geodesic" in name or "spherical" in name:
            return "sphere rigid", "surface transport"
        if "implicit" in name:
            return "implicit reservoir", "reservoir occupancy"
        if "2d" in name or name.startswith(("dd", "get_prev", "calc_pirr", "create_dd", "create_norm", "create_pir", "create_surv")) and "molecule" not in name:
            return "plane assembly", "planar quadrature and history"
        if "3d" in name or "passoc" in name or "pfree" in name:
            return "pair binding", "bulk encounters"
        if "state" in name or "unimol" in name or "zeroth" in name or "create_molecule" in name or "empty_slots" in name:
            return "turnover site_rules simulation", "state and population changes"
        if "overlap" in name or "associate" in name or "displacement" in name:
            return "assembly angles rigid", "association geometry and exclusion"
    return AREAS[family], family


def main():
    base, current = sources(BASE), sources(CANDIDATE)
    assert len(base) == 278
    print("reference_path\tchange\tinspect_rust_src\treview_area")
    for path in sorted(set(base) | set(current)):
        change = ("added" if path not in base else "removed" if path not in current
                  else "unchanged" if base[path] == current[path] else "modified")
        modules, area = review(path)
        paths = [m + ".rs" for m in modules.split()]
        assert all((ROOT / "rust/src" / p).is_file() for p in paths)
        print(path, change, ",".join(paths), area, sep="\t")


if __name__ == "__main__":
    main()
