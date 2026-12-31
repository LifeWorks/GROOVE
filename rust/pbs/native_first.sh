#!/bin/bash
# Test the same welcome action from extracted and development binaries.
set -euo pipefail
: "${PBS_JOBID:?}" "${DISPLAY:?}"
mkdir -p home empty screens existing
echo 'Keep this file' >existing/model.inp
app=${NATIVE_APP:-"$PWD/bin/groove-studio"}
env -i DISPLAY="$DISPLAY" XAUTHORITY="$XAUTHORITY" XDG_RUNTIME_DIR="$XDG_RUNTIME_DIR" \
    LIBGL_ALWAYS_SOFTWARE=1 LP_NUM_THREADS=3 PATH="$PWD/empty" HOME="$PWD/home" \
    LANG=C.UTF-8 "$app" > desktop.log 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
bin/x11_drive < source/rust/pbs/native_first.events | tee first.log || { tail -15 desktop.log; exit 1; }
wait "$pid"
trap - EXIT
test "$(cat existing/model.inp)" = "Keep this file"
test "$(ls -A existing)" = model.inp
bin/groove model example --out cli > summary.json
for file in model.inp A.mol coords.txt; do
    cmp "cli/$file" "workspace/$file"
    cmp "cli/$file" "source/rust/tests/fixtures/sites/replay/$file"
done
bin/groove run cli/model.inp -c cli/coords.txt -s 123 --out reference
diff -qr workspace/runs-001/1/DATA reference
grep -F '"seed":123' workspace/runs-001/1/run.json
python3 -IB source/rust/pbs/native_first.py
echo 'PASS real welcome actions, existing folder, three source files, CLI parity and export'
