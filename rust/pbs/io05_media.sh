#!/bin/bash
# Sourced by io05_python.sh. Viewer checks use separate Python installations.
set -euo pipefail
export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
export HOME="$run/home" XDG_RUNTIME_DIR="$run/tmp/runtime" LIBGL_ALWAYS_SOFTWARE=1
mkdir -p -m 700 "$XDG_RUNTIME_DIR"
if [[ $STAGE == pymedia ]]; then
    cd "$run/source"
    cargo fmt --all --check
    cargo clippy --offline --locked --bin groove --test workflow -- -D warnings
    cargo test --offline --locked --test workflow workflow_help_preserves_the_requested_entrypoint
    export GROOVE_TEST_EXECUTABLE="$CARGO_TARGET_DIR/debug/groove"
    export GROOVE_TEST_FIXTURE="$run/source/rust/tests/fixtures/sites/replay"
    cd "$run"
    export PYTHONPATH="${CODEC_SITE:-$repo/target/pbs/378389.bcm11/extras}"
    "$python" -B "$run/source/rust/python/tests/pymedia.py"
else
    cd "$repo/target/pbs/${MEDIA_JOB:?}/media"
    cp -r replicas "$run"
    cd "$run"
    viewer="$run/source/rust/python/tests/pyviewers.py"
    export GROOVE_WHEEL_SITE=$("$python" -Ic 'import sysconfig; print(sysconfig.get_path("purelib"))')
    ovito="${OVITO_ROOT:-$repo/target/pbs/378368.bcm11/python}"
    pymol="${PYMOL_ROOT:-$repo/target/pbs/378369.bcm11/python}"
    passed=0
    xvfb-run -a -s '-screen 0 1024x768x24 +extension GLX' "$ovito/bin/python" -IB "$viewer" ovito || passed=1
    export GROOVE_DEPS_SITE=$("$stack/python/bin/python" -Ic 'import sysconfig; print(sysconfig.get_path("purelib"))')
    env -u LD_LIBRARY_PATH xvfb-run -a "$pymol/bin/python" -IB "$viewer" pymol || passed=1
    (( passed == 0 ))
fi
echo "PASS $STAGE"
exit 0
