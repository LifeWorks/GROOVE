"""Store a compact set of rigid single-anchor reference cases."""
from pathlib import Path
import sys

from assembly_reference import extract_tables


def extract(fixed, rotating, out):
    out.mkdir(parents=True, exist_ok=True)
    for run, tag in ((fixed, "fixed"), (rotating, "rotating")):
        if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
            raise ValueError("unfinished surface reference")
        for index in (0, 2):
            baseline = run / f"{index}-capture"
            for mode in ("free", "capture", "escape", "wall"):
                src = run / f"{index}-{mode}"
                for name in ("A.mol", "M.mol", "short.inp", "start.txt"):
                    if name == "A.mol":
                        dest = f"{tag}-{index}.mol"
                    elif name == "M.mol":
                        dest = name
                    elif name == "short.inp":
                        dest = "escape.inp" if mode == "escape" else "capture.inp"
                    else:
                        dest = f"{mode}.txt"
                    text = "".join(s.rstrip() + "\n" for s in (src / name).read_text().splitlines())
                    if (out / dest).exists() and (out / dest).read_text() != text:
                        raise ValueError(f"non-equivalent {dest}")
                    (out / dest).write_text(text)
                rows = (src / "cpp.trace").read_text().splitlines()
                if len(rows) != 12:
                    raise ValueError("bad frame count")
                for step, row in enumerate(rows[1:]):
                    m, *sites, bound = map(int, row.split()[2].split(",")[1:])
                    if len(sites) != 4 or sites[index] + bound != 1 or sum(sites) + bound != 4 or m + bound != 11900:
                        raise ValueError(f"bad occupancy {row}")
                    if bound != (step % 2 if mode == "escape" else int(step > 0 and mode != "free")):
                        raise ValueError(f"unexpected binding sequence {row}")
                if mode == "wall":
                    xyz = (src / "DATA/trajectory.xyz").read_text().splitlines()
                    center = (baseline / "DATA/trajectory.xyz").read_text().splitlines()
                    xs = [float(xyz[i].split()[1]) - float(center[i].split()[1]) for i in (9, 16)]
                    if abs(xs[0] - xs[1]) < 0.1:
                        raise ValueError("wall control missed reflection")
                (out / f"{tag}-{index}-{mode}.trace").write_text("\n".join(rows) + "\n")
                if run == fixed and index == 0:
                    extract_tables(src, out, mode)
                else:
                    for file in ("event_counters_time.dat", "bound_pair_time.dat"):
                        ref = fixed / f"0-{mode}" / "DATA" / file
                        if (src / "DATA" / file).read_bytes() != ref.read_bytes():
                            raise ValueError(f"unexpected {mode} table {file}")


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
