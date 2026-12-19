#!/bin/bash
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")"
sha256sum --quiet --strict --check SHA256SUMS
python3 -B - <<'PY'
import csv
import math
from collections import Counter


def rows(name):
    with open(name + ".tsv") as src:
        return list(csv.DictReader(src, delimiter="\t"))


def check(ok, info):
    if not ok:
        raise ValueError(info)


sweeps = rows("threshold")
check(len(sweeps) == 516 and sum(int(r["carriers"]) for r in sweeps) == 148, "coverage")
check(len({r["case"] for r in rows("replay")}) == 80, "release replay")
for r in sweeps:
    n = int(r["serial"])
    check(n == int(r["cpp"]) == int(r["physical"]) + int(r["carriers"]), r)
    check(int(r["substeps"]) == (10 if n > 30 else 1), r)
sizes = Counter(int(r["serial"]) for r in sweeps)
check((sizes[30], sizes[32]) == (33, 193), sizes)

exchange = rows("exchange")
check(len(exchange) == len({(r["model"], r["step"]) for r in exchange}) == 163, "matrix")
bad = {(r["model"], int(r["step"])) for r in exchange if r["rust_roundtrip"] == "wrong-side"}
check(bad == {("outside3", n) for n in [2,7,8,10]}, bad)
for r in exchange:
    if r["rust_roundtrip"] != "wrong-side":
        check(r["rust_roundtrip"] == "ok" and r["stock_rng"] == "1", r)
    if r["step"] == "1":
        check(r["original_rc"] == r["converted_rc"] == ("0" if r["model"]=="plane" else "-11"), r)
reader = rows("reader")
cases = {r["model"] for r in exchange} - {"plane"}
check(len(cases)==16 and {(r["case"], r["step"]) for r in reader}
      == {(name, s) for name in cases for s in ("1","5")}, "paired reader")
for r in reader:
    check(r["original_rc"] == r["converted_rc"] == "0" and r["stock_stream"] == r["paired"] == "1", r)

p = -math.expm1(-.3)
mu = 640000 * .18066
for rate in (1000, 100000, 1000000):
    data = [{key:int(v) for key,v in row.items()} for row in rows(f"off-{rate}")]
    check([r["seed"] for r in data] == list(range(1,65)), rate)
    for r in data:
        check(0 < r["first"] <= 10000 and 0 <= r["turnover"] <= r["linked_steps"] <= 10000, r)
        check(0 <= r["duration"] <= r["bound"] <= r["live"], r)
        check(0 <= r["censored"] <= 1 + r["births"] - r["deaths"], r)
        check(r["deaths"] <= r["eligible"], r)
    totals = Counter()
    for r in data:
        totals.update(r)
    n = totals["eligible"]
    check(abs(totals["births"]-mu) <= 6*math.sqrt(mu), rate)
    check(abs(totals["deaths"]-n*p) <= 6*math.sqrt(n*p*(1-p)), rate)
    if rate == 1000:
        check(max(r["max_members"] for r in data) >= 3 and totals["turnover"]>0, rate)
    else:
        check(totals["releases"]>0, rate)
    print(rate, totals["births"], totals["deaths"], totals["releases"], totals["censored"])
controls = rows("control")
check({(int(r["off"]),int(r["seed"])) for r in controls}
      == {(rate, seed) for rate in (100000,1000000) for seed in range(1,33)}, "controls")
check(all(r["copies"] == r["rng"] == "1" for r in controls), "C++ control")
print("Checked serial sweeps, paired archives, turnover and independent controls")
PY
if [[ ${1:-} == --local ]];then
    root=../../../target/pbs
    for id in 583 584 585 586 587 588 607 608 609 610 611 612 613 614 615;do
        test "$(tail -1 "$root/315$id.bcm11/job.log")" = exit=0
    done
    for pair in 585:1000 586:1000000 587:100000;do
        cmp "off-${pair#*:}.tsv" "$root/315${pair%:*}.bcm11/ensemble.tsv"
    done
    for pair in 588:replay 612:exchange 613:threshold 614:reader 615:control;do
        cmp "${pair#*:}.tsv" "$root/315${pair%:*}.bcm11/${pair#*:}.tsv"
    done
    grep -Fq 'imports=240 failures=0 paired=216' "$root/315583.bcm11/job.log"
    grep -Fq 'imports=380 failures=0 paired=342' "$root/315584.bcm11/job.log"
    test "$(awk '/^test result: ok/{n+=$4}END{print n}' "$root/315607.bcm11/job.log")" = 531
    test "$(grep -c '^compared ' "$root/315608.bcm11/job.log")" = 21
    grep -Fq 'Verified 25 models' "$root/315609.bcm11/job.log"
    grep -Fq 'Verified 21 hybrid restart comparisons' "$root/315610.bcm11/job.log"
    test "$(awk 'NF==3{n+=$3}END{print n}' "$root/315613.bcm11/job.log")" = 68
    echo "Local PBS results match"
fi
