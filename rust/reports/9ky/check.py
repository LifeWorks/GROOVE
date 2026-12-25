"""Isolate the changed NRAM4 component records across the mobility correction."""
from collections import Counter
import csv
from hashlib import sha256
import math
from pathlib import Path
import re
import struct
import sys
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

here = Path(__file__).resolve().parent
fresh = {"9iw_mpi_turnover": ("turnover", "9jn"),
         "9ix_rates": ("combined", "9ix"),
         "9jn_catalytic": ("catalytic", "9jn")}
reviews = {"9iw_review_archive": (90, 18), "9ix_review_archive": (108, 48),
           "9jn_review_one": (90, 12), "9jn_review_two": (54, 15), "9jn_review_catalytic": (324, 167)}


def table(path):
    with (here / path).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def digest(data):
    return sha256(data).hexdigest()


class Artifacts:
    """Deduplicate unchanged ranks and identical components across the controls."""
    def __init__(self, bundle, pbs):
        self.archive = bundle
        self.pbs = pbs
        self.members = set()
        self.index = {}
        self.used = set()
        if not pbs:
            for row in table("audit/index.tsv"):
                assert row["path"] not in self.index
                self.index[row["path"]] = row["sha256"]

    def get(self, path):
        self.used.add(path)
        if self.pbs:
            content = (self.pbs / path).read_bytes()
            key = digest(content)
            assert self.index.setdefault(path, key) == key
            if key not in self.members:
                self.archive.writestr(ZipInfo(key), content, compress_type=ZIP_DEFLATED)
        else:
            key = self.index[path]
            content = self.archive.read(key)
            assert digest(content) == key
        self.members.add(key)
        return content

    def finish(self, folder):
        assert self.used == set(self.index)
        assert self.members == set(self.archive.namelist()) and len(self.members) == len(self.archive.namelist())
        with (folder/"index.tsv").open("w") as f:
            print("path", "sha256", sep="\t", file=f)
            for key in sorted(self.index):
                print(key, self.index[key], sep="\t", file=f)
        print(len(self.index), "raw artifacts,", len(self.members), "distinct")


def decode(source, job, case, run, step, count, expected):
    prefix = f"{job}.bcm11/{case}"
    model = source.get(prefix+"/model.inp")
    labels = set(re.findall(rb"observeLabel\s*=\s*(\w+)", model)) - {b"bound"}
    path = prefix+f"/{run}/restart-{step}/"
    lines = source.get(path+"manifest").decode().splitlines()
    tag, *fields = lines[0].split()
    writer, t, seed, issued, ranks, history, live = map(int, fields)
    assert tag == "NRAM4" and (t, seed, ranks) == (step, 123, len(lines)-1)
    common = {}
    pose = {}
    links = set()
    contacts = {}
    checks = {}
    totals = [0] * len(labels)
    for rank in range(ranks):
        raw = source.get(path+f"rank-{rank}.bin")
        assert raw[:5] == b"NRAS\x04"
        at = 5

        def read(size, typecode="Q"):
            nonlocal at
            values = struct.unpack_from(f"<{size}{typecode}", raw, at)
            at += 8*size
            return values

        assert read(7) == (writer, step, seed, issued, rank, ranks, history)
        totals = [x+y for x, y in zip(totals, read(len(labels), "q"))]
        while at < len(raw):
            start = at
            members, edges, retained = read(3)
            ids = []
            for _ in range(members):
                i, kind, width = read(3)
                assert kind == 0 and i < issued and i not in pose
                ids.append(i)
                pose[i] = read(3+5*width)
            assert ids and ids == sorted(ids)
            for _ in range(edges):
                i, a, j, b = read(4)
                assert i in ids and j in ids and i != j and {a,b} == {0,1}
                links.update(((i,a), (j,b)))
            # Keep all member data, states, order and links byte for byte.
            common[ids[0]] = raw[start:start+16] + raw[start+24:at]
            keys = [read(4) for _ in range(retained)]
            for key in keys:
                i, a, j, b = key
                assert i in ids and i < j and {a,b} == {0,1} and key not in contacts
                values = read(4, "d")
                assert all(math.isfinite(v) for v in values)
                contacts[key] = (ids[0], *values)
            checks[ids[0]] = digest(raw[start:at])
        assert at == len(raw)
    assert len(pose) == live and len(contacts) == count
    message = "".join(f"{i} {checks[i]}\n" for i in sorted(checks))
    assert digest(message.encode()) == expected
    for i, a, j, b in contacts:
        assert i in pose and j in pose
        assert (i,a) not in links and (j,b) not in links
    return (model, writer, issued, ranks, live, totals, common), contacts, history


