#!/bin/bash
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")"
sha256sum --quiet --strict --check SHA256SUMS
python3 - <<'PY'
import csv
import math
import re
from collections import Counter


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


families = ("legacy", "small")
basic = {f"{tag}_{label}" for tag in families for label in ("random", "far", "wall")}
basic.update(f"{tag}_{label}{n}" for tag in families for label in ("held", "escape")
             for n in (1, 2, 3, 123))
extra = {f"{tag}_{label}{n}" for tag in families for label in ("held", "partial")
         for n in range(4 if label == "held" else 1, 25)}
names = basic | extra
imports = table("imports", "case step exit", 2)
check(imports == {(m, str(n)): ["0"] for m in names for n in range(1, 11)}, "imports")
paired = table("paired", "case step uninterrupted_rng", 2)
check(set(paired) == {(m, str(n)) for m in names
                      for n in ((1, 2, 5) if m in basic else range(1, 10))}, "C++ restarts")
check(all(v in (["0"], ["1"]) for v in paired.values()), "GSL flags")
matches = sum(v == ["1"] for v in paired.values())
check(matches == 43, "uninterrupted RNG matches")
parallel = table("parallel", "case mode step sha256", 2)
modes = ("serial", "rayon1", "rayon4", "mpi", "hybrid")
check(set(parallel) == {(m, mode) for m in names for mode in modes}, "execution modes")
for m in names:
    digest = parallel[m, "serial"][1]
    check(re.fullmatch("[a-f0-9]{64}", digest) and
          all(parallel[m, mode] == ["1", digest] for mode in modes), m)
states = table("occupancy", "case 0 1 2 3 4 5 6 7 8 9 10", 1)
check(set(states) == {(m,) for m in extra}, "extended cases")
check(all(v[0] == "000" and all(re.fullmatch("[01]{3}", s) for s in v)
          for v in states.values()), "site flags")
check(Counter(s.count("1") for v in states.values() for s in v) ==
      {0: 342, 1: 397, 2: 191, 3: 60}, "occupancies")
lost = {(m, str(k), str(i+3)) for (m,), v in states.items()
        for k, (a, b) in enumerate(zip(v, v[1:]), 1)
        for i in range(3) if a[i] == "1" and b[i] == "0"}
rows = table("releases", "case step site links mobility diffusion off probability draw", 3)
check(len(rows) == 366, "release probe size")
released, changed = set(), set()
for key, row in rows.items():
    m, k, site = key
    links, mobility, d, off, p, x = map(float, row)
    prev = states[m,][int(k)-1]
    check("partial" in m and site in ("3", "4", "5") and prev[int(site)-3] == "1"
          and links == prev.count("1") and off == (0 if site == "4" else 500000)
          and 0 <= x < 1, key)
    body, pool = (13, 9000) if m.startswith("legacy") else (10, 7000)
    planar = 1 / (1 / mobility - 2) + 0.5
    relative = (2 * planar + body) / 3 if links == 1 else planar
    check(abs(relative - d) < 1e-13, key)
    if links == 1:
        def prob(diff):
            rate = 4 * math.pi * diff
            return -math.expm1(-3e-6 * off * rate / (2000 + rate))
        expected = prob(d)
        if (x < p) != (x < prob(body + 1/3)):
            changed.add((m, k))
    else:
        b = 2 * math.sqrt(1e6 / (pool - links) / math.pi + 1)
        u = 1 - b**-2
        r = (4 * math.log(b) / u**2 - 2/u - 1) / (8 * math.pi * d)
        expected = -math.expm1(-3e-6 * off / (1 + (1000/30) * r))
    check(abs(expected - p) < 1e-14, key)
    if x < p:
        released.add(key)
check(lost == released and len(lost) == 35, "actual detachments")
check(changed == {("small_partial1", "5"), ("small_partial2", "4"),
                  ("small_partial11", "10")}, "last-link decision changes")
