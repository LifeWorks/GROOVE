"""Compare pending rigid edits at import with the same edits at a manifest."""
import csv
import subprocess

from domain_assemblies import digest, exe, groups, metrics, root, run, table, validate
from domain_assembly_additions import cases, edits, inspect, setup, sizes
from domain_origins import FIELDS, FORMATS, check_tail, configure, origin_check, prepare


def cuts(folder):
    source = prepare(folder, 1)
    yield 1, 0, source
    middle = folder/"source-4"
    with (folder/"source-4.log").open("w") as log:
        subprocess.run([exe/"nerdss-rs", "-f", "model.inp", "-r", source/"restart.rsdat",
                        "-a", "hold.inp", "-a", "D.inp", "--export-cpp", "--until", "4", "--out", middle],
                       cwd=folder, stdout=log, stderr=log, timeout=60, check=True)
    yield 4, 2, middle


def compare(folder, cut, prefix, serial, mode, option, filename, out, saved):
    case = folder.name
    name = f"{mode}-{cut}-"
    source = (option, serial/filename)
    specific = source + (("--cpp-stage", str(prefix)) if mode == "text" else ())
    original = sum(sizes[:3 + prefix//2])
    seen = {}
    previous = None
    checkpoints = {}
    for part, shape, workers, parent, origin in [
        ("home", "1x1x1", 1, None, source),
        ("one", "1x1x1", 1, None, source),
        ("four", "2x2x1", 1, None, specific),
        ("staged", "2x2x1", 1, name+"home", None),
        ("tail", "1x2x1", 2, name+"four", None),
    ]:
        start = 5 if part == "tail" else cut
        home = part == "home"
        stop = cut if home else 10
        stage = prefix if home else 4
        kinds = "ABC" if not stage else "ABCD" if stage == 2 else "ABCDE"
        count = sum(sizes[:len(kinds)])
        dest, n = run(folder, start, stop, name+part, shape, workers, parent, edits[:stage],
                      hierarchical=part in ("four", "staged"), seed=123, origin=origin)
        total = metrics(dest, n, start, stop, count)
        data = validate(dest, n, start, stop, kinds)
        data["complexes"] = [f"{t}\t{row}" for t in range(start+1, stop+1)
                             for row in groups(dest, n, t)]
        assert len(data["domains"]) == (stop-start+1)*count
        key = [case, cut, mode, part]
        if home:
            origin_check(serial, data, cut)
            previous = data["domains"]
        elif part == "tail":
            check_tail(full, data, 5-cut)
        else:
            assert data["domains"][:original] == previous
            if part == "one":
                full = data
            else:
                assert data == full, (key, [k for k in full if data.get(k) != full[k]])
        intro = (0, 0, 0, 1, cut)
        for t in [stop] if home or part == "tail" else [5, 10]:
            record = inspect(case, dest, t, n, stage, seen, intro)
            if part == "one":
                checkpoints[t] = record
            elif not home:
                assert checkpoints[t] == record, (key, t, record, checkpoints[t])
            saved.writerow([*key, t, *record])
        out.writerow([*key, start, stop, n, workers, stage, count, *total,
                      *(digest(data[k]) if k in data else "-" for k in FIELDS)])


def main():
    with (root/"origin_edits.tsv").open("w") as f, (root/"edit_cuts.tsv").open("w") as g:
        out, saved = [csv.writer(h, delimiter="\t", lineterminator="\n") for h in (f,g)]
        out.writerow(("case cut mode part start end ranks threads prefix population regions associations "
                      "cross releases migrated migrated_linked replays rounds bytes max_bonds").split()+FIELDS)
        saved.writerow("case cut mode part step writer prior retained bonds components".split())
        for case in cases:
            folder = setup(case)
            configure(folder)
            for cut, prefix, serial in cuts(folder):
                for mode, option, filename in FORMATS:
                    compare(folder, cut, prefix, serial, mode, option, filename, out, saved)
                    f.flush()
                    g.flush()
    assert len(table(root/"origin_edits.tsv")) == 80
    assert len(table(root/"edit_cuts.tsv")) == 128


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
