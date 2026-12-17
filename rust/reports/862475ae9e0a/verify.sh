#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export LC_ALL=C
sha256sum --strict --quiet --check SHA256SUMS
old=../96f29ffdd333
for f in validation.tsv other.tsv paired.txt upgrades.tsv downstream.tsv;do cmp "$old/$f" "$f";done
diff -u <(cut -f1-3,5 "$old/continuation.tsv") <(cut -f1-3,5 continuation.tsv)
diff -u <(cut -f1-5 baseline.tsv) <(cut -f1-5 growth.tsv)
diff -u <(cut -f1,2 growth.tsv) <(cut -f1,2 exchange.tsv)
awk 'NR>1{n+=$10} END{if(n!=70) exit 1}' baseline.tsv
awk 'NR>1{
    if($7 || !$10 || !$11 || !$12 || $2!=++steps[$1] || $9>1.03e-10)exit 1
    if($3>m)m=$3
    if($2==200){joins+=$4;breaks+=$5}
    n+=$6;errors+=$8
} END{if(NR!=601 || n!=42856 || errors!=79 || m!=6 || joins!=78 || breaks!=275)exit 1}' growth.tsv
awk 'NR>1 && ($3!="ok" || $4!="ok" || $5!="ok" || $6!="ok" || $7!=1){exit 1}' exchange.tsv
awk 'NR>1 && ($10>1e-12 || ($7-$8)^2<=1e-24 || ($8-$9)^2>1e-24){exit 1} END{if(NR!=80)exit 1}' precision.tsv
awk 'NR>1{if($6 || $7 || $8>1e-12 || !$9 || !$10 || !$11)exit 1; n+=$5}
    END{if(NR!=61 || n!=65613)exit 1}' comparison.tsv
echo 'Verified serial controls for 862475ae9e0a including 79 C++ weight discrepancies'
if [[ $# -eq 0 ]];then exit 0;fi
[[ $# -eq 1 && "$1" == --local ]]
report=$PWD
cd ../../../target/pbs
for job in 313596 313604 31362{7,8,9} 31363{0..9} 31364{0..2};do
    test "$(tail -1 "$job.bcm11/job.log")" = exit=0
done
test "$(grep 'test result:' 313630.bcm11/job.log | awk '{n+=$4}END{print n}')" -eq 489
grep -Fxq 'imports=480 failures=0' 313635.bcm11/job.log
grep -Fxq 'Offline serial build and native continuation passed' 313633.bcm11/job.log
for row in 596:baseline 627:growth 628:precision 629:exchange 634:comparison 637:validation 638:other 639:continuation 640:growth 641:upgrades 642:downstream;do
    cmp "313${row%:*}.bcm11/results.tsv" "$report/${row#*:}.tsv"
done
cmp 313635.bcm11/paired "$report/paired.txt"
cat 31363{1,6}.bcm11/*.tar.gz.sha256 | cmp - "$report/archives.sha256"
for job in 313631 313636;do
    (cd "$job.bcm11" && sha256sum --strict --check *.tar.gz.sha256)
    (cd "$job.bcm11"/unpack/* && sha256sum --strict --quiet --check SHA256SUMS)
    diff -qr "$job.bcm11"/unpack/*/src/rust/src 313630.bcm11/source/rust/src
done
for job in 313627 313632 313633 313634 313635 313637 313638;do
    diff -qr "$job.bcm11/source/rust/src" 313630.bcm11/source/rust/src
done
diff -qr 313631.bcm11/chain 313636.bcm11/chain-mpi
cmp 313631.bcm11/unpack/*/bin/nerdss-rs 313636.bcm11/unpack/*/bin/nerdss-rs
echo 'Verified local sources, packages and PBS outputs'
