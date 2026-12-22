"""Recover the probability of association from the unbound transition density."""
import csv
from hashlib import sha256
from io import StringIO
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
samples = "03c45cf4d9380a985bb42b89fb9fca8b33b77ea5"
grids = "511b58ba3ca4cdeeb741b10102c2e7d7254cc82b"
jobs = {"samples": 318930, "988": 318932, "1000000": 318933, "10000000": 318934}
rates = {"988": 988.19 / 4, "1000000": 250000, "10000000": 2500000}
picks = {
    "988": [0,164,165,166,209,210,211,214,215,216,274,275,285,286,289,290,291,337,344,351],
    "1000000": [0,133,134,240,241,269,351],
    "10000000": [0,22,80,122,135,240,351],
}
mapping = {"rates.txt":".txt", "job.log":".log.txt", "manifest.sha256":".sha256"}


def rust():
    with (here.parent/"9hq/plane-grid.tsv").open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    result = {(float(row["rate"]),int(row["index"])): float(row["probability"]) for row in rows}
    assert len(rows) == len(result) == 1056
    return result


def extract(path, group, values):
    expected = ([(rates[g],i) for g in rates for i in picks[g]] if group=="samples"
                else [(rates[group],i) for i in range(352)])
    rows = path.read_text().splitlines()
    assert len(rows) == len(expected)
    for line, (rate,i) in zip(rows, expected):
        k, index, low, middle, high = map(float, line.split())
        assert (k,index) == (rate,i)
        assert abs(high-middle) < 1e-8, (rate,i,high,middle)
        extrapolated = high+(high-middle)/15
        error = abs(values[rate,i]-extrapolated)
        assert error < 1e-9, (rate,i,error)
        yield (k,i), (low,middle,high,extrapolated,values[rate,i],error)


def table(folder):
    values = rust()
    target = StringIO()
    out = csv.writer(target, delimiter="\t", lineterminator="\n")
    out.writerow("job rate index n256 n512 n1024 refined rust absolute_error".split())
    selected = dict(extract(folder/"samples.txt", "samples", values))
    assert len(selected) == 34
    for group, job in jobs.items():
        log = (folder/(group+".log.txt")).read_text().splitlines()
        rev = samples if group=="samples" else grids
        assert log[0]=="Testing "+rev and log[-1]=="exit=0" and "pir_function.o: OK" in log
        src = folder/(group+".txt")
        assert sha256(src.read_bytes()).hexdigest() == log[-2].split()[0]
        if group=="samples":
            continue
        assert "Unbound density grid "+group in log
        probabilities = []
        for key, vals in extract(src, group, values):
            if key in selected:
                assert selected.pop(key) == vals
            probabilities.append(vals[3])
            out.writerow((job,*key,*vals))
        assert all(0 <= p <= 1 for p in probabilities)
        assert all(a > b for a,b in zip(probabilities,probabilities[1:]))
    assert not selected
    return target.getvalue()


def collect(root):
    files = {}
    for group, job in jobs.items():
        directory = root/f"{job}.bcm11"
        assert (directory/"original.txt").read_bytes() == (here.parents[1]/"tests/fixtures/plane/mass.txt").read_bytes()
        for source, suffix in mapping.items():
            files[group+suffix] = (directory/source).read_bytes()
    return files


if __name__=="__main__":
    if not __debug__ or len(sys.argv)!=3:
        raise SystemExit("measure.py PBS_ROOT OUTPUT")
    dest = Path(sys.argv[2])
    files = collect(Path(sys.argv[1]))
    for name, data in files.items():
        (dest/name).write_bytes(data)
    (dest/"comparison.tsv").write_text(table(dest))
    print("Four mass checks and 1056 independent grid comparisons")
