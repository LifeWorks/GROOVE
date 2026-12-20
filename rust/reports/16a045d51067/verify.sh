#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export LC_ALL=C
sha256sum --quiet --strict --check SHA256SUMS
tmp=$(mktemp -d)
trap 'rm -f "$tmp"/{population,survival,phases}.tsv "$tmp"/{summary,timing}.txt; rmdir "$tmp"' EXIT
python3 -B analyze.py "$tmp" >"$tmp/summary.txt"
python3 -B timing.py >"$tmp/timing.txt"
for file in population.tsv survival.tsv summary.txt timing.txt;do cmp "$file" "$tmp/$file";done
if [[ ${1:-} == --local ]];then
    root=../../../target/pbs
    for id in 315911 315912 315918 315920 315923 315924 315926 315927 315928 315929 \
              315931 315932 315933 315934 315935 315939 315940 315941 315942 \
              315945 315946 315947 315950 315953 315955;do
        test "$(tail -1 "$root/$id.bcm11/job.log")" = exit=0
    done
    for spec in 315918:guard 315940:guard 315920:precision 315920:difference 315929:replays \
                315934:audit 315934:coordinates 315935:coverage 315935:boundary 315935:odd \
                315935:turnover 315939:tx1 315939:wall 315941:multi 315942:transmit 315953:results 315955:launch;do
        cmp "${spec#*:}.tsv" "$root/${spec%:*}.bcm11/${spec#*:}.tsv"
    done
    python3 -B targeted.py "$root"/{315913,315920}.bcm11 |cmp - targeted.tsv
    cmp multi-before.tsv "$root/315923.bcm11/multi.tsv"
    cmp ../../tests/fixtures/long_anchor/71153.rsdat "$root"/315924.bcm11/*:71153/before.rsdat
    cat "$root"/{315924,315928}.bcm11/loss.tsv |sort -u|cmp - loss.tsv
    cat "$root"/{315911,315912}.bcm11/observations.tsv |cmp - <(gzip -dc observations.tsv.gz)
    grep '^ring ' "$root/315935.bcm11/job.log"|cmp - rings.txt
    awk '/^test result: ok/{n+=$4}END{exit n!=540}' "$root/315950.bcm11/job.log"
    test "$(grep -c '^verified ' "$root/315931.bcm11/job.log")" = 23
    grep -q '^Verified 25 models' "$root/315932.bcm11/job.log"
    grep -q '^Verified 21 hybrid restart comparisons and 7 returns' "$root/315945.bcm11/job.log"
    grep -q 'Absorbing state passed' "$root/315953.bcm11/job.log"
    python3 -B - "$root/315953.bcm11" "$tmp" <<'PY'
import sys,os
from pathlib import Path
import timing
source=Path(sys.argv[1]).resolve()
os.chdir(sys.argv[2])
timing.collect(source)
PY
    cmp phases.tsv "$tmp/phases.tsv"
fi
echo "9az evidence verified"
