"""Join the strict verdict to each writer and independently measure the three refused cuts."""
import csv
from hashlib import sha256
from itertools import groupby
from math import dist, isclose, isfinite
from pathlib import Path
import re
import tarfile

ROOT = Path(__file__).resolve().parent
FAILED = {("box-reverse-4",3), ("box-back-4",2), ("box-equal-back-4",2)}


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def separation(tar, expected):
    path = f'{expected["case"]}/{expected["variant"]}/restart{expected["step"]}.dat'
    data = tar.extractfile(path).read()
    assert sha256(data).hexdigest() == expected["text"]
    text = data.decode()
    if expected["variant"] == "nominal":
        reactions = text.split("#Reactions")[1].split("#")[0].strip().splitlines()
        assert reactions[0] == "2 1 1 0 0 3"
        assert float(reactions[7].split()[0]) == 2.
        assert float(reactions[-4]) > 0.
    section = text.split("#All Molecules and coordinates")[1].split("#")[0].strip().splitlines()
    assert section[0] == "2 2" and section[8].endswith(" 0") and section[23].endswith(" 0")
    if expected["variant"] == "nominal":
        assert section[23].endswith(" P 0")
        assert section[10:16] == section[25:31] == ["0"]*6
    return dist(*(list(map(float, section[i].split())) for i in (3,18)))


def verify():
    source = read(ROOT.parent/"9qw/archive.tsv")
    runs = read(ROOT/"exchange.tsv")
    assert len(runs) == len(source) == 1600
    refused = set()
    with tarfile.open(ROOT.parent/"9qw/serial.tar.gz") as archive:
        for ref,r in zip(source,runs):
            assert all(ref[k] == r[k] for k in ("case","variant","program","step"))
            assert r["own"] == "1"
            t = int(r["step"])
            key = r["case"],t
            if r["read"] == "0":
                assert r["program"] == "cpp" and key in FAILED
                assert r["reason"] == "nerdss-rs: overlapping free pair"
                assert all(r[k] == "0" for k in ("native","recut","histories"))
                assert isclose(separation(archive,ref), 1.9635090941188706, abs_tol=1e-14, rel_tol=0.)
                refused.add(key)
                continue
            assert r["reason"] == "-"
            assert all(r[k] == "1" for k in ("read","native","recut","cut_state","cut_pose","cut_label","cut_rng"))
            assert float(r["cut_error"]) == 0.
            assert re.fullmatch("[0-9a-f]{64}", r["tail_digest"])
            assert 0 <= int(r["retained"]) <= int(r["histories"]) <= 1
            for k in ("state_rows","pose_rows","label_rows","rng_rows"):
                assert 0 <= int(r[k]) <= 10-t
            for k in ("start_error","peak_error"):
                assert 0 <= float(r[k]) and isfinite(float(r[k]))
            if r["variant"] == "adjusted":
                assert all(int(r[k]) == 10-t for k in ("state_rows","label_rows","rng_rows"))
                if key in FAILED:
                    assert separation(archive,ref) >= 2.-2e-10
    assert refused == FAILED
    fields = ("state_rows","pose_rows","label_rows","rng_rows","histories","retained")
    print("program","cuts","read","own","suffix_steps",*fields,"max_cut_delta","max_suffix_delta",sep="\t")
    for name,group in groupby(sorted(runs,key=lambda r:r["program"]),key=lambda r:r["program"]):
        rows = list(group)
        ok = [r for r in rows if r["read"] == "1"]
        print(name,len(rows),len(ok),sum(int(r["own"]) for r in rows),sum(10-int(r["step"]) for r in ok),
              *(sum(int(r[k]) for r in ok) for k in fields),
              max(float(r["start_error"]) for r in rows),max(float(r["peak_error"]) for r in ok),sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    verify()
