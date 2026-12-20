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
    for id in 115 116 117 118 119 121 124 125 126 127 130 131 132 140; do
        test "$(tail -1 "$root/316$id.bcm11/job.log")" = exit=0
    done
    for name in coverage.tsv observations.tsv.gz; do
        cmp "$name" "$root/316117.bcm11/$name"
    done
    gzip -cd model.inp.gz | cmp - "$root/316117.bcm11/model.inp"
    cat "$root"/{316118,316119}.bcm11/loss.tsv | sort -u | cmp loss.tsv -
    for spec in 121:late:before 126:late:late 132:contact:contact 130:results:scale \
                130:calls:calls 131:results:population_mpi; do
        IFS=: read -r id src dest <<<"$spec"
        cmp "$dest.tsv" "$root/316$id.bcm11/$src.tsv"
    done
    python3 -B population_calls.py "$root/316131.bcm11" | cmp population_calls.tsv -
    test "$(grep -c '^verified ' "$root/316125.bcm11/job.log")" = 23
    grep -q 'Verified 21 hybrid' "$root/316124.bcm11/job.log"
    for id in 127 140; do
        awk '/^test result: ok/{n+=$4}END{print n,"release tests";exit (n!=551)}' "$root/316$id.bcm11/job.log"
    done
fi
echo "9bd verification passed"
