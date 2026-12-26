"""Test an additional rate and new copies at the same distributed join."""
import csv
from condition_append import inputs
from domain_assemblies import digest, merge, root, run


def read(dest, n):
    poses = merge("domains", "--ranks", n, dest)[1:]
    counts = merge("counts", *[dest / f"DATA/copy_numbers_time_{r}.dat" for r in range(n)])
    labels = merge("observables", *[dest / f"DATA/observables_time_{r}.dat" for r in range(n)])
    return poses, counts, labels


def verify(report):
    folder = root / "mixed"
    inputs(folder)
    template = (folder / "B.mol").read_text()
    assert "Name = B" in template
    (folder / "D.mol").write_text(template.replace("Name = B", "Name = D"))
    copies = "start molecules\n    D : 3\nend molecules\n"
    branch = (folder / "branch.inp").read_text()
    (folder / "both.inp").write_text(copies + branch)
    (folder / "copies.inp").write_text(copies)
    (folder / "off.inp").write_text(branch.replace("1e7", "0"))
    saved = {}
    for tag, grid, threads, start, stop, parent, edits, control in [
        ("parent", "1x1x1", 1, 0, 1, None, [], None),
        ("both", "2x2x1", 1, 1, 1, "parent", ["both"], None),
        ("separate", "2x1x1", 2, 1, 1, "parent", ["branch", "copies"], "both"),
        ("direct", "1x1x1", 1, 1, 3, "parent", ["both"], None),
        ("rest", "2x1x1", 2, 1, 3, "both", ["both"], "direct"),
        ("split", "1x2x2", 1, 1, 3, "separate", ["branch", "copies"], "direct"),
        ("disable", "1x1x1", 1, 3, 4, "rest", ["both", "off"], None),
        ("relocate", "1x1x2", 2, 3, 4, "split", ["branch", "copies", "off"], "disable"),
    ]:
        dest, n = run(folder, start, stop, tag, grid, threads, parent, edits)
        values = read(dest, n)
        rows, counts, labels = values
        size = 6 if edits else 3
        for step in range(start, stop+1):
            frame = [r.split("\t") for r in rows if int(r.split("\t")[0]) == step]
            assert [int(r[1]) for r in frame] == list(range(size))
            if step == 1:
                assert frame[0][-1].split("|")[0].split(",")[4:] == ["1", "1"]
                assert frame[1][-1].split("|")[1].split(",")[4:] == ["0", "0"]
                if edits:
                    assert rows[:3] == saved["parent"][0][-3:]
        if control:
            for k, (a, b) in enumerate(zip(values, saved[control])):
                assert a == b, (tag, control, k)
        saved[tag] = values
        print(tag, counts[-1], labels[-1])
        report.writerow([tag, grid, threads, start, stop, control or "-", len(rows),
                         digest(rows), digest(counts), digest(labels)])


if __name__ == "__main__":
    with (root / "branches.tsv").open("w", buffering=1) as sink:
        rows = csv.writer(sink, delimiter="\t", lineterminator="\n")
        rows.writerow("stage grid threads first last control particles poses counts observables".split())
        verify(rows)
