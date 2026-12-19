#!/bin/bash
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")"
sha256sum --quiet --strict --check SHA256SUMS
python3 - <<'PY'
import csv
import math
import re


def check(value, context):
    if not value:
        raise SystemExit(context)


def table(name, header, keys):
    fields = header.split()
    rows = {}
    with open(name + ".tsv", newline="") as stream:
        reader = csv.reader(stream, delimiter="\t")
        check(next(reader) == fields, name + " header")
        for row in reader:
            key = tuple(row[:keys])
            check(key not in rows and len(row) == len(fields), (name, row))
            rows[key] = row[keys:]
    return rows


names = {f"{size}_{name}" for size in ("small", "large") for name in (
    "random", "far", "wall", "double", "survive",
    *(f"{p}_{mode}" for mode in ("cycle", "held")
      for p in ("plane", "arm1", "arm2", "arm3", "chain", "pair11", "pair12")))}
check(table("imports", "case step exit", 2) ==
      {(m, str(i)): ["0"] for m in names for i in range(1, 11)}, "v16 import matrix")
check(table("paired", "case step uninterrupted_rng", 2) ==
      {(m, str(i)): ["1"] for m in names for i in range(1, 10)}, "v16 C++ reloads")
modes = ("serial", "rayon1", "rayon4", "mpi", "hybrid")
parallel = table("parallel", "case mode step sha256", 2)
check(set(parallel) == {(m, mode) for m in names for mode in modes}, "v16 modes")
for m in names:
    digest = parallel[m, "serial"][1]
    check(re.fullmatch("[a-f0-9]{64}", digest) and
          all(parallel[m, mode] == ["1", digest] for mode in modes), m)
print("v16 passed 380 imports, 342 three-way reloads and 190 mode checks")

scan = table("scan", "case exit retries", 1)
check(scan.keys() == {(f"gap{g}-{s}",) for g in (17, 14, 15, 12, 9)
                      for s in range(1, 25 if g in (17, 14) else 65)}, "scan coverage")
invalid = {("gap14-5",), ("gap14-7",)}
check({case for case, (code, _) in scan.items() if code != "0"} == invalid and
      all(scan[case] == ["1", "0"] for case in invalid) and
      sum(int(n) for _, n in scan.values()) == 207, "scan results")
clusters = table("clusters", "case cpp rust same_order retries sha256", 1)
cases = {"prefix_true", *(f"retry{i}_true" for i in range(1, 4)),
         *(f"dual{i}" for i in range(1, 13)), *(f"three{i}" for i in range(1, 65))}
check(set(clusters) == {(m,) for m in cases}, "cluster controls")
replay = table("replay", "case sha256", 1)
check(replay.keys() == clusters.keys(), "release replay coverage")
orders = table("sweeps", "case engine number step cursor order", 3)
events = table("retries", "case number step substep pair before after cpp_index rust_index", 2)
used, count = set(), 0
for (m,), (a, b, same, retries, digest) in clusters.items():
    check(all(re.fullmatch("[a-f0-9]{64}", h) for h in (replay[m,][0], digest)), m)
    dual = m.startswith("dual")
    if dual or m.startswith("three"):
        gap = "gap17-" + m[4:] if dual else "gap15-" + m[5:]
        check(scan[gap,] == ["0", retries], gap)
    else:
        check(retries == str(int(m != "prefix_true")), m)
    count += int(retries)
    both = []
    for engine, n in (("cpp", a), ("rust", b)):
        runs = []
        for i in range(1, int(n)+1):
            key = (m, engine, str(i))
            used.add(key)
            step, pos, raw = orders[key]
            check(1 <= int(step) <= 10 and 0 <= int(pos) <= 624, key)
            runs.append((step, pos, raw.split(",")))
        both.append(runs)
        for i in range(1, int(retries)+1):
            step, sub, pair, before, after, c, r = events[m, str(i)]
            index = int(c if engine == "cpp" else r)
            check(all(0 <= int(v) <= 624 for v in (before, after)) and before != after, m)
            check(any(s == step and 0 <= index < len(pairs) and pairs[index] == pair
                      and 0 <= int(sub) < (10 if len(pairs) > 30 else 1)
                      for s, _, pairs in runs), (m, engine, i))
    check((both[0] == both[1]) == bool(int(same)) == (not dual or m == "dual6"), m)
check(used == orders.keys() and count == len(events) == 68, "probe coverage")
check(sum(int(r[4]) < int(r[3]) for r in events.values()) == 4, "cursor wrap")
check([events["three3", str(i)][-1] for i in range(1, 5)] == ["18", "14", "18", "13"],
      "repeated retry")
print("80 controls, 68 physical retries, four cursor wraps and 80 native replays")

ens = table("ensemble", "seed steps births eligible deaths bound_steps mixed_steps captures concurrent peak end", 1)
check(set(ens) == {(str(i),) for i in range(1, 33)}, "seeds")
concurrent = table("concurrent", "seed step newly_bound born removed", 2)
check(len(concurrent) == 4, "concurrent events")
jobs = table("events", "seed step mode sha256", 3)
check(set(jobs) == {(s, i, mode) for s, i in concurrent for mode in modes}, "replay coverage")
for (seed,), row in ens.items():
    n, b, f, d, bound, mixed, captures, together, peak, end = map(int, row)
    check(n == 4096 and 1 + b - d == end and captures <= end <= peak and
          together <= mixed <= bound <= n and d <= f and
          together == sum(s == seed for s, _ in concurrent), seed)
