"""Cross-reference reconfiguration runs with the archived independent serial grids."""
from collections import Counter, defaultdict
from hashlib import sha256
from pathlib import Path
import sys
import measure as m


def controls():
    for r in m.read(m.here.parent / "9hd/rates.tsv"):
        if (r["mode"] in ("loss", "both") and r["schedule"] in ("retune", "reopen", "released")
                and r["labels"] == "all" and r["width"] == {"17": "3", "123": "7"}.get(r["seed"])
                and int(r["ordered"]) == (r["mode"] == "both")):
            yield ("turnover", r["geometry"], r["mode"], r["seed"], r["schedule"]), r
    for r in m.read(m.here.parent / "9hf/rates.tsv"):
        if ((r["kind"] == "transfer" and r["case"] in ("inward", "outward") and r["seed"] in ("2", "832"))
                or (r["kind"] == "pair" and r["seed"] in ("17", "123"))):
            yield (r["kind"], r["shape"], r["case"], r["seed"], r["kind"]), r


def check(root=None):
    path = m.here / "segments.tsv"
    assert (m.here / "tables.sha256").read_text() == sha256(path.read_bytes()).hexdigest()+"  segments.tsv\n"
    if root:
        assert path.read_text() == m.build(root)
    groups = defaultdict(list)
    for r in m.read(path):
        key = tuple(r[k] for k in ("group", "shape", "variant", "seed", "schedule"))
        groups[key].append(r)
    assert Counter(k[0] for k in groups) == {"turnover": 24, "pair": 16, "transfer": 20}
    matched = total = files = paired = 0
    versions = Counter()
    for key, baseline in controls():
        rows = groups.pop(key)
        assert len(rows) == 18
        start = int(baseline.get("start", 1))
        cut = int(baseline.get("cut", start))
        found = {}
        for row, (name, engine, ref, step, changes) in zip(rows, m.plan(start, cut)):
            assert int(row["job"]) == m.jobs[key[0]]
            assert [row[k] for k in ("part", "engine", "reference")] == [name, engine, ref]
            _, ranks, threads, local = m.layouts[engine]
            assert [int(row[k]) for k in ("ranks", "threads", "local", "step", "changes")] == [
                ranks, threads, int(local), step, changes]
            found[name] = row
            total += 1
            files += int(row["files"])
            if ref != "-":
                assert all(row[k] == found[ref][k] for k in
                           ("files", "full_sha256", "restart_sha256", "physical_sha256", "version"))
                matched += 1
                paired += int(row["files"])
        assert found["stage0"]["version"] == baseline["middle"]
        assert found["stage1"]["version"] == baseline["edited"]
        versions[baseline["edited"]] += 1
        assert found["direct"]["restart_sha256"] == found["tail"]["restart_sha256"] == baseline["sha256"]
        assert found["direct"]["physical_sha256"] == found["imported"]["physical_sha256"]
    assert not groups and (total, matched, files, paired) == (1080, 660, 19872, 12480)
    assert versions == {"17": 28, "18": 8, "24": 8, "45": 8, "46": 8}
    print(total, "segments,", matched, "matched worker runs,", paired, "paired files, 60 serial controls")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit("check.py [PBS_ROOT]")
    check(Path(sys.argv[1]) if len(sys.argv) == 2 else None)
