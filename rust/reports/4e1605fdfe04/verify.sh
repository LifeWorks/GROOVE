#!/bin/bash
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")"
sha256sum --check --quiet --strict SHA256SUMS
python3 - <<'PY'
from pathlib import Path
from itertools import product
from decimal import Decimal
import csv, re

def check(ok, message):
    if not ok:
        raise SystemExit(message)

def read(name, header, columns):
    with open(name, newline='') as f:
        reader=csv.reader(f, delimiter='\t')
        check(next(reader)==header.split(), name+' header')
        data={}
        for row in reader:
            key=tuple(row[:columns])
            check(len(row)==len(header.split()) and key not in data, name+str(row))
            data[key]=row[columns:]
        return data

rods=['implicit-'+name for name in 'free population pair paircycle mem memcycle capture escape'.split()]
models=rods+'large-free large-population population far near contact cycle capture escape two crowded soluble planar'.split()
models += [a+'-'+b for a,b in product(['none','A','B','AB'], ['capture','escape','paircycle'])]
imports=read('imports.tsv','case step exit',2)
check(imports=={(m,str(i)):['0'] for m in models for i in range(1,11)},'checkpoint matrix')
paired=read('paired.tsv','case step uninterrupted_rng',2)
special={'soluble':[5,8,9],'planar':[2,5,8]}
check(paired=={(m,str(i)):['1' if (m,i)==('near',2) else '0']
               for m in models for i in special.get(m,[1,2,5])},'C++ continuation coverage or RNG changes')
slow=read('slow.tsv','case step mode uninterrupted_rng trajectory_xyz final_xyz',3)
expected={(m,i,t):['0','1','1'] for m,i in [('soluble','1'),('soluble','2'),('planar','1')]
          for t in ('exported','generated')}
expected['soluble','2','generated']=['0','0','1']
check(slow==expected,'supplemental C++ controls')
prefix=read('prefix.tsv','case step end',2)
check(prefix=={('soluble',i):['8'] for i in ('1','2')},'shortened C++ replays')
parallel=read('parallel.tsv','case mode step sha256',2)
modes=['serial','rayon1','rayon4','mpi','hybrid']
check(set(parallel)==set(product(models,modes)),'parallel coverage')
for m in models:
    digest=parallel[m,'serial'][1]
    check(re.fullmatch('[a-f0-9]{64}',digest) and all(parallel[m,t]==['1',digest] for t in modes),m)
previous=read('../a25ef3f7b344/parallel.tsv','case mode step sha256',2)
check(previous.keys()==parallel.keys(),'old mode coverage')
changed={case for case,mode in parallel if parallel[case,mode]!=previous[case,mode]}
check(changed=={'escape','crowded','soluble'},'unexpected native digest changes')
diffs=read('rounding.tsv','sample file line column original generated',4)
xyz={('planar-2-generated','DATA/trajectory.xyz','91','1'),
    ('planar-2-generated','DATA/trajectory.xyz','103','1'),
    ('planar-2-generated','DATA/final_coords.xyz','7','1'),
    ('two-fresh','final_coords.xyz','7','1'),
    ('soluble-2-generated','DATA/trajectory.xyz','72','1'),
    ('soluble-2-generated','DATA/trajectory.xyz','84','1'),
    ('soluble-2-generated','DATA/final_coords.xyz','12','1')}
check(set(diffs)==xyz,'unexpected XYZ difference')
for key,values in diffs.items():
    a,b=map(Decimal,values)
    check(abs(a-b)<=Decimal('5e-9') and
          abs(round(a,6)-round(b,6))==Decimal('1e-6'),str(key))
check(len(Path('core.sha256').read_text().splitlines())==63,'core file count')
print('330 imports, 99 standard and 2 shortened three-way C++ restarts, 165 mode comparisons')
print('Three cases have known last-digit XYZ differences. One C++ restart keeps the uninterrupted RNG.')
print('Three additional full C++ continuations checked, including planar step 1.')
PY
case "${1:-}" in
    '') exit 0 ;;
    --local) ;;
    *) echo "usage: bash verify.sh [--local]" >&2;exit 2 ;;
