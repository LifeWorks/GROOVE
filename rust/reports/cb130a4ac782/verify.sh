#!/bin/bash
# Check retained upgrade evidence against the earlier verification report.
set -euo pipefail
cd "$(dirname "$0")"
export LC_ALL=C
sha256sum --strict --quiet --check SHA256SUMS
old=../01f1bfa170a1
bash "$old/verify.sh"
cmp validation.tsv "$old/validation.tsv"
cmp other.tsv "$old/other.tsv"
diff -u <(cut -f1-3,5 continuation.tsv) <(cut -f1-3,5 "$old/continuation.tsv")
diff -u <(tail -n +2 continuation.tsv | cut -f1,2,5) <(tail -n +2 upgrades.tsv | cut -f1,2,4)
awk -F '\t' 'NR>1 && (length($3)!=64 || $3!~/^[a-f0-9]+$/) {exit 1} END{if(NR!=93)exit 1}' upgrades.tsv
for kind in hexamer homoTrimer;do
    for name in free contact cycle population;do
        for step in 1 2 5;do grep -Fxq "$kind-$name $step" paired.txt;done
    done
done
test "$(wc -l <paired.txt)" -eq 24
echo "Verified saved results for cb130a4ac782"
if [[ $# -eq 0 ]];then exit 0;fi
[[ $# -eq 1 && "$1" == --local ]]
report=$PWD
cd ../../../target/pbs
for job in 313518 313519 313520 313521 313522 313524 313525 313526 313528 313529;do
    test "$(tail -1 "$job.bcm11/job.log")" = exit=0
done
test "$(grep 'test result:' 313521.bcm11/job.log|awk '{n+=$4}END{print n}')" -eq 478
grep -Fxq 'imports=80 failures=0' 313519.bcm11/job.log
grep -Fxq 'imports=200 failures=0' 313520.bcm11/job.log
cmp 313519.bcm11/paired "$report/paired.txt"
cmp 313522.bcm11/results.tsv "$report/validation.tsv"
cmp 313526.bcm11/results.tsv "$report/other.tsv"
cmp 313528.bcm11/results.tsv "$report/continuation.tsv"
cmp 313529.bcm11/results.tsv "$report/upgrades.tsv"
cat 31352{4,5}.bcm11/*.tar.gz.sha256 | cmp - "$report/archives.sha256"
for job in 313524 313525;do
    (cd "$job.bcm11" && sha256sum --strict --check *.tar.gz.sha256)
    (cd "$job.bcm11"/unpack/* && sha256sum --strict --quiet --check SHA256SUMS)
    diff -qr "$job.bcm11"/unpack/*/src/rust/src 313521.bcm11/source/rust/src
done
for job in 313518 313519 313520 313522 313526;do
    diff -qr "$job.bcm11/source/rust/src" 313521.bcm11/source/rust/src
done
diff -qr 313524.bcm11/assembly 313525.bcm11/assembly-mpi
cmp 313524.bcm11/unpack/*/bin/nerdss-rs 313525.bcm11/unpack/*/bin/nerdss-rs
echo "Verified local package contents, tested sources and outputs"
