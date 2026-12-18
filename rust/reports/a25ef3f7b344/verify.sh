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
expected['planar','1','generated']=['0','0','0']
check(slow==expected,'supplemental C++ controls')
prefix=read('prefix.tsv','case step end',2)
check(prefix=={('soluble',i):['8'] for i in ('1','2')},'shortened C++ replays')
parallel=read('parallel.tsv','case mode step sha256',2)
modes=['serial','rayon1','rayon4','mpi','hybrid']
check(set(parallel)==set(product(models,modes)),'parallel coverage')
for m in models:
    digest=parallel[m,'serial'][1]
    check(re.fullmatch('[a-f0-9]{64}',digest) and all(parallel[m,t]==['1',digest] for t in modes),m)
diffs=read('rounding.tsv','sample file line column original generated',4)
check(set(diffs)=={
    ('two-fresh','final_coords.xyz','7','1'),
    ('two-fresh','final_coords.xyz','12','2'),
    ('soluble-2-generated','DATA/trajectory.xyz','72','1'),
    ('soluble-2-generated','DATA/trajectory.xyz','84','1'),
    ('soluble-2-generated','DATA/final_coords.xyz','12','1')
},'unexpected XYZ difference')
for key,values in diffs.items():
    a,b=map(Decimal,values)
    check(abs(a-b)<=Decimal('5e-9') and
          abs(round(a,6)-round(b,6))==Decimal('1e-6'),str(key))
check(len(Path('core.sha256').read_text().splitlines())==63,'core file count')
print('330 imports, 99 full and 2 shortened three-way C++ restarts, 165 mode comparisons')
print('One fresh case differs in printed XYZ. One standard C++ restart keeps the uninterrupted RNG.')
print('Supplemental planar step 1 shows the original orientation failure with a fresh Rust checkpoint.')
PY
case "${1:-}" in
    '') exit 0 ;;
    --local) ;;
    *) echo "usage: bash verify.sh [--local]" >&2;exit 2 ;;
esac
root=../../../target/pbs
cmp "$root/314879.bcm11/results.tsv" slow.tsv
test "$(tail -1 "$root/314879.bcm11/job.log")" = exit=1
grep -Fxq 'failed=0' "$root/314879.bcm11/job.log"
for job in {314865..314874} 314877 314878 314880 314881;do
    test "$(tail -1 "$root/$job.bcm11/job.log")" = exit=0
done
for job in 314865 {314867..314873} 314877 314880;do
    (cd "$root/$job.bcm11/source" && sha256sum --quiet --strict --check -) <core.sha256
done
test "$(awk '/^test result: ok\./{n+=$4}END{print n}' "$root/314865.bcm11/job.log")" = 503
test "$(wc -l <"$root/314867.bcm11/results.tsv")" = 76
test "$(wc -l <"$root/314868.bcm11/results.tsv")" = 22
grep -Fxq 'imports=200 failures=0' "$root/314869.bcm11/job.log"
grep -Fxq 'paired reloads=60 stock C++ rng differences=60' "$root/314869.bcm11/job.log"
grep -Fxq 'imports=480 failures=0' "$root/314870.bcm11/job.log"
grep -Fxq 'paired reloads=48' "$root/314870.bcm11/job.log"
cmp "$root/314873.bcm11/results.tsv" ../724e084b52be/imports.tsv
cmp "$root/314873.bcm11/paired" ../724e084b52be/paired.txt
d="$root/314877.bcm11"
cmp <(head -211 imports.tsv) "$d/results.tsv"
cmp <(sed -n '2,64p' paired.tsv) "$d/paired"
cmp <(tail -n +2 prefix.tsv) "$d/prefix"
cmp <(tail -n +2 rounding.tsv) "$d/differences"
cmp <(head -106 parallel.tsv) "$root/314878.bcm11/results.tsv"
orders="$root/314880.bcm11"
cmp <(tail -n +212 imports.tsv) <(tail -n +2 "$orders/results.tsv")
cmp <(tail -n +65 paired.tsv) "$orders/paired"
cmp <(tail -n +107 parallel.tsv) <(tail -n +2 "$root/314881.bcm11/results.tsv")
test ! -s "$orders/differences"
test ! -s "$orders/prefix"
cmp <(head -201 imports.tsv) "$root/314872.bcm11/results.tsv"
cmp <(sed -n '2,61p' paired.tsv) "$root/314872.bcm11/paired"
cmp <(head -101 parallel.tsv) "$root/314874.bcm11/results.tsv"
for name in implicit-capture capture near cycle;do
    job=312044
    lines=27,36
    if [[ $name == implicit-capture ]];then job=311635;lines=19,24;fi
    src="$root/$job.bcm11/$name"
    out=../../tests/fixtures/serial_implicit/$name
    cmp "$src/RESTARTS/restart1.dat" "$out-1.txt"
    cmp "$src/RESTARTS/rng_state1" "$out-1.bin"
    cmp "$src/RESTARTS/rng_state2" "$out-2.bin"
    sed -n "${lines}p" "$src/DATA/trajectory.xyz" | cmp - "$out-2.xyz.txt"
done
echo 'Verified retained jobs, core sources and stock fixtures.'