esac
root=../../../target/pbs
for job in {314886..314892} 314894 314895 314898 {314900..314902};do
    test "$(tail -1 "$root/$job.bcm11/job.log")" = exit=0
done
for job in 314886 {314888..314895} 314901;do
    (cd "$root/$job.bcm11/source" && sha256sum --quiet --strict --check -) <core.sha256
done
test "$(awk '/^test result: ok\./{n+=$4}END{print n}' "$root/314886.bcm11/job.log")" = 504
test "$(wc -l <"$root/314888.bcm11/results.tsv")" = 76
test "$(wc -l <"$root/314889.bcm11/results.tsv")" = 22
grep -Fxq 'imports=200 failures=0' "$root/314890.bcm11/job.log"
grep -Fxq 'paired reloads=60 stock C++ rng differences=60' "$root/314890.bcm11/job.log"
grep -Fxq 'imports=480 failures=0' "$root/314891.bcm11/job.log"
grep -Fxq 'paired reloads=48' "$root/314891.bcm11/job.log"
cmp "$root/314894.bcm11/results.tsv" ../724e084b52be/imports.tsv
cmp "$root/314894.bcm11/paired" ../724e084b52be/paired.txt
d="$root/314901.bcm11"
orders="$root/314895.bcm11"
cmp imports.tsv <(cat "$d/results.tsv";tail -n +2 "$orders/results.tsv")
cmp <(tail -n +2 paired.tsv) <(cat "$d/paired" "$orders/paired")
cmp <(tail -n +2 prefix.tsv) "$d/prefix"
cmp <(tail -n +2 rounding.tsv) "$d/differences"
cmp parallel.tsv <(cat "$root/314902.bcm11/results.tsv";tail -n +2 "$root/314898.bcm11/results.tsv")
test ! -s "$orders/differences"
test ! -s "$orders/prefix"
for model in escape crowded soluble;do
    for file in final_coords.xyz rng_state;do
        cmp "$root/314878.bcm11/$model/full/$file" "$root/314902.bcm11/$model/full/$file"
    done
done
slow="$root/314900.bcm11"
cmp "$slow/results.tsv" slow.tsv
grep -Fxq 'imports=210 failures=1 paired=62' "$root/314893.bcm11/job.log"
grep -Fxq 'failed planar 2' "$root/314893.bcm11/job.log"
# The slow readers launched from the completed rows of the first
# matrix. Verify both files against the complete replay.
for key in soluble-1 soluble-2 planar-1;do
    path="$d/${key%-*}"
    n=${key##*-}
    for mode in original generated exported;do
        if [[ $mode == exported ]];then
            cmp "$path/$n/save/restart.dat" "$slow/$key/$mode/restart.dat"
            cmp "$path/$n/save/rng_state" "$slow/$key/$mode/rng_state"
        else
            src="$path/fresh"
            if [[ $mode == original ]];then src="$d/source/${key%-*}";fi
            cmp "$src/RESTARTS/restart$n.dat" "$slow/$key/$mode/restart.dat"
            cmp "$src/RESTARTS/rng_state$n" "$slow/$key/$mode/rng_state"
        fi
    done
done
(cd "$slow" && sha256sum --strict --quiet --check inputs.sha256)
for job in 314879 314900;do
    grep -q '^293ab45e813a8a521d83504d3f84af5e3a35c7285d66ea276ab95246a58a017b ' "$root/$job.bcm11/job.log"
done
for model in planar-1 soluble-1 soluble-2;do
    old="$root/314879.bcm11/$model/original/DATA"
    cmp "$old/trajectory.xyz" "$slow/$model/original/DATA/trajectory.xyz"
    cmp "$old/rng_state" "$slow/$model/original/DATA/rng_state"
done
for mode in exported generated;do
    cmp "$slow/planar-1/original/DATA/trajectory.xyz" "$slow/planar-1/$mode/DATA/trajectory.xyz"
    cmp "$slow/planar-1/original/DATA/final_coords.xyz" "$slow/planar-1/$mode/DATA/final_coords.xyz"
done
echo 'Verified retained jobs, core sources and stock controls.'
