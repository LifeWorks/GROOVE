#!/bin/bash
# Run from a new empty test directory inside the Studio job, with source and bin present.
set -euo pipefail
here=$PWD
baseline=${STUDIO_100_PACKAGES:-"$PBS_O_WORKDIR/../stable10/target/verify10/release-100/packages"}
old=groove-1820bcf9a368-x86_64-unknown-linux-gnu
(cd "$baseline" && grep -F "  $old.tar.gz" SHA256SUMS | sha256sum --strict -c -)
tar -xzf "$baseline/$old.tar.gz"
(cd "$old" && sha256sum --check --strict --quiet SHA256SUMS)
test "$("$old/bin/groove" --version)" = "groove 1.0.0"
cp -R source/rust/tests/fixtures/sites/replay deck
(
    cd deck
    "$here/$old/bin/groove" batch start model.inp -c coords.txt --seed 123 --until 2 \
        --out "$here/previous" > "$here/first-100.json"
    "$here/$old/bin/groove" -f model.inp -c coords.txt -s 123 --out "$here/direct-100"
    "$here/bin/groove" -f model.inp -c coords.txt -s 123 --out "$here/direct-110"
)
# Preserve the actual close-contact rejection observed at PBS 378791 (#700).
# Fixed centers do not fix the orientations sampled by the solver.
(
    cd deck
    sed 's/nItr = 5/nItr = 7/' model.inp >model-edited.inp
    for engine in "$here/$old/bin/groove" "$here/bin/groove"; do
        version=$("$engine" --version | cut -d' ' -f2)
        if "$engine" -f model-edited.inp -c coords.txt -s 1802606142 --out "$here/reject-$version" \
            >"$here/reject-$version.log" 2>&1; then exit 1; else test $? -eq 1; fi
        grep -Fx 'groove: overlapping free sites in supplied coordinates' "$here/reject-$version.log"
    done
)
echo "PASS rejected orientation at seed 1802606142 with both the release and the candidate"
sha256sum previous/1/{run.json,DATA/restart.rsdat} > parent.sha256
bash source/rust/pbs/native_interactions.sh upgrade
sha256sum --check --strict parent.sha256
cmp previous/1/DATA/restart.rsdat previous/1/part-001/restart.rsdat
cmp direct-100/restart.rsdat previous/1/part-001/DATA/restart.rsdat
cmp direct-100/restart.rsdat direct-110/restart.rsdat
for f in copy_numbers_time.dat observables_time.dat histogram_complexes_time.dat; do
    cmp "direct-100/$f" "direct-110/$f"
    cmp "direct-100/$f" "previous/1/joined-001/DATA/$f"
done
sha256sum previous/1/part-001/DATA/restart.rsdat direct-{100,110}/restart.rsdat | tee restart.sha256
python3 -IB - <<'PY'
import json
from pathlib import Path
r = json.loads(Path('previous/1/part-001/run.json').read_text())
assert r['groove_version'] == '1.1.0' and r['status'] == 'completed'
assert r['seed'] is None and r['initial_seed'] == 123 and r['stream'] == 'native_checkpoint'
assert json.loads(Path('previous/1/run.json').read_text())['groove_version'] == '1.0.0'
PY
echo "PASS 1.0.0 installed solver to 1.1.0 GUI, archived restart and 3 joined tables"
