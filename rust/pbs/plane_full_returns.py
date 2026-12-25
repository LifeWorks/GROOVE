"""Replay the measured C++ table on current Rust exports, including PB1."""
from collections import defaultdict
import csv
from hashlib import sha256
from pathlib import Path
import sys
from zipfile import ZipFile

from plane_cached import base, root

control = base/"9sh"
terminal = base/"9jq/terminal"


def read(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def grid(extend):
    path = root/"rows.tsv"
    source = (control/"rows.tsv").read_text()
    lookup = {}
    for line in source.splitlines():
        rate, i, r, p = line.split()
        key = (float(rate), int(i))
        assert key not in lookup
        lookup[key] = (float(r), float(p))
    assert len(lookup) == 708
    for row in read(terminal/"integrals.tsv"):
        assert row["pass"] == "1" and row["job"] == "336508"
        index, radius, p = int(row["index"]), float(row["radius"]), float(row["direct"])
        assert radius == lookup[2500000, index][0] and (250000, index) not in lookup
        lookup[250000, index] = (radius, p)
        source += f"250000\t{index}\t{radius}\t{p}\n"
    assert len(lookup) == 994
    if extend:
        assert path.read_bytes() == (control/"rows.tsv").read_bytes()
        path.write_text(source)
    assert path.read_text() == source
    return lookup


def queries(folder):
    result = defaultdict(list)
    for row in read(folder/"requests.tsv"):
        group = result[row["case"], row["leg"]]
        assert int(row["call"]) == len(group)
        group.append((row["k"], row["index"], row["radius"], row["value"]))
    return dict(result)


def xyz(data, first):
    lines = data.splitlines()
    if lines[-54:] == lines[-108:-54]:
        lines = lines[:-54]
    assert len(lines) == 54*(11-first), (first, len(lines))
    frames = {}
    for t in range(first, 11):
        start = 54*(t-first)
        frame = lines[start:start+54]
        assert int(frame[0]) == 52 and frame[1] == f"iteration: {t}".encode()
        frames[t] = b"\n".join(frame)
    return frames


def archive(z, name, back, record):
    prefix = f"336508/{name}/"
    for src, dest in (("requests.tsv", "requests.tsv"), ("counts.csv", "DATA/copy_numbers_time.dat"),
                      ("final.xyz", "DATA/final_coords.xyz"), ("trajectory.xyz", "DATA/trajectory.xyz")):
        assert z.read(prefix+src) == (back/dest).read_bytes(), (name, src)
    for t in range(4, 11):
        file = f"rng_state{t}"
        assert z.read(prefix+file)[:4996] == (back/"RESTARTS"/file).read_bytes()[:4996]
    assert sha256((back/"requests.tsv").read_bytes()).hexdigest() == record["requests"]


def check():
    lookup = grid(False)
    before, after = queries(control), queries(root)
    assert set(before) == set(after)
    original = {r["case"]: r for r in read(terminal/"returns.tsv")}
    prior, now = read(control/"parents.tsv"), read(root/"parents.tsv")
    assert len(prior) == len(now) == 32 and len(original) == 16
    calls = matches = 0
    indices = set()
    with ZipFile(terminal/"completed.zip") as z, (root/"frames.tsv").open("w") as stream:
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
        writer.writerow("case step native return cpp_sha256 rust_sha256".split())
        for old, new in zip(prior, now):
            name = old["case"]
            assert new == {**old, "return": "0", "missing": "-"}, name
            assert (old["return"] == "75") == (name in original)
            assert before[name, "parent"] == after[name, "parent"]
            prefix, trace = before[name, "return"], after[name, "return"]
            for (k, i, r, p) in trace:
                assert (float(r), float(p)) == lookup[float(k), int(i)]
            back = root/name/"back"
            if name in original:
                record = original[name]
                assert len(trace) == int(record["calls"]) >= len(prefix)
                for a, b in zip(prefix, trace):
                    assert a == b or (a[:3] == b[:3] and a[3] == "missing")
                calls += len(trace)
                indices.update(int(i) for k, i, _, _ in trace if float(k) == 250000)
                archive(z, name, back, record)
            else:
                assert prefix == trace
            stock = xyz((back/"DATA/trajectory.xyz").read_bytes(), 4)
            direct = xyz((root/name/"rs/trajectory.xyz").read_bytes(), 1)
            cut = xyz((root/name/"resume/trajectory.xyz").read_bytes(), 3)
            for t in range(4, 11):
                same = stock[t] == direct[t]
                assert cut[t] == direct[t]
                matches += same
                writer.writerow((name, t, 1, int(same), sha256(stock[t]).hexdigest(),
                                 sha256(direct[t]).hexdigest()))
    assert calls == 1724 and len(indices) == 290
    print("Original-rate queries", calls, "unique 250000 indices", len(indices))
    print("C++ vs Rust frames", matches, "of 224")


if __name__ == "__main__":
    if not __debug__ or sys.argv[1:] not in (["extend"], ["check"]):
        raise SystemExit("choose extend or check")
    if sys.argv[1] == "extend":
        grid(True)
    else:
        check()
