#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export LC_ALL=C
sha256sum --strict --quiet --check SHA256SUMS
old=../cb130a4ac782
first=../8ba42fc05fab
bash "$old/verify.sh"
(cd "$first" && sha256sum --strict --quiet --check SHA256SUMS)
cmp "$old/validation.tsv" validation.tsv
cmp "$old/other.tsv" other.tsv
cmp "$first/downstream.tsv" downstream.tsv
cmp "$first/paired.txt" paired.txt
diff -u <(tail -n +2 continuation.tsv | cut -f1,2,5) <(tail -n +2 upgrades.tsv | cut -f1,2,4)
diff -u <(tail -n +2 continuation.tsv | cut -f1,2) <(tail -n +2 downstream.tsv | cut -f1,2)
diff -u <(cut -f1-3 "$old/continuation.tsv") <(cut -f1-3 continuation.tsv)
awk -F '\t' 'NR>1 && (length($3)!=64 || $3!~/^[a-f0-9]+$/) {exit 1} END{if(NR!=93)exit 1}' upgrades.tsv
awk -F '\t' 'NR>1 {a+=$6; c+=$3; h+=$4; x+=$5}
    END {if (NR!=93 || a!=253028 || c!=704 || h!=704 || x!=280)exit 1}' downstream.tsv
awk -F '\t' 'NR>1 && ($11!=1 || $9-$10>1e-12 || $10-$9>1e-12 || $8==$9) {exit 1}
    END{if(NR!=19)exit 1}' reference.tsv
awk -F '\t' 'NR>1{if($5>1e-12)exit 1; n+=$4} END{if(NR!=13 || n!=24976)exit 1}' contacts.tsv
awk -F '\t' 'NR>1 && $3{if ($4!=$3+1 || $5!=3)exit 1; n++}
    END{if(NR!=51 || n!=6)exit 1}' "$first/history.tsv"
test "$(wc -l <paired.txt)" -eq 48
while read -r flag seed step loop bonds;do
    if [[ $flag == flag ]];then continue;fi
    if ((step>0));then
        for i in "$((step-1))" "$step" "$loop";do grep -Fxq "$flag-$seed $i" paired.txt;done
    elif [[ $seed == 123 ]];then
        for i in 1 2 5;do grep -Fxq "$flag-$seed $i" paired.txt;done
    fi
done <"$first/history.tsv"
head -24 paired.txt | cmp - "$old/paired.txt"
echo "Verified archived evidence for b42a5d7a2e1c"
if [[ $# -eq 0 ]];then exit 0;fi
[[ $# -eq 1 && "$1" == --local ]]
report=$PWD
cd ../../../target/pbs
for job in 313531 313559 31356{0..9};do
    test "$(tail -1 "$job.bcm11/job.log")" = exit=0
done
test "$(grep 'test result:' 313559.bcm11/job.log | awk '{n+=$4}END{print n}')" -eq 482
grep -Fxq 'imports=480 failures=0' 313563.bcm11/job.log
grep -Fxq 'verified 18 serial imports through step 200' 313567.bcm11/job.log
cmp 313531.bcm11/history.tsv "$report/$first/history.tsv"
cmp 313563.bcm11/paired "$report/paired.txt"
cmp 313564.bcm11/results.tsv "$report/validation.tsv"
cmp 313565.bcm11/results.tsv "$report/other.tsv"
cmp 313566.bcm11/results.tsv "$report/continuation.tsv"
cmp 313567.bcm11/contacts.tsv "$report/contacts.tsv"
cmp 313567.bcm11/reference.tsv "$report/reference.tsv"
cmp 313568.bcm11/results.tsv "$report/upgrades.tsv"
cmp 313569.bcm11/results.tsv "$report/downstream.tsv"
cut -f1-9 "$report/reference.tsv" | cmp - 313568.bcm11/changes.tsv
cat 31356{0,1}.bcm11/*.tar.gz.sha256 | cmp - "$report/archives.sha256"
for job in 313560 313561;do
    (cd "$job.bcm11" && sha256sum --strict --check *.tar.gz.sha256)
    (cd "$job.bcm11"/unpack/* && sha256sum --strict --quiet --check SHA256SUMS)
    diff -qr "$job.bcm11"/unpack/*/src/rust/src 313559.bcm11/source/rust/src
done
for job in 313562 313563 313564 313565;do
    diff -qr "$job.bcm11/source/rust/src" 313559.bcm11/source/rust/src
done
diff -qr 313560.bcm11/chain 313561.bcm11/chain-mpi
cmp 313560.bcm11/unpack/*/bin/nerdss-rs 313561.bcm11/unpack/*/bin/nerdss-rs
echo "Verified local package contents, tested sources and outputs"
