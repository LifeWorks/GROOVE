"""Record serial C++ counts, XYZ frame digests and MT19937 cursor after each step."""
from pathlib import Path
import shutil
import struct
import subprocess
import sys

from extract import digest

fixtures = Path(__file__).resolve().parents[1] / "tests/fixtures"
run = Path(sys.argv[1]).resolve()
exe = run / "bin/nerdss"
out = run / "sweep"
out.mkdir()
for case in (fixtures / "sweep/cases.txt").read_text().splitlines():
    name, seed, a, r, on, off = case.split()
    work = out / name
    work.mkdir()
    for template in (fixtures / "pair").glob("*.mol"):
        shutil.copy(template, work)
    inp = (fixtures / "pair/short.inp").read_text()
    inp = inp.replace("A : 1", f"A : {a}").replace("R : 1", f"R : {r}")
    inp = inp.replace("988.19", on).replace("99.15", off)
    if name == "macro":
        inp = inp.replace("onRate3Dka", "onRate3DMacro").replace("offRatekb", "offRateMacro")
    inp = inp.replace("start parameters", "start parameters\n    RNGwrite = true\n    checkPoint = 1")
    (work / "cpp.inp").write_text(inp)
    coords = fixtures / "sweep" / f"{name}.txt"
    with (work / "reference.log").open("w") as log:
        subprocess.run([exe, "-f", "cpp.inp", "-s", seed, "-c", coords],
                       cwd=work, stdout=log, stderr=subprocess.STDOUT, check=True, timeout=20)
    data = work / "DATA"
    rows = (data / "trajectory.xyz").read_bytes().splitlines(keepends=True)
    counts = (data / "copy_numbers_time.dat").read_text().splitlines()[1:]
    width = 2 + 2 * (int(a) + int(r))
    assert len(rows) == 12 * width and rows[-width:] == rows[-2*width:-width]
    assert len(counts) == 12 and counts[-1] == counts[-2]
    records = []
    for step in range(1, 11):
        frame = rows[step*width:(step+1)*width]
        assert frame[1].strip() == f"iteration: {step}".encode()
        # Reference host uses 624 unsigned longs followed by the int cursor.
        state = (work / "RESTARTS" / f"rng_state{step}").read_bytes()
        assert struct.calcsize("@L") == 8 and len(state) == 5000
        cursor = struct.unpack_from("@i", state, 624*8)[0]
        assert 0 <= cursor <= 624
        records.append(f"{step} {cursor} {counts[step]} {digest(b''.join(frame))}\n")
    (out / f"{name}.trace").write_text("".join(records))
