#!/bin/bash
# Run only in the job's virtual display with installed executables.
set -euo pipefail
: "${PBS_JOBID:?}" "${DISPLAY:?}"
mkdir -p screens home/desktop empty
tools="$PWD/bin"
view() {
    local events=$1
    shift
    local app="${NATIVE_APP:-$tools/groove-studio}"
    if [[ "$events" == open && -n ${TRAJECTORY_LAUNCHER:-} ]]; then
        app="$TRAJECTORY_LAUNCHER"
        set -- studio --native "$@"
    fi
    env -i DISPLAY="$DISPLAY" XAUTHORITY="$XAUTHORITY" XDG_RUNTIME_DIR="$XDG_RUNTIME_DIR" \
        LIBGL_ALWAYS_SOFTWARE=1 LP_NUM_THREADS=3 PATH="$PWD/empty" HOME="$PWD/home/desktop" \
        LANG=C.UTF-8 "$app" "$@" >"desktop-$events.log" 2>&1 &
    pid=$!
    trap 'kill "$pid" 2>/dev/null || true' EXIT
    "$tools/x11_drive" <"source/rust/pbs/trajectory_$events.events" | tee "$events.log" || { cat "desktop-$events.log"; exit 1; }
    wait "$pid"
    trap - EXIT
}
if [[ ${1:-open} == loose ]]; then
    input="recorded frames β/frames alone/3.pdb"
    if [[ -n ${BEFORE_APP:-} ]]; then NATIVE_APP="$BEFORE_APP" view previous --trajectory "$input"; fi
    view loose --trajectory "$input" --out "$PWD/loose"
    grep -F '"time_us": null' loose/view.json
    grep -F '"step": 3,' loose/view.json
    echo 'PASS open standalone PDB, show iteration and export without a guessed time'
elif [[ ${1:-open} == inspect ]]; then
    view project "recorded frames β/direct"
    view states --trajectory "recorded frames β/states/1" --xyz --out "$PWD/states"
    view large --trajectory "${LARGE_JOB:?}/saved/1" --xyz --out "$PWD/large"
    view inspect --trajectory "recorded frames β/split/1/finish" --out "$PWD/selected"
    grep -Fx 'TITLE GROOVE Studio | 3D | PDB | Step 3 | Ready' inspect.log
    identify {selected,large}/frame.png
    python3 -IB source/rust/pbs/trajectory_verify.py "$PWD"
else
    view open --trajectory "recorded frames β/split/1/finish" --out "$PWD/export"
    identify export/frame.png
fi
echo 'PASS native 3D interaction, real X11 window and figure output'
