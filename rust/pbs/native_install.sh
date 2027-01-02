#!/bin/bash
# Qualify the actual tarball away from the source tree. Called by studio_bundle.sh.
set -euo pipefail
run=$PWD
folder=$1
tools=$2
[[ $run == */target/pbs/"${PBS_JOBID:?}" && "$folder" == groove-studio-*-linux-x86_64 ]]
tarball=$run/artifacts/$folder.tar.gz
scratch=$(mktemp -d "/tmp/studio-$PBS_JOBID.XXXXXXXX")
# Preserve the complete external installation and output even if verification fails.
trap 'cp -a "$scratch" "$run/installed"' EXIT
install="$scratch/GROOVE Studio β"
mkdir -p "$install" "$scratch/home" "$scratch/empty"
tar -xzf "$tarball" --strip-components=1 -C "$install"
cd "$install"
sha256sum --check --strict --quiet SHA256SUMS
echo "Extracted $tarball to $install"
for b in groove groove-studio nerdss-data; do
    test "$(bin/$b --version)" = "$b 1.2.0"
    bin/$b --help > "$scratch/$b.help.txt"
    env -u LD_LIBRARY_PATH /usr/bin/ldd "bin/$b" | tee "$scratch/$b.ldd"
    if grep -iE 'not found|libpython|libmpi|libQt' "$scratch/$b.ldd"; then exit 1; fi
done
bin/groove check examples/replay/model.inp > "$scratch/check.txt"
test "$(bin/groove studio --native --version)" = "groove-studio 1.2.0"
test "$(bin/groove gui --native --version)" = "groove-studio 1.2.0"
if env -i PATH="$scratch/empty" HOME="$scratch/home" bin/groove-studio --check-display \
    > "$scratch/no-display.txt" 2>&1; then exit 1; fi
grep 'requires X11 and OpenGL' "$scratch/no-display.txt"
if command -v fish > /dev/null; then
    fish --no-config -c 'bin/groove studio --native --version' | grep "groove-studio 1.2.0"
fi
export NATIVE_APP="$install/bin/groove-studio" scratch
timeout 30s xvfb-run -a -s '-screen 0 1440x920x24 +extension GLX' bash -eu -c '
    env -i DISPLAY="$DISPLAY" XAUTHORITY="$XAUTHORITY" XDG_RUNTIME_DIR="$XDG_RUNTIME_DIR" \
        LIBGL_ALWAYS_SOFTWARE=1 PATH="$scratch/empty" HOME="$scratch/home" \
        LANG=C.UTF-8 LD_DEBUG=libs bin/groove studio --native --check-display \
        > "$scratch/display.txt" 2> "$scratch/loader.log"
'
grep 'GROOVE Studio display ready' "$scratch/display.txt"
grep 'calling init:' "$scratch/loader.log" | sed 's/^.*calling init: //' | sort -u > "$scratch/graphics.txt"
if grep -iE '/lib(python|mpi|Qt)|/target/|/ionerdss/' "$scratch/graphics.txt"; then exit 1; fi
grep -E '/lib(X11|GL)' "$scratch/graphics.txt"
# Only the test processes receive XTest, shell and analysis tools. The
# workbench gets a new home, an empty PATH and the host display libraries.
for scenario in first example interaction upgrade trajectory geometry launch; do
    mkdir -p "$scratch/$scenario/bin"
    cd "$scratch/$scenario"
    mkdir -p source/rust/{tests/fixtures,tools}
    cp -a "$run/source/rust/pbs" source/rust/
    cp -R "$run/source/sample_inputs" source/
    mkdir -p source/rust/tests/fixtures/sites
    cp -R "$install/examples/replay" source/rust/tests/fixtures/sites/
    cp "$tools/x11_drive" bin/
    for b in groove nerdss-data; do ln -s "$install/bin/$b" "bin/$b"; done
    if [[ "$scenario" == first ]]; then
        timeout 90s xvfb-run -a -s '-screen 0 1440x920x24 +extension GLX' bash source/rust/pbs/native_first.sh
    elif [[ "$scenario" == geometry || "$scenario" == launch ]]; then
        ln -s "$install/bin/groove-studio" bin/groove-studio
        cp -R "$install/examples/replay" example
        timeout 120s xvfb-run -a -s '-screen 0 1440x920x24 +extension GLX' \
            bash source/rust/pbs/modeling_x11.sh "$scenario"
    elif [[ "$scenario" == trajectory ]]; then
        cp -R "$run/source/rust/tests/fixtures/flat_free" source/rust/tests/fixtures/
        export TRAJECTORY_LAUNCHER="$install/bin/groove"
        export LARGE_JOB="${LARGE_JOB:-$PBS_O_WORKDIR/../studio08/target/pbs/379243.bcm11}"
        bash source/rust/pbs/trajectory_fixture.sh "$TRAJECTORY_LAUNCHER" \
            "$PWD/source/rust/tests/fixtures" "$PWD/recorded frames β"
        mkdir -p "recorded frames β/frames alone"
        cp "recorded frames β/split/1/finish/DATA/PDB/3.pdb" "recorded frames β/frames alone/"
        for mode in open inspect loose clock; do
            timeout 120s xvfb-run -a -s '-screen 0 1440x920x24 +extension GLX' \
                bash source/rust/pbs/trajectory_x11.sh "$mode"
        done
        grep -F '"groove_version": "1.2.0"' export/view.json
        echo "PASS installed native 3D launcher, trajectory controls, standalone PDB and data readback"
    elif [[ "$scenario" == upgrade ]]; then
        bash source/rust/pbs/native_upgrade.sh
    else
        bash source/rust/pbs/native_interactions.sh "$scenario"
    fi
