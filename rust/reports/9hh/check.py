"""Check the unrounded poses, exact serial returns and changed worker checkpoints."""
from collections import Counter
from pathlib import Path
import sys
import measure as m

sys.path.insert(0, str(m.here.parents[1] / "pbs"))
from point_workers import fingerprint, signature

workers = {"pair": 318843, "transfer": 318846}
driver = "240f6cda89b0fd17910909af3ffd212ccee5b201"
read = m.original.read


def rates():
    before, after = [read(m.here.parent / tag / "rates.tsv") for tag in ("9hf", "9hh")]
    assert len(before) == len(after) == 168
    changed = {}
    records = {}
    for old, row in zip(before, after):
        name = "-".join(row[k] for k in ("shape", "case", "seed"))
        assert name not in records and int(row["job"]) == m.jobs[row["kind"]]
        assert row["back_counts"] == row["back_xyz"] == row["back_rng"] == "1"
        assert row["max_error_nm"] == "0" and row["differences"] == "-"
        records[name] = row
        delta = {k for k in row if row[k] != old[k]} - {"job"}
        if delta:
            assert delta == ({"sha256", "back_xyz", "max_error_nm", "differences", "trajectory_sha256"}
                             if name == "pair2-retune-17" else {"sha256"})
            changed[name] = old["sha256"]
    assert sum(int(row["frames"]) for row in after) == 1272
    assert set(changed) == {"pair1-bound-123", "pair2-bound-123", "pair2-retune-7", "pair2-retune-17"}
    return records, changed


def motion(records, changed):
    rows = read(m.here / "motion.tsv")
    steps = {(name, step) for name in changed for step in range(2, 11)}
    releases = Counter()
    prior, current = [], []
    for row in rows:
        name, step = row["name"], int(row["step"])
        steps.remove((name, step))
        assert row["transition"] == records[name]["states"][step-2:step]
        if row["transition"] == "10":
            releases[name] += 1
        old, new = [float(row[k+"_max_nm"]) for k in ("old", "new")]
        assert 0 <= new <= old
        prior.append(old)
        current.append(new)
        for part in ("0", "1", "_site"):
            cpp = float(row["cpp"+part])
            assert abs(float(row["new"+part])-cpp) <= new
            assert abs(float(row["old"+part])-cpp) <= old
        if step == 10:
            assert row["old_snapshot"] == changed[name]
            assert row["new_snapshot"] == records[name]["sha256"]
            if name == "pair2-retune-17":
                diagnostic, = read(m.here.parent / "9hf/precision.tsv")
                assert float(diagnostic["cpp_x"]) == float(row["cpp_site"]) == float(row["new_site"])
                assert format(float(row["old_site"]), ".6f") == "1.327071"
                assert format(float(row["new_site"]), ".6f") == "1.327070"
    assert not steps and set(releases) == set(changed)
    assert sum(releases.values()) == 7 and releases["pair2-retune-17"] == 4
    assert max(prior) > 3.8e-9 and max(current) < 4.8e-14
    print(len(rows), "pose comparisons, maximum errors in nm", max(prior), max(current))


def layouts(root, records):
    seen = set()
    previous = read(m.here.parent / "9hg/segments.tsv")
    for group, job in workers.items():
        if root:
            d = root / f"{job}.bcm11"
            log = (d / "job.log").read_text().splitlines()
            assert log[:3] == ["Testing "+m.revision, "Driver "+driver, "Set rigid_rates_"+group]
            assert log[-1] == "exit=0"
            assert m.original.sha(d / "rate_workers.tsv") == m.original.sha(m.here / (group+".tsv"))
        old_rows = [r for r in previous if r["group"] == group]
        new_rows = read(m.here / (group+".tsv"))
        assert len(old_rows) == len(new_rows) == 18 * (16 if group == "pair" else 20)
        results = {}
        for old, row in zip(old_rows, new_rows):
            for k in ("shape variant seed schedule part engine ranks threads local step changes "
                      "reference files").split():
                assert row[k] == old[k]
            case = "-".join(row[k] for k in ("shape", "variant", "seed"))
            name, ref = row["part"], row["reference"]
            saved = row["full_sha256"], row["restart_sha256"]
            if root:
                files = fingerprint(d / (case+"-"+row["schedule"]) / name)
                assert len(files) == int(row["files"])
                assert saved == (signature(files), files["restart.rsdat"])
            if ref != "-":
                assert results[case, ref] == saved
            if name in ("direct", "tail"):
                assert saved[1] == records[case]["sha256"]
            if saved != (old["full_sha256"], old["restart_sha256"]):
                seen.add(case)
            results[case, name] = saved
    assert seen == {"pair1-bound-123", "pair2-bound-123", "pair2-retune-17"}


def check(root=None):
    assert (m.here / "tables.sha256").read_text() == "".join(
        m.original.sha(p)+"  "+p.name+"\n" for p in sorted(m.here.glob("*.tsv")))
    if root:
        for name, text in m.tables(root).items():
            assert text == (m.here / (name+".tsv")).read_text()
    records, changed = rates()
    motion(records, changed)
    layouts(root, records)
    print("168 exact returns, 1272 exact frames and 648 worker segments")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit("check.py [PBS_ROOT]")
    check(Path(sys.argv[1]).resolve() if len(sys.argv) == 2 else None)
