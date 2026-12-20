#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export LC_ALL=C
sha256sum --quiet --strict --check SHA256SUMS
tmp=$(mktemp -d)
trap 'rm -f "$tmp"/{population,survival,phases,seeds}.tsv "$tmp"/{summary,timing}.txt; rmdir "$tmp"' EXIT
python3 -B analyze.py "$tmp" >"$tmp/summary.txt"
python3 -B timing.py >"$tmp/timing.txt"
for file in population.tsv seeds.tsv survival.tsv summary.txt timing.txt; do cmp "$file" "$tmp/$file"; done
if [[ ${1:-} == --local ]];then
    root=../../../target/pbs
    for id in 958 959 961 963 964 965 967 968 969 970 971 975 977 978 980 981 982 \
              985 986 987 988 989 990 991; do
        test "$(tail -1 "$root/315$id.bcm11/job.log")" = exit=0
    done
    for spec in 961:boundary 961:coverage 961:odd 961:turnover 965:results 975:contact \
                980:audit 990:audit 988:tx1 988:wall 991:multi;do
        cmp "${spec#*:}.tsv" "$root/315${spec%:*}.bcm11/${spec#*:}.tsv"
    done
    for id in 315993 315995 315999 316000 316001 316002 316003 316004 316005 316006 316007 316008 316009 316010;do
        test "$(tail -1 "$root/$id.bcm11/job.log")" = exit=0
    done
    python3 -B inventory.py |cmp - cpp.tsv
    python3 -B trace.py "$root/315999.bcm11" |cmp - trace.txt
    cmp guarded.tsv "$root/315993.bcm11/precision.tsv"
    cmp projected.tsv "$root/316000.bcm11/precision.tsv"
    cmp precision.tsv "$root/316001.bcm11/precision.tsv"
    cmp geometry.tsv "$root/315995.bcm11/geometry.tsv"
    cmp geometry.tsv "$root/316002.bcm11/geometry.tsv"
    cmp native.txt "$root/316002.bcm11/native.txt"
    grep -q '^late import ok' "$root/316002.bcm11/job.log"
    cmp imports.tsv "$root/316010.bcm11/imports.tsv"
    cmp fork-late.tsv "$root/315999.bcm11/fork.tsv"
    cmp audit.tsv "$root/316007.bcm11/audit.tsv"
    cmp contact.tsv "$root/316008.bcm11/contact.tsv"
    awk '/^test result: ok/{n+=$4}END{exit n!=545}' "$root/316003.bcm11/job.log"
    test "$(grep -c '^verified ' "$root/316005.bcm11/job.log")" = 23
    grep -q '^Verified 25 models' "$root/316004.bcm11/job.log"
    grep -q '^Verified 21 hybrid restart comparisons and 7 returns' "$root/316006.bcm11/job.log"
    cmp dense.txt "$root/315963.bcm11/rows"
    cmp growth.txt "$root/315967.bcm11/rows"
    cmp fork-before.tsv "$root/315978.bcm11/fork.tsv"
    cmp fork-overlap.tsv "$root/315981.bcm11/fork.tsv"
    cmp baseline.tsv "$root/315968.bcm11/precision.tsv"
    cmp guarded.tsv "$root/315982.bcm11/precision.tsv"
    cmp replay.txt "$root/315977.bcm11/replay.txt"
    (cd "$root/315977.bcm11"; sha256sum -c --quiet replay.txt)
    dir=../../tests/fixtures/long_anchor
    for step in 52558 69817 70743;do cmp "$dir/$step.rsdat" "$root/315977.bcm11/$step/before.rsdat";done
    cmp "$dir/9296.rsdat" "$root/315963.bcm11/207/9296-before.rsdat"
    cmp "$dir/17943.rsdat" "$root/315967.bcm11/253/17943-before.rsdat"
    cat "$root"/{315970,315971}.bcm11/loss.tsv |sort -u|cmp - loss.tsv
    cat "$root"/{315958,315959}.bcm11/observations.tsv |cmp - <(gzip -dc observations.tsv.gz)
    grep '^ring ' "$root/315961.bcm11/job.log"|cmp - rings.txt
    awk '/^test result: ok/{n+=$4}END{exit n!=544}' "$root/315985.bcm11/job.log"
    test "$(grep -c '^verified ' "$root/315986.bcm11/job.log")" = 23
    grep -q '^Verified 25 models' "$root/315987.bcm11/job.log"
    grep -q '^Verified 21 hybrid restart comparisons and 7 returns' "$root/315969.bcm11/job.log"
    python3 -B - "$root/315965.bcm11" "$tmp" <<'PY'
import sys,os
from pathlib import Path
import timing
source=Path(sys.argv[1]).resolve()
os.chdir(sys.argv[2])
timing.collect(source)
PY
    cmp phases.tsv "$tmp/phases.tsv"
fi
echo "9ba evidence verified"
