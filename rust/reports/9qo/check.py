"""Recover the original cuts without regenerating any missing history."""
import argparse
from collections import Counter
import csv
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

PREV = Path(__file__).resolve().parents[1]/"9qj"
INPUTS = ["model.inp", "coords.txt", "pip2.mol", "ap2.mol", "clat.mol", "syn.mol", "alt.mol"]
TABLES = dict(counts="copy_numbers_time.dat", obs="observables_time.dat", xyz="trajectory.xyz")
OUTPUTS = dict(TABLES, last="final_coords.xyz", rng="rng_state")
STEPS = (1, 4)


def table(name):
    with (PREV/(name+".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def capture(file, root, records):
    launch, = table("queue")
    receipt, = table("receipts")
    assert launch["job"] == receipt["job"] == "349186" and receipt["exit"] == "0"
    source = root/(launch["job"]+".bcm11")
    assert (source/"job.log").read_text().splitlines()[-1] == "exit=0"
    assert (source/"control.tsv").read_bytes() == (PREV/"control.tsv").read_bytes()
    model = {}
    with ZipFile(file, "x", ZIP_DEFLATED) as z:
        for r in records:
            seed = r["seed"]
            d = source/seed
            for key in INPUTS:
                data = (d/key).read_bytes()
                assert data == model.setdefault(key, data)
            for key, name in OUTPUTS.items():
                data = (d/"full"/name).read_bytes()
                assert sha256(data).hexdigest() == r[key]
                if key in TABLES:
                    stock = (d/"DATA"/name).read_bytes()
                    lines = stock.splitlines()
                    extra = 21 if key == "xyz" else 1
                    assert lines[:-extra] == data.splitlines() and lines[-extra:] == lines[-2*extra:-extra]
                    z.writestr(seed+"/"+name, stock)
            for t in STEPS:
                state = f"rng_state{t}"
                rng = (d/"RESTARTS"/state).read_bytes()
                assert rng[:4996] == (d/"full/RESTARTS"/state).read_bytes()[:4996]
                z.writestr(seed+"/"+state, rng)
                snapshot = f"restart{t}.dat"
                z.write(d/"RESTARTS"/snapshot, seed+"/"+snapshot)
        for key, data in model.items():
            z.writestr("input/"+key, data)


def classify(path):
    if path[-1] == "2":
        return "via" if "1" in path else "direct"
    return "UP"[int(path[-1])]


def verify(file, records):
    print("seed\tstep1\tstep4\tselected\tfirst_dat\tfirst_gsl\tfourth_dat\tfourth_gsl")
    counts = Counter()
    with ZipFile(file) as z:
        assert all(z.read("input/"+key) for key in INPUTS)
        assert len(z.namelist()) == len(INPUTS)+7*len(records)
        for r in records:
            seed = r["seed"]
            full = r["original"]
            assert full == r["path"] and r["same_rng"] == "10"
            copies, obs, points = [z.read(seed+"/"+name).decode().splitlines() for name in TABLES.values()]
            assert len(copies) == 13 and len(obs) == 12 and len(points) == 12*21
            labels = list(csv.DictReader(obs))
            for t in range(1, 11):
                path = full[:t]
                state = [int(x) for x in copies[t+1].split(",")[1:4]]
                assert state == [int(str(i) == path[-1]) for i in range(3)]
                credits = [int(labels[t-1][k]) for k in ("pip2P", "otherP", "shortcut")]
                assert credits == [int("1" in path), int(classify(path) == "via"), int(classify(path) == "direct")]
                assert points[t*21:t*21+2] == ["19", f"iteration: {t}"]
            hashes = []
            for t in STEPS:
                raw = z.read(f"{seed}/restart{t}.dat")
                rng = z.read(f"{seed}/rng_state{t}")
                assert raw.splitlines()[2].split() == [b"currItr", b"=", str(t).encode()]
                assert len(rng) >= 4996
                hashes.extend([sha256(raw).hexdigest(), sha256(rng).hexdigest()])
            end = classify(full[:4])
            counts[end] += 1
            print(seed, classify(full[:1]), end, int(counts[end] <= 6), *hashes, sep="\t")
    assert len(counts) == 4 and min(counts.values()) >= 6


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--capture", type=Path)
    args = parser.parse_args()
    records = table("control")
    assert [int(r["seed"]) for r in records] == list(range(75001, 75129))
    if args.capture:
        capture(args.archive, args.capture, records)
    verify(args.archive, records)