print(f"1120 imports, 876 three-way C++ reloads, {matches} uninterrupted RNG matches, 560 mode checks")
print("990 frames, 366 decisions and 35 detachments including 3 changed last-link decisions")
PY
case "${1:-}" in
    '') exit 0 ;;
    --local) ;;
    *) echo "usage: bash verify.sh [--local]" >&2;exit 2 ;;
esac
root=../../../target/pbs
echo "293ab45e813a8a521d83504d3f84af5e3a35c7285d66ea276ab95246a58a017b  $root/311340.bcm11/bin/nerdss" | sha256sum --strict --quiet --check -
for id in 315392 315393 {315395..315403} {315405..315414};do
    test "$(tail -1 "$root/$id.bcm11/job.log")" = exit=0
done
for id in 315392 {315394..315401} 315403 {315406..315412};do
    manifest=initial.sha256
    if (( id >= 315406 ));then manifest=core.sha256;fi
    (cd "$root/$id.bcm11/source" && sha256sum --quiet --strict --check -) <"$manifest"
done
failed="$root/315394.bcm11/job.log"
test "$(tail -1 "$failed")" = exit=1
grep -Fxq 'imports=900 failures=30 paired=783' "$failed"
cmp <(awk '/^failed /{print $2,$3}' "$failed" | sort) <(
    for n in 1 2 11;do
        for i in {1..10};do echo "small_partial$n $i";done
    done | sort
)
cmp releases.tsv "$root/315405.bcm11/trace.tsv"
cmp <(tail -n +2 occupancy.tsv) <(awk 'BEGIN{OFS="\t"} /^states /{$1="";sub(/^\t/,"");print}' "$root/315393.bcm11/job.log")
cmp legacy_held1.inp <(sed 's/[[:space:]]*$//' "$root/312144.bcm11/legacy_held1/short.inp")
basic="$root/315407.bcm11"
extra="$root/315406.bcm11"
grep -Fxq 'imports=220 failures=0 paired=66' "$basic/job.log"
grep -Fxq 'imports=900 failures=0 paired=810' "$extra/job.log"
for dir in "$basic" "$extra";do
    test -f "$dir/differences"
    test ! -s "$dir/differences"
done
cmp imports.tsv <(cat "$basic/results.tsv"; tail -n +2 "$extra/results.tsv")
cmp <(tail -n +2 paired.tsv) <(cat "$basic/paired" "$extra/paired")
cmp parallel.tsv <(cat "$root/315413.bcm11/results.tsv"; tail -n +2 "$root/315414.bcm11/results.tsv")
test "$(awk '/^test result: ok\./{n+=$4}END{print n}' "$root/315408.bcm11/job.log")" = 519
test "$(wc -l <"$root/315410.bcm11/results.tsv")" = 76
test "$(wc -l <"$root/315411.bcm11/results.tsv")" = 22
cmp ../ccdd768ba5fc/imports.tsv "$root/315400.bcm11/results.tsv"
cmp <(tail -n +2 ../ccdd768ba5fc/paired.tsv) "$root/315400.bcm11/paired"
cmp <(tail -n +2 ../ccdd768ba5fc/rounding.tsv) "$root/315400.bcm11/differences"
cmp ../093438f6446d/imports.tsv "$root/315401.bcm11/results.tsv"
cmp <(tail -n +2 ../093438f6446d/paired.tsv) "$root/315401.bcm11/paired"
python3 -B - "$root" <<'PY'
from pathlib import Path
import subprocess
import sys
import tempfile

root = Path(sys.argv[1])
with tempfile.TemporaryDirectory() as dst:
    subprocess.run([sys.executable, "-B", "../../pbs/extract_anchor_restart.py",
                    root/"312144.bcm11", root/"315393.bcm11", dst], check=True)
    subprocess.run(["diff", "-qr", "../../tests/fixtures/serial_anchor", dst], check=True)
PY
echo "Verified original job outputs, source hashes, release probe and compact fixtures."
