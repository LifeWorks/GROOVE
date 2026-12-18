#!/bin/bash
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")"
root=../../../target/pbs
matrix() {
    local kind=$1 source file
    case "$kind" in
        imports) source=results.tsv;printf 'family\tcase\tstep\texit\n' ;;
        paired) source=paired;printf 'family\tcase\tstep\tuninterrupted_rng\n' ;;
        rounding) source=differences;printf 'family\tsample\tfile\tline\tcolumn\toriginal\tgenerated\n' ;;
        parallel) source=results.tsv;printf 'family\tcase\tmode\tstep\tsha256\n' ;;
    esac
    for family in network axial;do
        if [[ $family == network ]];then
            file=314917
            if [[ $kind == parallel ]];then file=314929;fi
        else
            file=314918
            if [[ $kind == parallel ]];then file=314930;fi
        fi
        awk -v f="$family" -v header="$source" 'NR>1 || header!="results.tsv" {print f "\t" $0}' "$root/$file.bcm11/$source"
    done
}
sha256sum --check --quiet --strict SHA256SUMS
python3 - <<'PY'
from pathlib import Path
from decimal import Decimal
import csv
import re


def check(ok, message):
    if not ok:
        raise SystemExit(message)


def read(name, header, columns):
    with open(name, newline='') as f:
        reader = csv.reader(f, delimiter='\t')
        check(next(reader) == header.split(), name + ' header')
        data = {}
        for row in reader:
            key = tuple(row[:columns])
            check(len(row) == len(header.split()) and key not in data, name + str(row))
            data[key] = row[columns:]
        return data


network = """carry chain closure separate gated near near_self far self_bound self_cycle
cross_bound cross_cycle capture loop indirect20 indirect30 indirect40 population alternate""".split()
axial = """shared shared_escape anchor_bound anchor_cycle bridge_bound bridge_cycle
carry1 carry2 carry4 escape far near population""".split()
axial += [f'probe{a}_{b}' for a in range(5) for b in (1, 2, 4)]
models = [('network', m) for m in network] + [('axial', m) for m in axial]
imports = read('imports.tsv', 'family case step exit', 3)
check(imports == {(f, m, str(i)): ['0'] for f, m in models for i in range(1, 11)}, 'imports')
paired = read('paired.tsv', 'family case step uninterrupted_rng', 3)
special = {'carry': [1, 5, 6], 'chain': [1, 2, 3], 'closure': [1, 2, 3]}
check(set(paired) == {(f, m, str(i)) for f, m in models for i in special.get(m, [1, 2, 5])},
      'three-way stock reader coverage')
check(all(v in (['1'], ['0']) for v in paired.values()), 'invalid RNG comparison')
matched = sum(v == ['1'] for v in paired.values())
check(matched == 8, 'unexpected number of stock RNG matches')
frames = read('frames.tsv', 'family case step frames rng stock_rng', 3)
check(frames == {key: [str(11-int(key[2])), str(10-int(key[2])),
                       str(10-int(key[2])) if key in paired else '0'] for key in imports},
      'per-update coverage')
carry = read('carry.tsv', 'case start mode step original_y resumed_y', 4)
check(set(carry) == {('carry', str(i), m, '8') for i in range(2, 6)
                     for m in ('direct', 'native', 'round')}, 'resumed rounding cases')
for key, values in carry.items():
    a, b = map(Decimal, values)
    check(abs(a-b) <= Decimal('4e-10') and f'{a:.6f}' == '-9.052687' and f'{b:.6f}' == '-9.052688'
          and values == carry['carry', key[1], 'direct', '8'], str(key))
modes = ['serial', 'rayon1', 'rayon4', 'mpi', 'hybrid']
parallel = read('parallel.tsv', 'family case mode step sha256', 3)
check(set(parallel) == {(f, m, mode) for f, m in models for mode in modes}, 'mode coverage')
for f, m in models:
    digest = parallel[f, m, 'serial'][1]
    check(re.fullmatch('[a-f0-9]{64}', digest) and
          all(parallel[f, m, t] == ['1', digest] for t in modes), f + '/' + m)
