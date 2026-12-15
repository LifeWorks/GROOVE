"""Compare seeded 3D point populations in an isolated PBS job directory."""
from pathlib import Path
import hashlib
import re
import shutil
import struct
import subprocess
import sys

from extract import digest

root = Path(__file__).resolve().parents[2]
base = root / "sample_inputs/VALIDATE_SUITE/bimolecular_reversible/rev_3D"
run = Path(sys.argv[1]).resolve()
cpp = Path(sys.argv[2]).resolve()
rust = run / "cargo/release/nerdss-rs"


def prepare_symmetric(work, name):
    fixtures = root / "rust/tests/fixtures/symmetric"
    shutil.copy(fixtures / "A.mol", work)
    text = (fixtures / "short.inp").read_text()
    coords = (fixtures / "contact.txt").read_text()
    copies = 2
    if name == "identical_macro":
        text = text.replace("onRate3Dka = 494.095", "onRate3DMacro = 150")
        text = text.replace("offRatekb = 99.15", "offRateMacro = 50")
    elif name == "identical_compete":
        copies = 3
        text = text.replace("A : 2", "A : 3").replace("494.095", "1e7").replace("99.15", "1e9")
        coords = (fixtures.parent / "sweep/competition.txt").read_text().replace("COM    R", "COM    A")
    (work / "start.txt").write_text(coords)
    return text, copies


def prepare(work, name):
    if name.startswith("identical"):
        text, population = prepare_symmetric(work, name)
    else:
        for template in base.glob("*.mol"):
            shutil.copy(template, work)
        text = (base / "parms3d.inp").read_text()
        fields = dict(nItr=26, timeWrite=1, trajWrite=1, restartWrite=25)
        copies = 1000
        if name == "crowded":
            copies = 16
            fields.update(WaterBox="[10,10,10]", timeStep=0.0001)
        elif name == "thin":
            copies = 16
            fields.update(WaterBox="[60,60,5]")
        elif name == "many":
            copies = 40
            fields.update(onRate3Dka=1e9, offRatekb=6931471.805599453)
        for key, value in fields.items():
            text, n = re.subn(rf"(?m)^ *{key} *=.*$", f"    {key} = {value}", text)
            assert n == 1
        text = text.replace(": 1000", f": {copies}")
        population = 2 * copies
    (work / "short.inp").write_text(text)
    (work / "cpp.inp").write_text(text.replace(
        "start parameters", "start parameters\n    RNGwrite = true\n    checkPoint = 1"))
    if name == "many":
        with (work / "start.txt").open("w") as stream:
            for kind, dx in [("A", -1.001), ("R", 1.001)]:
                for index in range(copies):
                    x = 50 * (index % 8 - 4) + dx
                    y = 50 * (index // 8 - 2)
                    i = index + 1
                    stream.write(f"ATOM  {i:5} COM  {kind:>3}  {i:4}    {x:8.3f}{y:8.3f}{0:8.3f}\n")
    return population


def compare(name, seed):
    work = run / name
    work.mkdir()
    population = prepare(work, name)
    args = ["-s", str(seed)]
    if (work / "start.txt").exists():
        args.extend(["-c", "start.txt"])
    for engine, command in [("cpp", [cpp, "-f", "cpp.inp"]), ("rust", [rust, "-f", "short.inp", "--out", "rust"])]:
        with (work / f"{engine}.log").open("w") as log:
            subprocess.run(command + args, cwd=work, stdout=log, stderr=subprocess.STDOUT,
                           check=True, timeout=180)
    data = work / "DATA"
    native = work / "rust"
    width = 2 + 2 * population
    def load(path):
        counts = (path / "copy_numbers_time.dat").read_text().splitlines()[1:]
        xyz = (path / "trajectory.xyz").read_bytes().splitlines(keepends=True)
        return counts, [xyz[i:i + width] for i in range(0, len(xyz), width)]
    counts, frames = load(data)
    rs_counts, rs_frames = load(native)
    assert frames[-1] == frames[-2] and counts[-1] == counts[-2]
    size = 11 if name.startswith("identical") else 26
    assert len(counts) == len(frames) == size+1 and len(rs_counts) == len(rs_frames) == size
    for row in counts + rs_counts:
        free, *others, pairs = map(int, row.split(",")[1:])
        assert free >= 0 and pairs >= 0
        if name.startswith("identical"):
            assert not others and free + 2 * pairs == population
        else:
            assert others == [free] and free + pairs == population // 2
    if name == "crowded":
        assert "Overlapping Proteins (true)" in (work / "cpp.log").read_text()
    if name == "thin":
        # Step 2 has no bonds in the reference. Record the actual geometry
        # of the two free endpoints missed by its four-layer grid.
        import math
        assert counts[2].endswith(",16,16,0")
        def center(i):
            return [float(x) for x in frames[2][2+2*i].split()[1:]]
        separation = math.dist(center(7), center(31))
        print("C++ thin, step 2, IDs 7 and 31", separation)
        assert separation < 2.0
    trace = []
    differences = []
    for step, frame in enumerate(frames[:-1]):
        assert frame[1].strip() == f"iteration: {step}".encode()
        cursor = "-"
        if step:
            raw = (work / "RESTARTS" / f"rng_state{step}").read_bytes()
            assert len(raw) == 5000 and struct.calcsize("@L") == 8
            cursor = struct.unpack_from("@i", raw, 624 * 8)[0]
        trace.append(f"{step} {cursor} {counts[step]} {digest(b''.join(frame))}\n")
        if frame != rs_frames[step] or counts[step] != rs_counts[step]:
            particle = next(((i - 2)//2 for i, (a, b) in enumerate(zip(frame, rs_frames[step])) if a != b), None)
            differences.append((step, particle))
    (work / "cpp.trace").write_text("".join(trace))
    rs_cursor = (native / "restart.rsdat").read_text().splitlines()[1].split()[3]
    print(name, "input", hashlib.sha256((work / "short.inp").read_bytes()).hexdigest(),
          "first (step, ID)", differences[:1], "different frames", len(differences),
          "last counts", counts[-1], rs_counts[-1], "cursor", cursor, rs_cursor, flush=True)


    if name == "thin":
        return frames[0] == rs_frames[0]
    if differences or str(cursor) != rs_cursor:
        return False
    return True


if __name__ == "__main__":
    ok = []
    for case in ("population", "crowded", "thin", "many", "identical", "identical_macro", "identical_compete"):
        ok.append(compare(case, 1 if case == "identical_macro" else 123))
    if not all(ok):
        raise RuntimeError("unexpected serial trace differences")
