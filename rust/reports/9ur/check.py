"""Reconcile both reverse indices, sites, and matched zero-rate controls."""
import csv
from itertools import product
from pathlib import Path

root = Path(__file__).resolve().parent


def read(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def check():
    rows = read(root/"frames.tsv")
    cases = product(("ABC","ACB"), ("bcf","cbf"), ("both","remote"),
                    ("off","same","fast"), ("1","2","7","123"))
    expected = ["-".join(group) for group in cases]
    assert len(rows) == 960 and [r["case"] for r in rows[::10]] == expected
    digests = {(r["case"],r["file"]):r["sha256"] for r in read(root.parent/"9uq/archive.tsv")}
    assert len(digests) == 2976
    fields = ("state","pose","labels","associations","rng","bins")
    print("case\tindex\tfirst_distance\tcpp_first_P\trust_first_P\tcpp_first_hit\trust_first_hit\tinside\tread",
          *fields, "matched_files", sep="\t")
    for i,case in enumerate(expected):
        species, order, scene, rate, seed = case.split("-")
        control = case.replace("-"+rate+"-","-off-")
        files = [f for c,f in digests if c == case and f.startswith(("DATA/", "RESTARTS/rng_state"))]
        assert len(files) == 16
        matched = sum(digests[case,f] == digests[control,f] for f in files)
        assert matched == 16
        frames = rows[i*10:i*10+10]
        for t,r in enumerate(frames,1):
            assert r["case"] == case and int(r["step"]) == t and r["own"] == "1"
            for engine in ("cpp","rust"):
                enabled = rate != "off" or r[engine+"_B"] == "P"
                inside = enabled and not int(r[engine+"_bound"]) and float(r[engine+"_distance"]) < 2-1e-10
                assert int(r[engine+"_inside"]) == inside
            assert r["rust_inside"] == "0"
            assert int(r["read"]) == 1-int(r["cpp_inside"])
            if r["read"] == "1":
                assert r["instant"] == "1" and r["reason"] == "-"
            else:
                assert r["instant"] == "-" and r["reason"] == "nerdss-rs: overlapping free pair"
            if rate == "off":
                assert all(r[k] == "1" for k in fields)
        def first(field, absent):
            return next((r["step"] for r in frames if r[field] != absent), "-")
        print(case, int(order == "bcf"), frames[0]["cpp_distance"],
              first("cpp_B","U"), first("rust_B","U"), first("cpp_hits","0"), first("rust_hits","0"),
              *(sum(int(r[k]) for r in frames) for k in ("cpp_inside","read",*fields)),
              matched if rate != "off" else "-", sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    check()
