#!/bin/bash
# Run inside a disposable unpacked desktop, under PBS and Xvfb.
set -euo pipefail
: "${PBS_JOBID:?}" "${DISPLAY:?}"
driver=${1:?path to x11_drive}
guide=docs/studio-trajectory.md
awk '/^```bash$/{emit=1;next} /^```$/{emit=0} emit' "$guide" > ../example.sh
awk '/^```sh$/{emit=1;next} /^```$/{emit=0} emit' "$guide" > ../launch.sh
grep -- '--until 1' ../example.sh
grep -- '--trajectory ../replay-3d/1/finish' ../launch.sh
test ! -e ../replay-3d
bash -eu ../example.sh > ../transcript.jsonl
test -s ../replay-3d/1/finish/DATA/PDB/4.pdb
cmp ../replay-3d/1/DATA/restart.rsdat ../replay-3d/1/finish/restart.rsdat
for shell in bash fish; do
    if [[ "$shell" == fish ]]; then
        fish --no-config ../launch.sh >"../$shell.out" 2>&1 &
    else
        bash -eu ../launch.sh >"../$shell.out" 2>&1 &
    fi
    pid=$!
    trap 'kill "$pid" 2>/dev/null || true' EXIT
    "$driver" <<EOF
expect PDB | Step 0 | Ready
key right
expect PDB | Step 1 | Ready
click 549 277
expect Ready | Row 2
move 1150 750
shot ../$shell-launch
key end
expect PDB | Step 4 | Ready
close
EOF
    wait "$pid"
    trap - EXIT
done
echo "PASS literal trajectory tutorial, original native restart and Bash and Fish window commands"
