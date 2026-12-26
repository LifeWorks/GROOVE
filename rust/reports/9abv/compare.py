"""Compare both PS1 routes against their immutable references and the #448 probe."""
from pathlib import Path
import csv

HERE = Path(__file__).resolve().parent


def rows(name):
    with (HERE / name).open() as stream:
        data = list(csv.DictReader(stream, delimiter="\t"))
    by_key = {(r["case"], r["step"]): r for r in data}
    assert len(data) == len(by_key) == 640
    return by_key


def compare():
    with (HERE / "channels.tsv").open() as f:
        probe = {(r["case"], "1"): r for r in csv.DictReader(f, delimiter="\t")}
    changed = {k for k, v in probe.items() if v["state"] == "P"}
    assert len(changed) == 5 and len(probe) == 8
    shared = rows("shared.tsv")
    supplemented = rows("supplemented.tsv")
    assert shared.keys() == supplemented.keys()
    refused = {k for k, v in shared.items() if "require PS1" in v["reason"]}
    assert len(refused) == 240
    assert {k for k in shared if shared[k] != supplemented[k]} == refused
    for current, name in ((shared, "9ry"), (supplemented, "9sr")):
        old = rows(f"../{name}/exchange.tsv")
        assert current.keys() == old.keys()
        assert {k for k in current if old[k] != current[k]} == changed
        for k in changed:
            assert current[k].keys() == old[k].keys()
            assert {f for f in current[k] if old[k][f] != current[k][f]} == {"live"}
            assert int(current[k]["live"]) == 1 + int(old[k]["live"])
            assert old[k]["live"] == probe[k]["old_count"]
            assert probe[k]["after"] == probe[k]["candidate"]
            assert probe[k]["candidate"] == {"0": "0", "1": "0,1"}[old[k]["live"]]
    for full, partial in (("supplemented", "exchange"), ("free", "free")):
        original = (HERE / f"failed-{partial}.tsv").read_bytes()
        assert len(original.splitlines()) == 282
        assert (HERE / f"{full}.tsv").read_bytes().startswith(original)
    assert (HERE / "free.tsv").read_bytes() == (HERE / "../9sr/free.tsv").read_bytes()
    print("400 matching unambiguous cuts, 240 PS1 refusals, 5 PC1 changes per route, 2 exact prefixes")


if __name__ == "__main__":
    compare()
