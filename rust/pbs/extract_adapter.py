"""Store adapter controls as input line edits and independent serial frame digests."""
from pathlib import Path
import sys

from compare_short import expected
from point_reference import root


def write_case(source, out, base, original, header):
    case = source.name
    for f in base.glob("*.mol"):
        if f.read_bytes() != (source / f.name).read_bytes():
            raise ValueError(f"template mismatch in {case}")
    short = (source / "short.inp").read_text().splitlines()
    if len(original) != len(short):
        raise ValueError(f"line count changed in {case}")
    changes = "".join(f"{i} {row}\n" for i, row in enumerate(short) if row != original[i])
    coords = (source / "start.txt").read_text() if (source / "start.txt").is_file() else ""
    text = (source / "cpp.trace").read_text()
    trace = text.splitlines()[1:]
    if len(trace) != 11:
        raise ValueError(f"incomplete trace in {case}")
    counts = [list(map(int, row.split()[2].split(",")[1:])) for row in trace]
    name = "observables_time.dat"
    obs = expected(name, (source / "DATA" / name).read_bytes())
    if obs[0] != header or len(obs) != (12 if header.count(b',') == 1 else 11):
        raise ValueError(f"invalid observable rows in {case}")
    (out / f"{case}.case").write_text(changes + "---\n" + coords + "---\n"
                                      + b"".join(obs).decode())
    (out / f"{case}.trace").write_text(text)
    return counts


def extract(run, out):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("unfinished adapter reference")
    base = root / "sample_inputs/clathrin_pioneer/ap2cla"
    original = (base / "parms.inp").read_text().splitlines()
    out.mkdir(parents=True, exist_ok=True)
    pairs = [f"{op}{ij}" for op in ("join", "cycle") for ij in (11, 12, 13, 22, 23, 33)]
    arms = [f"arm{i}{tag}_{seed}" for i, seed in enumerate((2, 3, 1), 1)
            for tag in ("held", "break", "gated")]
    for case in ("population", "far", "wall", "capture", "escape", "later", "triple",
                 *pairs, *arms, *(f"seed{i}" for i in [1, 2, 3, 4, 5, 6, 7, 8, 123])):
        source = run / case
        counts = write_case(source, out, base, original, b"Time (s),ap2Mem,leg\n")
        attached = [row[12] for row in counts]
        bridge = [sum(row[13:16]) for row in counts]
        legs = [sum(row[16:22]) for row in counts]
        if case in pairs:
            if legs != ([0, 1]*5+[0] if case.startswith("cycle") else [0]+[1]*10):
                raise ValueError(f"wrong soluble events in {case}")
        if case in arms:
            if "gated" in case:
                valid = not any(bridge + attached)
            else:
                valid = attached == [0]+[1]*10 and bridge == (
                    [0]+[0, 1]*5 if "break" in case else [0, 0]+[1]*9)
            if not valid:
                raise ValueError(f"wrong adapter events in {case}")


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
