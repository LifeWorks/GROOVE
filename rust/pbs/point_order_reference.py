"""Isolate molecule order and reverse reaction number in the #436 witness."""
import csv
import gzip
from itertools import product
import sys
import tarfile

from point_release_reference import ROOT, capture_prepared, inputs, reports, prepare as base


def cases():
    for species, order, scene, rate, seed in product(
            ("ABC","ACB"), ("bcf","cbf"), ("both","remote"), ("off","same","fast"), (1,2,7,123)):
        yield f"{species}-{order}-{scene}-{rate}-{seed}",species,order,scene,rate,seed


def prepare(folder, species, order, scene, rate):
    base(folder, "back", order, "both")
    path = folder/"parms.inp"
    text = path.read_text()
    prefix, rest = text.split("start molecules\n")
    counts, rules = rest.split("end molecules\n")
    counts = {r.strip()[0]:r for r in counts.splitlines()}
    speed = dict(off="0", same="988.19", fast="1e7")[rate]
    assert rules.count("offRatekb = 988.19") == 1
    rules = rules.replace("offRatekb = 988.19", "offRatekb = "+speed)
    path.write_text(prefix+"start molecules\n"+"\n".join(counts[k] for k in species)+"\nend molecules\n"+rules)
    coords = {"A":-2 if scene == "both" else -20, "B":0, "C":2}
    data = "".join(f"ATOM  {i:5} COM    {k} {i:5}    {coords[k]:8.3f}{0.:8.3f}{0.:8.3f}\n"
                   for i,k in enumerate(species,1))
    (folder/"initial.txt").write_text(data)


def main():
    failures = 0
    with (ROOT/"status.tsv").open("x") as status, (ROOT/"archive.tsv").open("x") as index, \
            (ROOT/"stock.tar.gz").open("xb") as raw, gzip.GzipFile(fileobj=raw, mode="wb", mtime=0) as gz, \
            tarfile.open(fileobj=gz, mode="w|") as tar:
        writer, trace = [csv.writer(f, delimiter="\t", lineterminator="\n") for f in (status, index)]
        writer.writerow(["case", "exit", "steps", "reports"])
        trace.writerow(["case", "file", "sha256"])
        for case, species, order, scene, rate, seed in cases():
            folder = ROOT/case
            prepare(folder, species, order, scene, rate)
            row = capture_prepared(case, folder, seed, tar, trace, inputs, reports, 20)
            writer.writerow(row)
            status.flush()
            index.flush()
            failures += row[1:] != [0, 10, len(reports)]
    return int(failures != 0)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    sys.exit(main())
