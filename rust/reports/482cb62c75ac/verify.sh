#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export LC_ALL=C
sha256sum --quiet --strict --check SHA256SUMS
tmp=$(mktemp -d)
trap 'rm -f "$tmp"/{population,survival}.tsv "$tmp/summary.txt"; rmdir "$tmp"' EXIT
python3 -B analyze.py "$tmp" >"$tmp/summary.txt"
for file in population.tsv survival.tsv summary.txt;do cmp "$file" "$tmp/$file";done
if [[ ${1:-} == --local ]];then
    root=../../../target/pbs
    for id in 315677 315679 315694 315695 315699 315700 315701 315703 {315705..315714};do
        test "$(tail -1 "$root/$id.bcm11/job.log")" = exit=0
    done
    for spec in 315694:wall 315694:tx1 315695:results 315699:turnover 315710:replays \
                315711:transmit 315712:boundary 315712:coverage 315712:odd 315713:loss \
                315714:audit 315714:coordinates;do
        cmp "${spec#*:}.tsv" "$root/${spec%:*}.bcm11/${spec#*:}.tsv"
    done
    cmp transmit-before.tsv "$root/315687.bcm11/transmit.tsv"
    cmp step15-before.tsv "$root/315677.bcm11/case/diff.tsv"
    test ! -s "$root/315679.bcm11/case/diff.tsv"
    gzip -dc observations.tsv.gz | cmp - "$root/315699.bcm11/observations.tsv"
    gzip -dc natural.tsv.gz | cmp - "$root/315703.bcm11/natural.tsv"
    for step in 39771 43391 44650 67266 67267 72929;do
        id=315700
        if [[ $step == 72929 ]];then id=315701;fi
        cmp "../../tests/fixtures/long_anchor/$step.rsdat" "$root/$id.bcm11"/*:"$step"/before.rsdat
    done
    cmp "$root"/315700.bcm11/*:67266/after.rsdat "$root"/315700.bcm11/*:67267/before.rsdat
    awk '/^test result: ok/{n+=$4}END{exit n!=539}' "$root/315705.bcm11/job.log"
    test "$(grep -c '^verified ' "$root/315706.bcm11/job.log")" = 23
    grep -q '^Verified 25 models' "$root/315707.bcm11/job.log"
    grep -q '^Verified 21 hybrid restart comparisons and 7 returns' "$root/315708.bcm11/job.log"
    grep -q 'Two-template distributed switches passed' "$root/315695.bcm11/job.log"
fi
echo "9ay evidence verified"
