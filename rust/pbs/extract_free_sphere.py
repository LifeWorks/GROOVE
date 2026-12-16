"""Validate and extract independent sphere controls from a guarded serial run."""
from pathlib import Path
import struct
import sys

from extract import digest
from free_sphere import prepare

run = Path(sys.argv[1]).resolve()
assert (run / "job.log").read_text().splitlines()[-1] == "exit=0"
assert "if (membraneObject.implicitLipid)" in (run / "guard.diff").read_text()
out = Path(__file__).resolve().parents[1] / "tests/fixtures/free_sphere"
out.mkdir(exist_ok=True)
for case in ("free", "wall", "states", "source", "removal"):
    model, templates, coords = prepare(case)
    work = run / case
    assert model == (work / "short.inp").read_text()
    for mol in templates.glob("*.mol"):
        assert mol.read_bytes() == (work / mol.name).read_bytes()
    if coords:
        assert coords == (work / "start.txt").read_text()
        (out / (case+".txt")).write_text(coords)
    (out / (case+".inp")).write_text(model)
    data = work / "DATA"
    counts = (data / "copy_numbers_time.dat").read_text().splitlines()
    xyz = (data / "trajectory.xyz").read_bytes().splitlines(keepends=True)
    assert len(counts) == (9 if case == "removal" else 13) and counts[-1] == counts[-2]
    trace = [counts[0]]
    for i, count in enumerate(counts[1:-1]):
        width = 2 + 2 * sum(map(int, count.split(",")[1:]))
        frame, xyz = xyz[:width], xyz[width:]
        assert len(frame) == width and frame[1].strip() == f"iteration: {i}".encode()
        if case == "removal" and i in (5, 6):
            # The serial header includes one retired point after its slot
            # is reused. Preserve the raw hash and fix only the row count.
            assert int(frame[0]) == width
            if i == 5:
                raw = []
            raw.append(f"{i} {digest(b''.join(frame))}")
        else:
            assert int(frame[0]) == width-2
        normalized = [f"{width-2}\n".encode(), *frame[1:]]
        cursor = "-"
        if i:
            state = (work / "RESTARTS" / f"rng_state{i}").read_bytes()
            assert len(state) == 5000
            cursor = struct.unpack_from("<i", state, 4992)[0]
            assert 0 <= cursor <= 624
        trace.append(f"{i} {cursor} {count} {digest(b''.join(normalized))}")
    assert xyz == frame
    if case == "removal":
        (out / "removal-raw.txt").write_text("\n".join(raw)+"\n")
    text = "\n".join(trace)+"\n"
    if case not in ("source", "removal"):
        assert text == (work / "cpp.trace").read_text()
    (out / (case+".trace")).write_text(text)
    if case == "states":
        for name, file in [("restart5.dat", "restart5.txt"), ("rng_state5", "rng5.bin")]:
            source = work / "RESTARTS" / name
            if file.endswith(".txt"):
                (out / file).write_text("\n".join(line.rstrip() for line in source.read_text().splitlines()).rstrip()+"\n")
            else:
                (out / file).write_bytes(source.read_bytes())
