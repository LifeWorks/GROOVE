#!/bin/bash
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")"
sha256sum --quiet --strict --check SHA256SUMS
python3 - <<'PY'
from pathlib import Path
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


cases = 'population far wall capture later escape triple'.split()
cases += [op + str(pair) for op in ('join', 'cycle') for pair in (11, 12, 13, 22, 23, 33)]
cases += [f'seed{n}' for n in (1, 2, 3, 4, 5, 6, 7, 8, 123)]
cases += [f'arm{i}{op}_{seed}' for i, seed in enumerate((2, 3, 1), 1)
          for op in ('held', 'break', 'gated')]
imports = read('imports.tsv', 'case step exit', 2)
check(imports == {(m, str(i)): ['0'] for m in cases for i in range(1, 11)}, 'imports')
paired = read('paired.tsv', 'case step uninterrupted_rng', 2)
same = {('far', 2), ('join13', 1), ('join13', 2)}
check(paired == {(m, str(i)): [str(int((m, i) in same))] for m in cases for i in (1, 2, 5)},
      'stock RNG and restart coverage')
parallel = read('parallel.tsv', 'case mode step sha256', 2)
modes = ('serial', 'rayon1', 'rayon4', 'mpi', 'hybrid')
check(set(parallel) == {(m, t) for m in cases for t in modes}, 'mode coverage')
for model in cases:
    digest = parallel[model, 'serial'][1]
    check(re.fullmatch('[a-f0-9]{64}', digest) and
          all(parallel[model, t] == ['1', digest] for t in modes), model)
cross = read('five-type.tsv', 'case start exit', 2)
models = 'population far wall anchor escape shared release bridge_join bridge_cycle indirect_join indirect_cycle double'.split()
models += [op + str(pair) for op in ('near', 'join', 'cycle') for pair in (12, 13, 22, 33)]
models += [f'leg{i}{op}' for i in (1, 2, 3) for op in ('held', 'break')]
models += [f'seed{i}' for i in (1, 2, 3, 4, 123)]
check(cross == {(m, str(i)): ['0'] for m in models for i in (1, 2)}, 'diagnostic coverage')
check(len(Path('five-type.sha256').read_text().splitlines()) == 63, 'diagnostic source count')
print('Separate five-type build passed 70 one-update comparisons and stock reader pairs')
check(len(Path('core.sha256').read_text().splitlines()) == 63, 'source count')
print('370 imports, 111 three-way C++ reloads, 3 uninterrupted RNG matches, 185 mode checks')
print(sum(11-int(step) for _, step in imports), 'frames and',
      sum(10-int(step) for _, step in imports), 'post-import RNG states per Rust path')
print(sum(10-int(step) for _, step in paired), 'post-reload RNG states per C++ input source')
PY
case "${1:-}" in
    '') exit 0 ;;
    --local) ;;
    *) echo "usage: bash verify.sh [--local]" >&2;exit 2 ;;
esac
root=../../../target/pbs
cmp "$root/314954.bcm11/cargo/release/nerdss-rs" "$root/314958.bcm11/cargo/release/nerdss-rs"
cmp five-type.tsv "$root/314957.bcm11/results.tsv"
cmp five-type.sha256 "$root/314957.bcm11/core.sha256"
cmp ../../pbs/cross_restart.pbs "$root/314957.bcm11/cross_restart.pbs"
(cd "$root/314954.bcm11/source" && sha256sum --quiet --strict --check -) <five-type.sha256
for job in {314939..314952} 314954 314956 314957 314958;do
    test "$(tail -1 "$root/$job.bcm11/job.log")" = exit=0
done
for job in 314939 314940 {314942..314951};do
    (cd "$root/$job.bcm11/source" && sha256sum --quiet --strict --check -) <core.sha256
done
test "$(awk '/^test result: ok\./{n+=$4}END{print n}' "$root/314940.bcm11/job.log")" = 509
test "$(wc -l <"$root/314942.bcm11/results.tsv")" = 76
test "$(wc -l <"$root/314943.bcm11/results.tsv")" = 22
grep -Fxq 'imports=200 failures=0' "$root/314944.bcm11/job.log"
grep -Fxq 'imports=480 failures=0' "$root/314945.bcm11/job.log"
cmp "$root/314948.bcm11/results.tsv" ../724e084b52be/imports.tsv
cmp "$root/314948.bcm11/paired" ../724e084b52be/paired.txt
cmp ../4e1605fdfe04/imports.tsv <(cat "$root/314947.bcm11/results.tsv";tail -n +2 "$root/314949.bcm11/results.tsv")
cmp <(tail -n +2 ../4e1605fdfe04/paired.tsv) <(cat "$root/314947.bcm11/paired" "$root/314949.bcm11/paired")
cmp <(tail -n +2 ../4e1605fdfe04/rounding.tsv) "$root/314947.bcm11/differences"
for family in network axial;do
    job=314950
    if [[ $family == axial ]];then job=314951;fi
    d="$root/$job.bcm11"
    for table in imports paired rounding;do
        case $table in
            imports) file=results.tsv ;;
            paired) file=paired ;;
            rounding) file=differences ;;
        esac
        cmp <(awk -v f="$family" '$1==f' "../823eb50c694f/$table.tsv"|cut -f2-) <(grep -v '^case\b' "$d/$file")
    done
done
d="$root/314939.bcm11"
cmp imports.tsv "$d/results.tsv"
cmp <(tail -n +2 paired.tsv) "$d/paired"
cmp parallel.tsv "$root/314952.bcm11/results.tsv"
test ! -s "$d/differences"
grep -Fxq 'imports=370 failures=0 paired=111' "$d/job.log"
grep -q '^293ab45e813a8a521d83504d3f84af5e3a35c7285d66ea276ab95246a58a017b ' "$d/job.log"
src="$root/312097.bcm11"
cmp arm1held_2.inp <(sed 's/[[:space:]]*$//' "$src/arm1held_2/short.inp")
fixtures=../../tests/fixtures/serial_network
for input in arm1held_2-{1,2} arm1gated_2-1 arm1break_2-2 arm2held_3-1 arm3held_1-1 join12-1 cycle11-1;do
    name=${input%-*}
    step=${input##*-}
    next=$((step+1))
    cmp "$src/$name/RESTARTS/restart$step.dat" "$fixtures/$input.txt"
    cmp "$src/$name/RESTARTS/rng_state$step" "$fixtures/$input.bin"
    cmp "$src/$name/RESTARTS/rng_state$next" "$fixtures/$name-$next.bin"
    awk -v n="$next" '$1=="iteration:"{take=($2==n);next}take && NF==4{print}' "$src/$name/DATA/trajectory.xyz" | cmp - "$fixtures/$name-$next.xyz.txt"
done
echo 'Verified retained jobs, core sources and eight adapter fixtures.'
