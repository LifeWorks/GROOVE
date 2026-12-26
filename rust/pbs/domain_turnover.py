"""Compare merged particle identities and free targets over a change of owners."""
import csv
import os
import shutil
from transfer_shape import prepare
from domain_assemblies import root, run, merge, digest, table
from transfer_population import cases, model


def check(report, name):
    folder = root / name
    if name == "shape":
        prepare(folder)
    else:
        model(folder, cases[name])
    shutil.copyfile(folder / "initial.txt", folder / "coords")
    if name == "target":
        # Isolate a deficit in A and excess in B after entry.
        p = folder / "model.inp"
        p.write_text(p.read_text().replace("offRatekb = 1e7", "offRatekb = 0"))
    reference = {}
    for label, grid, threads, start, end, parent in [
        ("one", "1x1x1", 1, 0, 10, None),
        ("split", "2x2x1", 1, 0, 4, None),
        ("rest", "1x2x1", 2, 4, 10, "split"),
    ]:
        dest, ranks = run(folder, start, end, label, grid, threads, parent)
        poses = merge("domains", "--ranks", ranks, dest)[1:]
        counts = merge("counts", *[dest / f"DATA/copy_numbers_time_{r}.dat" for r in range(ranks)])
        rows = list(csv.reader(counts))[1:]
        assert len(rows) == end-start+1
        events = [table(dest / f"events-{r}.tsv") for r in range(ranks)]
        assert all(len(batch) == len(rows) for batch in events)
        created = lost = crossed = 0
        prior = None
        for offset, row in enumerate(rows):
            t = start + offset
            records = [v for v in poses if v.split("\t")[0] == str(t)]
            live = [0, 0]
            for item in records:
                fields = item.split("\t")
                k = int(fields[2])
                live[k] += 1
                r2 = sum(float(v)**2 for v in fields[3:6])
                assert (k == 0 and r2 >= 24**2) or (k == 1 and r2 <= 24**2)
            expected = live + [live[1]] if name == "shape" else live
            assert expected == list(map(int, row[1:]))
            changes = []
            for field in ("created_ids", "removed_ids", "transfers"):
                if name == "shape" and field != "transfers":
                    assert all(field not in batch[offset] for batch in events)
                    changes.append([])
                else:
                    changes.append(sorted(s for batch in events for s in batch[offset][field].split(",") if s != "-"))
            created += len(changes[0])
            lost += len(changes[1])
            crossed += len(changes[2])
            if name == "target" and prior is not None:
                assert len(changes[0]) == max(0, 1-prior[0])
                assert len(changes[1]) == max(0, prior[1]-1)
            prior = live
            if label == "one":
                reference[t] = (records, row, changes)
            else:
                assert reference[t][:2] == (records, row)
                if offset:
                    assert reference[t][2] == changes
        print(name, label, len(poses), created, lost, crossed)
        report.writerow([name, label, grid, threads, start, end, len(poses), created, lost,
                         crossed, digest(poses), digest(counts)])
        if label == "one":
            if name == "shape":
                assert crossed and not created and not lost
            else:
                assert created and lost and crossed


if __name__ == "__main__":
    with (root / "combined.tsv").open("w", buffering=1) as sink:
        out = csv.writer(sink, delimiter="\t", lineterminator="\n")
        out.writerow("case segment grid threads first last records created removed crossed poses counts".split())
        for case in (("shape",) if os.environ.get("SHAPE") == "1" else ("rates", "target")):
            check(out, case)
