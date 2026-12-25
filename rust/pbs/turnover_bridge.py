"""Check two-site RX1 returns and paired continuations without the optional ID record."""
import csv
from pathlib import Path
import re
import shutil
import sys

import coupled_turnover as case
from site_switch import root


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def marker(path):
    records = re.findall(rb" RX1 ([^\n]+)", path.read_bytes())
    assert len(records) == 1, path
    _, step, issued, n, *ids = map(int, records[0].split())
    live = ids[:n]
    assert live == sorted(set(live)) and all(i < issued for i in live)
    return step, issued, live


def check(mode):
    reference = "diagnostic" if mode == "isolated" else mode
    runs = read(Path(f"rust/reports/9iy/{reference}.tsv"))
    assert len(runs) == 72
    case.executable = root/(mode+"-cpp")
    case.root = root/mode
    case.root.mkdir()
    with (root/(mode+".tsv")).open("w") as report, (root/(mode+"_cuts.tsv")).open("w") as history:
        out = csv.writer(report, delimiter="\t", lineterminator="\n")
        out.writerow(runs[0].keys())
        cuts = csv.writer(history, delimiter="\t", lineterminator="\n")
        cuts.writerow("case cut final issued old new markers plain_counts plain_xyz plain_rng".split())
        for row in runs:
            args = (int(row["sites"]), row["endpoint"], row["mode"], row["schedule"], int(row["seed"]))
            name = "-".join(map(str, args))
            print(mode, name)
            values = [*args, *case.run(*args)]
            assert len(values) == len(row)
            got = dict(zip(row, map(str, values)))
            assert all(row[k] == got[k] for k in row if not k.startswith("to_cpp")), (name, got, row)
            out.writerow(values)
            folder = case.root/name
            for step in (2, 3):
                d = folder/str(step)
                saved = d/"split/restart.dat"
                t, issued, ids = marker(saved)
                assert t == step
                marks = 0
                for i in range(step+1, 11):
                    t, current, live = marker(d/f"back/RESTARTS/restart{i}.dat")
                    assert t == i and current >= issued
                    assert all(j in ids or j >= issued for j in live)
                    issued, ids = current, live
                    marks += 1
                key = f"to_cpp{step}"
                plain = ["na"]*3
                if args[0] == 2 and row["mode"] == "both":
                    path = d/"plain"
                    path.mkdir()
                    content, count = re.subn(rb" RX1 [^\n]+", b"", saved.read_bytes())
                    assert count == 1
                    (path/"restart.dat").write_bytes(content)
                    shutil.copy(d/"split/rng_state", path)
                    case.invoke(path, "return", [case.executable, "-r", "restart.dat", "-s", row["seed"]])
                    assert b" RX1 " not in (path/"RESTARTS/restart10.dat").read_bytes()
                    def series(source):
                        with (source/"copy_numbers_time.dat").open() as f:
                            data = list(csv.reader(f))[1:]
                        return [r[1:] for r in data[:11-step]]
                    plain = [int(series(path/"DATA") == series(d/"native")),
                             int((path/"DATA/final_coords.xyz").read_bytes() ==
                                 (d/"native/final_coords.xyz").read_bytes()),
                             int(all((path/f"RESTARTS/rng_state{i}").read_bytes()[:4996] ==
                                     (d/f"native/RESTARTS/rng_state{i}").read_bytes()[:4996]
                                     for i in range(step+1, 11)))]
                    assert int(all(plain)) == int(row[key]), (name, step, plain, row[key])
                cuts.writerow([name, step, len(ids), issued, row[key], got[key], marks, *plain])
                if reference == "diagnostic":
                    assert got[key] == "1" and (issued, ids) == case.live(folder/"rs"), (name, step)
            report.flush()
            history.flush()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    check(sys.argv[1])
