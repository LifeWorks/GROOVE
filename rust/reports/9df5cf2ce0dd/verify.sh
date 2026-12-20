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
    for id in 013 014 015 016 019 020 021 022 023 024 025 027 028 029 030 031 032 034 035 036 037 038 039 040 041;do
        test "$(tail -1 "$root/316$id.bcm11/job.log")" = exit=0
    done
    for name in boundary.tsv coverage.tsv observations.tsv.gz odd.tsv turnover.tsv;do
        cmp "$name" "$root/316015.bcm11/$name"
    done
    cmp pairs.tsv "$root/316041.bcm11/ref/bound_pair_time.dat"
    for spec in 016:cycles:cycles 021:exchange:before 022:results:results 024:exchange:fixed \
                025:loss:loss 030:audit:intermediate 031:contact:contact 032:exchange:fixed \
                036:results:blocks 038:exchange:exchange 040:audit:audit 041:results:reactive;do
        IFS=: read -r id src dest <<<"$spec"
        cmp "$dest.tsv" "$root/316$id.bcm11/$src.tsv"
    done
    grep -q 'Testing git archive 9df5cf2ce0ddf8c6a74b06ed98d02db996f031ca' "$root/316037.bcm11/job.log"
    test "$(grep -c '^verified ' "$root/316035.bcm11/job.log")" = 23
    grep -q 'Verified 21 hybrid' "$root/316039.bcm11/job.log"
    grep -q 'Verified 25 models' "$root/316028.bcm11/job.log"
    awk '/^test result: ok/{n+=$4}END{print n,"release tests";exit (n!=548)}' "$root/316037.bcm11/job.log"
fi
echo "9bb verification passed"
