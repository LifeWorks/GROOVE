"""PBS-only paired legacy restart checks. Keep stock failures distinct from Rust checks."""
from pathlib import Path
import os
import re
import shutil
import subprocess
import sys

run = Path(sys.argv[1])
cpp = Path(sys.argv[2])
wide = os.environ.get("WIDE_PLANE") == "1"
exe = run / "cargo/release/nerdss-rs"


def execute(path, *args):
    path.mkdir(exist_ok=True)
    with (path / "log").open("w") as log:
        result = subprocess.run(args, cwd=path, stdout=log, stderr=log, timeout=240)
    return result.returncode


def plane():
    dst = run / "plane"
    dst.mkdir()
    for mol in Path("plane").glob("*.mol"):
        shutil.copy(mol, dst)
    src = Path("plane/parms_clath_ap_pip.inp").read_text()
    if wide:
        for old, new in [("[100,100,100]", "[200,200,100]"), ("pip2 : 5000","pip2 : 20000"),
                         ("ap2 : 300","ap2 : 1200"), ("clat : 100","clat : 400")]:
            assert src.count(old) == 1
            src = src.replace(old,new)
    for key, value in dict(nItr=4, timeWrite=1, trajWrite=1, restartWrite=3).items():
        src, n = re.subn(rf"(?m)^    {key} = \d+ *$", f"    {key} = {value}", src)
        assert n == 1
    (dst / "cpp.inp").write_text(src.replace("start parameters",
        "start parameters\n    RNGwrite = true\n    checkPoint = 1\n    transitionWrite = 1"))
    assert execute(dst, cpp, "-f", "cpp.inp", "-s", "123") == 0
    return dst


def same(a, b):
    assert a.read_bytes() == b.read_bytes(), (a, b)


def case(src, step):
    base = run / f"{src.name}-{step}"
    base.mkdir()
    data = src / "RESTARTS"
    archive, rng = data / f"restart{step}.dat", data / f"rng_state{step}"
    save = base / "save"

    def rust(dest, *args):
        path = base / dest
        with (base / f"{dest}.log").open("w") as log:
            result = subprocess.run([exe, "-f", "cpp.inp", "--serial-neighbors", "--export-cpp",
                                     "--out", path, *args], cwd=src, stdout=log, stderr=log, timeout=240)
        if result.returncode:
            raise ValueError((base / f"{dest}.log").read_text().splitlines()[-1])
        return path

    args = ["--import-cpp", archive, "--cpp-rng", rng]
    rust("save", *args, "--until", str(step))
    same(rng, save / "rng_state")
    direct = rust("direct", *args)
    native = rust("native", "-r", save / "restart.rsdat")
    again = rust("round", "--import-cpp", save / "restart.dat", "--cpp-rng", save / "rng_state")
    same(direct / "restart.rsdat", native / "restart.rsdat")
    for dest in (native, again):
        for file in ("trajectory.xyz", "final_coords.xyz", "rng_state", "copy_numbers_time.dat",
                     "bound_pair_time.dat", "event_counters_time.dat", "histogram_complexes_time.dat"):
            same(direct / file, dest / file)
    end = 3 if src.name == "plane" else 10
    stream = all((data / f"rng_state{i}").read_bytes() ==
                 (direct / "RESTARTS" / f"rng_state{i}").read_bytes() for i in range(step+1, end+1))
    assert stream, (src.name, step, "stock RNG")
    if src.name == "plane":
        # 5,400 centers and 6,200 sites. Stock writes the last frame twice.
        width = 46402 if wide else 11602
        rows = (src / "DATA/trajectory.xyz").read_bytes().splitlines(keepends=True)
        assert len(rows) == (end + 2) * width
        assert rows[-width:] == rows[-2*width:-width]
        assert b"".join(rows[step*width:-width]) == (direct / "trajectory.xyz").read_bytes()
    codes = []
    if step == 1:
        for name, text, state in (("original", archive, rng), ("converted", save / "restart.dat", save / "rng_state")):
            path = base / name
            path.mkdir()
            shutil.copyfile(text, path / "restart.dat")
            shutil.copyfile(state, path / "rng_state")
            codes.append(execute(path, cpp, "-r", "restart.dat", "-s", "123"))
        if src.name == "plane":
            assert codes == [0, 0], codes
            same(base / "original/DATA/trajectory.xyz", base / "converted/DATA/trajectory.xyz")
            same(base / "original/DATA/copy_numbers_time.dat", base / "converted/DATA/copy_numbers_time.dat")
            assert b"".join(rows[2*width:]) == (base / "converted/DATA/trajectory.xyz").read_bytes()
            for i in range(2, end+1):
                file = f"RESTARTS/rng_state{i}"
                same(base / "original" / file, base / "converted" / file)
        else:
            # #25 can fail in stock even for an unmodified serial pair.
            assert codes[0] == codes[1], codes
    return (int(stream), *codes)


# #13. These exterior slots have r < 400 with zero entry rate.
rejected = {("outside3", i) for i in (2, 7, 8, 10)}
failed = 0
with (run / "exchange.tsv").open("w") as out:
    print("model\tstep\trust_roundtrip\tstock_rng\toriginal_rc\tconverted_rc", file=out)
    for src in ([plane()] if wide else [plane(), *sorted(p.parent.resolve() for p in Path.cwd().glob("*/cpp.inp"))]):
        for step in range(1, 4 if src.name == "plane" else 11):
            try:
                result = case(src, step)
                assert (src.name, step) not in rejected
                print(src.name, step, "ok", *result, *["-"]*(3-len(result)), sep="\t", file=out, flush=True)
            except Exception as err:
                if (src.name, step) in rejected and "wrong compartment side" in str(err):
                    print(src.name, step, "wrong-side", "-", "-", "-", sep="\t", file=out, flush=True)
                    continue
                print(src.name, step, err)
                failed += 1
assert failed == 0, failed
