"""Verify canceled trial evidence and compare the two complete owner grids."""
import csv
import math
from pathlib import Path
import struct
import sys

root = Path(__file__).resolve().parent
sys.path.insert(0, str(root.parent.parent / "pbs"))
from domain_states import stream


def read(file):
    with (root/file).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def check_trial(job):
    # The 0.16516 draw proposes L -> H. A(1) is still free L on the
    # next frame. B(5) was too close for the new radius at time six.
    particles = read(job + "/particles-0.tsv")
    frames = {(int(r["step"]), int(r["id"])): r for r in particles}
    xyz = lambda t, i: tuple(float(frames[t, i][k]) for k in "xyz")
    assert next(stream(1, 7, 1, 3)) < -math.expm1(-.2)
    assert all((frames[t, 1]["state"], frames[t, 1]["partner"]) == ("0", "-") for t in (6, 7))
    assert xyz(6, 1) == xyz(7, 1) and math.dist(xyz(6, 1), xyz(6, 5)) == 1
    data = (root/job/"rank-0.bin").read_bytes()
    offset = 5

    def get(fmt):
        nonlocal offset
        result = struct.unpack_from("<"+fmt, data, offset)
        offset += struct.calcsize("<"+fmt)
        return result

    assert data[:5] == b"NRDS\x05"
    ident, *values = get("8Q")
    assert values == [7, 1, 1, 0, ident, 1, 2]
    assert (root/job/"manifest").read_text().splitlines()[0] == f"NRDM5 {ident} 7 1 1 {ident}"
    prior = {}
    while offset < len(data):
        marker, size = get("QQ")
        assert marker == 0 and size in (1, 2)
        members = [get("QQdddQ") for _ in range(size)]
        for i, k, x, y, z, state in members:
            assert (x, y, z) == xyz(7, i) and state == int(frames[7, i]["state"])
        for _ in range(get("Q")[0]):
            peer, d, w, old = get("QddQ")
            prior[members[0][0], peer] = d
    assert set(prior) == {(1, 4), (1, 7), (3, 7)}
    for (i, peer), d in prior.items():
        assert math.isclose(d, math.dist(xyz(6, i), xyz(6, peer)))


if not __debug__:
    raise SystemExit("enable assertions")
jobs = {r["test"]: r["job"] for r in read("queue.tsv")}
codes = {r["job"]: r["exit"] for r in read("receipts.tsv")}
assert len(jobs) == len(codes) == 21
assert {k: v for k, v in codes.items() if v != "0"} == {str(i): "1" for i in (335393, 335400, 335401, 335402)}
for job in ("335400", "335401", "335402"):
    check_trial(job)
    assert "reaction zone" in (root/(job+".log.txt")).read_text()
assert "assert xyz == pos and partner is None" in (root/"335393.log.txt").read_text()
immediate = {}
for r in read("immediate.tsv"):
    key = tuple(r[k] for k in ("job", "variant", "seed", "case"))
    assert key not in immediate and int(r["immediate"]) > 0
    immediate[key] = int(r["immediate"])
out = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
out.writerow("job case segments revised_history retired free immediate coupled reverted bonds breaks".split())
total = 0
for name, job in jobs.items():
    if not name.startswith("corrected_") or not (root/name).is_dir():
        continue
    case = name.removeprefix("corrected_")
    stem = "coupled" if case == "coupled" else "partners" if case.startswith("partners") else "catalytic"
    table = "/" + stem + ".tsv"
    rows = read(name + table)
    assert len(rows) == (192 if case == "coupled" else 128)
    total += len(rows)
    revised, retired = 0, 0
    if case.startswith("planar"):
        planes = read(name + "/plane.tsv")
        assert len(planes) == len(rows)
        for p, item in zip(planes, rows):
            assert all(p[k] == item[k] for k in ("variant", "seed", "case"))
            assert int(p["fixed"]) == 4*len(p["planar"])*int(p["frames"])
    else:
        previous = read(case + table)
        assert len(previous) == len(rows)
        for old, new in zip(previous, rows):
            diff = int(old["history"])-int(new["history"])
            assert diff >= 0 and set(old) == set(new)
            assert all(new[k] == old[k] for k in new if k != "history")
            revised += int(diff > 0)
            retired += diff
    primary = [r for r in rows if r["variant"] == "mixed" and r["case"] == "one"]
    assert len(primary) == (3 if case == "coupled" else 4)
    for item in rows:
        pair = tuple(item[k] for k in ("variant", "seed", "case"))
        count = immediate.pop((job, *pair), 0)
        assert count <= min(int(item["free"]), int(item["bonds"]))
        if not case.startswith("planar"):
            assert immediate.pop((jobs[case], *pair), 0) == count
        item["immediate"] = count
    totals = [sum(int(r[k]) for r in primary) for k in "free immediate coupled reverted bonds breaks".split()]
    assert totals[1] > 0
    out.writerow([job, case, len(rows), revised if retired else "-", retired or "-", *totals])
assert total == 1088 and not immediate
