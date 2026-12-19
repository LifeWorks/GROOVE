#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export LC_ALL=C
sha256sum --strict --quiet -c SHA256SUMS
tmp=$(mktemp -d)
trap 'rm -f "$tmp"/{survival,population,boundary,threshold}.tsv; rmdir "$tmp"' EXIT
args=()
if [[ ${1:-} == --local ]];then
    root=../../../target/pbs
    for id in 315619 315620 315621 315622 315623 315624 315626 315627 315628 {315633..315643};do
        test "$(tail -1 "$root/$id.bcm11/job.log")" = exit=0
    done
    for spec in 315620:exchange 315633:paired 315634:tx1 315627:tx1 315635:turnover; do
        cmp "${spec#*:}.tsv" "$root/${spec%:*}.bcm11/${spec#*:}.tsv"
    done
    cmp results-48.tsv "$root/315624.bcm11/results.tsv"
    cmp results-256.tsv "$root/315628.bcm11/results.tsv"
    for id in 315626 315635;do cmp <(gzip -dc observations.tsv.gz) "$root/$id.bcm11/observations.tsv";done
    cmp <(gzip -dc observations.tsv.gz | grep -v '^site') "$root/315619.bcm11/observations.tsv"
    cmp "$root"/{311340,315642}.bcm11/bin/nerdss
    test "$(grep -c '^verified ' "$root/315637.bcm11/job.log")" = 23
    grep -q 'Verified 25 models' "$root/315638.bcm11/job.log"
    grep -q 'Verified 21 hybrid restart comparisons' "$root/315639.bcm11/job.log"
    grep -q '^Uneven switch partitions and both restart directions passed' "$root/315643.bcm11/job.log"
    awk '/^test result:/{n+=$4;bad+=$6+$8}END{exit (n!=534 || bad!=0)}' "$root/315636.bcm11/job.log"
    args=("$root/315623.bcm11/natural.tsv" "$root/315635.bcm11")
elif (($#));then
    echo 'Usage: verify.sh [--local]' >&2
    exit 2
fi
python3 -B analyze.py "$tmp" "${args[@]}"
for table in "$tmp"/*.tsv;do cmp "$table" "$(basename "$table")";done
python3 -B - <<'PY'
from analyze import rows
from collections import Counter

assert __debug__
lengths = Counter()
trials = retries = 0
for row in rows("threshold.tsv"):
    length,n,r,k = map(int,row.values())
    lengths[length] += k
    trials += k
    retries += r*k
assert (trials,retries)==(72978,23613)
assert [lengths[i] for i in (29,30,31)]==[122,107,95]
odd = list(rows("paired.tsv"))
assert len(odd)==11
matched = [r for r in odd if r["first_xyz_diff"]==r["first_rng_diff"]=="-"]
assert len(matched)==5 and {r["rust_count"] for r in matched}=={"29","31"}
assert all(r["rust_count"] in r["cpp_count"].split(",") for r in matched)
late = [r for r in odd if r["first_xyz_diff"] != "-" and int(r["first_xyz_diff"]) > int(r["target"])]
assert len(late)==1 and late[0]["seed"]=="16"
sizes = Counter()
for r in rows("boundary.tsv"):
    sizes[int(r["real"])+int(r["carrier"]), int(r["members"])] += 1
    assert int(r["substeps"]) == (10 if int(r["real"])+int(r["carrier"])>30 else 1)
assert (sizes[29,3],sizes[31,3],sizes[29,4])==(2,1,1)
events = Counter()
for r in rows("turnover.tsv"):
    events[r["event"],int(r["largest"])] += int(r["count"])
assert [events["retry",i] for i in (1,2,3,4)] == [6881,1324,348,21]
exchange = list(rows("exchange.tsv"))
assert [r["step"] for r in exchange]==["1","2","3"]
assert all(r["rust_roundtrip"]=="ok" and r["stock_rng"]=="1" for r in exchange)
assert exchange[0]["original_rc"]==exchange[0]["converted_rc"]=="0"
pairs = list(rows("tx1.tsv"))
assert len({r["case"] for r in pairs})==21
assert all(r["result"]=="ok" for r in pairs)
assert sum(r["format"]=="TX1" for r in pairs)==4
print("9aw evidence verified")
PY