totals = [sum(map(int, col)) for col in zip(*ens.values())]
check(totals[:8] == [131072, 23612, 91454, 23384, 128021, 3552, 246, 4], totals)
from pathlib import Path
from hashlib import sha256
for (s, step), ids in concurrent.items():
    path = Path("../../tests/fixtures/anchor_turnover")
    def state(label):
        data = (path/f"{s}-{step}-{label}.rsdat").read_bytes()
        rows = data.splitlines()
        _, it, n, _, cursor, links, *_ = map(int, rows[1].split())
        check(it == int(step) - (label == "before"), label)
        live = [int(row.split()[0]) for row in rows[3:3+n]]
        first = 3+n+links
        bound = {i for i, r in zip(live, rows[first:first+n]) if int(r.split()[0])}
        return set(live), bound, cursor, sha256(data).hexdigest()
    old, bound, cursor, _ = state("before")
    new, next_bound, end, digest = state("after")
    check(bound <= next_bound and new-old == set(range(cursor, end)) and
          [next_bound-bound, new-old, old-new] == [set(map(int, v.split(","))) for v in ids],
          (s, step))
    check(all(jobs[s, step, m] == [digest] for m in modes), (s, step))
dist = table("distribution", "eligible births deaths steps", 3)
rows = [tuple(map(int, (*key, n))) for key, (n,) in dist.items()]
check(all(0 <= d <= f and b >= 0 and n > 0 for f, b, d, n in rows), "eligibility")
check([sum(r[3] for r in rows)] + [sum(r[3]*r[i] for r in rows) for i in (1, 0, 2)]
      == totals[:4], "frequency totals")
mu, p = 0.6022 * 1e9 * 0.0001 * 3e-6, -math.expm1(-0.3)
for column in (1, 2):
    def prob(n, j):
        if column == 1:
            return math.exp(-mu)*mu**j/math.factorial(j)
        return math.comb(n,j)*p**j*(1-p)**(n-j)
    for k in range(4):
        observed = sum(r[3] for r in rows if min(r[column], 3) == k)
        expected = variance = 0.
        for f, _, _, n in rows:
            q = prob(f,k) if k < 3 else 1-sum(prob(f,j) for j in range(3))
            expected += n*q
            variance += n*q*(1-q)
        check(abs(observed-expected) < 6*math.sqrt(variance), (column,k))
print("131072 updates, four simultaneous events, 20 mode checks and eight frequency bins")
PY
case "${1:-}" in
    '') exit 0 ;;
    --local) ;;
    *) echo "usage: bash verify.sh [--local]" >&2;exit 2 ;;
esac
root=../../../target/pbs
for id in 315512 315517 315518 315519 315521 315527 315528 315529 315530 315531 315534 {315535..315546} 315551;do
    job="$root/$id.bcm11"
    test "$(tail -1 "$job/job.log")" = exit=0
    if (( id >= 315535 && id <= 315542 ));then
        (cd "$job/source" && sha256sum --quiet --strict --check -) <core.sha256
    fi
done
for id in 315518 315542;do
    job="$root/$id.bcm11"
    grep -Fxq 'imports=380 failures=0 paired=342' "$job/job.log"
    test -f "$job/differences"
    test ! -s "$job/differences"
    cmp imports.tsv "$job/results.tsv"
    cmp <(tail -n +2 paired.tsv) "$job/paired"
done
for id in 315521 315535;do
    cmp ../e5cf4c2768ad/imports.tsv "$root/$id.bcm11/results.tsv"
    cmp <(tail -n +2 ../e5cf4c2768ad/paired.tsv) "$root/$id.bcm11/paired"
    test ! -s "$root/$id.bcm11/differences"
done
for id in 315534 315545;do cmp ../e5cf4c2768ad/turnover.tsv "$root/$id.bcm11/turnover.tsv";done
for id in 315528 315544;do cmp parallel.tsv "$root/$id.bcm11/results.tsv";done
for id in 315519 315527 315531 315541;do cmp ensemble.tsv "$root/$id.bcm11/ensemble.tsv";done
for id in 315527 315531 315541;do cmp concurrent.tsv "$root/$id.bcm11/concurrent.tsv";done
for id in 315531 315541;do
    cmp distribution.tsv "$root/$id.bcm11/distribution.tsv"
    for f in ../../tests/fixtures/anchor_turnover/{model.inp,*.rsdat};do
        cmp "$f" "$root/$id.bcm11/source/${f##*/}"
    done
done
cmp events.tsv "$root/315543.bcm11/events.tsv"
for t in clusters retries sweeps replay;do cmp "$t.tsv" "$root/315546.bcm11/$t.tsv";done
cmp <(grep '^gap' "$root/315517.bcm11/job.log") <(grep '^gap' "$root/315551.bcm11/job.log")
for seed in 5 7;do
    grep -Fxq "nerdss-rs: overlapping free sites in supplied coordinates" "$root/315551.bcm11/gap14-$seed/run.log"
done
cmp <(tail -n +2 scan.tsv) <(awk '/^gap/{print $1"\t"$2"\t"$3}' "$root"/{315517,315529}.bcm11/job.log)
cmp small_chain_held.inp <(sed 's/[[:space:]]*$//' "$root/312162.bcm11/small_chain_held/short.inp")
test "$(awk '/^test result: ok\./{n+=$4}END{print n}' "$root/315536.bcm11/job.log")" = 527
test "$(wc -l <"$root/315538.bcm11/results.tsv")" = 76
test "$(wc -l <"$root/315539.bcm11/results.tsv")" = 22
python3 -B - "$root" <<'PY'
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess
import sys

with TemporaryDirectory() as dst:
    subprocess.run([sys.executable, "-B", "../../pbs/extract_explicit_restart.py",
                    Path(sys.argv[1])/"312162.bcm11", dst], check=True)
    subprocess.run(["diff", "-qr", "../../tests/fixtures/serial_explicit", dst], check=True)
PY
echo "Local PBS files, source hashes and extracted fixtures checked."
