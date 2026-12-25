"""Reconcile the two point addition probes from tracked evidence."""
import csv
from pathlib import Path

HERE = Path(__file__).resolve().parent
OLD = HERE.parent / "9so"
REVISION = "31d8bb8200e509cb2358fa64d3ee66d922b4bdc9"


def table(path):
    with path.open(newline="") as data:
        return list(csv.DictReader(data, delimiter="\t"))


def compare(mode):
    rows = table(HERE / f"{mode}.tsv")
    index = {(r["tracked"], r["segment"]): r for r in rows}
    assert len(index) == len(rows) == 16
    layouts = {"pause": (2, 2), "one": (1, 1), "other": (4, 1), "continue": (4, 1)}
    for stage, start, finish in [(1, 1, 5), (2, 5, 10)]:
        for suffix, size in layouts.items():
            name = f"s{stage}-{suffix}"
            after = suffix != "pause"
            end = finish if after else start
            off, on = [index[t, name] for t in "01"]
            assert off["pose"] == on["pose"] and off["counts"] == on["counts"]
            assert off["histories"] != on["histories"] and off["output"] != on["output"]
            for row in (off, on):
                assert row["mode"] == mode
                assert (int(row["ranks"]), int(row["threads"])) == size
                assert row["templates"] == ("AB" if row is on else "") + "CD"[:stage]
                assert [int(row[k]) for k in ("start", "end", "frames", "reports")] == [
                    start, end, end - start + 1, 4 if after else 1
                ]
                assert int(row["owners_read"]) == size[0] * max(end - start, 1)
                assert 0 <= int(row["empty_shards"]) < int(row["owners_read"])
                pair = int(mode == "fixed" and stage == 1 and after)
                births = stage if mode == "child" and after else 0
                live = 3 + stage if mode == "fixed" else 4 + 2 * stage + births
                assert [int(row[k]) for k in ("joins", "releases", "births", "last_live", "next_id")] == [
                    pair, pair, births, live, live
                ]
                if after:
                    reference = index[row["tracked"], f"s{stage}-one"]
                    for key in ("pose", "counts", "histories", "output"):
                        assert len(row[key]) == 64 and row[key] == reference[key]
    return rows


if __name__ == "__main__":
    assert __debug__
    for folder, codes in [(OLD, {"fixed": "0", "child": "1"}), (HERE, {"fixed": "0", "child": "0"})]:
        receipts = table(folder / "receipts.tsv")
        jobs = table(folder / "queue.tsv")
        assert len(receipts) == len(jobs) == 2
        assert {r["test"]: r["exit"] for r in receipts if r["state"] == "F"} == codes
        assert {r["job"] for r in receipts} == {r["job"] for r in jobs}
        assert all(r["variables"].startswith("REVISION=" + REVISION + ",") for r in jobs)
    assert (HERE / "fixed.tsv").read_bytes() == (OLD / "fixed.tsv").read_bytes()
    compare("fixed")
    assert table(OLD / "child.partial.tsv") == compare("child")[:1]
    assert [r["step"] for r in table(OLD / "events.tsv")] == ["1", "2", "3"]
    assert "failed to place a child" in (OLD / "placement.log.txt").read_text()
    print("Checked 32 segments, including 16 repeated fixed rows, and the original step-4 refusal")
