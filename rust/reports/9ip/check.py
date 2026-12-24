"""Check the two discarded provisional joins and the committed transitions."""
import csv
from pathlib import Path

here = Path(__file__).parent


def rows(file):
    with (here/file).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


if not __debug__:
    raise SystemExit("enable assertions")
assert [(r["job"], r["state"], r["exit"]) for r in rows("receipts.tsv")] == [
    ("335417", "F", "0"), ("335420", "F", "0")]
assert "rigid_trial_with_a_new_neighbor_replays_only_committed_events ... ok" in (here/"335417.log.txt").read_text()
one, four, split, rest, back = rows("assemblies.tsv")
assert [r["run"] for r in (one, four, split, rest, back)] == ["one", "four", "split", "rest", "back"]
for key in "poses actions counts histogram observables cif transitions".split():
    assert one[key] == four[key] and rest[key] == back[key]
for row, n, first, end in [(one, 1, 0, 4), (four, 4, 0, 4), (split, 2, 0, 2), (rest, 4, 2, 4), (back, 1, 2, 4)]:
    assert tuple(int(row[k]) for k in ("ranks", "start", "end")) == (n, first, end)
    assert int(row["replays"]) == n*(end-first)//2
    assert int(row["associations"]) == int(row["releases"]) == (end-first)//2
    assert int(row["max_bonds"]) == 1
events = [rows(f"events-{i}.tsv") for i in range(4)]
assert all(len(stream) == 5 for stream in events)
for t, sample in enumerate(zip(*events)):
    assert all(int(s["step"]) == t and int(s["replays"]) == t % 2 for s in sample)
    totals = [sum(int(s[k]) for s in sample) for k in
              ("particles", "bonds", "regions", "associations", "cross", "releases")]
    assert totals == [3, t % 2, int(t > 0), t % 2, t % 2, int(t > 0 and not t % 2)]
print("5 segments, 2 replay phases, 2 committed cross-owner bonds and 2 releases")
