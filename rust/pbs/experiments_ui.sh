#!/bin/bash
# The captured window runs with only the desktop package and system graphics.
# The XTest driver and independent result checks run outside that environment.
set -euo pipefail
export work=$PWD
export suite="${SUITE:-$work/source/rust/pbs}"
export programs="${STUDIO_BIN:-$work/bin}"
export driver="${X11_DRIVER:-$work/bin/x11_drive}"
mkdir -p screens empty private
"$programs/groove" model example --out example
cp "$suite/../../docs/examples/experiment.json" experiment.json
"$programs/groove" experiment create experiment.json --out plan.json >preview.json
export app="$programs/groove-studio"
timeout 180 xvfb-run -a -s '-screen 0 1440x920x24 +extension GLX' \
    bash -eu -o pipefail -c '
    interact(){
        name="$1"
        shift
        env -i DISPLAY="$DISPLAY" XAUTHORITY="$XAUTHORITY" XDG_RUNTIME_DIR="$XDG_RUNTIME_DIR" \
            LIBGL_ALWAYS_SOFTWARE=1 LP_NUM_THREADS=2 PATH="$work/empty" HOME="$work/private" \
            LANG=C.UTF-8 "$app" "$@" >"$work/$name.studio.log" 2>&1 &
        pid=$!
        trap "kill $pid 2>/dev/null || true" EXIT
        "$driver" < "$suite/experiments_$name.events" | tee "$work/$name.interaction.log" || { tail -20 "$work/$name.studio.log"; exit 1; }
        wait "$pid"
        trap - EXIT
    }
    interact design example/model.inp
    interact launch
    interact reopen
'
"$programs/groove" experiment inspect example/plan.json > saved.json
"$programs/groove" experiment status study > cross-status.json
"$programs/groove" experiment compare study > cross-comparison.json
python3 -IB - <<'PY'
from pathlib import Path
import json
def doc(path):
    return json.loads(Path(path).read_text())
plan = doc("plan.json")
other = doc("saved.json")
for field in ("conditions","model","seeds","jobs","until","column","baseline"):
    assert plan[field] == other[field], field
assert plan == doc("study/plan.json") == doc("review/plan.json")
assert doc("cross-status.json") == doc("review/status.json")
assert doc("cross-comparison.json") == doc("review/comparison.json")
assert [g["n"] for g in doc("cross-comparison.json")["groups"]] == [3,3,3]
assert len(list(Path("screens").glob("*.png"))) >= 8
print("Studio field choices and CLI agree. Reopened plan, observations and summaries match. Installed desktop PATH is empty.")
PY