diffs = read('rounding.tsv', 'family sample file line column original generated', 5)
check(len(diffs) == 32, 'rounding count')
reloads = set()
for (family, sample, file, line, col), values in diffs.items():
    if sample.endswith('-generated'):
        name, step, _ = sample.split('-')
        check((family, name, step) in paired and file in ('DATA/trajectory.xyz', 'DATA/final_coords.xyz'), sample)
        reloads.add((family, sample))
    else:
        check(sample.endswith('-fresh') and (family, sample[:-6]) in models and
              file in ('trajectory.xyz', 'final_coords.xyz'), sample)
    a, b = map(Decimal, values)
    check(abs(a-b) <= Decimal('1e-8') and abs(round(a, 6)-round(b, 6)) == Decimal('1e-6')
          and int(line) > 2 and col in '123', sample)
check(len(reloads) == 16, 'stock restart rounding cases')
check(len(Path('core.sha256').read_text().splitlines()) == 63, 'core source count')
print(f'470 imports, 141 three-way C++ restarts, {matched} stock RNG matches, 235 mode checks')
print('12 resumed carry rows, each within 4e-10 nm')
print('32 fresh or C++ reload differences including duplicate terminal rows, each within 1e-8 nm in the text checkpoints')
PY
case "${1:-}" in
    '') exit 0 ;;
    --local) ;;
    *) echo "usage: bash verify.sh [--local]" >&2;exit 2 ;;
esac
for job in {314917..314930} 314932;do
    test "$(tail -1 "$root/$job.bcm11/job.log")" = exit=0
done
for job in {314917..314919} {314921..314928};do
    (cd "$root/$job.bcm11/source" && sha256sum --quiet --strict --check -) <core.sha256
done
cmp carry.tsv "$root/314932.bcm11/carry.tsv"
cmp frames.tsv "$root/314932.bcm11/frames.tsv"
cmp ../../pbs/network_frames.pbs "$root/314932.bcm11/network_frames.pbs"
for kind in imports paired rounding parallel;do
    cmp "$kind.tsv" <(matrix "$kind")
done
test "$(awk '/^test result: ok\./{n+=$4}END{print n}' "$root/314919.bcm11/job.log")" = 506
test "$(wc -l <"$root/314921.bcm11/results.tsv")" = 76
test "$(wc -l <"$root/314922.bcm11/results.tsv")" = 22
grep -Fxq 'imports=200 failures=0' "$root/314923.bcm11/job.log"
grep -Fxq 'imports=480 failures=0' "$root/314924.bcm11/job.log"
cmp "$root/314927.bcm11/results.tsv" ../724e084b52be/imports.tsv
cmp "$root/314927.bcm11/paired" ../724e084b52be/paired.txt
cmp ../4e1605fdfe04/imports.tsv <(cat "$root/314926.bcm11/results.tsv";tail -n +2 "$root/314928.bcm11/results.tsv")
cmp <(tail -n +2 ../4e1605fdfe04/paired.tsv) <(cat "$root/314926.bcm11/paired" "$root/314928.bcm11/paired")
cmp <(tail -n +2 ../4e1605fdfe04/rounding.tsv) "$root/314926.bcm11/differences"
for input in carry-5 carry-6 chain-3 near-1 shared-1;do
    name=${input%-*}
    step=${input##*-}
    job=312062
    if [[ $name == shared ]];then job=312072;fi
    src="$root/$job.bcm11/$name"
    fixtures=../../tests/fixtures/serial_network
    cmp "$src/RESTARTS/restart$step.dat" "$fixtures/$input.txt"
    cmp "$src/RESTARTS/rng_state$step" "$fixtures/$input.bin"
    next=$((step+1))
    cmp "$src/RESTARTS/rng_state$next" "$fixtures/$name-$next.bin"
    awk -v n="$next" '$1=="iteration:"{take=($2==n);next}take && NF==4{print}' "$src/DATA/trajectory.xyz" | cmp - "$fixtures/$name-$next.xyz.txt"
done
echo 'Verified retained PBS results, core sources and fixtures.'
