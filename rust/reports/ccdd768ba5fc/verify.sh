#!/bin/bash
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")"
sha256sum --quiet --strict --check SHA256SUMS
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


models = 'population far wall anchor escape shared release bridge_join bridge_cycle indirect_join indirect_cycle double'.split()
models += [op + str(pair) for op in ('near', 'join', 'cycle') for pair in (12, 13, 22, 33)]
models += [f'leg{i}{op}' for i in (1, 2, 3) for op in ('held', 'break')]
models += [f'seed{i}' for i in (1, 2, 3, 4, 123)]
imports = read('imports.tsv', 'case step exit', 2)
check(imports == {(m, str(n)): ['0'] for m in models for n in range(1, 11)}, 'imports')
paired = read('paired.tsv', 'case step uninterrupted_rng', 2)
matches = {('cycle12', 1), ('join12', 1), ('leg3break', 2), ('wall', 2),
           ('leg3held', 1), ('leg3held', 2), ('leg3held', 5),
           ('near22', 2), ('near33', 1), ('near33', 5)}
check(paired == {(m, str(n)): [str(int((m, n) in matches))] for m in models
                 for n in (1, 2, 5)}, 'paired restarts')
parallel = read('parallel.tsv', 'case mode step sha256', 2)
modes = ('serial', 'rayon1', 'rayon4', 'mpi', 'hybrid')
check(set(parallel) == {(m, t) for m in models for t in modes}, 'mode matrix')
for model in models:
    digest = parallel[model, 'serial'][1]
    check(re.fullmatch('[a-f0-9]{64}', digest) and
          all(parallel[model, t] == ['1', digest] for t in modes), model)

changes = read('rounding.tsv', 'sample file line step row column original generated', 6)
fresh, generated = set(), set()
check(len(changes) == 66, 'printed differences')
for key, values in changes.items():
    sample, file, line, step, row, axis = key
    if sample.endswith('-fresh'):
        check(file in ('trajectory.xyz', 'final_coords.xyz') and sample[:-6] in models, sample)
        fresh.add(sample)
    else:
        case, start, mode = sample.split('-')
        check(mode == 'generated' and (case, start) in paired and int(start) < int(step)
              and file in ('DATA/trajectory.xyz', 'DATA/final_coords.xyz'), sample)
        generated.add(sample)
    a, b = map(Decimal, values)
    check(abs(a-b) <= Decimal('7e-8') and abs(round(a, 6)-round(b, 6)) == Decimal('1e-6')
          and 1 <= int(step) <= 10 and int(line) >= 3 and int(row) >= 0 and 1 <= int(axis) <= 3, key)
check((len(fresh), len(generated)) == (4, 9), 'rounding case counts')

long = read('long.tsv', 'case seed step rng counts pairs transitions xyz_rows changed_rows max_nm import', 3)
sizes = {('join12', '123'): 31, ('cycle13', '123'): 31, ('cycle22', '123'): 31,
         ('leg1break', '123'): 23, ('population', '17'): 2005, ('population', '123'): 2005}
check(long == {(m, s, str(n)): ['1']*4 + [str(width), '0', '0', '1']
               for (m, s), width in sizes.items() for n in range(10, 101, 10)}, '100-step samples')
resume = read('resume.tsv', 'case seed start frames rng changed_rows max_nm', 3)
check(set(resume) == {(m, s, str(n)) for m, s in sizes for n in (0, 10, 50, 90)}, 'resume coverage')
for (case, seed, step), (frames, rng, changes, maximum) in resume.items():
    check(int(frames) == 101-int(step) and int(rng) == (100-int(step))//10
          and int(changes) == 0 and float(maximum) == 0, (case, seed, step))
check(len(Path('core.sha256').read_text().splitlines()) == 63, 'core source count')
print('350 imports, 105 three-way C++ reloads, 10 uninterrupted RNG matches, 175 mode checks')
print('66 printed crossings confined to four fresh cases and nine generated reloads')
print('60 samples and 18 continuations across six 100-step controls')
PY
case "${1:-}" in
    '') exit 0 ;;
    --local) ;;
    *) echo "usage: bash verify.sh [--local]" >&2;exit 2 ;;
esac
root=../../../target/pbs
for job in 315277 {315279..315294} 315296;do
    test "$(tail -1 "$root/$job.bcm11/job.log")" = exit=0
done
for job in 315277 315279;do
    d="$root/$job.bcm11"
    (cd "$d/source" && sha256sum --quiet --strict --check -) <core.sha256
    cmp imports.tsv "$d/results.tsv"
    cmp <(tail -n +2 paired.tsv) "$d/paired"
    cmp <(tail -n +2 rounding.tsv) "$d/differences"
    grep -Fxq 'imports=350 failures=0 paired=105' "$d/job.log"
    grep -q '^293ab45e813a8a521d83504d3f84af5e3a35c7285d66ea276ab95246a58a017b ' "$d/job.log"
done
cmp parallel.tsv "$root/315293.bcm11/results.tsv"
solver=$(sha256sum "$root/315277.bcm11/cargo/release/nerdss-rs" | cut -d' ' -f1)
for job in 315294 315296;do
    grep -q "^$solver  .*/315277.bcm11/cargo/release/nerdss-rs$" "$root/$job.bcm11/job.log"
done
cmp long.tsv "$root/315294.bcm11/results.tsv"
cmp resume.tsv "$root/315296.bcm11/results.tsv"
cmp ../09c49ae179c4/imports.tsv "$root/315280.bcm11/results.tsv"
cmp <(tail -n +2 ../09c49ae179c4/paired.tsv) "$root/315280.bcm11/paired"
test ! -s "$root/315280.bcm11/differences"
for job in {315280..315292};do
    (cd "$root/$job.bcm11/source" && sha256sum --quiet --strict --check -) <core.sha256
done
test "$(awk '/^test result: ok\./{n+=$4}END{print n}' "$root/315281.bcm11/job.log")" = 512
test "$(wc -l <"$root/315283.bcm11/results.tsv")" = 76
test "$(wc -l <"$root/315284.bcm11/results.tsv")" = 22
grep -Fxq 'imports=200 failures=0' "$root/315285.bcm11/job.log"
grep -Fxq 'imports=480 failures=0' "$root/315286.bcm11/job.log"
cmp "$root/315289.bcm11/results.tsv" ../724e084b52be/imports.tsv
cmp "$root/315289.bcm11/paired" ../724e084b52be/paired.txt
cmp ../4e1605fdfe04/imports.tsv <(cat "$root/315288.bcm11/results.tsv";tail -n +2 "$root/315290.bcm11/results.tsv")
cmp <(tail -n +2 ../4e1605fdfe04/paired.tsv) <(cat "$root/315288.bcm11/paired" "$root/315290.bcm11/paired")
cmp <(tail -n +2 ../4e1605fdfe04/rounding.tsv) "$root/315288.bcm11/differences"
for family in network axial;do
    job=315291
    if [[ $family == axial ]];then job=315292;fi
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
src="$root/312107.bcm11"
cmp join12.inp <(sed 's/[[:space:]]*$//' "$src/join12/short.inp")
python3 -B - "$src" <<'PY'
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess
import sys

with TemporaryDirectory() as tmp:
    subprocess.run([sys.executable, '-B', '../../pbs/extract_cross_restart.py', sys.argv[1], tmp], check=True)
    subprocess.run(['diff', '-qr', '../../tests/fixtures/serial_cross', tmp], check=True)
PY
echo 'Verified retained jobs, core sources and compact C++ fixtures.'