def effect(source, jobs, name, key, old, new, out):
    case, run, step = key
    before = decode(source, jobs[0], case, run, step, int(old[0]), old[1])
    after = decode(source, jobs[1], case, run, step, int(new[0]), new[1])
    assert before[0] == after[0], (name, key, "physical state")
    left, right = before[1], after[1]
    assert left.keys() <= right.keys(), (name, key, "retired")
    assert all(left[k] == right[k] for k in left), (name, key, "reweighted")
    added = right.keys() - left.keys()
    assert added
    for k in added:
        _, diffusion, distance, weight, probability = right[k]
        assert diffusion > 0 and distance >= 0.729108 and weight >= 0 and 0 <= probability < 1
    out.writerow([name, case, run, step, *jobs, len(left), len(right), len(added), before[2], after[2]])
    return len(added)


def compare(source, out):
    jobs = {r["test"]: r["job"] for r in table("queue.tsv")}
    for name, (stem, parent) in fresh.items():
        ids = [jobs[side+"_"+name] for side in ("before", "after")]
        file = stem+"_components.tsv"
        fields = [file, stem+("_population.tsv" if stem == "catalytic" else ".tsv")]
        if stem == "catalytic":
            fields.append("catalytic_decisions.tsv")
        for item in fields:
            assert (here/"before"/item).read_bytes() == (here.parent/parent/item).read_bytes(), item
            if item not in (file, "combined.tsv"):
                assert (here/"before"/item).read_bytes() == (here/"after"/item).read_bytes()
        if stem == "combined":
            runs = [table(side+"/combined.tsv") for side in ("before","after")]
            assert len(runs[0]) == len(runs[1]) == 108
            changed = Counter(k for a,b in zip(*runs) for k in a if a[k] != b[k])
            assert changed == {"retained":26, "history":4}
        first, second = (table(side+"/"+file) for side in ("before","after"))
        assert len(first) == len(second)
        changes = added = 0
        for a, b in zip(first,second):
            if a == b:
                continue
            assert {k for k in a if a[k]!=b[k]} == {"retained","components"}
            key = (a["case"], a["run"], int(a["step"]))
            added += effect(source, ids, name, key, (a["retained"], a["components"]),
                            (b["retained"], b["components"]), out)
            changes += 1
        print(name, changes, "changed frames,", added, "additional contacts", flush=True)
    for name, (count, revised) in reviews.items():
        ids = [next(r["job"] for r in table(side+"/queue.tsv") if r["test"]==name)
               for side in ("prior", "capture")]
        data = table("capture/steps/"+name+".tsv")
        assert len(data) == count
        assert (here/"prior"/(name+".tsv")).read_bytes() == (here/"capture"/(name+".tsv")).read_bytes()
        changes = added = 0
        rank_checks = {}
        for r in data:
            key = (r["case"], r["run"], int(r["step"]))
            old = (r["previous_count"], r["previous_components"])
            new = (r["retained"], r["components"])
            assert rank_checks.setdefault((key[0],key[2]),(old,new)) == (old,new)
            if old != new:
                added += effect(source, ids, name, key, old, new, out)
                changes += 1
        assert changes == revised
        print(name, changes, "changed steps,", added, "additional contacts", flush=True)


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) not in (2,3):
        raise SystemExit("check.py OUT [PBS]")
    folder = Path(sys.argv[1])
    pbs = Path(sys.argv[2]) if len(sys.argv) == 3 else None
    archive = folder/"components.zip" if pbs else here/"audit/components.zip"
    with ZipFile(archive, "x" if pbs else "r") as bundle, (folder/"effects.tsv").open("w") as f:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow("suite case run step before_job after_job original current added old_history new_history".split())
        files = Artifacts(bundle, pbs)
        compare(files, writer)
        files.finish(folder)
