"""Short C++ references for single-site models with a changing population."""
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys

from extract import digest

root = Path(__file__).resolve().parents[2]
source = root / "sample_inputs/VALIDATE_SUITE/clock_model"
run = Path(sys.argv[1]).resolve()
exe = Path(sys.argv[2]).resolve()


def record(name, text, coords=None):
    work = run / name
    work.mkdir()
    for path in source.glob("*.mol"):
        shutil.copy(path, work)
    text = "\n".join(line.rstrip() for line in text.splitlines()).rstrip() + "\n"
    (work / "short.inp").write_text(text)
    cpp = text.replace("start parameters", "start parameters\n    RNGwrite = true\n    checkPoint = 1")
    (work / "cpp.inp").write_text(cpp)
    args = [exe, "-f", "cpp.inp", "-s", "123"]
    if coords:
        data = "".join(f"ATOM  {i:5} COM  {kind:>3}  {i:4}    {x:8.3f}{0:8.3f}{0:8.3f}\n"
                       for i, (kind, x) in enumerate(coords, 1))
        (work / "start.txt").write_text(data)
        args.extend(["-c", "start.txt"])
    with (work / "cpp.log").open("w") as log:
        subprocess.run(args, cwd=work, stdout=log, stderr=subprocess.STDOUT, check=True, timeout=60)
    data = work / "DATA"
    counts = (data / "copy_numbers_time.dat").read_text().splitlines()
    assert len(counts) == 13 and counts[-2] == counts[-1]
    rows = (data / "trajectory.xyz").read_bytes().splitlines(keepends=True)
    starts = [i - 1 for i, row in enumerate(rows) if row.startswith(b"iteration:")]
    assert len(starts) == 12 and starts[0] == 0
    frames = [rows[a:b] for a, b in zip(starts, starts[1:] + [len(rows)])]
    assert frames[-1] == frames[-2]
    trace = [counts[0]+"\n"]
    for step, frame in enumerate(frames[:-1]):
        assert frame[1].strip() == f"iteration: {step}".encode()
        if int(frame[0]) != len(frame)-2:
            print(name, step, "declared XYZ", int(frame[0]), "actual", len(frame)-2)
            frame[0] = f"{len(frame)-2}\n".encode()
        cursor = "-"
        if step:
            state = (work / "RESTARTS" / f"rng_state{step}").read_bytes()
            assert len(state) == 5000 and struct.calcsize("@L") == 8
            cursor = struct.unpack_from("@i", state, 624*8)[0]
            assert 0 <= cursor <= 624
        trace.append(f"{step} {cursor} {counts[step+1]} {digest(b''.join(frame))}\n")
    (work / "cpp.trace").write_text("".join(trace))
    print(name, counts[0], counts[1:5], counts[-1], flush=True)


raw = (source / "clock_model.inp").read_text()
for field, value in dict(nItr=11, timeWrite=1, trajWrite=1, restartWrite=10).items():
    raw, n = re.subn(rf"(?im)^ *{field} *=.*$", f"    {field} = {value}", raw)
    assert n == 1
record("clock", raw)
header = raw.split("start molecules")[0] + "start molecules\n"
pair = """    A(a) + R(r) <-> A(a!1).R(r!1)
    onRate3Dka = 1e10
    offRatekb = 0
    sigma = 2
    norm1 = [0,0,1]
    norm2 = [0,0,1]
    assocAngles = [nan,nan,nan,nan,nan]
"""


def small(name, points, reactions):
    molecules = "".join(f"    {kind} : {int(x is not None)}\n" for kind, x in points)
    text = header + molecules + "end molecules\nstart reactions\n" + pair + reactions + "end reactions\n"
    record(name, text, [(kind, x) for kind, x in points if x is not None])


small("parent", [("A", -80), ("R", 80), ("RNA", None)], """    A(a) -> A(a) + RNA(a)
    rate = 1e9
""")
small("bound_parent", [("A", -1), ("R", 1), ("RNA", None)], """    A(a!*).R(r!*) -> A(a!*).R(r!*) + RNA(a)
    rate = 1e9
""")
small("remove", [("RNA", 90), ("A", -1), ("R", 1)], """    RNA(a) -> NULL
    rate = 1e9
""")
small("coupled_remove", [("A", -1), ("R", 1)], """    coupledRxnLabel = gone
    kcat = 1e9
    A(a) -> NULL
    rate = 0
    rxnLabel = gone
""")
