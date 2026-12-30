#!/bin/bash
# Sourced by io05.pbs. Build from the archived revision with local dependencies.
set -euo pipefail
bridge="${BRIDGE_ROOT:-$repo/target/pbs/378346.bcm11}"
stack="${STACK_ROOT:-$repo/target/pbs/378345.bcm11}"
export PYO3_PYTHON="$py"
printf '[source.crates-io]\nreplace-with="vendored-sources"\n[source.vendored-sources]\ndirectory="%s"\n' "$bridge/vendor" > "$CARGO_HOME/config.toml"
cd "$run/source/rust/python"
saved="${REUSE_PYTHON_JOB:-}"
if [[ -n $saved ]]; then
    [[ $saved =~ ^[0-9]+\.bcm11$ ]]
    old="$repo/target/pbs/$saved"
    for path in gui.py rust/Cargo.toml rust/src rust/python/{Cargo.lock,Cargo.toml,pyproject.toml,src,python}; do
        diff -qr "$old/source/$path" "$run/source/$path"
    done
    python="$old/python/bin/python"
    echo "Reusing identical sources installed by $saved"
    cd "$run"
else
if [[ $STAGE == pybuild && ! -e Cargo.lock ]]; then
    cargo generate-lockfile --offline
fi
cargo fmt --all --check
cargo clippy --offline --locked -- -D warnings
"$bridge/build/bin/maturin" build --locked --offline -i "$py" --compatibility linux -o "$run/artifacts"
if [[ $STAGE == pyextras ]]; then
    cd "$run"
    bash source/rust/pbs/io05_extras.sh "$run"/artifacts/*.whl "$stack/wheels" "$py"
    echo "PASS pyextras"
    exit 0
fi
"$py" -m venv "$run/python"
python="$run/python/bin/python"
cd "$run"
install_local(){
    "$python" -m pip --isolated --disable-pip-version-check --no-cache-dir install --no-index --find-links "$stack/wheels" --no-compile "$@" >>"$run/install.log" 2>&1 || {
        tail -15 "$run/install.log"
        return 1
    }
}
install_local "$run"/artifacts/*.whl
"$python" -I -B - <<'PY'
import importlib.util
import groove
assert all(importlib.util.find_spec(name) is None for name in ("numpy", "pandas", "ionerdss", "matplotlib"))
assert groove.analyze(["counts","--help"]).startswith("nerdss-data counts")
try:
    groove.compat.System
except ImportError as error:
    assert "compat" in str(error)
else:
    raise AssertionError("optional reference present in empty environment")
assert groove.System is groove.SystemRecords
assert groove.Simulation.__module__.startswith("groove.")
print("bare extension", groove.__version__, groove.__file__)
PY
if [[ $STAGE == pybuild ]]; then
    echo "PASS $STAGE"
    exit 0
fi
# Only deployment checks need to reinstall the complete scientific stack.
# Point the job-local development venv at the read-only PBS reference packages.
if [[ $STAGE == pyanalysis ]]; then
    install_local -r "$stack/requirements.in"
else
    local_site=$("$python" -c 'import sysconfig; print(sysconfig.get_path("purelib"))')
    ref_site=$("$stack/python/bin/python" -c 'import sysconfig; print(sysconfig.get_path("purelib"))')
    printf '%s\n' "$ref_site" >"$local_site/io05.pth"
fi
fi
"$python" -m pip --isolated check
export PATH="$(dirname "$python"):$PATH"
if [[ $STAGE == pymedia || $STAGE == pyviewers || $STAGE == pygui ]]; then
    source "$run/source/rust/pbs/io05_media.sh"
fi
if [[ $STAGE == pybatch ]]; then
    reference="$repo/../../../../GROOVE-main/target/pbs/377788.bcm11/home/Downloads"
    export GROOVE_TEST_SERIAL="${GROOVE_TEST_SERIAL:-$reference/groove-d6493a2a1a0c-x86_64-unknown-linux-gnu.tar.gz}"
fi
if [[ $STAGE == pyanalysis ]]; then
    data="$run/source/rust/tests/fixtures/io05"
    mkdir -p "$run/observations"
    while read -r digest file; do
        dest="$run/observations/$file"
        mkdir -p "$(dirname "$dest")"
        gzip -dc "$data/$file.gz" > "$dest"
    done < "$run/source/rust/reports/ionerdss/377792.files.sha256"
    (cd "$run/observations" && sha256sum -c "$run/source/rust/reports/ionerdss/377792.files.sha256")
fi
"$python" -B "$run/source/rust/python/tests/$STAGE.py"
echo "PASS $STAGE"
exit 0
