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
        mkdir history
        "$PWD/bin/groove" run example/model.inp -c example/coords.txt -s 123 --out history/DATA
        drive camera "$PWD/bin/groove-studio" --trajectory history
        for pair in template:rotated history:history-moved; do
            a=${pair%:*}
            b=${pair#*:}
            for image in "$a" "$b"; do
                convert "screens/$image.png" -crop 580x350+285+230 +repage "$image-view.png"
            done
            count=$(compare -metric AE "$a-view.png" "$b-view.png" null: 2>&1 || test "$?" = 1)
            echo "$pair changed view pixels $count"
            awk -v n="$count" 'BEGIN{exit !(n+0>100)}'
        done
        echo "PASS template geometry, camera, exact offset edit and standalone save"
        ;;
    snapshot|launch)
        app=("$PWD/bin/groove-studio")
        if [[ $1 == launch ]]; then
            app=("$PWD/bin/groove" studio)
            test "$(bin/groove studio --version)" = "$(bin/groove-studio --version)"
            env -i DISPLAY="$DISPLAY" XAUTHORITY="$XAUTHORITY" XDG_RUNTIME_DIR="$XDG_RUNTIME_DIR" \
                LIBGL_ALWAYS_SOFTWARE=1 LP_NUM_THREADS=3 PATH="$PWD/empty" HOME="$PWD/home/desktop" \
                LANG=C.UTF-8 "${app[@]}" --check-display
            bin/groove doctor --json | grep -o '"studio_route":"native"'
            echo "PASS automatic installed native route and display check"
        fi
        drive prepare "${app[@]}" example/model.inp
        cmp example/model.inp source/rust/tests/fixtures/sites/replay/model.inp
        cmp example/A.mol source/rust/tests/fixtures/sites/replay/A.mol
        mkdir "new machine β"
        cp example/model.groove.json "new machine β/"
        "$PWD/bin/groove" model edit example/model.inp --set nItr=7 --out example/changed.inp
        "$PWD/bin/groove" run example/changed.inp -c example/coords.txt -s 123 --out reference-run
        drive restore "${app[@]}" "new machine β/model.groove.json"
        target="new machine β/model-restored"
        cmp example/changed.inp "$target/model.inp"
        cmp example/A.mol "$target/A.mol"
        cmp example/coords.txt "$target/coords.txt"
        grep -F '"coordinates":"coords.txt"' <(tr -d ' ' < "$target/.groove-studio.json")
        data="$target/runs-001/1/DATA"
        grep -F '"completed"' "$target/runs-001/1/run.json"
        grep -F '123' "$target/runs-001/1/run.json"
        diff -qr reference-run "$data"
        (cd "$data"; find . -type f -print0 | sort -z | xargs -0 sha256sum) > snapshot.sha256
        echo "PASS extracted a changed draft in a new Unicode path, checked the original and all $(wc -l < snapshot.sha256) outputs"
        ;;
    *) exit 2 ;;
esac
