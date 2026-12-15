#!/bin/bash
# Run in a completed serial reference job directory, reusing compiled objects.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
g++ -std=c++0x -O0 -Iinclude $(gsl-config --cflags) "$root/rust/pbs/rigid_reference.cpp" obj/*/*.o $(gsl-config --libs) -o bin/rigid_reference
bin/rigid_reference > rigid.txt
test "$(wc -l < rigid.txt)" = 9
