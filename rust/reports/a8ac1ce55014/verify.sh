#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export LC_ALL=C
sha256sum --quiet --strict --check SHA256SUMS
tmp=$(mktemp -d)
trap 'rm -f "$tmp"/{population,survival}.tsv "$tmp/summary.txt"; rmdir "$tmp"' EXIT
python3 -B analyze.py "$tmp" >"$tmp/summary.txt"
for file in population.tsv survival.tsv summary.txt;do cmp "$file" "$tmp/$file";done
gzip -t decisions.txt.gz
if [[ ${1:-} == --local ]];then
    root=../../../target/pbs
    for id in 315633 315647 315649 315650 315658 315660 315662 315663 {315664..315668} {315670..315673};do
        test "$(tail -1 "$root/$id.bcm11/job.log")" = exit=0
    done
    for spec in 315633:paired 315647:plane 315649:wall 315649:tx1 315658:turnover 315660:results \
                315662:loss 315663:first 315670:scan 315671:audit 315671:coordinates 315672:boundary 315673:first;do
        cmp "${spec#*:}.tsv" "$root/${spec%:*}.bcm11/${spec#*:}.tsv"
    done
    gzip -dc observations.tsv.gz | cmp - "$root/315658.bcm11/observations.tsv"
    for f in "$root"/315673.bcm11/*/*.step;do
        echo "== $(basename "$(dirname "$f")") $(basename "$f")"
        cat "$f"
    done | cmp - <(gzip -dc decisions.txt.gz)
    for step in 37792 49258;do
        cmp "../../tests/fixtures/long_anchor/$step.rsdat" "$root"/315670.bcm11/11-*/"$step"-*-before.rsdat
    done
    for step in 39269 70465 51289 65640 75000;do
        cmp "../../tests/fixtures/long_anchor/$step.rsdat" "$root"/315662.bcm11/*:"$step"/before.rsdat
    done
    awk '/^test result: ok/{n+=$4}END{exit n!=536}' "$root/315664.bcm11/job.log"
    test "$(grep -c '^verified ' "$root/315665.bcm11/job.log")" = 23
fi
echo "9ax evidence verified"
