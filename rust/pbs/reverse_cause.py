"""Check the missing single-rate branch on precisely the 9uf active cuts."""
from collections import Counter
import csv
from pathlib import Path
from tempfile import TemporaryDirectory

from point_release_reference import cases, inputs, reports
from point_classes_exchange import unpack_archive
from point_mixed_exchange import frame, compare, MATCH
from point_mixed_return import read, CONTROL
from point_contact_exchange import RUN, run, incoming


def difference(a, b):
    row, error = compare(a, b)
    return "".join(str(int(s)) for s in row), error


def main():
    entries = list(cases("back"))
    unpack_archive(Path("rust/reports/9ud/back"), [r[0] for r in entries], inputs, reports)
    with Path("rust/reports/9uf/back.tsv").open() as file:
        prior = {(r["case"], int(r["step"])): r for r in csv.DictReader(file, delimiter="\t")
                 if r["writer"] == "rust"}
    assert len(prior) == 324
    assert sum(int(r["frames"]) for r in prior.values()) == 1620
    failures = Counter()
    summary = Counter()
    fields = "case cut reverse step active error_nm control control_error_nm first".split()
    with (RUN/"causes.tsv").open("w") as output, (RUN/"cuts.tsv").open("w") as log:
        rows = csv.writer(output, delimiter="\t", lineterminator="\n")
        cuts = csv.writer(log, delimiter="\t", lineterminator="\n")
        rows.writerow(fields)
        cuts.writerow("case cut reverse count reproduced first_active first_control result".split())
        for name, order, _, seed in entries:
            folder = RUN/name
            idx = int(order.index("c") > order.index("b"))
            fresh = None
            edit = folder/"disable.inp"
            edit.write_text("start reactions\nC(s) + B(s~P) <-> C(s) + B(s~U)\n"
                            "onRate3Dka=988.19\noffRatekb=0\nend reactions\n")
            for t in range(1, 10):
                record = prior.pop((name, t))
                count = 10 - t
                assert int(record["frames"]) == count and record["exit"] == "0"
                expected = list(map(int, (record[k] for k in MATCH)))
                if all(n == count for n in expected):
                    summary["archived_equal"] += count
                    continue
                if fresh is None:
                    fresh = run(folder, folder/"fresh", 10, ["-s", str(seed), "-c", "initial.txt"])/"RESTARTS"
                active = {j: frame(fresh, j) for j in range(t+1,11)}
                result, stock, _ = read(CONTROL/"cpp", RUN, fresh, name, t, "rust",
                                         active, None, seed=seed)
                reproduced = int(result[8:13] == expected)
                if not reproduced:
                    failures["reproduction"] += 1
                    cuts.writerow([name,t,idx,count,0,"-","-","changed"])
                    print(name,t,expected,result[8:13])
                    continue
                summary["affected_cuts"] += 1
                with TemporaryDirectory(dir=RUN) as tmp:
                    try:
                        parked = run(folder, Path(tmp)/"zero", 10,
                                     incoming(fresh,t)+["-a",edit])/"RESTARTS"
                    except ValueError as err:
                        failures["edit"] += 1
                        print(name,t,str(err)[:240])
                        cuts.writerow([name,t,idx,count,1,"-","-","edit"])
                        continue
                    first = mismatch = None
                    for j in active:
                        before, delta = difference(stock[j], active[j])
                        after, residual = difference(stock[j], frame(parked, j))
                        new = int(first is None and before != "11111")
                        if new:
                            first = j
                        if after != "11111":
                            failures["residual"] += 1
                            mismatch = mismatch or j
                        rows.writerow([name,t,idx,j,before,delta,after,residual,new])
                        summary["compared"] += 1
                        summary["index"+str(idx)] += 1
                        for k, b in zip(MATCH, before):
                            summary[k+"_different"] += int(b=="0")
                    cuts.writerow([name,t,idx,count,1,first,mismatch or "-", "residual" if mismatch else "match"])
            output.flush()
            log.flush()
    assert not prior
    print(dict(summary),dict(failures))
    if not failures:
        assert summary["compared"] + summary["archived_equal"] == 1620
        assert [summary[k+"_different"] for k in MATCH] == [66,786,66,66,774]
    return int(bool(failures))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    raise SystemExit(main())
