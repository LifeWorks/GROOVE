#!/bin/bash
# Check small committed results offline. Optionally check the original PBS artifacts.
set -euo pipefail
cd "$(dirname "$0")"
export LC_ALL=C
sha256sum --strict --check --quiet SHA256SUMS
awk -F '\t' 'NR>1 && (NF!=3 || $3!="0") {exit 1} END {if(NR!=24) exit 1}' validation.tsv
awk -F '\t' '
  NR>1 {
    if (NF!=4 || $3!="0") exit 1
    if ($4~/^passed /) ok++
    else if ($4~/^blocked / && ($2=="rates" || $2=="conflicting-rates")) blocked++
  }
  END {if (NR!=69 || ok!=66 || blocked!=2) exit 1}
' other.tsv
for seed in 1 17 123 4096; do
    diff -u <(tail -n +2 validation.tsv | cut -f1) \
        <(awk -F '\t' -v s="$seed" '$2==s && $3=="0" {print $1}' continuation.tsv)
done
test "$(wc -l <continuation.tsv)" -eq 93
diff -u <(tail -n +2 continuation.tsv | cut -f1,2,5) <(tail -n +2 upgrades.tsv | cut -f1,2,4)
awk -F '\t' '
  NR>1 {if (NF!=4 || $2<0 || $2>108 || $2<$3-$4 || $2>$3+$4) exit 1}
  END {if (NR!=10 || $1!=19999999) exit 1}
' states.tsv
echo "Verified saved results for 01f1bfa170a1"
if [[ $# -eq 0 ]];then exit 0;fi
[[ $# -eq 1 && $1 == --local ]] || { echo 'usage: bash verify.sh [--local]' >&2;exit 2; }
report=$PWD
cd ../../..
git diff --exit-code 581e1d1 01f1bfa -- Cargo.toml Cargo.lock rust/Cargo.toml rust/mpi rust/src ':(exclude)rust/src/bin/nerdss-data'
cd target/pbs
grep -Fxq 'Testing git archive 01f1bfa170a1298fce0f91fd999b197da98ab822' 313488.bcm11/job.log
awk '/^test result:/ {if ($3!="ok." || $6!=0 || $8!=0 || $12!=0) exit 1; tests+=$4}
     END {if (tests!=473) exit 1}' 313488.bcm11/job.log
cmp 313481.bcm11/job.log "$report/solver.txt"
for id in 313478 313479 313481 313482 313483 313488 313490 313491 313492 313495 313496 313497;do
    test "$(tail -1 "$id.bcm11/job.log")" = exit=0
done
for id in 313497 313495 313496;do
    (cd "$id.bcm11" && sha256sum --strict --check *.tar.gz.sha256)
    (cd "$id.bcm11"/unpack/* && sha256sum --strict --check --quiet SHA256SUMS)
done
cat 313497.bcm11/*.tar.gz.sha256 313495.bcm11/*.tar.gz.sha256 | cmp - "$report/archives.sha256"
cmp 313478.bcm11/unpack/*/bin/nerdss-rs 313497.bcm11/unpack/*/bin/nerdss-rs
cmp 313492.bcm11/results.tsv "$report/validation.tsv"
diff -qr 313479.bcm11/plane-mpi 313490.bcm11/plane-mpi
diff -qr 313490.bcm11/plane-mpi 313495.bcm11/plane-mpi
diff -qr 313495.bcm11/plane-mpi 313496.bcm11/plane-mpi
cmp 313495.bcm11/*.tar.gz 313496.bcm11/*.tar.gz
cmp 313495.bcm11/package.pbs 313496.bcm11/package.pbs
cmp 313495.bcm11/package.pbs 313497.bcm11/package.pbs
cmp 313495.bcm11/rank-series.csv 313496.bcm11/rank-series.csv
cmp 313497.bcm11/unpack/*/bin/nerdss-rs 313495.bcm11/unpack/*/bin/nerdss-rs
cmp 313497.bcm11/unpack/*/bin/nerdss-data 313495.bcm11/unpack/*/bin/nerdss-data
(cd 313495.bcm11/unpack/*/bin && sha256sum --strict --check "$report/binaries.sha256")
(cd 313483.bcm11/full && sha256sum --strict --check "$report/states.sha256")
cmp 313483.bcm11/samples.tsv "$report/states.tsv"
cmp 313482.bcm11/results.tsv "$report/upgrades.tsv"
for table in validation continuation other;do
    cmp "313481.bcm11/$table.tsv" "$report/$table.tsv"
done
echo "Verified local packages, solver identity and simulation outputs"
