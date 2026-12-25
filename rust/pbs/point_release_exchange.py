"""Validate actual link numbering and the two families of point continuations."""
import csv
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

from point_release_reference import cases, inputs, reports
from point_classes_exchange import delta, fields, history, normalize, sample, stages, unpack_archive
from point_contact_exchange import RUN, digest, incoming, run


def links(folder, step, direction, order):
    before = order[:order.index("f")]
    rel = len(before)
    absolute = rel + int("b" in before) + int("c" in before and direction != "one")
    raw = (folder/"RESTARTS"/f"restart{step}.dat").read_text()
    lines = raw.splitlines()
    start, = [i for i, line in enumerate(lines) if line.strip() == "#Reactions"]
    end = next(i for i in range(start+1, len(lines)) if lines[i].lstrip().startswith("#"))
    rows = lines[start+1:end]
    back = 1 + int(direction != "one")
    values = [r.split() for r in rows if len(r.split()) == 6 and r.split()[4] == "flip"]
    return int(list(map(int, rows[0].split())) == [3+back, 3, back, 0, 0, 5] and len(values) == 2
               and all(list(map(int, v[:4])) == [1, absolute, rel, 0] and abs(float(v[-1])-100/101) < 1e-14
                       for v in values))


def check_cut(folder, seed, t, stock, reference):
    result = dict.fromkeys(keys, "-")
    failures = []
    with TemporaryDirectory(dir=RUN) as tmp:
        dest = Path(tmp)
        try:
            part = run(folder, dest/"part", t, ["-s", seed, "-c", "initial.txt"])
            native = run(folder, dest/"own", 10, ["-r", part/"restart.rsdat"])
            result["native"] = int(digest(native/"restart.rsdat") == reference)
            own = run(folder, dest/"text", 10, incoming(part, ""))
            result["serial"] = int(digest(own/"restart.rsdat") == reference)
        except ValueError as exc:
            failures.append(str(exc))
        try:
            source = incoming(folder/"RESTARTS", t)
            instant = run(folder, dest/"check", t, source)
            result["read"] = 1
            first, error = delta(stock[t][0], sample(instant))
            for key, flag in zip(fields, first):
                result["cut_"+key] = flag
            result["peak_error"] = error
            tail = run(folder, dest/"tail", 10, source)
            final = digest(tail/"restart.rsdat")
            result["final_sha256"] = final
            totals = dict.fromkeys(fields, 0)
            for step in range(t+1, 11):
                verdict, err = delta(stock[step][0], sample(tail/"RESTARTS", step))
                result["peak_error"] = max(result["peak_error"], err)
                for key, flag in zip(fields, verdict):
                    totals[key] += flag
            for key, n in totals.items():
                result["tail_"+key] = n
            native = run(folder, dest/"native", 10, ["-r", instant/"restart.rsdat"])
            result["import_native"] = int(digest(native/"restart.rsdat") == final)
            text = run(folder, dest/"serial", 10, incoming(instant, ""))
            result["import_serial"] = int(digest(text/"restart.rsdat") == final)
        except ValueError as exc:
            failures.append(str(exc))
        result["reason"] = " / ".join(failures).replace("\t", " ") or "-"
        ok = not failures and all(result[k] == 1 for k in flags) and all(
            result["tail_"+k] == 10-t for k in fields)
    return [result[k] for k in keys], ok


flags = ["native", "serial", "read", "import_native", "import_serial", *("cut_"+k for k in fields)]
keys = [*flags, *("tail_"+k for k in fields), "peak_error", "final_sha256", "reason"]


def main(direction):
    names = [x[0] for x in cases(direction)]
    unpack_archive(Path("rust/reports/9ud")/direction, names, inputs, reports)
    failures = 0
    with (RUN/"history.tsv").open("w") as hist, (RUN/"cuts.tsv").open("w") as cuts, \
            (RUN/"reports.tsv").open("w") as out:
        h, c, f = [csv.writer(a, delimiter="\t", lineterminator="\n") for a in (hist, cuts, out)]
        h.writerow(["case", "step", "stock_link", "rust_link", "stock_bins", "rust_bins", *fields, "error"])
        c.writerow(["case", "step", *keys])
        f.writerow(["case", *reports, "native_sha256"])
        for name, order, scene, seed in cases(direction):
            folder = RUN/name
            full = run(folder, folder/"fresh", 10, ["-s", str(seed), "-c", "initial.txt"])
            reference = digest(full/"restart.rsdat")
            same = [int(normalize(folder/"DATA"/k, 3) == normalize(full/k, 3)) for k in reports]
            f.writerow([name, *same, reference])
            failures += int(not all(same))
            stock, rust = (history(p, "b") for p in (folder, full))
            for t in stages:
                result, e = delta(stock[t][0], rust[t][0])
                verdict = [links(p, t, direction, order) for p in (folder, full)]
                verdict.extend((stock[t][1], rust[t][1], *result))
                h.writerow([name, t, *verdict, e])
                failures += int(not all(verdict))
                row, passed = check_cut(folder, str(seed), t, stock, reference)
                c.writerow([name, t, *row])
                failures += int(not passed)
            for stream in hist, cuts, out:
                stream.flush()
            print(name, "files", *same, "cumulative failures", failures)
    return int(failures != 0)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    sys.exit(main(sys.argv[2]))
