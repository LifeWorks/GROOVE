"""Reconstruct the extra free channels for all six MPI layouts from the raw shards."""
from collections import Counter
import csv
from hashlib import sha256
import math
from pathlib import Path
import struct
import sys
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

here = Path(__file__).resolve().parent
cases = ("birth_box", "birth_sphere")
ids = {"before": "344512", "after": "344524"}


def table(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def digest(raw):
    return sha256(raw).hexdigest()


def capture(base, run):
    with ZipFile(run/"ranks.zip", "x") as z:
        for version, job in ids.items():
            root = base / (job+".bcm11")
            for name in ("turnover", "turnover_components"):
                path = name+".tsv"
                assert (here/version/path).read_bytes() == (root/path).read_bytes()
                if version == "after":
                    assert (root/path).read_bytes() == (base/"344262.bcm11"/path).read_bytes()
            for row in table(here/version/"turnover.tsv"):
                case, tag = row["case"], row["run"]
                if case not in cases:
                    continue
                start, end = int(row["start"]), int(row["end"])
                paths = []
                if tag == "one":
                    paths.extend([f"{case}/one/particles-0.tsv", *(f"{case}/{file}" for file
                                 in ("A.mol", "model.inp", "coords"))])
                for t in range(min(start+1,end), end+1):
                    for rank in range(int(row["ranks"])):
                        paths.append(f"{case}/{tag}/restart-{t}/rank-{rank}.bin")
                for file in paths:
                    z.writestr(ZipInfo(version+"/"+file), (root/file).read_bytes(), compress_type=ZIP_DEFLATED)


def geometry(pose, groups, key):
    d, locations = 0., []
    for i, k in zip(key[::2], key[1::2]):
        ids = groups[i]
        center = tuple(sum(pose[j][0][u] for j in ids)/len(ids) for u in range(3))
        site = tuple(x+y for x, y in zip(pose[i][0], pose[i][k+1]))
        locations.append(site)
        angle = math.sqrt(4*(0.2/len(ids)**3)*0.3)
        d += 20/len(ids) + math.dist(center,site)**2*(1-math.cos(angle))/(3*0.3)
    return d, math.dist(*locations)


def initial(z, case):
    data = z.read(f"after/{case}/one/particles-0.tsv").decode().splitlines()
    pose = {}
    for row in csv.DictReader(data, delimiter="\t"):
        if row["step"] != "0":
            break
        i = int(row["id"])
        offsets = [tuple(map(float, value.split(",")[:3])) for value in row["sites"].split("|")]
        pose[i] = (tuple(float(row[k]) for k in "xyz"), *offsets)
    assert sorted(pose) == [0, 1]
    return pose, {i:(i,) for i in pose}


def state(z, version, row, ranks):
    case, name, step = row["case"], row["run"], int(row["step"])
    pose, groups, links, records, digests = {}, {}, set(), {}, {}
    for rank in range(ranks):
        raw = z.read(f"{version}/{case}/{name}/restart-{step}/rank-{rank}.bin")
        assert raw[:5] == b"NRAS\x04"
        at = 5

        def read(n, code="Q"):
            nonlocal at
            values = struct.unpack_from(f"<{n}{code}", raw, at)
            at += 8*n
            return values

        writer = int(row["writer"])
        assert read(7) == (writer, step, 123, int(row["allocated"]), rank, ranks, writer)
        read(1, "q")  # cumulative additions
        while at < len(raw):
            start = at
            n, bonds, retained = read(3)
            members = []
            for _ in range(n):
                i, kind, width = read(3)
                assert kind == 0 and width == 2 and i not in pose
                members.append(i)
                pose[i] = tuple(read(3, "d") for _ in range(3))
                assert read(2) == (0, 0) and sorted(read(2)) == [0, 1]
            for i in members:
                groups[i] = tuple(members)
            for _ in range(bonds):
                i, a, j, b = read(4)
                assert i in members and j in members and {a,b} == {0,1}
                links.update([(i, a), (j, b)])
            keys = [read(4) for _ in range(retained)]
            for key in keys:
                assert key not in records and key[0] in members and key[0] < key[2]
                records[key] = read(4, "d")
            digests[members[0]] = digest(raw[start:at])
        assert at == len(raw)
    assert len(pose) == int(row["live"]) and len(links) == 2*int(row["bonds"])
    assert len(records) == int(row["retained"])
    assert row["components"] == digest("".join(f"{k} {digests[k]}\n" for k in sorted(digests)).encode())
    for key, (d, r, w, p) in records.items():
        assert all(math.isfinite(x) for x in (d, r, w, p))
        assert d > 0 and r >= 0.729108 and w >= 0 and 0 <= p < 1
        assert not links.intersection((key[:2], key[2:]))
        assert {key[1], key[3]} == {0, 1}
    return pose, groups, links, records


def examine(run, archive):
    before = table(here/"before/turnover_components.tsv")
    after = table(here/"after/turnover_components.tsv")
    assert len(before) == len(after) == 186
    for fname in ("turnover.tsv", "turnover_components.tsv"):
        assert (here/"before"/fname).read_bytes() == (here.parent/"9jn/two"/fname).read_bytes()
    assert (here/"before/turnover.tsv").read_bytes() == (here/"after/turnover.tsv").read_bytes()
    layouts = {(r["case"], r["run"]): int(r["ranks"]) for r in table(here/"after/turnover.tsv")}
    changes = Counter()
    with ZipFile(archive) as z, (run/"contacts.tsv").open("w") as f, (run/"steps.tsv").open("w") as g:
        contacts, steps = [csv.writer(file,delimiter="\t",lineterminator="\n") for file in (f,g)]
        contacts.writerow("case step i a j b internal diffusion prior_d final_d distance prior_r "
                          "weight probability prior_free new_member".split())
        steps.writerow("case run step before after added lost reweighted internal external".split())
        assert len(z.namelist()) == len(set(z.namelist()))
        for case in cases:
            for name in ("A.mol", "model.inp", "coords", "one/particles-0.tsv"):
                assert z.read(f"before/{case}/{name}") == z.read(f"after/{case}/{name}")
        original = {(c,0): (*initial(z,c),set(),{}) for c in cases}
        for left, right in zip(before, after):
            case, tag, t = left["case"], left["run"], int(left["step"])
            diff = {k for k in left if left[k] != right[k]}
            if diff:
                assert diff == {"retained", "components"} and case in cases
                changes[case] += 1
            if case not in cases:
                continue
            n = layouts[case,tag]
            old = state(z, "before", left, n)
            new = state(z, "after", right, n)
            assert old[:3] == new[:3]
            if tag == "one":
                original[case,t] = new
            else:
                assert original[case,t] == new
            a,b = old[3], new[3]
            added = b.keys() - a.keys()
            lost = a.keys() - b.keys()
            changed = sum(a[k] != b[k] for k in a.keys() & b.keys())
            assert not lost and not changed
            pose, groups, bound, _ = new
            prior, prior_groups, prior_bound, _ = original[case,t-1]
            internal = 0
            for key in sorted(added):
                i,s,j,h = key
                assert i in prior and j in prior
                d,r,w,p = b[key]
                expected, span = geometry(prior,prior_groups,key)
                final, _ = geometry(pose,groups,key)
                same = groups[i] == groups[j]
                internal += same
                earlier = not prior_bound.intersection(((i,s),(j,h)))
                assert earlier and max(i,j) < len(prior)
                assert math.isclose(d, expected, rel_tol=1e-12)
                assert math.isclose(r, span, rel_tol=1e-12)
                assert not math.isclose(d, final, rel_tol=1e-10)
                if tag == "one":
                    contacts.writerow([case,t,*key,int(same),d,expected,final,r,span,w,p,int(earlier),
                                       int(max(i,j)>=len(prior))])
            steps.writerow([case, tag, t, len(a), len(b), len(added), len(lost), changed,
                            internal, len(added)-internal])
    assert changes == {"birth_box":19,"birth_sphere":28}
    contacts = table(run/"contacts.tsv")
    assert len(contacts) == 414 and sum(int(r["internal"]) for r in contacts) == 28
    print("Isolated changes", dict(changes))


def serial_outcomes(run):
    rows = table(run/"serial.tsv")
    rejected = [(r["case"],r["seed"]) for r in rows if r["comparison"] == "rejected"]
    assert rejected == [("birth_box","7")]
    for version in ("before", "after", "cpp", "current"):
        data = [r for r in rows if r["source"] == version]
        assert len(data) == 24 and sum(int(r["bound"]) for r in data) == 6
        for row in data:
            missing = version == "before" and row["bound"] == "1"
            assert row["comparison"] == ("missing" if missing else "match")
    print("Verified six post-join channels and 18 free controls across three Rust versions")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    run = Path(sys.argv[1])
    if len(sys.argv) == 3:
        capture(Path(sys.argv[2]), run)
        archive = run/"ranks.zip"
    else:
        archive = here/"ranks/ranks.zip"
        serial_outcomes(run)
    examine(run, archive)
