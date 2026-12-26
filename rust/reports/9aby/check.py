"""Verify the #448 history added to each changed checkpoint from 9ug."""
from pathlib import Path
import csv
import hashlib
import io
import sys
from zipfile import ZipFile, ZIP_DEFLATED

HERE = Path(__file__).resolve().parent
SOURCES = {"one": (360664, 374440, 72), "zero": (360665, 374442, 48), "back": (360670, 374444, 36)}


def rows(data):
    return list(csv.DictReader(io.StringIO(data.decode()), delimiter="\t"))


def digest(data):
    return hashlib.sha256(data).hexdigest()


def native(lines):
    values = lines[0].split()
    assert values[0] == "NERDSS-RS" and len(values) == 3
    assert lines[1].split()[3] == "3"
    index = {"31": 6, "35": 7}[lines[1].split()[1]]
    rate = lines[6].split() if index == 7 else [lines[1].split()[0], "0"]
    assert len(rate) == 2 and rate[1] in ("0", "1")
    n = int(lines[index])
    return lines[index+1:index+1+n], lines[index+1+n:], rate


def channels(line):
    header, body = line.split(" PC1 ")
    fields = body.split()
    n = int(fields[2])
    return (header, fields[0], fields[3+n:]), fields[1], fields[3:3+n]


def check(old, new, before, after, record):
    first, tail, previous = native(old)
    last, end, current = native(new)
    assert old[0].split()[:2] == new[0].split()[:2] and old[1:6] == new[1:6] and tail == end
    assert previous[0] == current[0]
    assert len(last) == len(first) + 1
    # The first edit disables the reverse C-B channel. When the
    # pre-edit schedule is retained it still occupies a channel slot.
    direction, order, scene, seed = record["case"].split("-")
    binding_first = order.index("b") < order.index("c")
    retained = direction == "back"
    if retained:
        assert record["stage"] == "now" and previous[1] == "0" and current[1] == "1"
    extra, = [x for x in last if x.split()[1:3] == ["1", "2"]]
    channel, a, b, distance, weight = extra.split()
    assert int(channel) == int(binding_first) + int(retained)
    remaining = [x for x in last if x != extra]
    assert len(remaining) == len(first)
    for prior, present in zip(first, remaining):
        assert retained and scene == "both" and seed == "123"
        assert prior.split()[1:] == present.split()[1:] == ["0", "1", "2", "1"]
        assert int(prior.split()[0]) == (0 if binding_first else 1)
        assert int(present.split()[0]) == (0 if binding_first else 2)
    assert len(before) == len(after)
    changed = [i for i, (x, y) in enumerate(zip(before, after)) if x != y]
    assert len(changed) == 7 and changed[1:] == list(range(changed[1], changed[1]+6))
    line = changed[0]
    left, old_writer, p = channels(before[line])
    right, writer, q = channels(after[line])
    assert left == right
    assert left[1] == old[1].split()[0]
    assert old_writer == (previous[0] if previous[1] == "1" else old[1].split()[0])
    assert writer == (current[0] if current[1] == "1" else new[1].split()[0])
    assert p == [x.split()[0] for x in first] and q == [x.split()[0] for x in last]
    assert all(before[i] == "0" for i in changed[1:])
    histories = [after[i].split() for i in changed[1:]]
    assert histories[:3] == [["1", "2"], ["1", "0"], ["1", "0"]]
    assert all(len(v) == 2 and v[0] == "1" for v in histories)
    w, survival, r = [float(v[1]) for v in histories[3:]]
    assert 0 < survival <= 1 and w == float(weight) and r == float(distance)
    return channel, len(first), len(last), int(bool(first) and first != remaining), current[1], r, w, survival


def audit(pbs, dest):
    capture = pbs is not None
    output = io.StringIO()
    writer = csv.writer(output, delimiter="\t", lineterminator="\n")
    writer.writerow("case shared stage step channel prior current remapped rate_history distance weight survival".split())
    with ZipFile(dest / "pairs.zip", "x" if capture else "r", ZIP_DEFLATED) as pairs:
        saved = set()

        def raw(key, path):
            if capture and key not in saved:
                data = path.read_bytes()
                pairs.writestr(key, data)
            else:
                data = pairs.read(key)
            assert digest(data) == key
            saved.add(key)
            return data

        refs = rows((HERE.parent / "9va/updates.tsv").read_bytes())
        for name, (previous, job, count) in SOURCES.items():
            ref, = [r for r in refs if r["job"] == str(job) and r["file"] == "stages.tsv"]
            assert ref["match"] == "0" and ref["source"] == f"9ug/{name}/stages.tsv"
            old = (HERE.parent / ref["source"]).read_bytes()
            assert digest(old) == ref["expected"]
            root = pbs if capture else Path()
            new = raw(ref["observed"], root / f"{job}.bcm11/stages.tsv")
            assert len(rows(old)) == len(rows(new)) == 432
            changes = 0
            for left, right in zip(rows(old), rows(new)):
                if left == right:
                    continue
                assert {k for k in left if left[k] != right[k]} == {"native", "text"}
                path = Path(left["case"]+("-shared" if left["shared"] == "1" else "-separate")) / left["stage"]
                payloads = []
                for key, filename in (("native","restart.rsdat"), ("text","restart.dat")):
                    for source, record in ((previous, left), (job, right)):
                        value = raw(record[key], root / f"{source}.bcm11" / path / filename)
                        payloads.append(value.decode().splitlines())
                values = check(*payloads, right)
                writer.writerow([left[k] for k in ("case", "shared", "stage", "step")] + list(values))
                changes += 1
            assert changes == count
            print(name, changes, "changed pairs out of 432", flush=True)
        assert sorted(saved) == sorted(pairs.namelist())
    return output.getvalue()


if __name__ == "__main__":
    dest = HERE
    if len(sys.argv) == 3:
        dest = Path(sys.argv[2])
        (dest / "history.tsv").write_text(audit(Path(sys.argv[1]), dest))
    assert audit(None, dest) == (dest / "history.tsv").read_text()
