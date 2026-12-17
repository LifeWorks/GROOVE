#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export LC_ALL=C
sha256sum --strict --quiet --check SHA256SUMS
old=../b42a5d7a2e1c
bash "$old/verify.sh"
for file in validation.tsv other.tsv paired.txt downstream.tsv;do cmp "$file" "$old/$file";done
diff -u <(cut -f1-3,5 "$old/continuation.tsv") <(cut -f1-3,5 continuation.tsv)
diff -u <(tail -n +2 continuation.tsv | cut -f1,2,5) <(tail -n +2 upgrades.tsv | cut -f1,2,4)
awk -F '\t' 'NR>1 && (length($3)!=64 || $3!~/^[a-f0-9]+$/) {exit 1} END{if(NR!=93)exit 1}' upgrades.tsv
for file in baseline.tsv release-fix.tsv comparison.tsv;do
    diff -u <(cut -f1-3 "$file") <(cut -f1-3 comparison.tsv)
done
awk 'NR>1{n+=$9} END{if(n!=38)exit 1}' baseline.tsv
awk 'NR>1{n+=$9} END{if(n!=57)exit 1}' release-fix.tsv
awk 'NR>1{if($6 || $7 || $8>1e-12 || !$9 || !$10 || !$11 || seen[$1,$2,$3]++)exit 1; n+=$5}
    END{if(NR!=61 || n!=65611)exit 1}' comparison.tsv
awk 'NR>1 && $8>1e-6{exit 1}' rounding.tsv
echo 'Verified archived assembly comparisons for 96f29ffdd333'
if [[ $# -eq 0 ]];then exit 0;fi
[[ $# -eq 1 && "$1" == --local ]]
report=$PWD
cd ../../../target/pbs
for job in 313572 313574 313575 313577 313578 313580 31358{3..9} 31359{0..5};do
    test "$(tail -1 "$job.bcm11/job.log")" = exit=0
done
test "$(grep 'test result:' 313583.bcm11/job.log | awk '{n+=$4}END{print n}')" -eq 486
grep -Fxq 'imports=480 failures=0' 313587.bcm11/job.log
grep -Fxq 'frames 60 rng 60 counters 60 xyz 60 weights 60' 313590.bcm11/job.log
cmp 313572.bcm11/results.tsv "$report/baseline.tsv"
cmp 313578.bcm11/results.tsv "$report/release-fix.tsv"
cmp 313580.bcm11/results.tsv "$report/comparison.tsv"
cmp 313587.bcm11/paired "$report/paired.txt"
cmp 313588.bcm11/results.tsv "$report/validation.tsv"
cmp 313589.bcm11/results.tsv "$report/other.tsv"
cmp 313590.bcm11/results.tsv "$report/comparison.tsv"
cmp 313592.bcm11/results.tsv "$report/continuation.tsv"
cmp 313593.bcm11/results.tsv "$report/upgrades.tsv"
cmp 313594.bcm11/results.tsv "$report/downstream.tsv"
cmp 313595.bcm11/rounding.tsv "$report/rounding.tsv"
cat 31358{4,5}.bcm11/*.tar.gz.sha256 | cmp - "$report/archives.sha256"
for job in 313584 313585;do
    (cd "$job.bcm11" && sha256sum --strict --check *.tar.gz.sha256)
    (cd "$job.bcm11"/unpack/* && sha256sum --strict --quiet --check SHA256SUMS)
    diff -qr "$job.bcm11"/unpack/*/src/rust/src 313583.bcm11/source/rust/src
done
for job in 313586 313587 313588 313589 313590;do
    diff -qr "$job.bcm11/source/rust/src" 313583.bcm11/source/rust/src
done
diff -qr 313584.bcm11/chain 313585.bcm11/chain-mpi
cmp 313584.bcm11/unpack/*/bin/nerdss-rs 313585.bcm11/unpack/*/bin/nerdss-rs
echo 'Verified local package contents, tested sources and outputs'
