#!/bin/bash
# Generate new observations in an empty PBS directory with the accepted model.
set -euo pipefail
: "${PBS_JOBID:?}"
solver=${1:?}
fixtures=${2:?}
dest=${3:?}
mkdir -p "$dest"
(
    cd "$fixtures/sites/replay"
    "$solver" batch start model.inp -c coords.txt --out "$dest/direct" --seed 123 > "$dest/direct.json"
    "$solver" batch start model.inp -c coords.txt --out "$dest/split" --seed 123 --until 1 > "$dest/split.json"
    "$solver" batch resume "$dest/split" --name finish > "$dest/resume.json"
)
(
    cd "$fixtures/flat_free"
    "$solver" batch start states.inp --out "$dest/states" --seed 123 > "$dest/states.json"
)
cmp "$dest/direct/1/DATA/restart.rsdat" "$dest/split/1/finish/DATA/restart.rsdat"
echo "PASS fixed-seed continuous and resumed solver checkpoints"
