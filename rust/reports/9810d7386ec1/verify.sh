#!/bin/bash
# Verify the small saved tables alone, or compare to cluster files as well.
set -euo pipefail
cd "$(dirname "$0")"
export LC_ALL=C
sha256sum --strict --quiet --check SHA256SUMS
awk -F '\t' '
    NR==1 {next}
    {
        if (NF!=7 || ($1!="box" && $1!="sphere") || ($2!=123 && $2!=1 && $2!=2)) exit 1
        if (seen[$1,$2]++ || $3!=($1=="box"?5001:10001)) exit 1
        for(i=3;i<=7;i++) if($i!~/^[0-9]+$/) exit 1
        if(!$5 || $4-$5!=$7 || $6<$7 || $6>($1=="box"?200:500)) exit 1
    }
    END {if(NR!=7) exit 1}
' samples.tsv
test "$(grep -c '^compared .* errors=0$' prefix.txt)" -eq 6
test "$(grep -c '^continue[0-9]* XYZ component differences ' prefix.txt)" -eq 60
test "$(grep -c '^rust XYZ component differences 0$' prefix.txt)" -eq 5
grep -Fxq 'rust XYZ component differences 2' prefix.txt
echo "Verified saved results for 9810d7386ec1"
if [[ $# -eq 0 ]];then exit 0;fi
[[ $# -eq 1 && "$1" == --local ]]
report=$PWD
cd ../../../target/pbs
for id in 313504 313505 313507 313508 313509 313510 313511 313512 313513 313514;do
    test "$(tail -1 "$id.bcm11/job.log")" = exit=0
done
test "$(grep 'test result:' 313507.bcm11/job.log | awk '{n+=$4}END{print n}')" -eq 475
grep -Fxq 'imports=200 failures=0' 313514.bcm11/job.log
grep -Fxq 'paired reloads=60 stock C++ rng differences=60' 313514.bcm11/job.log
grep -E '^(rust |continue[0-9]|compared )' 313511.bcm11/job.log | cmp - "$report/prefix.txt"
sha256sum --strict --quiet --check "$report/outputs.sha256"
for id in 313508 313509;do
    dir="$id.bcm11"
    for file in restart.rsdat restart.dat rng_state final_coords.xyz;do
        cmp "$dir/full123/$file" "$dir/last/$file"
    done
    for seed in 123 1 2;do
        for file in final_coords.xyz rng_state;do
            cmp "$dir/full$seed/$file" "$dir/resume$seed/$file"
        done
    done
done
for id in 313513 313512;do
    (cd "$id.bcm11" && sha256sum --strict --check *.tar.gz.sha256)
    (cd "$id.bcm11"/unpack/* && sha256sum --strict --quiet --check SHA256SUMS)
done
cat 31351{3,2}.bcm11/*.tar.gz.sha256 | cmp - "$report/archives.sha256"
diff -qr 313513.bcm11/surface 313512.bcm11/surface-mpi
cmp 313513.bcm11/unpack/*/bin/nerdss-rs 313512.bcm11/unpack/*/bin/nerdss-rs
echo "Verified local job outputs and packages"
