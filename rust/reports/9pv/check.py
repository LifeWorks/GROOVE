"""Recount exchange calls and payload volume by solver, mode and segment layout."""
from collections import Counter
import csv
from pathlib import Path

HERE = Path(__file__).resolve().parent
FIELDS = "rounds flags messages bytes alltoall_calls allgather_calls idle_routes".split()


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def main():
    totals = {}
    counts, timing = rows(HERE/"counts.tsv"), rows(HERE/"timing.tsv")
    assert len(counts) == len(timing) == 918
    old = []
    for mode in ("contact", "release", "birth"):
        old.extend((mode, row) for row in rows(HERE.parent/"9pr"/(mode+"_runs.tsv")))
    assert len(old) == len(counts)
    for (mode, segment), pair, times in zip(old, counts, timing):
        assert pair["mode"] == times["mode"] == mode
        for k in ("case", "seed", "cut", "tag", "ranks", "threads"):
            assert segment[k] == pair[k] == times[k]
        n = int(segment["ranks"])
        steps = int(segment["end"])-int(segment["start"])
        for row in pair, times:
            assert int(row["steps"]) == steps and int(row["rank_steps"]) == n*steps
        assert all(int(v) >= 0 for k, v in times.items() if k.endswith("_ns"))
        data = Counter({k: int(v) for k, v in pair.items() if k.startswith(("old_", "new_"))})
        data.update(segments=1, steps=steps, rank_steps=n*steps)
        for version in ("old_", "new_"):
            assert data[version+"alltoall_calls"] == 2 * data[version+"rounds"]
            assert data[version+"allgather_calls"] == 2 * data[version+"flags"]
            if n == 1:
                assert data[version+"messages"] == data[version+"bytes"] == 0
        assert data["old_flags"] == data["new_flags"]
        assert data["old_rounds"]-data["new_rounds"] == (n*steps if mode == "contact" else 0)
        for key in ("all", mode):
            for tag in ("all", pair["tag"]):
                totals.setdefault((key, tag), Counter()).update(data)
    fields = ["segments", "steps", "rank_steps"]+[p+k for k in FIELDS for p in ("old_", "new_")]
    print("mode", "layout", *fields, sep="\t")
    for (mode, tag), total in sorted(totals.items()):
        print(mode, tag, *(total[k] for k in fields), sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
