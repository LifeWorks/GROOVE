"""Apply transfer edits after a native or TX1 origin and account for every passage."""
import csv

from domain_assemblies import digest, groups, metrics, root, run, validate
from domain_origins import configure, check_tail, FORMATS, origin_check, prepare
from domain_passages import events, fields, inspect, setup, subset


def compare(folder, serial, cut, fmt, option, file, out, moves):
    prefix = f"{fmt}-{cut}-"
    origin = option, serial/file
    writers = {}
    home = prefix+"home"

    def launch(part, edit, shape, threads, parent=None):
        start = 5 if part == "tail" else cut
        end = cut if part == "home" else 10
        tag = home if part == "home" else prefix+edit+"-"+part
        args = edit.split("+") if edit else ()
        dest, n = run(folder, start, end, tag, shape, threads, parent, args,
                      hierarchical=part in ("four", "staged"), seed=123,
                      origin=None if parent else origin)
        key = [folder.name, cut, fmt, edit or "-", part]
        total = metrics(dest, n, start, end, 6)
        data = validate(dest, n, start, end)
        data["complexes"] = [f"{t}\t{x}" for t in range(start+1, end+1)
                             for x in groups(dest, n, t)]
        data["transfers"] = events(dest, n, start, end, edit, data["domains"])
        writer, history = inspect(dest, end, n, edit, writers)
        assert writer == history
        if part != "tail":
            points, err = origin_check(serial, data, cut)
            assert points == 18
        else:
            err = 0.
        for row in data["transfers"]:
            moves.writerow([*key, *row.split("\t")])
        out.writerow([*key, start, end, n, threads, writer, f"{err:.12g}", *total, len(data["transfers"]),
                      *(digest(data[f]) if f in data else "-" for f in fields)])
        return data

    launch("home", "", "1x1x1", 1)
    for edit in ("stop", "stop+open+release"):
        one = launch("one", edit, "1x1x1", 1)
        for part, parent in (("four", None), ("staged", home)):
            many = launch(part, edit, "2x2x1", 1, parent)
            assert one == many, (folder.name, edit, part, [k for k in one if one[k] != many[k]])
        tail = launch("tail", edit, "1x2x1", 2, prefix+edit+"-four")
        check_tail(one, tail, 5-cut)
        assert tail["transfers"] == subset(one["transfers"], lambda t: t > 5)


def main():
    with (root/"passage_origins.tsv").open("w") as f, (root/"origin_transfers.tsv").open("w") as g:
        out, moves = [csv.writer(h, delimiter="\t", lineterminator="\n") for h in (f, g)]
        out.writerow(("case cut mode edit part start end ranks threads writer error regions associations cross "
                      "releases migrated migrated_linked replays rounds bytes max_bonds passages").split()+list(fields))
        moves.writerow("case cut mode edit part step id before after".split())
        for name in ("cross", "close", "seam"):
            folder = setup(name)
            configure(folder)
            for cut in (1, 4):
                serial = prepare(folder, cut)
                assert " TX1 " in (serial/"restart.dat").read_text()
                for mode, option, file in FORMATS:
                    compare(folder, serial, cut, mode, option, file, out, moves)
                    f.flush()
                    g.flush()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
