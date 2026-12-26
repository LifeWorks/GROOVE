"""Append one plane conversion to the catalyst that supplied the first label."""
import csv

from domain_assemblies import root, run, merge, digest
from explicit_rates import prepare


def inputs(folder):
    prepare(folder, 19, "switch")
    mol = folder / "pip2.mol"
    mol.write_text(mol.read_text().replace("head~U~P", "head~U~P~Q"))
    text = (folder / "model.inp").read_text()
    rule = text.split("### SYN - PIP2 ###")[1].split("### SYN - AP2 ###")[0]
    first = "syn(pi) + pip2(head~U) -> syn(pi) + pip2(head~P)"
    second = "syn(pi) + pip2(head~P) -> syn(pi) + pip2(head~Q)"
    assert rule.count(first) == rule.count("observeLabel = pip2P") == 1
    add = rule.replace(first, second).replace("observeLabel = pip2P", "observeLabel = next")
    for name, rows in [("add", add), ("off", second + "\nonRate3Dka = 0"),
                       ("on", second + "\nonRate3Dka = 1e7")]:
        (folder / (name + ".inp")).write_text("start reactions\n" + rows + "\nend reactions\n")


def verify(report):
    folder = root / "plane"
    inputs(folder)
    saved = {}
    enabled = ["add", "off", "on"]
    for tag, grid, threads, start, stop, parent, edits in [
        ("parent", "2x2x1", 1, 0, 1, None, []),
        ("added", "2x1x1", 2, 1, 1, "parent", ["add"]),
        ("paused", "1x1x2", 1, 1, 1, "added", ["add", "off"]),
        ("held", "1x1x1", 1, 1, 2, "paused", ["add", "off"]),
        ("direct", "1x1x1", 1, 1, 3, "parent", enabled),
        ("staged", "1x2x2", 1, 1, 3, "paused", enabled),
        ("after", "2x1x1", 2, 3, 3, "staged", enabled),
    ]:
        path, n = run(folder, start, stop, tag, grid, threads, parent, edits)
        poses = merge("domains", "--ranks", n, path)[1:]
        points = [line.split("\t") for line in poses if line.split("\t")[2] == "0"]
        assert len(poses) == 4*(stop-start+1) and len(points) == stop-start+1
        observations = merge("observables", *[path / f"DATA/observables_time_{r}.dat" for r in range(n)])
        counts = merge("counts", *[path / f"DATA/copy_numbers_time_{r}.dat" for r in range(n)])
        print(tag, observations)
        rows = list(csv.DictReader(observations))
        assert len(rows) == stop - max(1, start) + 1
        for i, row in enumerate(rows, max(1, start)):
            changed = int(edits == enabled and i >= 2)
            site = points[i-start][-1].split(",")
            assert (int(site[3]), site[4]) == (1 + changed, "-")
            assert int(row["pip2P"]) == 1
            if edits:
                assert int(row["next"]) == changed
        if start == 1:
            assert poses[:4] == saved["parent"][0][-4:]
        current = poses, counts, observations
        if tag == "staged":
            assert current == saved["direct"]
        if tag == "after":
            a, b, c = saved["direct"]
            assert current == (a[-4:], [b[0], b[-1]], [c[0], c[-1]])
        saved[tag] = current
        report.writerow([tag, grid, threads, start, stop, len(poses), rows[-1]["pip2P"],
                         rows[-1].get("next", "-"), digest(poses), digest(counts), digest(observations)])


if __name__ == "__main__":
    with (root / "plane.tsv").open("w", buffering=1) as sink:
        rows = csv.writer(sink, delimiter="\t", lineterminator="\n")
        rows.writerow("stage grid threads first last poses original added trajectory counts observations".split())
        verify(rows)
