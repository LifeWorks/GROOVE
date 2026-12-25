"""Isolate effects of the text rewrite under the same original reader."""
import csv
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

from point_release_reference import cases, inputs, reports
from point_classes_exchange import unpack_archive
from point_mixed_exchange import frame
from point_mixed_return import read, CONTROL, FIELDS
from point_contact_exchange import RUN, run, incoming


def main(direction):
    names = [x[0] for x in cases(direction)]
    unpack_archive(Path("rust/reports/9ud")/direction, names, inputs, reports)
    with (Path("rust/reports/9ue/fixed")/direction/"cuts.tsv").open() as f:
        refused = {(r["case"], int(r["step"])): r["reason"] for r in csv.DictReader(f, delimiter="\t")
                   if r["read"] != "1" and int(r["step"]) < 10}
    assert len(refused) == (6 if direction == "back" else 0)
    failures = 0
    with (RUN/"return.tsv").open("x") as output, TemporaryDirectory(dir=RUN) as tmp:
        table = csv.writer(output, delimiter="\t", lineterminator="\n")
        table.writerow(FIELDS)
        for case, _, _, seed in cases(direction):
            folder = RUN/case
            source = folder/"RESTARTS"
            fresh = run(folder, folder/"fresh", 10, ["-s", str(seed), "-c", "initial.txt"])/"RESTARTS"
            refs = {path: {t: frame(path, t) for t in range(1, 11)} for path in (source, fresh)}
            for t in range(1, 10):
                baseline = None
                for writer, path in (("cpp", source), ("rust", fresh), ("rewritten", source)):
                    ref = {k: refs[path][k] for k in range(t+1, 11)}
                    if writer == "rewritten":
                        try:
                            path = run(folder, folder/f"instant-{t}", t, incoming(source, t))
                        except ValueError as exc:
                            assert str(exc) == refused.pop((case, t))
                            table.writerow([case, t, "cpp", writer, "-", "-", "refused", 0]+["-"]*12)
                            continue
                        assert (case, t) not in refused and frame(path) == refs[source][t]
                    row, result, ok = read(CONTROL/"cpp", Path(tmp), path, case, t, writer, ref, baseline,
                                           seed=seed)
                    if writer == "cpp":
                        baseline = result
                    table.writerow(row)
                    failures += int(not ok)
            output.flush()
            print(case, "cumulative failures", failures)
    assert not refused
    return int(failures != 0)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    sys.exit(main(sys.argv[3]))
