#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export LC_ALL=C
sha256sum --quiet --strict -c SHA256SUMS
tmp=$(mktemp -d)
trap 'rm -f "$tmp"/{population,seeds,survival,pooled}.tsv "$tmp"/{summary,timing}.txt; rmdir "$tmp"' EXIT
python3 -B analyze.py "$tmp" >"$tmp/summary.txt"
python3 -B checks.py >"$tmp/timing.txt"
for f in {population,seeds,survival,pooled}.tsv {summary,timing}.txt; do cmp "$f" "$tmp/$f"; done
if [[ ${1:-} == --local ]];then
    root=../../../target/pbs
    for id in 071 072 076 079 080 081 085 087 088 091 093 094 095 096 097 098 099 100 101 102 103 104 105 106 107 109 110 113; do
        test "$(tail -1 "$root/316$id.bcm11/job.log")" = exit=0
    done
    for name in coverage.tsv observations.tsv.gz; do
        cmp "$name" "$root/316102.bcm11/$name"
    done
    gzip -cd model.inp.gz | cmp - "$root/316102.bcm11/model.inp"
    cat "$root"/{316087,316088}.bcm11/loss.tsv | sort -u | cmp loss.tsv -
    for spec in 079:contact:contact 080:results:reactive512 081:results:reactive1024 \
                093:turnover:before 094:results:population_mpi 097:audit:audit \
                100:turnover:fixed 101:exchange:exchange 103:turnover:turnover \
                104:exchange:exchange 105:exchange:wide 106:results:repeat512 \
                107:results:repeat_population 109:turnover:turnover 110:results:repeat1024 113:return:return; do
        IFS=: read -r id src dest <<<"$spec"
        cmp "$dest.tsv" "$root/316$id.bcm11/$src.tsv"
    done
    follow="$root/316113.bcm11"
    test -s "$follow/RESTARTS/restart1.dat"
    for prefix in "$follow"/{cycle,remove,growth,reuse}{1..8}; do
        test -s "$prefix-full/ids"
        for name in ids final_coords.xyz rng_state; do
            cmp "$prefix-full/$name" "$prefix-return/$name"
        done
    done
    for id in 106 110; do
        cmp ../../pbs/batched_profile.pbs "$root/316$id.bcm11/batched_profile.pbs"
    done
    for id in 17 65 66 69 71 72; do
        for name in final_coords.xyz rng_state; do
            cmp "$root/316104.bcm11/$id/"{original,direct}"/$name"
        done
    done
    grep -q 'Testing git archive 567d38852001fef8cf58e831a4708a4c48f580e1' "$root/316095.bcm11/job.log"
    test "$(grep -c '^verified ' "$root/316098.bcm11/job.log")" = 23
    grep -q 'Verified 21 hybrid' "$root/316096.bcm11/job.log"
    grep -q 'Offline serial build and native continuation passed' "$root/316091.bcm11/job.log"
    awk '/^test result: ok/{n+=$4}END{print n,"release tests";exit (n!=549)}' "$root/316095.bcm11/job.log"
fi
echo "9bc verification passed"
