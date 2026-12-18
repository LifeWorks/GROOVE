#!/bin/bash
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")"
sha256sum --check --quiet --strict SHA256SUMS
python3 - <<'PY'
from pathlib import Path
from itertools import product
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

models=[a+'-'+b for a,b in product(['intrinsic','macro'],['free','contact','cycle','population'])]
models.extend(['intrinsic-ac','intrinsic-cb'])
models.extend('conditional-'+case for case in ['free','contact','cycle','population','gated','join'])
imports=read('imports.tsv','model step exit',2)
check(imports=={(m,str(i)):['0'] for m in models for i in range(1,11)},'short controls')
check(sorted(Path('paired.txt').read_text().splitlines())==
      sorted(f'{m} {i}' for m in models for i in [1,2,5]),'three-way C++ controls')
parallel=read('parallel.tsv','case mode step sha256',2)
modes=['serial','rayon1','rayon4','mpi','hybrid']
starts={'intrinsic-ac':'1','intrinsic-cb':'1','macro-population':'6'}
starts.update({'conditional-'+case:'1' for case in ['gated','join','population']})
check(set(parallel)==set(product(starts,modes)),'parallel coverage')
for m,step in starts.items():
    digest=parallel[m,'serial'][1]
    check(re.fullmatch('[a-f0-9]{64}',digest) and all(parallel[m,t]==[step,digest] for t in modes),m)

seeds=['1','17','123']
keys=product(['intrinsic','macro','conditional'],seeds,map(str,range(100,1001,100)))
data=read('long.tsv','model seed step rng xyz counts pairs transitions import',3)
expected={k:['1']*6 for k in keys}
for step in ('400','600','900'):
    expected['intrinsic','17',step][1]='0'
check(data==expected,'long-run sample coverage or results changed')
frames=read('frames.tsv','model seed frames rows different max_nm',2)
check(set(frames)==set(product(['conditional'],seeds)),'missing frame series')
for key,row in frames.items():
    check(row[:3]==['1001','900900','1'] and 0<float(row[3])<=2e-6,str(key))
print('160 imports, 48 three-way C++ comparisons and 30 execution-mode rows checked')
print('90 samples, 87 exact XYZ matches and 3 known control differences')
print('3003 conditional frames, 2702700 XYZ rows, 3 differing rows within 2e-6 nm')
PY
case "${1:-}" in
    '') exit 0 ;;
    --local) ;;
    *) echo "usage: bash verify.sh [--local]" >&2;exit 2 ;;
esac
root=../../../target/pbs
for job in {314431..314440} {314442..314444};do
    test "$(tail -1 "$root/$job.bcm11/job.log")" = exit=0
done
for pair in 314432:imports 314433:long 314440:parallel;do
    cmp "$root/${pair%:*}.bcm11/results.tsv" "${pair#*:}.tsv"
done
cmp "$root/314432.bcm11/paired" paired.txt
cmp <(cat "$root"/31444{2,3,4}.bcm11/frames.tsv) <(tail -n +2 frames.tsv)
cmp <(head -61 long.tsv) ../9b2425ae5ec2/long.tsv
test "$(awk '/^test result: ok\./{n+=$4}END{print n}' "$root/314434.bcm11/job.log")" = 498
for job in 314432 314433 314436 314437;do
    dir="$root/$job.bcm11"
    cmp core.sha256 <(grep -F '  ./rust/src/' "$dir/manifest.sha256")
    (cd "$dir/source" && sha256sum --quiet --strict --check -) <core.sha256
done
(cd "$root/314434.bcm11/source" && sha256sum --quiet --strict --check -) <core.sha256
src="$root/314431.bcm11/conditional-join"
base=../../tests/fixtures/serial_assembly/conditional
cmp "$src/RESTARTS/restart1.dat" "$base-1.txt"
cmp "$src/RESTARTS/rng_state1" "$base-1.bin"
cmp "$src/RESTARTS/rng_state2" "$base-next.bin"
sed -n '25,33p' "$src/DATA/trajectory.xyz" | cmp - "$base-next.txt"
echo "retained PBS jobs, archived core sources and original fixtures checked"
