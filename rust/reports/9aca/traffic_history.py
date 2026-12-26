"""Reconcile the original P10 control with the registered #396 update."""
from hashlib import sha256

CLOCKS = {"communication_ns", "step_ns", "partition_ns"}


def digest(records):
    keys = [k for k in records[0] if k not in CLOCKS]
    lines = ["\t".join(keys)] + ["\t".join(r[k] for k in keys) for r in records]
    return sha256(("\n".join(lines) + "\n").encode()).hexdigest()


def reconcile(base, rows, prior, candidate, revision, job):
    assert revision == "7a1c86ea24b90a72f7442249af3c839e76d18c6e" and job == "373618"
    before, after = [r for r in rows(base/"9rd/sources.tsv") if r["test"] == "shards"]
    assert (before["job"], after["job"]) == ("348763", "349397")
    update, = [r for r in rows(base/"9va/updates.tsv") if r["test"] == "shards" and r["file"] == "traffic.tsv"]
    assert update["source"] == "9sb/checked/shards/traffic.tsv"
    assert update["job"] == job and update["match"] == "1"
    reference = base/update["source"]
    assert sha256(reference.read_bytes()).hexdigest() == after["raw_sha256"]
    registered = rows(reference)
    assert digest(prior) == before["compared_sha256"] == update["previous"]
    assert digest(candidate) == digest(registered) == after["compared_sha256"] == update["expected"] == update["observed"]
    deltas = [r for r in rows(base/"9rd/bytes.tsv") if r["table"] == "traffic"]
    assert len(prior) == len(registered) == len(deltas) == len(candidate) == 21
    for i, (left, right, d, current) in enumerate(zip(prior, registered, deltas, candidate), 1):
        assert left.keys() == right.keys() == current.keys()
        assert all(left[k] == right[k] for k in left if k not in CLOCKS and k != "bytes")
        assert d["rank_key"] == left["case"] + "," + left["rank"]
        assert int(d["row"]) == i and d["step"] == "0"
        assert d["before"] == left["bytes"] and d["after"] == right["bytes"]
        assert int(d["delta"]) == int(right["bytes"]) - int(left["bytes"])
    changes = [int(r["delta"]) for r in deltas if int(r["delta"])]
    assert changes == [27, 9, 9, 9, 18, 54, 18] and sum(changes) == 144
    print("P10 21 rank totals agree with 349397 and the exact 349502 byte changes from the old control")
    return registered
