"""Validate the serial column of 9nj with original trajectories and bidirectional exchange."""
import csv
from hashlib import sha256
import os
from pathlib import Path
import sys

from explicit_rates import root, rust, cpp, invoke, outputs, rows, compare, returned

routes = os.environ.get("SUITE") == "routes_control"
study = "9qi" if routes else "9nj"
sys.path.insert(0, str(Path("rust/reports", study).resolve()))
from prepare import prepare


def state(row):
    width = 3 if routes else 4
    flags = list(map(int, row[1:width+1]))
    assert sorted(flags) == [0]*(width-1)+[1]
    return flags.index(1)


def first_difference(expected, actual):
    for t, (a, b) in enumerate(zip(expected, actual)):
        if a != b:
            return str(t)
    return "ok" if len(expected) == len(actual) else "length"


def measure(seed):
    folder = root/str(seed)
    folder.mkdir()
    prepare(folder)
    model = ["-f", "model.inp"]
    start = ["-s", str(seed), "-c", "coords.txt"]
    cmd = [rust, *model, "--serial-neighbors", "--export-cpp"]

    def solve(dest, args, step=10):
        return invoke(folder, dest, cmd+args+["--out", dest, "--until", str(step)])

    assert not solve("full", start)
    assert not solve("cut", start, 5)
    assert not solve("direct", ["-r", "cut/restart.rsdat"])
    full, direct = folder/"full", folder/"direct"
    native = compare(full, direct, ("rng_state", "restart.rsdat", "final_coords.xyz"))
    code = invoke(folder, "cpp", [cpp, *model, *start])
    imports = []
    for name, checkpoint, rng in (("serial", "cut/restart.dat", "cut/rng_state"),
                                  ("stock", "RESTARTS/restart5.dat", "RESTARTS/rng_state5")):
        if name == "stock" and code:
            imports.append("stock-"+str(code))
            continue
        rc = solve(name, ["--import-cpp", checkpoint, "--cpp-rng", rng])
        if rc:
            print(seed, name, (folder/(name+".log")).read_text().splitlines()[-1], flush=True)
        imports.append("exit-"+str(rc) if rc else compare(direct, folder/name))
    back = returned(folder, "cut", 5, seed, begin=5)
    saved = rows(full, outputs[0])
    assert len(saved) == 12
    path = "".join(str(state(row)) for row in saved[2:])
    checks = ["stock-"+str(code)]*6
    if not code:
        data = folder/"DATA"
        copies, obs = (rows(data, k) for k in outputs[:2])
        expected = (full/outputs[2]).read_bytes().splitlines()
        actual = (data/outputs[2]).read_bytes().splitlines()
        frame = int(expected[0])+2
        assert len(expected) == 11*frame
        same = sum((folder/f"RESTARTS/rng_state{t}").read_bytes()[:4996] ==
                   (full/f"RESTARTS/rng_state{t}").read_bytes()[:4996] for t in range(1, 11))
        repeated = (copies[-1] == copies[-2] and obs[-1] == obs[-2] and
                    actual[-frame:] == actual[-2*frame:-frame])
        checks = [first_difference(saved, copies[:-1]), first_difference(rows(full, outputs[1]), obs[:-1]),
                  first_difference(expected, actual[:-frame]), same, int(repeated),
                  "".join(str(state(r)) for r in copies[2:-1])]
    return [native, *imports, back, path, *checks,
            *(sha256((full/k).read_bytes()).hexdigest() for k in outputs)]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"control.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow(("seed native serial incoming return5 path counts_row obs_row xyz_line "
                      "same_rng duplicate original counts obs xyz last rng").split())
        start = 75001 if routes else 58001
        for seed in range(start, start+128):
            print(seed, flush=True)
            result = measure(seed)
            out.writerow([seed, *result])
            f.flush()
            print(*result[:11], flush=True)
