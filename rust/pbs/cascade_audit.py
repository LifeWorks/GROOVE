"""Check every frame at two serial import cuts in a fixed plane cascade."""
import csv
import os
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

from explicit_rates import outputs, root, run, stop
from plane_cascade import record_steps, second_import

REPORT = Path("rust/reports")
BASE = REPORT / "9mo"
INPUTS = ("model.inp", "middle", "active", "coords", "pip2.mol", "clat.mol",
          "ap2.mol", "syn.mol", "alt.mol", "RESTARTS/restart1.dat", "RESTARTS/rng_state1",
          "RESTARTS/restart2.dat", "RESTARTS/rng_state2")
KEYS = "first label seed gap edit".split()


def name(row):
    return "-".join(row[k] for k in ("first", "label", "gap", "seed"))


def extract(table):
    path = REPORT / "9mp/reference" / (stop+".zip")
    names = sorted(name(row)+"/"+f for row in table for f in INPUTS)
    assert len(names) == len(set(names)) == 36*len(INPUTS)
    if "CASCADE_SOURCE" in os.environ:
        with (BASE/"receipts.tsv").open() as f:
            src, = (r for r in csv.DictReader(f, delimiter="\t") if r["test"] == stop)
        assert src["exit"] == "0" and os.environ["CASCADE_SOURCE"] == src["job"]+".bcm11"
        folder = Path(os.environ["PBS_O_WORKDIR"])/"target/pbs"/os.environ["CASCADE_SOURCE"]
        assert (folder/"cascade.tsv").read_bytes() == (BASE/(stop+".tsv")).read_bytes()
        path = root/"reference.zip"
        with ZipFile(path, "w") as z:
            for file in names:
                z.writestr(ZipInfo(file), (folder/file).read_bytes(), ZIP_DEFLATED)
    with ZipFile(path) as z:
        assert z.namelist() == names
        for file in names:
            target = root/file
            target.parent.mkdir(exist_ok=True, parents=True)
            target.write_bytes(z.read(file))


def original(path):
    lines = path.read_text().split("#All Molecules and coordinates")[1].splitlines()[2:]
    centers = []
    i = 0
    for kind, sites in enumerate((1, 3, 6, 2, 2)):
        assert lines[i].split()[:4] == [str(kind), "0", str(kind), str(kind)]
        centers.extend(map(float, lines[i+2].split()))
        i += 13 + 2*sites
    assert len(centers) == 15
    return centers


def native(path):
    lines = (path/"restart.rsdat").read_text().splitlines()
    assert lines[0].startswith("NERDSS-RS 44 ") and lines[1].split()[1] == "19"
    return [float(x) for line in lines[3:8] for x in line.split()[2:5]]


def delta(a, b):
    assert len(a) == len(b)
    return max(abs(x-y) for x, y in zip(a, b))


def xyz(folder, cut):
    data = (folder/"trajectory.xyz").read_text().splitlines()
    assert len(data) == 21*(11-cut)
    return [float(x) for i, line in enumerate(data) if i % 21 > 1 for x in line.split()[1:]]


def measure(folder, cut):
    before, after = ("direct", "incoming") if cut == 1 else ("after2", "cpp2")
    a, b = folder/before, folder/after
    head = folder/("parent" if cut == 1 else "at2")
    probe = original(folder/f"RESTARTS/restart{cut}.dat")
    head_error = delta(native(head), probe)
    final_error = delta(native(a), native(b))
    exact = [int((a/k).read_bytes() == (b/k).read_bytes()) for k in outputs]
    x, y = xyz(a, cut), xyz(b, cut)
    idx = [i for i, (left, right) in enumerate(zip(x, y)) if left != right]
    states = [f"RESTARTS/rng_state{i}" for i in range(cut+1, 11)]
    mt = sum((a/k).read_bytes() == (b/k).read_bytes() for k in states)
    return [cut, *exact, len(idx), delta(x, y), mt, len(states), head_error, final_error]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    with (BASE/(stop+".tsv")).open() as f:
        table = list(csv.DictReader(f, delimiter="\t"))
    extract(table)
    steps_file = root/"cascade_steps.tsv"
    with (root/"audit.tsv").open("w") as f, (root/"runs.tsv").open("w") as g, steps_file.open("w") as h:
        steps = csv.writer(h, delimiter="\t", lineterminator="\n")
        steps.writerow(KEYS + "step P Q second pip2P otherP".split())
        audit = csv.writer(f, delimiter="\t", lineterminator="\n")
        runs = csv.writer(g, delimiter="\t", lineterminator="\n")
        audit.writerow(KEYS + ("cut counts observables xyz last rng different max_nm exact_mt mt "
                               "cut_center_nm final_center_nm").split())
        runs.writerow(table[0].keys())
        for row in table:
            key = [row[k] for k in KEYS]
            folder = root/name(row)
            result = run(44, name(row), row["seed"], (folder, float(row["floor_lift_nm"])),
                         recorded=lambda _: None)
            other = second_import(folder)
            second = record_steps(folder, *key[:4], steps)
            runs.writerow([*key, *result, other, second])
            print(*key, *result[7:10], other, flush=True)
            for cut in (1, 2):
                audit.writerow([*key, *measure(folder, cut)])
            f.flush()
            g.flush()
            h.flush()
    assert steps_file.read_bytes() == (BASE/(stop+"_steps.tsv")).read_bytes()
