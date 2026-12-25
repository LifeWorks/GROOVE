"""Apply a suffix of point edits directly and through one-owner manifests."""
import csv
from pathlib import Path
import shutil

import domain_additions as additions
from rank_regions import BIN, ROOT, digest, invoke

FILES = additions.complete.split("+")
SEEDS = (17, 832)
PARTS = (("home", 1, 1), ("one", 1, 1), ("four", 4, 1), ("staged", 4, 1), ("tail", 2, 2))


def flags(case, count):
    return [value for name in FILES[:count] for value in ("-a", f"{case}-{name}.inp")]


def prepare(folder, case):
    shutil.copy(folder/f"{case}.inp", folder/"model.inp")
    serial = []
    for t, prefix in ((1, 0), (4, 3)):
        name = f"serial-{t}"
        args = (["-s", "123", "-c", f"{case}.txt"] if t == 1 else
                ["-r", "serial-1/restart.rsdat", *flags(case, prefix)])
        formats = [("native", "--import-native", "restart.rsdat")]
        if case == "dynamic" or case == "plain" and t == 1:
            formats.append(("text", "--import-cpp", "restart.dat"))
            args.append("--export-cpp")
        path = invoke(folder, name, args, t)
        lines = (path/"restart.rsdat").read_text().splitlines()
        header = list(map(int, lines[1].split()))
        if lines[0].split()[1] == "38":
            header.pop(1)
        writer, time, live, _, limit, links, _, _ = header
        assert time == t
        frame = {}
        for row in lines[3:3+live]:
            i, kind, x, y, z, dx, dy, dz, state = row.split()
            assert float(dx) == float(dy) == float(dz) == 0
            frame[int(i)] = (int(kind), int(state), tuple(map(float, (x, y, z))), None)
        for row in lines[3+live:3+live+links]:
            a, _, b, _ = map(int, row.split())
            for i, j in [(a,b), (b,a)]:
                assert frame[i][-1] is None
                frame[i] = (*frame[i][:3], j)
        starts = () if not prefix else (min(i for i, p in frame.items() if p[0] == len(additions.names(case, 0))),)
        for fmt, option, file in formats:
            source = [option, f"{name}/{file}"]
            if fmt == "text" and prefix:
                source.extend(["--cpp-stage", str(prefix)])
            serial.append((t, prefix, fmt, source, str(writer), (frame, limit, starts, None)))
    return serial


def trial(folder, case, seed, serial, out, saved):
    cut, prefix, fmt, source, writer, original = serial
    label = f"{seed}-{cut}-{fmt}-"
    traces = {"serial": {cut: original}}
    ids = {"+".join(FILES[:prefix]): writer}
    for part, n, workers in PARTS:
        name = label+part
        start, stop = (5 if part == "tail" else cut), (cut if part == "home" else 10)
        count = prefix if part == "home" else len(FILES)
        active = "+".join(FILES[:count])
        prior = {"home": "serial", "tail": label+"four"}.get(part, label+"home")
        if part in ("staged", "tail"):
            args = ["-r", f"{prior}/restart-{start}/manifest"]
        else:
            args = ["-s", str(seed), *source]
        invoke(folder, name, args+flags(case, count), stop, n, workers, balance=part in ("four", "staged"))
        layout = name, "", n, workers, prior, start, stop, 0, active
        result = additions.inspect(folder, BIN/"nerdss-data", case, seed, layout, traces, ids)
        if part == "one":
            reference = result[-4:]
        elif part in ("staged", "four"):
            assert reference == result[-4:]
        for t, current in traces[name].items():
            if part in ("four", "staged", "tail"):
                one = traces[label+"one"][t]
                assert current[:3] == one[:3]
                if current[3] is not None:
                    assert current[3] == one[3]
            frame, issued, starts, history = current
            if history is not None:
                fingerprint, earlier, records = history
                rows = [f"{i} {j} {r}" for (i,j), r in sorted(records.items())]
                saved.writerow([case, cut, fmt, seed, part, t, issued, len(frame), *list(starts),
                                *(["-"]*(2-len(starts))), fingerprint, earlier or "-", len(rows), digest(rows)])
        out.writerow([case, cut, fmt, seed, part, workers, *result[3:]])
        print(case, cut, fmt, seed, part, "ok")


def main():
    with (ROOT/"point_edits.tsv").open("w") as f, (ROOT/"point_saved.tsv").open("w") as g:
        out, saved = [csv.writer(h, delimiter="\t", lineterminator="\n") for h in (f,g)]
        out.writerow("case cut mode seed part threads ranks start end".split()+additions.keys+
                     "domains counts observations changes".split())
        saved.writerow("case cut mode seed part step issued live batch1 batch2 writer history contacts digest".split())
        for case in additions.cases:
            folder = ROOT/case
            folder.mkdir()
            additions.prepare_bulk(folder, Path("rust/tests/fixtures/point_types"))
            for serial in prepare(folder, case):
                for seed in SEEDS:
                    trial(folder, case, seed, serial, out, saved)
                    f.flush()
                    g.flush()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
