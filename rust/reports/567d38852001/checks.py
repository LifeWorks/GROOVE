"""Check retained results without the cluster or any simulator."""
import csv
from collections import defaultdict
from statistics import median


def table(name):
    with open(name + ".tsv") as src:
        return list(csv.DictReader(src, delimiter="\t"))


def digest(rows):
    values = {r["sha256"] for r in rows}
    assert len(values) == 1
    result = values.pop()
    assert len(result) == 64 and int(result, 16)
    return result


audit = table("audit")
previous = table("../9df5cf2ce0dd/audit")
assert len(audit) == len(previous) == len({r["file"] for r in audit}) == 96
for key, n in (("check", 83), ("native", 77), ("export", 78), ("import", 77)):
    assert sum(r[key] == "ok" for r in audit) == n
for old, new in zip(previous, audit):
    assert all(old[k] == new[k] for k in ("file", "mode", "check", "version", "native"))
    assert (new["native"] == "ok") == (new["import"] == "ok")
    assert old["export"] != "ok" or new["export"] == "ok"
new_ids = {i for i, (a, b) in enumerate(zip(previous, audit))
           if a["export"] != "ok" and b["export"] == "ok"}
assert new_ids == {17, 65, 66, 71, 72}
assert {int(r["id"]) for r in table("exchange")} == new_ids | {69}
assert len(table("wide")) == 26
assert table("wide") == table("../9df5cf2ce0dd/exchange")
for r in table("wide") + table("exchange"):
    row = audit[int(r["id"])]
    assert row["file"] == r["path"] and row["version"] == r["version"]
    assert r["export"] == r["read"] == r.get("original", "ok") == "ok"
    if r["id"] == "37":
        assert row["native"] != "ok" and r["cpp"] == "-"
    else:
        assert r["cpp"] == r["back"] == "ok"
        assert all(r[k] == "1" for k in ("xyz", "rng", "cpp_rng", "cpp_xyz", "back_xyz"))

assert [(r["model"], int(r["step"])) for r in table("before") if r["cpp_xyz"] == "0"] == [
    ("remove", t) for t in (1, 2, 5, 7)]
cases = table("turnover")
assert cases[:27] == table("fixed")
assert [(r["model"], int(r["step"])) for r in cases] == [
    (m, t) for m in ("cycle", "remove", "growth", "reuse") for t in range(1, 10)]
for r in cases:
    assert all(r[k] == "1" for k in ("reload_rng", "reload_xyz", "cpp", "cpp_rng", "cpp_xyz", "back_xyz", "ids"))
assert [int(r["released"]) for r in cases[:9]] == [0, 1] * 4 + [0]
assert any(int(r["next_id"]) > 12 and int(r["live"]) < int(r["next_id"]) for r in cases[27:])
assert [(r["model"], int(r["split"]), int(r["end"])) for r in table("return")] == [
    (m, t, t+2) for m in ("cycle", "remove", "growth", "reuse") for t in range(1, 9)]
assert all(r["xyz"] == r["rng"] == r["ids"] == "1" for r in table("return"))
coverage = table("coverage")
assert [(int(r["seed"]), int(r["step"])) for r in coverage] == [
    (s, t) for s in range(129, 161) for t in range(5000, 100001, 5000)]
for r in coverage:
    assert int(r["next_id"]) >= int(r["live"]) >= int(r["bodies"])
    assert int(r["sites"]) >= int(r["bodies"])
for seed in ("1", "17", "123", "832"):
    group = [r for r in table("contact") if r["seed"] == seed]
    assert sorted(r["mode"] for r in group) == ["hybrid", "mpi", "resume"]
    assert all(int(r["decisions"]) > 0 for r in group)
    digest(group)


def report(name, steps=None):
    rows = table(name)
    groups = defaultdict(dict)
    for r in rows:
        mode = r.get("mode", r.get("version"))
        key = mode, r.get("nodes", "1" if mode == "serial" else "2"), r["ranks"], r["threads"]
        rep = int(r["rep"])
        assert rep not in groups[key] and float(r["seconds"]) > 0
        groups[key][rep] = float(r["seconds"])
        if steps:
            expected = {512: (10062, 7930), 1024: (19967, 15924)}[steps]
            assert (int(r["delegated"]), int(r["history"])) == (expected if mode == "worker" else (0, 0))
            if "batches" in r:
                assert int(r["batches"]) == (steps if mode == "worker" else 0)
    assert len(groups) == (5 if steps else 7)
    for key, counts in sorted(groups.items()):
        assert set(counts) == {1, 2, 3}
        print(name, *key, f"{median(counts.values()):.2f}")
    return digest(rows)


print("table mode nodes ranks threads median_seconds")
old = report("../9df5cf2ce0dd/reactive", 512)
assert report("reactive512", 512) == report("repeat512", 512) == old
assert report("reactive1024", 1024) == report("repeat1024", 1024)
assert report("population_mpi") == report("repeat_population")
