"""Match the completed serial integrals by radius and retain every absent row."""
import csv
from hashlib import sha256
import math
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
rates = (988.19 / 4, 250_000, 2_500_000)
solver = "05504b516fdcca9b01a89c4268f24fd2f510334f"
driver = "8cb8205912e81cf8db6cc6a3fd887e3af8d7b285"


def digest(p):
    return sha256(p.read_bytes()).hexdigest()


def reference(progress):
    base = here.parent/"9fp/rate_988.tsv"
    assert digest(base) == "a86d140b8261667bd1ee89ed72402481780befdbba1725419e3413687981bf82"
    grid = [tuple(map(float, line.split())) for line in base.read_text().splitlines()]
    assert len(grid) == 352
    refs = {(rates[0], i): p for i, (_, p) in enumerate(grid)}
    high = (here.parent/"9hb/high.tsv").read_text().splitlines()
    assert len(high) == 9 and high[-1].split()[:3] == ["request","250000","269"]
    for row in high[1::2]:
        label, k, index, radius, value, seconds = row.split()
        assert label == "result" and int(k) == rates[1] and float(seconds) > 0.
        assert float(radius) == grid[int(index)][0] and (int(k),int(index)) not in refs
        refs[int(k),int(index)] = float(value)
    for line in progress.read_text().splitlines():
        index, radius, value, elapsed = line.split()
        i = int(index)
        assert 0 <= i < 352 and float(radius) == grid[i][0] and float(elapsed) >= 0.
        assert (rates[2],i) not in refs and math.isfinite(float(value))
        refs[rates[2],i] = float(value)
    return [r for r, _ in grid], refs


def compare(path, progress):
    radii, refs = reference(progress)
    lines = ["rate\tindex\tserial_radius\tserial_probability\trust_probability\tabsolute_error\tverdict"]
    with path.open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    assert len(rows) == 1056
    for group, k in enumerate(rates):
        errors = []
        failed = []
        for i, radius in enumerate(radii):
            row = rows[352*group+i]
            assert float(row["rate"]) == k and int(row["index"]) == i
            # Original grid adds the increment repeatedly. Rust multiplies by the index.
            assert abs(float(row["radius"])-radius) < 1e-12
            p = float(row["probability"])
            assert 0. <= p <= 1.
            if i:
                assert p < float(rows[352*group+i-1]["probability"])
            if (k,i) in refs:
                value = refs.pop((k,i))
                error = abs(p-value)
                if error >= 1.1e-5:
                    failed.append(i)
                errors.append((error,i))
                result = (value, p, error, "pass" if error < 1.1e-5 else "fail")
            else:
                result = ("-", p, "-", "missing")
            lines.append("\t".join(map(str, (k, i, radius, *result))))
        print(f"k={k} passed {len(errors)-len(failed)}/{len(errors)}, "
              f"missing {352-len(errors)}, max error and index {max(errors)}, failed {failed}")
        assert failed == ([165, 210, 215, 290] if group == 0 else [])
    assert not refs
    return "\n".join(lines)+"\n"


def check(root):
    with (here/"queue.tsv").open() as f:
        jobs = list(csv.DictReader(f, delimiter="\t"))
    with (here/"receipts.tsv").open() as f:
        receipts = list(csv.DictReader(f, delimiter="\t"))
    assert len(jobs)==len(receipts)==2
    for job, receipt in zip(jobs, receipts):
        assert all(job[key]==receipt[key] for key in ("job","test","queue"))
        assert receipt["state"]=="F" and receipt["ended"]!="-"
    assert [(r["job"],r["exit"]) for r in receipts]==[("318929","0"),("318478","-29")]
    assert receipts[1]["limit"]=="04:00:00"
    assert jobs[0]["variables"]=="REVISION="+solver+",PLANE_SAMPLES=1"
    assert jobs[1]["variables"]=="REVISION="+driver+",RATE=10000000"
    assert len((here/"progress.tsv").read_text().splitlines())==220
    files = ("plane-grid.tsv", "progress.tsv", "comparison.tsv", "reference.log.txt",
             "reference.sha256", "physics.log.txt")
    assert (here/"tables.sha256").read_text() == "".join(
        f"{digest(here/f)}  {f}\n" for f in files)
    original = (here/"reference.log.txt").read_text().splitlines()
    assert original[0] == "Testing "+driver
    # Preserve the historical mismatch in #245. PBS ended this partial run.
    assert original[-1] == "exit=0" and receipts[1]["exit"] == "-29"
    assert "Input rate 10000000" in original and "Computing 352 radii at k=2.5e+06" in original
    replay = (here/"physics.log.txt").read_text().splitlines()
    assert replay[0] == "Testing "+solver and replay[-1] == "exit=0"
    assert any("large_finite_rates_match_the_sampled_serial_integrals ... ok" in s for s in replay)
    assert compare(here/"plane-grid.tsv", here/"progress.tsv") == (here/"comparison.tsv").read_text()
    if root:
        for job, files in [
            (318478, [("job.log","reference.log.txt"), ("manifest.sha256","reference.sha256"),
                      ("progress.tsv","progress.tsv")]),
            (318929, [("job.log","physics.log.txt"), ("plane-grid.tsv","plane-grid.tsv")]),
        ]:
            for src, saved in files:
                assert digest(root/f"{job}.bcm11"/src) == digest(here/saved)


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit("check.py [target/pbs]")
    check(Path(sys.argv[1]) if len(sys.argv) == 2 else None)
