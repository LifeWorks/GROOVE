"""Separate original thin-box restarts from a controlled change to the C++ sweep."""
from pathlib import Path
import math
import subprocess
import sys

from compare_short import differences, expected
from five_type import TABLES, check_tables, require, same, transition_state


def distance(frame):
    # Two XYZ headers, then one center and six sites per particle.
    def site(i):
        return list(map(float, frame[2 + 7*i + 4].split()[1:]))
    return math.dist(site(8), site(14))


def check(src, control, exe, out, rows):
    out.mkdir()
    fresh = out / "fresh"
    extra = control / "extra"
    base = control / "baseline"
    for path in (base, extra):
        log = (path / "cpp.log").read_text().splitlines()
        require("probe before 164 365 false 0 0" in log, path)
        require(("probe after 164 365 false 1 1" in log) == (path == extra), path)
    same(src / "DATA/trajectory.xyz", base / "DATA/trajectory.xyz")
    original = expected("trajectory.xyz", (src / "DATA/trajectory.xyz").read_bytes())
    repaired = expected("trajectory.xyz", (extra / "DATA/trajectory.xyz").read_bytes())
    size = 1402
    require(len(original) == len(repaired) == 11*size and original[:-size] == repaired[:-size], src)
    before, after = (distance(a[-size:]) for a in (original, repaired))
    print(src.name, before, after)
    require(before < 1 < after, src)

    def run(path, *args, reject=False):
        with (out / (path.name + ".log")).open("wb") as log:
            result = subprocess.run([exe, "-f", "cpp.inp", "--serial-neighbors", "--export-cpp",
                                     "--out", path, *args], cwd=src, timeout=120, stdout=log, stderr=log)
        if reject:
            require(result.returncode != 0 and not path.exists()
                    and b"overlapping assembly sites in checkpoint" in Path(log.name).read_bytes(), path)
        else:
            result.check_returncode()

    run(fresh, "-s", "123")
    failures = list(differences(src, fresh, slab=True))
    require(not failures, failures)
    require(repaired == (fresh / "trajectory.xyz").read_bytes().splitlines(keepends=True), extra)
    for step in range(1, 11):
        rng = f"RESTARTS/rng_state{step}"
        text = f"RESTARTS/restart{step}.dat"
        same(extra / rng, fresh / rng)
        args = ["--import-cpp", text, "--cpp-rng", rng]
        if step == 10:
            run(out / "overlap", *args, reject=True)
            run(out / "corrected", "--import-cpp", extra / text, "--cpp-rng", extra / rng)
            same(fresh / "final_coords.xyz", out / "corrected/final_coords.xyz")
            same(fresh / rng, out / "corrected/rng_state")
            break
        save = out / f"save{step}"
        direct = out / f"direct{step}"
        native = out / f"native{step}"
        converted = out / f"converted{step}"
        run(save, *args, "--until", str(step))
        same(src / rng, save / "rng_state")
        require(transition_state(save / "restart.dat") == transition_state(src / text)
                == transition_state(fresh / text), save)
        run(direct, *args)
        run(native, "-r", save / "restart.rsdat")
        run(converted, "--import-cpp", save / "restart.dat", "--cpp-rng", save / "rng_state")
        check_tables(src / "DATA", direct, step)
        require((direct / "trajectory.xyz").read_bytes() == b"".join(repaired[step*size:]), direct)
        same(fresh / "final_coords.xyz", direct / "final_coords.xyz")
        same(direct / "restart.rsdat", native / "restart.rsdat")
        for folder in (direct, native, converted):
            same(fresh / "rng_state", folder / "rng_state")
            for n in range(step+1, 11):
                file = f"RESTARTS/rng_state{n}"
                same(extra / file, folder / file)
            if folder != direct:
                for file in ("trajectory.xyz", "final_coords.xyz", *TABLES):
                    same(direct / file, folder / file)
        print(src.name, step, 10-step, 11-step, f"{before:.9f}", f"{after:.9f}", sep="\t", file=rows)
    print("checked", src.name)


if __name__ == "__main__":
    source, probe, serial = map(Path, sys.argv[1:])
    root = Path(__file__).resolve().parent
    with (root / "results.tsv").open("w") as stream:
        print("case\tstart\tstock_frames\tprobe_frames\toriginal_nm\tredrawn_nm", file=stream)
        for case in ("kd1", "kd10", "kd100", "kd500"):
            check(source / case, probe / case, serial, root / case, stream)
