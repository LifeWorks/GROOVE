#!/bin/bash
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")"
sha256sum --strict --quiet --check SHA256SUMS
for dir in threads[0-9]*;do python3 -B check_threads.py "$dir" "${dir#threads}";done
awk -F '\t' 'NR>1{
    if ($2!=1 && $2!=2 && $2!=4 || length($4)!=64 || seen[$1,$2]++)exit 1
    if ($1 in digest && digest[$1]!=$4)exit 1
    digest[$1]=$4
} END{if(NR!=76 || length(digest)!=25)exit 1}' rayon.tsv
awk -F '\t' 'FNR==1{next} {
    if ($2*$3!=4 || length($4)!=64 || seen[FILENAME,$1,$2]++)exit 1
    if ($1 in digest && digest[$1]!=$4)exit 1
    digest[$1]=$4
    if(FILENAME=="nodes.tsv" && ($2!=2 || !seen["hybrid.tsv",$1,$2]))exit 1
    n[FILENAME]++
} END{if(n["hybrid.tsv"]!=21 || n["nodes.tsv"]!=3 || length(digest)!=7)exit 1}' hybrid.tsv nodes.tsv
awk -F '\t' 'NR>1{
    if ($2*$3!=4 || $4<=0 || length($5)!=64 || seen[$1,$2]++)exit 1
    if(NR==2)d=$5
    if(d!=$5)exit 1
}END{if(NR!=10)exit 1}' hybrid-scale.tsv
diff -u <(cut -f1-3,5 ../862475ae9e0a/continuation.tsv) <(cut -f1-3,5 continuation.tsv)
cmp ../862475ae9e0a/upgrades.tsv upgrades.tsv
echo 'Verified archived parallel and serial checkpoint comparisons'
if [[ $# -eq 0 ]];then exit 0;fi
[[ $# -eq 1 && "$1" == --local ]]
report=$PWD
cd ../../../target/pbs
for job in 31364{5..9} 31365{0..3} 31365{5..9} 31366{0..2} 31366{4..9};do
    test "$(tail -1 "$job.bcm11/job.log")" = exit=0
done
for job in 313648 313657;do
    test "$(grep 'test result:' "$job.bcm11/job.log"|awk '{n+=$4}END{print n}')" -eq 491
done
for job in 313645 313647 313659;do cmp "$job.bcm11/results.tsv" "$report/rayon.tsv";done
for job in 313655 313656 313658 313659 313660;do
    diff -qr "$job.bcm11/source/rust/src" 313657.bcm11/source/rust/src
done
for job in 313665 313666 313667;do
    (cd "$job.bcm11" && sha256sum --strict --check *.tar.gz.sha256)
    (cd "$job.bcm11"/unpack/* && sha256sum --strict --quiet --check SHA256SUMS)
done
diff -qr 313667.bcm11/unpack/*/rust/src 313657.bcm11/source/rust/src
for runner in mpi rayon hybrid;do
    diff -qr 313667.bcm11/unpack/*/rust/$runner/src 313660.bcm11/source/rust/$runner/src
done
cat 31366{5,6,7}.bcm11/*.tar.gz.sha256 | cmp - "$report/archives.sha256"
cmp 313651.bcm11/results.tsv 313656.bcm11/results.tsv
cmp 313652.bcm11/results.tsv "$report/../862475ae9e0a/comparison.tsv"
cmp 313660.bcm11/results.tsv "$report/hybrid.tsv"
cmp 313662.bcm11/results.tsv "$report/nodes.tsv"
cmp 313664.bcm11/results.tsv "$report/hybrid-scale.tsv"
cmp 313668.bcm11/results.tsv "$report/continuation.tsv"
cmp 313669.bcm11/results.tsv "$report/../862475ae9e0a/growth.tsv"
cmp 313670.bcm11/results.tsv "$report/upgrades.tsv"
cmp 313671.bcm11/results.tsv "$report/../862475ae9e0a/downstream.tsv"
for job in 313670 313671;do test "$(tail -1 "$job.bcm11/job.log")" = exit=0;done
for spec in 16:313661:313673 32:313663:313675 64:313654:313674;do
    IFS=: read -r width run check <<<"$spec"
    for job in "$run" "$check";do test "$(tail -1 "$job.bcm11/job.log")" = exit=0;done
    (cd "$check.bcm11" && sha256sum --strict --quiet --check SHA256SUMS)
    diff -qr "$check.bcm11/threads$width" "$report/threads$width"
    for file in "$report/threads$width/"*;do cmp "$file" "$run.bcm11/${file##*/}";done
done
echo 'Verified local package manifests and PBS outputs'
