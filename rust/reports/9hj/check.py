"""Verify the two edits and all worker changes against independent serial histories."""
from collections import Counter, defaultdict
from hashlib import sha256
from pathlib import Path
import sys
import measure as m


def verify(root):
    path = m.here / "segments.tsv"
    assert (m.here / "tables.sha256").read_text() == sha256(path.read_bytes()).hexdigest()+"  segments.tsv\n"
    if root:
        assert path.read_text() == m.collect(root)
    keys = ("group", "shape", "variant", "seed", "schedule")
    groups = defaultdict(list)
    for r in m.worker.read(path):
        groups[tuple(r[k] for k in keys)].append(r)
    assert Counter(k[0] for k in groups) == {group: 24 for group in m.jobs}
    assert {k[3] for k in groups} == {"17", "123"}
    plan = list(m.worker.plan(1, 3, between=True))
    assert len(plan) == 20
    total = matched = files = paired = 0
    versions = Counter()
    for baseline in m.worker.read(m.here.parent / "9hi/rates.tsv"):
        if baseline["seed"] not in ("17", "123"):
            continue
        group = baseline["group"]
        rows = groups.pop(tuple(baseline[k] for k in keys))
        assert len(rows) == len(plan)
        seen = {}
        for r, (name, engine, ref, step, changes) in zip(rows, plan):
            assert int(r["job"]) == m.jobs[group]
            assert [r[k] for k in ("part", "engine", "reference")] == [name, engine, ref]
            _, ranks, threads, local = m.worker.layouts[engine]
            assert [int(r[k]) for k in ("ranks", "threads", "local", "step", "changes")] == [
                ranks, threads, int(local), step, changes]
            total += 1
            files += int(r["files"])
            if ref != "-":
                assert all(r[k] == seen[ref][k] for k in
                           ("files", "version", "full_sha256", "restart_sha256", "physical_sha256"))
                matched += 1
                paired += int(r["files"])
            seen[name] = r
        assert seen["stage0"]["version"] == baseline["first"]
        assert seen["stage1"]["version"] == baseline["edited"]
        assert seen["stage1"]["restart_sha256"] == baseline["cut_sha256"]
        assert seen["direct"]["restart_sha256"] == seen["tail"]["restart_sha256"] == baseline["sha256"]
        assert seen["imported"]["physical_sha256"] == seen["direct"]["physical_sha256"]
        versions[baseline["edited"]] += 1
    assert not groups and versions == {"17": 48, "18": 18, "24": 16, "45": 14}
    assert (total, matched, files, paired) == (1920, 1152, 33984, 20928)
    print(total, "segments,", matched, "worker runs,", paired, "paired files, 96 serial controls")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit("check.py [PBS_ROOT]")
    verify(Path(sys.argv[1]).resolve() if len(sys.argv) == 2 else None)
