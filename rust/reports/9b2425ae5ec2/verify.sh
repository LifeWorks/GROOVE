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
imports=read('imports.tsv','model step exit',2)
check(imports=={(m,str(i)):['0'] for m in models for i in range(1,11)},'short controls')
check(sorted(Path('paired.txt').read_text().splitlines())==
      sorted(f'{m} {i}' for m in models for i in [1,2,5]),'three-way C++ controls')
parallel=read('parallel.tsv','case mode step sha256',2)
modes=['serial','rayon1','rayon4','mpi','hybrid']
starts={'intrinsic-ac':'1','intrinsic-cb':'1','macro-population':'6'}
check(set(parallel)==set(product(starts,modes)),'parallel coverage')
for m,step in starts.items():
    digest=parallel[m,'serial'][1]
    check(re.fullmatch('[a-f0-9]{64}',digest) and all(parallel[m,t]==[step,digest] for t in modes),m)

keys=list(product(['intrinsic','macro'],['1','17','123'],map(str,range(100,1001,100))))
for filename in ['initial.tsv','wall.tsv','long.tsv']:
    data=read(filename,'model seed step rng xyz counts pairs transitions import',3)
    check(set(data)==set(keys) and all(set(v)<=set('01') for v in data.values()),filename)
    check({k for k,v in data.items() if v[-1]=='0'}==
          ({('intrinsic','1','500')} if filename=='initial.tsv' else set()),filename+' imports')
    totals=[sum(int(x) for x in col) for col in zip(*data.values())]
    print(filename,dict(zip('rng xyz counts pairs transitions import'.split(),totals)))
    if filename!='long.tsv':
        check(totals[:5]==[6 if filename=='initial.tsv' else 42]*5,filename+' baseline')
    else:
        different={('intrinsic','17',str(i)) for i in (400,600,900)}
        check(totals==[60,57,60,60,60,60] and {k for k,v in data.items() if v[1]=='0'}==different,
              'unexpected long-run difference')
frames=read('frames.tsv','model seed frames rows different max_nm',2)
check(set(frames)=={k[:2] for k in keys},'missing frame series')
for (label,seed),(steps,rows,different,maximum) in frames.items():
    expected={('intrinsic','17'):368,('intrinsic','123'):3}.get((label,seed),0)
    size={'intrinsic':999,'macro':300}[label]
    check(int(steps)==1001 and int(rows)==size*3*1001 and int(different)==expected
          and 0<=float(maximum)<=2e-6 and bool(expected)==bool(float(maximum)),label+seed)
print('6006 frames, 11702691 XYZ rows, 371 differing rows within 2e-6 nm')
print('100 imports, 30 three-way C++ comparisons and 15 execution-mode rows checked')
PY
case "${1:-}" in
    '') exit 0 ;;
    --local) ;;
    *) echo "usage: bash verify.sh [--local]" >&2;exit 2 ;;
esac
root=../../../target/pbs
for job in 314273 314277 314278 314279 314292 314298 314306 314307 314308 314310 314319 314329 314330 314331 314334 314332 314333 314316 314335 314337 314338 314339 314340 314341 314342;do
    test "$(tail -1 "$root/$job.bcm11/job.log")" = exit=0
done
# The initial run stopped at the final assertion after logging the rejected split.
test "$(tail -1 "$root/314289.bcm11/job.log")" = exit=1
for pair in 314289:initial 314298:wall 314329:long 314330:imports 314335:parallel;do
    cmp "$root/${pair%:*}.bcm11/results.tsv" "${pair#*:}.tsv"
done
cmp "$root/314310.bcm11/results.tsv" wall.tsv
cmp "$root/314330.bcm11/paired" paired.txt
cmp <(cat "$root"/3143{37,38,39,40,41,42}.bcm11/frames.tsv) <(tail -n +2 frames.tsv)
test "$(awk '/^test result: ok\./{n+=$4}END{print n}' "$root/314331.bcm11/job.log")" = 496
cmp "$root/314279.bcm11/results.tsv" ../862475ae9e0a/growth.tsv
for job in 314329 314330 314332 314333;do
    dir="$root/$job.bcm11"
    cmp core.sha256 <(grep -F '  ./rust/src/' "$dir/manifest.sha256")
    (cd "$dir/source" && sha256sum --quiet --strict --check -) <core.sha256
done
for name in ac cb;do
    src="$root/314273.bcm11/intrinsic-$name"
    base="../../tests/fixtures/serial_assembly/$name"
    cmp "$src/input.txt" "$base-start.txt"
    cmp "$src/RESTARTS/restart1.dat" "$base-1.txt"
    cmp "$src/RESTARTS/rng_state1" "$base-1.bin"
    cmp "$src/RESTARTS/rng_state2" "$base-next.bin"
    sed -n '25,33p' "$src/DATA/trajectory.xyz" | cmp - "$base-next.txt"
done
echo "retained PBS jobs, archived core sources and original fixtures checked"
