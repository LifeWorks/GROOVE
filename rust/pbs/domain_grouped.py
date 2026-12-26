"""Verify a resident-only rigid rule, its new counters and the edit at a rank cut."""
import csv
from domain_assemblies import digest, merge, root, run
from wide_states import prepare


def inputs():
    folder = root / "resident"
    folder.mkdir()
    prepare(folder, 4, "free")
    model = folder / "model.inp"
    switch = "A(x~U,y~U) -> A(x~P,y~U)"
    source = model.read_text()
    assert source.count(switch) == 1
    source = source.replace(switch + "\n    rate = 1e10",
                            "A(y~P) -> A(y~U)\n    rate = 0\n    observeLabel = prior")
    assert switch not in source
    model.write_text(source)
    for name, rule in [
        ("add", switch + "\nrate=0\nobserveLabel=changed\n"
         "A(x~P) -> A(x~U)\nrate=0\nobserveLabel=returning"),
        ("active", switch + "\nrate=1e10"),
    ]:
        (folder / (name + ".inp")).write_text("start reactions\n" + rule + "\nend reactions\n")
    return folder


def verify(folder, writer):
    added = ["add"]
    active = ["add", "active"]
    samples = {}
    for label, shape, threads, start, stop, parent, edits in [
        ("parent", "1x1x1", 1, 0, 1, None, []),
        ("cut", "2x2x1", 1, 1, 1, "parent", added),
        ("inactive", "2x1x1", 2, 1, 2, "cut", added),
        ("direct", "1x1x1", 1, 1, 3, "parent", active),
        ("rest", "2x1x1", 2, 1, 3, "cut", active),
        ("reopen", "1x2x2", 1, 3, 3, "rest", active),
    ]:
        dest, n = run(folder, start, stop, label, shape, threads, parent, edits)
        poses = merge("domains", "--ranks", n, dest)[1:]
        assert len(poses) == 2 * (stop - start + 1)
        for index, line in enumerate(poses):
            step, entity, *_, sites = line.split("\t")
            assert (int(step), int(entity)) == (start + index // 2, index % 2)
            x = sites.split("|")[2].split(",")[3]
            assert x == str(int(edits == active and int(step) > 1)), (label, line)
        observed = merge("observables", *[dest / f"DATA/observables_time_{r}.dat" for r in range(n)])
        print(label, observed)
        keys, *rows = csv.reader(observed)
        # The unedited single label has an explicit zero header sample.
        # Its live baseline first appears at the next scheduled step.
        assert len(rows) == stop - start + 1
        for step, row in enumerate(rows, start):
            assert abs(float(row[0]) / 3e-7 - step) < 1e-6
            expected = {"prior": 2 if step else 0}
            if edits:
                expected.update(returning=2, changed=2 * int(edits == active and step > 1))
            assert len(keys) == len(row) == len(expected) + 1
            assert dict(zip(keys[1:], map(int, row[1:]))) == expected, (label, row)
        if label == "cut":
            assert poses == samples["parent"][0][-2:]
        if label == "rest":
            assert (poses, observed) == samples["direct"]
        if label == "reopen":
            reference, counters = samples["rest"]
            assert poses == reference[-2:] and observed == [counters[0], counters[-1]]
        samples[label] = poses, observed
        writer.writerow([label, shape, threads, start, stop, len(poses), digest(poses),
                         digest(observed), ",".join(keys[1:]), ",".join(rows[-1][1:])])


if __name__ == "__main__":
    with (root / "resident.tsv").open("w", buffering=1) as out:
        table = csv.writer(out, delimiter="\t", lineterminator="\n")
        table.writerow("stage layout threads start stop poses poses_sha256 observables_sha256 labels totals".split())
        verify(inputs(), table)
