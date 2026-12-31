#!/bin/bash
# Read back the installed desktop, PBS example and wheel on the same plan.
# This script runs only inside experiments.pbs, under the selected worktree.
set -euo pipefail
repo=${PBS_O_WORKDIR:?}
test "$PWD" = "$repo/target/pbs/${PBS_JOBID:?}"
rev=${REVISION:?}
[[ ${COLLECTION_JOB:?} =~ ^[0-9]+\.bcm11$ && ${EXAMPLE_JOB:?} =~ ^[0-9]+\.bcm11$ ]]
area="$repo/target/pbs/$COLLECTION_JOB"
dist="$area/packages"
batch="$repo/target/pbs/$EXAMPLE_JOB"
test "$(cat "$area/revision.txt")" = "$rev"
grep -Fxq 'exit=0' "$batch/job.log"
(cd "$dist" && sha256sum -c --strict SHA256SUMS)
getjob() {
    awk -F '\t' -v name="$1" -v sha="$rev" '$1==name && $4==sha {print $2}' "$area/artifacts.tsv"
}
studio=$(getjob "groove-studio-1.1.0-${rev:0:12}-linux-x86_64.tar.gz")
wheel=$(getjob "groove_nerdss-1.1.0-cp310-abi3-manylinux_2_34_x86_64.whl")
[[ "$studio" =~ ^[0-9]+\.bcm11$ && "$wheel" =~ ^[0-9]+\.bcm11$ ]]
desktop="$repo/target/pbs/$studio/installed/experiments"
python="$repo/target/pbs/$wheel"
echo "Verifying $rev from $COLLECTION_JOB, Studio $studio, Python $wheel, PBS $EXAMPLE_JOB"
export LD_LIBRARY_PATH="/usr/local/python/3.12.8/lib:${LD_LIBRARY_PATH:-}"
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1 MPLBACKEND=Agg
export MPLCONFIGDIR="$PWD/tmp/plots"
mkdir serial
tar xzf "$dist/groove-${rev:0:12}-x86_64-unknown-linux-gnu.tar.gz" --strip-components=1 -C serial
(cd serial && sha256sum -c --quiet --strict SHA256SUMS)
grep -Fx "Source revision $rev" serial/BUILD.txt
export PATH="$PWD/serial/bin:${CARGO_HOME%/.cargo}/.linuxbrew/bin:$PATH"
test "$(groove --version)" = "groove 1.1.0"
test "$(nerdss-data --version)" = "nerdss-data 1.1.0"
# Work with copies of the transported tree. No writing to earlier jobs.
cp -a "$desktop"/{study,review,plan.json} .
cp -a "$repo/target/pbs/382175.bcm11/interrupted" .
groove experiment status study > cross-status.json
cmp cross-status.json review/status.json
groove experiment export study --out review-again > cross-comparison.json
diff -qr review review-again
cmp cross-comparison.json review/comparison.json
for file in plan.json comparison.json comparison.svg observations.csv summary.csv sensitivity.csv; do
    cmp "review/$file" "$batch/review/$file"
done
for file in observations.csv summary.csv sensitivity.csv comparison.svg; do
    cmp "review/$file" "serial/src/rust/reports/experiments11/controls/$file"
done
fish --no-config serial/src/docs/examples/experiment.fish report study > fish-installed.log
bash serial/src/docs/examples/experiment.sh prepare "prepared study" > bash-installed.log
cmp "prepared study/plan.json" plan.json
cmp plan.json "$batch/plan.json"
groove experiment run review/plan.json --out reproduced --task c001-r001 > replay.json
"$python/base/bin/python" -IB source/rust/python/tests/pyexperiments.py
"$python/full/bin/python" -IB source/rust/python/tests/experiment_notebook.py serial/src/docs/examples/experiments.ipynb
"$python/base/bin/python" -IB source/rust/pbs/experiments_identity.py "$studio" "$batch" "$repo/target/pbs/382175.bcm11"
# Read all archives in the manifest again after exercising the installed clients.
(cd serial && sha256sum -c --quiet --strict SHA256SUMS)
(cd "$dist" && sha256sum -c --strict --quiet SHA256SUMS)
echo "PASS installed experiment package readback"
