#!/bin/bash
# Called inside the task's isolated PBS directory. All input comes from XTest.
set -euo pipefail
stage=$1
export work=$PWD
export tools="$work/bin"
export app="${NATIVE_APP:-$tools/groove-studio}"
export fixtures="$work/source/rust/tests/fixtures"
mkdir -p screens "Experiment β" empty
cp "$fixtures"/sites/replay/{model.inp,coords.txt,A.mol} "Experiment β/"
ln -s "Experiment β" example
cp example/model.inp original.inp
mkdir -p home/native
cp "$work/source/rust/pbs/native_editor.events" events
if [[ "$stage" == example ]]; then
    cp source/rust/pbs/native_example.events events
elif [[ "$stage" == upgrade ]]; then
    cp source/rust/pbs/native_upgrade.events events
elif [[ "$stage" == dialog ]]; then
    mkdir -p incomplete
    cp original.inp incomplete/model.inp
    cp source/rust/pbs/native_dialog.events events
elif [[ "$stage" == explore ]]; then
    tar -xzf source/rust/reports/io05/performance/observations.tar.gz
    cp source/rust/pbs/native_explore.events events
elif [[ "$stage" == analysis || "$stage" == plot ]]; then
    cp -R "${SOURCE_RUN:?}/example/runs-002" example/
    cp source/rust/pbs/native_analysis.events events
elif [[ "$stage" != editor ]]; then
    cp example/A.mol invalid.txt
    mkdir long
    cp source/sample_inputs/VALIDATE_SUITE/unimolecular_reverse/{uni_reverse.inp,A.mol} long/
    sed -i '/^resize /,$d' events
    cat source/rust/pbs/native_run.events >>events
    if [[ "$stage" == interaction ]]; then
        sed -i '$d' events
        cat source/rust/pbs/native_analysis.events >>events
    fi
fi
timeout 180s xvfb-run -a -s '-screen 0 1440x920x24 +extension GLX' \
    bash -eu -o pipefail -c '
    env -i DISPLAY="$DISPLAY" XAUTHORITY="$XAUTHORITY" XDG_RUNTIME_DIR="$XDG_RUNTIME_DIR" \
        LIBGL_ALWAYS_SOFTWARE=1 LD_LIBRARY_PATH="$X11_LIB" PATH="$work/empty" HOME="$work/home/native" \
        LANG=C.UTF-8 "$app" >"$work/native.log" 2>&1 &
    pid=$!
    trap "kill $pid 2>/dev/null || true" EXIT
    "$tools/x11_drive" < "$work/events" | tee "$work/interaction.log" || { tail -15 native.log; exit 1; }
    wait "$pid"
    trap - EXIT
'
if [[ "$stage" == upgrade || "$stage" == example ]]; then
    exit 0
elif [[ "$stage" == analysis || "$stage" == plot ]]; then
    python3 -IB source/rust/pbs/native_plots.py
    exit
elif [[ "$stage" == explore ]]; then
    python3 -IB source/rust/pbs/native_explore.py
    exit
elif [[ "$stage" == dialog ]]; then
    cmp original.inp example/model.inp
    test -d 'study empty'
    test ! -d example/runs-001
    grep 'model.inp' example/.groove-studio.json
    echo 'PASS project creation, metadata, unsaved draft and inactive simulation behind modal dialog'
    exit
fi
cmp original.inp example/model.inp
sed 's/nItr = 5/nItr = 7/' original.inp | cmp - example/model-edited.inp
echo "PASS original and checked copy"
identify screens/*.png
if [[ "$stage" != editor ]]; then
    python3 -IB source/rust/pbs/native_validate.py "$stage"
    if [[ "$stage" == interaction ]]; then python3 -IB source/rust/pbs/native_plots.py; fi
fi
