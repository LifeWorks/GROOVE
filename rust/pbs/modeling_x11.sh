#!/bin/bash
# A normal installed desktop launched under Xvfb with an empty search path.
set -euo pipefail
: "${PBS_JOBID:?}" "${DISPLAY:?}"
mkdir -p screens home/desktop empty
drive() {
    local events=$1
    shift
    env -i DISPLAY="$DISPLAY" XAUTHORITY="$XAUTHORITY" XDG_RUNTIME_DIR="$XDG_RUNTIME_DIR" \
        LIBGL_ALWAYS_SOFTWARE=1 LP_NUM_THREADS=3 PATH="$PWD/empty" HOME="$PWD/home/desktop" \
        LANG=C.UTF-8 "$@" > "desktop-$events.log" 2>&1 &
    local pid=$!
    trap 'kill "$pid" 2>/dev/null || true' EXIT
    bin/x11_drive <"source/rust/pbs/modeling_$events.events" | tee "$events.log" || { tail -18 "desktop-$events.log"; exit 1; }
    wait "$pid"
    trap - EXIT
}
case "$1" in
    geometry)
        drive geometry "$PWD/bin/groove-studio" example/model.inp
        cmp example/A.mol source/rust/tests/fixtures/sites/replay/A.mol
        sed 's/^c .*/c -1.55 0.42 0.8/' example/A.mol | cmp - example/A-edited.mol
        if cmp -s screens/template.png screens/rotated.png; then exit 1; fi
        echo "PASS template geometry, camera, exact offset edit and standalone save"
        ;;
    *) exit 2 ;;
esac
