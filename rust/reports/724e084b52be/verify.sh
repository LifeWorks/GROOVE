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
shared=['shared-'+case for case in ['ab','ac','both','population']]
models.extend(shared)
imports=read('imports.tsv','model step exit',2)
check(imports=={(m,str(i)):['0'] for m in models for i in range(1,11)},'short controls')
check(sorted(Path('paired.txt').read_text().splitlines())==
      sorted(f'{m} {i}' for m in models for i in [1,2,5]),'three-way C++ controls')
parallel=read('parallel.tsv','case mode step sha256',2)
modes=['serial','rayon1','rayon4','mpi','hybrid']
starts={'intrinsic-ac':'1','intrinsic-cb':'1','macro-population':'6'}
starts.update({'conditional-'+case:'1' for case in ['gated','join','population']})
starts.update({name:'1' for name in shared})
check(set(parallel)==set(product(starts,modes)),'parallel coverage')
windows=read('windows.tsv','case mode step sha256',2)
early={'shared-17':'200','shared-123':'400'}
check(set(windows)==set(product(early,modes)),'long replay coverage')
parallel.update(windows)
starts.update(early)
for m,step in starts.items():
    digest=parallel[m,'serial'][1]
    check(re.fullmatch('[a-f0-9]{64}',digest) and all(parallel[m,t]==[step,digest] for t in modes),m)

seeds=['1','17','123']
keys=product(['intrinsic','macro','conditional','shared'],seeds,map(str,range(100,1001,100)))
data=read('long.tsv','model seed step rng xyz counts pairs transitions import',3)
expected={k:['1']*6 for k in keys}
for step in ('400','600','900'):
    expected['intrinsic','17',step][1]='0'
check(data==expected,'long-run sample coverage or results changed')
for seed,first in [('17',300),('123',500)]:
    for i in range(first,1001,100):
        expected['shared',seed,str(i)]=['0']*5+['1']
check(read('initial.tsv','model seed step rng xyz counts pairs transitions import',3)==expected,
      'original divergence windows changed')
frames=read('frames.tsv','model seed frames rows different max_nm',2)
check(frames=={('shared',seed):['1001','900900','0','0'] for seed in seeds},'dense comparison')
print('200 imports, 60 three-way C++ restarts, 50 short and 10 longer execution-mode comparisons')
print('120 samples, 117 exact XYZ matches, 3 known control differences and 14 corrected samples')
print('All 3003 shared-site frames and 2702700 printed XYZ rows agree')
PY
case "${1:-}" in
    '') exit 0 ;;
    --local) ;;
    *) echo "usage: bash verify.sh [--local]" >&2;exit 2 ;;
esac
root=../../../target/pbs
for job in {314811..314822} {314842..314856};do
    test "$(tail -1 "$root/$job.bcm11/job.log")" = exit=0
done
for pair in 314823:217 314824:410;do
    log="$root/${pair%:*}.bcm11/job.log"
    test "$(tail -1 "$log")" = exit=1
    grep -Fq "first geometric difference or counter change ${pair#*:} slots" "$log"
done
for pair in 314812:imports 314813:initial 314842:imports 314843:long 314851:parallel 314856:windows;do
    cmp "$root/${pair%:*}.bcm11/results.tsv" "${pair#*:}.tsv"
done
for job in 314812 314842;do cmp "$root/$job.bcm11/paired" paired.txt;done
cmp <(cat "$root"/31485{3,4,5}.bcm11/frames.tsv) <(tail -n +2 frames.tsv)
cmp <(head -91 long.tsv) ../43bc84b50f71/long.tsv
cmp "$root/314852.bcm11/results.tsv" ../862475ae9e0a/growth.tsv
test "$(awk '/^test result: ok\./{n+=$4}END{print n}' "$root/314844.bcm11/job.log")" = 501
for job in 314844 314846 314847 314850 314852;do
    (cd "$root/$job.bcm11/source" && sha256sum --quiet --strict --check -) <core.sha256
done
# The first two builds started before the new unit tests were added.
for job in 314842 314843;do
    dir="$root/$job.bcm11"
    (cd "$dir/source" && sha256sum --quiet --strict --check ../manifest.sha256)
    grep -v '  ./rust/src/assembly.rs$' core.sha256 |
        (cd "$dir/source" && sha256sum --quiet --strict --check -)
    python3 - "$root/314844.bcm11/source/rust/src/assembly.rs" "$dir/source/rust/src/assembly.rs" <<'PY'
from pathlib import Path
import sys
final,early=(Path(p).read_bytes() for p in sys.argv[1:])
start=final.index(b'    fn competing_model()')
stop=final.index(b'    #[test]\n    fn only_a_current_split_can_explain',start)
if final[:start]+final[stop:]!=early:
    raise SystemExit('unexpected solver change outside the new test block')
PY
done
for name in shared-ab shared-both;do
    src="$root/314811.bcm11/$name"
    base=../../tests/fixtures/serial_assembly/$name
    cmp "$src/RESTARTS/restart1.dat" "$base-1.txt"
    cmp "$src/RESTARTS/rng_state1" "$base-1.bin"
    cmp "$src/RESTARTS/rng_state2" "$base-next.bin"
    sed -n '25,33p' "$src/DATA/trajectory.xyz" | cmp - "$base-next.txt"
done
echo "retained PBS jobs, archived core sources and original fixtures checked"
