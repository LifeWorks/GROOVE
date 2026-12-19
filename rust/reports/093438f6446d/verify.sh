#!/bin/bash
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")"
sha256sum --quiet --strict --check SHA256SUMS
python3 - <<'PY'
import csv
import re


def check(value, context):
    if not value:
        raise SystemExit(context)


def table(name, header, keys):
    fields = header.split()
    rows = {}
    with open(name + ".tsv", newline="") as stream:
        reader = csv.reader(stream, delimiter="\t")
        check(next(reader) == fields, name + " header")
        for row in reader:
            key = tuple(row[:keys])
            check(key not in rows and len(row) == len(fields), (name, row))
            rows[key] = row[keys:]
    return rows


names = ["far", "wall", "capture"] + [f"surface{i}" for i in range(1, 9)]
names += [f"{site}_{mode}" for site in "abcd" for mode in ("bound", "cycle")]
imports = table("imports", "case step exit", 2)
check(imports == {(m, str(n)): ["0"] for m in names for n in range(1, 11)}, "imports")
paired = table("paired", "case step uninterrupted_rng", 2)
matches = {("capture", 5), ("surface4", 1), ("surface4", 2), ("surface8", 2), ("wall", 1)}
check(paired == {(m, str(n)): [str(int((m, n) in matches))]
                 for m in names for n in (1, 2, 5)}, "C++ restarts")
parallel = table("parallel", "case mode step sha256", 2)
modes = ("serial", "rayon1", "rayon4", "mpi", "hybrid")
check(set(parallel) == {(m, mode) for m in names for mode in modes}, "execution modes")
for m in names:
    digest = parallel[m, "serial"][1]
    check(re.fullmatch("[a-f0-9]{64}", digest) and
          all(parallel[m, mode] == ["1", digest] for mode in modes), m)
large = ("kd1", "kd10", "kd100", "kd500")
probe = table("probe", "case path stage cell8 cell14 neighbors contact8 contact14", 3)
check(probe == {(m, mode, stage): ["164", "365", "false"] + [str(int(stage == "after"))]*2
                for m in large for mode, stage in (("baseline", "before"), ("extra", "before"),
                                                    ("extra", "after"))}, "C++ grid probe")
pop = table("population", "case start stock_frames probe_frames original_nm redrawn_nm", 2)
check(pop == {(m, str(n)): [str(10-n), str(11-n), "0.857507706", "2.390756174"]
              for m in large for n in range(1, 10)}, "population windows")
print("190 imports, 57 three-way C++ reloads, 5 uninterrupted RNG matches, 95 mode checks")
print("4 grid probes, 36 population imports, 180 original frames and 216 diagnostic frames per path")
PY
case "${1:-}" in
    '') exit 0 ;;
    --local) ;;
    *) echo "usage: bash verify.sh [--local]" >&2;exit 2 ;;
esac
root=../../../target/pbs
for id in {315379..315388};do
    job="$root/$id.bcm11"
    test "$(tail -1 "$job/job.log")" = exit=0
    if ((id>=315380 && id<=315386));then
        (cd "$job/source" && sha256sum --quiet --strict --check -) <core.sha256
    fi
done
d="$root/315380.bcm11"
cmp imports.tsv "$d/results.tsv"
cmp <(tail -n +2 paired.tsv) "$d/paired"
test ! -s "$d/differences"
grep -Fxq 'imports=190 failures=0 paired=57' "$d/job.log"
test "$(awk '/^test result: ok\./{n+=$4}END{print n}' "$root/315381.bcm11/job.log")" = 514
test "$(wc -l <"$root/315383.bcm11/results.tsv")" = 76
test "$(wc -l <"$root/315384.bcm11/results.tsv")" = 22
cmp ../ccdd768ba5fc/imports.tsv "$root/315386.bcm11/results.tsv"
cmp <(tail -n +2 ../ccdd768ba5fc/paired.tsv) "$root/315386.bcm11/paired"
cmp <(tail -n +2 ../ccdd768ba5fc/rounding.tsv) "$root/315386.bcm11/differences"
cmp parallel.tsv "$root/315387.bcm11/results.tsv"
cmp population.tsv "$root/315388.bcm11/results.tsv"
for name in kd1 kd10 kd100 kd500;do
    for mode in baseline extra;do
        log="$root/315379.bcm11/$name/$mode/cpp.log"
        grep -Fq 'Dimensions: [10, 10, 4]' "$log"
        cmp <(awk -v n="$name" -v m="$mode" '$1==n && $2==m {print "probe",$3,$4,$5,$6,$7,$8}' probe.tsv) <(grep '^probe ' "$log")
    done
    grep -Fq 'overlapping assembly sites in checkpoint' "$root/315388.bcm11/$name/overlap.log"
done
python3 -B - "$root/312084.bcm11" <<'PY'
import subprocess
import sys
import tempfile

with tempfile.TemporaryDirectory() as dst:
    subprocess.run([sys.executable, "-B", "../../pbs/extract_cross_restart.py",
                    "--slab", sys.argv[1], dst], check=True)
    subprocess.run(["diff", "-qr", "../../tests/fixtures/serial_slab", dst], check=True)
PY
echo "Verified retained jobs, source hashes, grid traces and compact serial fixtures."
