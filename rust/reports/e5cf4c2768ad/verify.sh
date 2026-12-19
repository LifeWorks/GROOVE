#!/bin/bash
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")"
sha256sum --quiet --strict --check SHA256SUMS
python3 - <<'PY'
import csv
import math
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


names = {"cluster_" + n for n in ("random", "far", "wall", "growth")}
for mode, seeds in (("held", [*range(1, 12), 123]), ("escape", [1, 2, 3, 123]),
                    ("partial", range(1, 5))):
    names.update(f"cluster_{mode}{n}" for n in seeds)
imports = table("imports", "case step exit", 2)
check(imports == {(m, str(n)): ["0"] for m in names for n in range(1, 11)}, "imports")
paired = table("paired", "case step uninterrupted_rng", 2)
same = {(1, 2), (1, 6), (10, 2), (10, 3), (10, 4), (10, 5), (5, 1), (5, 3)}
matches = {(f"cluster_held{s}", n) for s, n in same}
check(paired == {(m, str(n)): [str(int((m, n) in matches))] for m in names
                 for n in range(1, 10)}, "C++ restarts")
parallel = table("parallel", "case mode step sha256", 2)
modes = ("serial", "rayon1", "rayon4", "mpi", "hybrid")
check(set(parallel) == {(m, mode) for m in names for mode in modes}, "execution modes")
for m in names:
    digest = parallel[m, "serial"][1]
    check(re.fullmatch("[a-f0-9]{64}", digest) and
          all(parallel[m, mode] == ["1", digest] for mode in modes), m)
rates = table("rate", "case stock strict rust imports", 1)
check(set(rates) == {(f"cluster_held{s}",) for s in (1, 2, 3, 123)}, "high-rate seeds")
changed = {}
for (name,), (stock, strict, rust, count) in rates.items():
    check(count == "10" and strict == rust and
          all(re.fullmatch("[0123]{11}", v) for v in (stock, strict)), name)
    if stock != strict:
        changed[name] = next(i for i in range(11) if stock[i] != strict[i])
check(changed == {"cluster_held1": 3, "cluster_held2": 4, "cluster_held123": 10}, changed)
flux = table("flux", "case eps d ka sigma dt block free integral error probability", 3)
expected = set()
for (name,), (original, strict, _, _) in rates.items():
    for eps in ("1e-5", "1e-9", "1e-10"):
        path = original if eps == "1e-5" else strict
        for state, d in (("1", 1.08), ("2", 0.84)):
            if state in path[:-1]:
                expected.add((name, eps, d))
check({(m, e, float(d)) for m, e, d in flux} == expected and len(flux) == 20, "flux rows")
values = {}
for (name, eps, raw), row in flux.items():
    d = float(raw)
    k, sigma, dt, block, free, integral, error, p = map(float, row)
    check(k == 1e7/30 and sigma == 1 and dt == 3 and 1 < block < 1.00001
          and free == (8999 if d == 1.08 else 8998) and 0 < error <= float(eps)
          and math.isclose(p, integral*4*k*free/1e6, rel_tol=1e-14), name)
    check(values.setdefault((d, eps), p) == p, name)
rust = table("probability", "d rust", 1)
check(set(rust) == {("1.08",), ("0.84",)}, "Rust flux")
for (raw,), (value,) in rust.items():
    d, p = float(raw), float(value)
    check(abs(values[d, "1e-9"] - values[d, "1e-10"]) < 5e-7 and
          abs(values[d, "1e-10"] - p) < 5e-6 and abs(values[d, "1e-5"] - p) > 0.02, raw)
turn = table("turnover", "case step next_id live sha256", 2)
check(set(turn) == {(m, str(i)) for m in ("replace", "turnover")
                    for i in range(11)}, "turnover steps")
for name in ("replace", "turnover"):
    previous, last = set(), 0
    for i in range(11):
        cursor, raw, digest = turn[name, str(i)]
        cursor = int(cursor)
        live = [] if raw == "-" else list(map(int, raw.split(",")))
        check(re.fullmatch("[0-9a-f]{64}", digest) and cursor >= last
              and live == sorted(set(live)) and set(live)-previous == set(range(last, cursor))
              and (name != "replace" or previous.isdisjoint(live)), (name, i))
        previous, last = set(live), cursor
    check(turn[name, "3"][:2] == ["4", "-"] and turn[name, "4"][:2] == ["5", "4"], name)
