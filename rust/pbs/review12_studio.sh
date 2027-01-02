#!/bin/bash
# XTest drives the installed app. Only the external controller has access to tools.
set -euo pipefail
root=$PWD
mkdir "Review β"
cd "Review β"
export work=$PWD
mkdir -m700 screens empty private
cp -a "$root/study" .
cp -a study damaged
# Fault injection in the purpose-made rejected copy.
mv damaged/tasks/c001-r001/attempt-1/1/DATA/{copy_numbers_time.dat,held-for-test}
export app="$STUDIO_BIN/groove-studio"
"$app" --version
cd "$work"
(
    cd study
    find . -type f -print0 | sort -z | xargs -0 sha256sum
) > before.sha256
timeout 180 xvfb-run -a -s '-screen 0 1600x1080x24 +extension GLX' bash -eu -o pipefail -c '
    xdpyinfo | grep -E "GLX|XTEST|dimensions"
    env -i DISPLAY="$DISPLAY" XAUTHORITY="$XAUTHORITY" XDG_RUNTIME_DIR="$XDG_RUNTIME_DIR" \
        LIBGL_ALWAYS_SOFTWARE=1 LP_NUM_THREADS=2 PATH="$work/empty" HOME="$work/private" \
        LANG=C.UTF-8 PBS_JOBID="$PBS_JOBID" NCPUS=8 "$app" >studio.log 2>&1 &
    pid=$!
    trap "kill $pid 2>/dev/null || true" EXIT
    printf "Application PID %d\n" "$pid"
    rc=0
    "$X11_DRIVER" < "$suite/review12.events" >interaction.log 2>&1 || rc=$?
    cat interaction.log
    echo "XTest exit $rc"
    test "$rc" = 0
    wait "$pid" || rc=$?
    trap - EXIT
    echo "Studio exit $rc"
    exit "$rc"
'
test ! -e stale
diff -qr study "$root/study"
diff -qr primary "$seven"
(cd study && sha256sum --check --strict --quiet ../before.sha256)
"$STUDIO_BIN/groove" --version
cols=(--column 'A(c)' --column 'A(q)' --column 'A(c!1).A(q!1)')
"$STUDIO_BIN/groove" experiment export study "${cols[@]}" --out cli-full > cli-full.json
"$STUDIO_BIN/groove" experiment export study "${cols[@]}" --row 2 --out cli-selected > cli-selected.json
diff -qr full cli-full
diff -qr selected cli-selected
/usr/bin/python3.11 -IB - <<'PYS'
import os, sys
from pathlib import Path
sys.path.insert(0, os.environ["suite"])
from review12_cli import check_bundle, load, verify
for name, rows in (("full", [1,2,3,4,5]), ("selected", [2])):
    j = load(f"cli-{name}.json")
    assert j["rows"] == rows
    check_bundle(Path(name),j)
    if name == "full":
        verify(j["columns"],Path("study"))
    else:
        print("Selected saved sample",j["times_s"])
        for c in j["columns"]:
            low = c["groups"][0]
            print(c["column"], c["role"], low["observations"][0], low["points"], c["local_slope"])
assert len(list(Path("screens").glob("*.png"))) == 7
print("PASS Studio and CLI agree on both exports, legacy after reopen, no stale output, original study unchanged")
PYS
sha256sum screens/*.png
