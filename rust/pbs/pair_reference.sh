#!/bin/bash
# Use the object files from a completed serial reference build.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
g++ -std=c++11 -O0 "$root/rust/pbs/pair_reference.cpp" obj/reactions/{passocF,pirr_pfree_ratio_psF}.o obj/math/Faddeeva.o -o bin/pair_reference
bin/pair_reference > pair.txt
test "$(wc -l < pair.txt)" = 224

# Short, seeded two-point traces. Refuse to mix files with an earlier run.
fixtures="$root/rust/tests/fixtures/pair"
for name in ordinary cycle bound; do
    mkdir "pair-$name"
    (
        cd "pair-$name"
        cp "$fixtures/"*.mol "$fixtures/short.inp" "$fixtures/contact.txt" .
        case "$name" in
            cycle) sed -i 's/988.19/1e7/;s/99.15/1e9/' short.inp ;;
            bound) sed -i 's/988.19/1e7/;s/99.15/0/' short.inp
                   sed -i 's/-1.000/-1.100/' contact.txt ;;
        esac
        ../bin/nerdss -f short.inp -s 123 -c contact.txt >reference.log 2>&1
        test -s DATA/copy_numbers_time.dat
        test -s DATA/trajectory.xyz
    )
done