check(turn["turnover", "7"][1] == "6,7" and turn["turnover", "9"][1] == "-"
      and turn["turnover", "10"][1] == "9", "survival and regrowth")
print("240 imports, 216 three-way C++ reloads, 8 uninterrupted RNG matches, 120 mode checks")
print("20 turnover steps across 5 modes, 20 flux rows and 40 refined high-rate imports")
PY
case "${1:-}" in
    '') exit 0 ;;
    --local) ;;
    *) echo "usage: bash verify.sh [--local]" >&2;exit 2 ;;
esac
root=../../../target/pbs
for id in 315433 315435 315440 315441 {315442..315450} 315452 315453;do
    job="$root/$id.bcm11"
    test "$(tail -1 "$job/job.log")" = exit=0
    if (( id >= 315442 && id <= 315449 ));then
        (cd "$job/source" && sha256sum --quiet --strict --check -) <core.sha256
    fi
done
j="$root/315442.bcm11"
grep -Fxq 'imports=240 failures=0 paired=216' "$j/job.log"
test -f "$j/differences"
test ! -s "$j/differences"
cmp imports.tsv "$j/results.tsv"
cmp <(tail -n +2 paired.tsv) "$j/paired"
cmp <(grep -v '^cluster_growth' imports.tsv) "$root/315433.bcm11/results.tsv"
cmp <(tail -n +2 paired.tsv | grep -v '^cluster_growth') "$root/315433.bcm11/paired"
cmp imports.tsv "$root/315440.bcm11/results.tsv"
cmp "$j/paired" "$root/315440.bcm11/paired"
cmp flux.tsv "$root/315435.bcm11/flux.tsv"
cmp flux.tsv "$root/315453.bcm11/flux.tsv"
for name in cluster_held{1,2,3,123};do
    cmp "$root/312139.bcm11/$name/cpp.inp" "$root/315453.bcm11/stock/$name/cpp.inp"
    cmp "$root/312139.bcm11/$name/DATA/trajectory.xyz" "$root/315453.bcm11/stock/$name/DATA/trajectory.xyz"
done
cmp rate.tsv "$root/315441.bcm11/rate.tsv"
cmp rate.tsv "$root/315448.bcm11/rate.tsv"
cmp parallel.tsv "$root/315450.bcm11/results.tsv"
cmp turnover.tsv "$root/315452.bcm11/turnover.tsv"
cmp cluster_growth.inp <(sed 's/[[:space:]]*$//' "$root/312144.bcm11/cluster_growth/short.inp")
cmp <(head -n 221 ../14afba39b3c8/imports.tsv) "$root/315449.bcm11/results.tsv"
cmp <(sed -n '2,67p' ../14afba39b3c8/paired.tsv) "$root/315449.bcm11/paired"
release="$root/315443.bcm11/job.log"
cmp <(tail -n +2 probability.tsv) <(sed -n 's/.*anchor flux D=\([^ ]*\) probability=/\1\t/p' "$release")
test "$(awk '/^test result: ok\./{n+=$4}END{print n}' "$release")" = 523
test "$(wc -l <"$root/315445.bcm11/results.tsv")" = 76
test "$(wc -l <"$root/315446.bcm11/results.tsv")" = 22
python3 -B - "$root" <<'PY'
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess
import sys

root = Path(sys.argv[1])
with TemporaryDirectory() as dst:
    subprocess.run([sys.executable, "-B", "../../pbs/extract_anchor_restart.py",
                    "--cluster", root/"312144.bcm11", dst], check=True)
    subprocess.run(["diff", "-qr", "../../tests/fixtures/serial_cluster", dst], check=True)
for path, expected in (("312144.bcm11/cluster_growth", 193.4032393619418),
                       ("315442.bcm11/cluster_growth/2/original", 0.)):
    rows = (root/path/"RESTARTS/restart3.dat").read_bytes().splitlines()
    i = next(i for i, row in enumerate(rows) if row.startswith(b"4 0 4 1 "))
    if abs(float(rows[i+2].split()[0])-expected) > 1e-10:
        raise SystemExit("source placement changed")
PY
echo "Retained PBS results, source hashes, fixtures and C++ placement checked."
