"""Reconstruct cumulative dimers from independent partner histories."""
import csv
from hashlib import sha256
from pathlib import Path
import sys
import tarfile
from tempfile import TemporaryDirectory

from point_classes_reference import groups, inputs, reports, seeds
from point_contact_exchange import RUN, digest, incoming, run
from point_mixed_exchange import MATCH, compare, frame

fields = (*MATCH, "bins")
stages = range(1, 11)


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def unpack(kind):
    archive = Path("rust/reports/9tu")/kind
    cases = [f"{kind}-{seed}" for seed in seeds]
    return unpack_archive(archive, cases, inputs, reports)


def unpack_archive(archive, cases, inputs, reports):
    status = read(archive/"status.tsv")
    assert [r["case"] for r in status] == cases
    assert all((r["exit"], r["steps"], r["reports"]) == ("0", "10", str(len(reports))) for r in status)
    files = inputs + ["DATA/"+name for name in reports] + [
        f"RESTARTS/{name}" for t in stages for name in (f"restart{t}.dat", f"rng_state{t}")]
    index = read(archive/"archive.tsv")
    expected = {r["case"]+"/"+r["file"]: r["sha256"] for r in index}
    assert len(expected) == len(index)
    with tarfile.open(archive/"stock.tar.gz") as z:
        assert sorted(z.getnames()) == sorted(expected)
        for case in cases:
            for name in files:
                key = case+"/"+name
                data = z.extractfile(key).read()
                assert sha256(data).hexdigest() == expected.pop(key)
                target = RUN/key
                target.parent.mkdir(exist_ok=True, parents=True)
                target.write_bytes(data)
    assert not expected
    return cases


def sample(path, t=None):
    f = path/("restart.dat" if t is None else f"restart{t}.dat")
    data = frame(path, t)
    rows = f.read_text().split("#counterArrays.NLoops .nCancels")[1].splitlines()[2:5]
    histogram = [list(map(int, row.split())) for row in rows]
    assert len(histogram) == 3 and all(row[1:] == [0]*19 for row in histogram)
    return data, tuple(row[0] for row in histogram)


def delta(old, new):
    values, error = compare(old[0], new[0])
    return values + [int(old[1] == new[1])], error


def history(work, active):
    totals = [0]*3
    last = set()
    result = {}
    for t in stages:
        value = sample(work/"RESTARTS", t)
        (state, _, _, total, _), bins = value
        linked = {i//2 for i in state[1]}
        assert all((i ^ 1) == peer and "bmp"[i//2] in active for i, (peer, _) in state[1].items())
        for k in linked-last:
            totals[k] += 1
        result[t] = value, int(tuple(totals) == bins and sum(totals) == total)
        last = linked
    return result


def normalize(path, particles=6):
    data = path.read_bytes().splitlines()
    if path.name == "trajectory.xyz":
        size = 2+2*particles
        if len(data) == 12*size:
            assert data[-size:] == data[-2*size:-size]
            data = data[:-size]
    elif path.name == "observables_time.dat" and len(data) == 12:
        assert data[-1] == data[-2]
        data.pop()
    elif path.name == "event_counters_time.dat":
        marks = [i for i, line in enumerate(data) if line.startswith(b"time (s):")]
        if len(marks) == 12:
            assert data[marks[-1]:] == data[marks[-2]:marks[-1]]
            data = data[:marks[-1]]
    elif path.name in ("bound_pair_time.dat", "copy_numbers_time.dat") and len(data) == 13:
        assert data[-1] == data[-2]
        data.pop()
    return data


def trial(dest, folder, seed, t, stock, reference):
    initial = ["-s", seed, "-c", "initial.txt"]
    part = run(folder, dest/"part", t, initial)
    assert (part/"restart.rsdat").read_bytes().startswith(b"NERDSS-RS 52 ")
    native = run(folder, dest/"native", 10, ["-r", part/"restart.rsdat"])
    own = run(folder, dest/"own", 10, ["--import-cpp", part/"restart.dat", "--cpp-rng", part/"rng_state"])
    results = [int(digest(work/"restart.rsdat") == reference) for work in (native, own)]
    source = incoming(folder/"RESTARTS", t)
    instant = run(folder, dest/"cut", t, source)
    left, error = delta(stock[t][0], sample(instant))
    live = run(folder, dest/"tail", 10, source)
    final = digest(live/"restart.rsdat")
    binary = run(folder, dest/"binary", 10, ["-r", instant/"restart.rsdat"])
    text = run(folder, dest/"text", 10, ["--import-cpp", instant/"restart.dat",
                                        "--cpp-rng", instant/"rng_state"])
    results.extend(int(digest(work/"restart.rsdat") == final) for work in (binary, text))
    totals = [0]*len(fields)
    for later in range(t+1, 11):
        verdict, e = delta(stock[later][0], sample(live/"RESTARTS", later))
        error = max(e, error)
        totals = [a+b for a, b in zip(totals, verdict)]
    good = all(results) and all(left) and all(n == 10-t for n in totals)
    return [*results, *left, *totals, error, final, "-"], good


def main(kind):
    assert kind in groups
    cases = unpack(kind)
    failures = 0
    with (RUN/"history.tsv").open("w") as events, (RUN/"cuts.tsv").open("w") as cuts, \
            (RUN/"reports.tsv").open("w") as files:
        h, c, f = [csv.writer(a, delimiter="\t", lineterminator="\n") for a in (events, cuts, files)]
        h.writerow(["case", "step", "stock_bins", "rust_bins", "bulk", "mixed", "plane", *fields, "error"])
        c.writerow(["case", "step", "native", "serial", "import_native", "import_serial",
                    *("cut_"+k for k in fields), *("tail_"+k for k in fields),
                    "peak_error", "final_sha256", "reason"])
        f.writerow(["case", *reports, "native_sha256"])
        for name in cases:
            seed = name.split("-")[1]
            folder = RUN/name
            full = run(folder, folder/"direct", 10, ["-s", seed, "-c", "initial.txt"])
            reference = digest(full/"restart.rsdat")
            same = [int(normalize(folder/"DATA"/k) == normalize(full/k)) for k in reports]
            f.writerow([name, *same, reference])
            print(name, "files", *same)
            stock, rust = (history(path, kind) for path in (folder, full))
            for t in stages:
                result, e = delta(stock[t][0], rust[t][0])
                assert rust[t][1], (name, t)
                h.writerow([name, t, stock[t][1], rust[t][1], *rust[t][0][1], *result, e])
                failures += int(not stock[t][1] or not all(result))
                with TemporaryDirectory(dir=RUN) as tmp:
                    try:
                        row, passed = trial(Path(tmp), folder, seed, t, stock, reference)
                    except ValueError as exc:
                        row = ["-"]*18 + [str(exc).replace("\t", " ")]
                        passed = False
                    c.writerow([name, t, *row])
                    if not passed:
                        print("cut", name, t, row)
                    failures += int(not passed)
            for table in (events, cuts, files):
                table.flush()
    print("decision failures", failures)
    return int(failures != 0)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    sys.exit(main(sys.argv[2]))