done
mkdir "$scratch/experiments"
(
    cd "$scratch/experiments"
    export SUITE="$run/source/rust/pbs" STUDIO_BIN="$install/bin" X11_DRIVER="$tools/x11_drive"
    export DESIGN_FILE="$install/docs/examples/experiment.json"
    if [[ $folder == groove-studio-1.2.0-* ]]; then
        test -s "$install/docs/experiment-review.md"
        # Open the completed release study. Never enqueue a second copy of the experiment.
        control="$PBS_O_WORKDIR/../experiments11/target/pbs/382242.bcm11/study"
        export suite="$run/audit/rust/pbs" ref="$run/audit/rust/reports/review12/reference"
        export seven="$run/audit/rust/reports/experiments11/qualification/review"
        cp -a "$control" study
        bash "$suite/review12_studio.sh"
        diff -qr "$control" study
        report="Review β/primary"
    elif [[ $folder == groove-studio-1.1.0-* ]]; then
        bash "$SUITE/experiments_ui.sh"
        report=review
    else
        exit 1
    fi
    cmp "$report/summary.csv" "$install/rust/reports/experiments11/controls/summary.csv"
    cmp "$report/observations.csv" "$install/rust/reports/experiments11/controls/observations.csv"
    cmp "$report/sensitivity.csv" "$install/rust/reports/experiments11/controls/sensitivity.csv"
    cmp "$report/comparison.svg" "$install/rust/reports/experiments11/controls/comparison.svg"
    echo "PASS installed Studio experiments, offline tutorial and all fixed controls"
)
cd "$install"
sha256sum --check --strict --quiet SHA256SUMS
echo "PASS external desktop installation, shipped example, cleared environment, X11 and 1.1.0 upgrade"
cd "$run"
if [[ -f "$install/docs/studio-installation.md" ]]; then
    mkdir terminal
    (
        cd terminal
        ln -s ../artifacts/"$folder.tar.gz" .
        ln -s ../artifacts/SHA256SUMS .
        guide="$install/docs/studio-installation.md"
        awk '/^```bash$/{in_block=1;next}/^```$/{in_block=0}in_block' "$guide" > check.sh
        awk '/^```fish$/{in_block=1;next}/^```$/{in_block=0}in_block' "$guide" > check.fish
        grep -F 'sha256sum --check --strict' check.sh
        grep -F 'bin/groove studio --native --check-display' check.fish
        xvfb-run -a -s '-screen 0 1440x920x24 +extension GLX' bash check.sh
        cd desktop
        awk '/^```sh$/{block=1;next}/^```$/{block=0} block' docs/studio-model-projects.md > model-guide.sh
        grep -F 'model pack' model-guide.sh
        xvfb-run -a -s '-screen 0 1440x920x24 +extension GLX' bash -e -o pipefail model-guide.sh
        cmp examples/replay/coords.txt restored/coords.txt
        cmp examples/replay/A.mol restored/A.mol
        grep -F 'nItr = 7' restored/model.inp
        echo "PASS installed project guide, template display and portable edit"
        xvfb-run -a -s '-screen 0 1440x920x24 +extension GLX' fish --no-config ../check.fish
        timeout 80s xvfb-run -a -s '-screen 0 1440x920x24 +extension GLX' \
            bash "$run/source/rust/pbs/trajectory_tutorial.sh" "$tools/x11_drive"
    )
    echo "PASS literal Bash and Fish guides"
fi
