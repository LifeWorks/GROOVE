#!/bin/bash
# Sourced by io05.pbs. Build from the archived revision with local dependencies.
set -euo pipefail
bridge="${BRIDGE_ROOT:-$repo/target/pbs/378346.bcm11}"
stack="${STACK_ROOT:-$repo/target/pbs/378345.bcm11}"
export PYO3_PYTHON="$py"
printf '[source.crates-io]\nreplace-with="vendored-sources"\n[source.vendored-sources]\ndirectory="%s"\n' "$bridge/vendor" > "$CARGO_HOME/config.toml"
cd "$run/source/rust/python"
if [[ $STAGE == pybuild && ! -e Cargo.lock ]]; then
    cargo generate-lockfile --offline
fi
cargo fmt --all --check
cargo clippy --offline --locked -- -D warnings
"$bridge/build/bin/maturin" build --locked --offline -i "$py" --compatibility linux -o "$run/artifacts"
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
print("bare extension", groove.__version__, groove.__file__)
PY
if [[ $STAGE == pybuild ]]; then
    echo "PASS $STAGE"
    exit 0
fi
install_local -r "$stack/requirements.in"
"$python" -m pip --isolated check
export PATH="$run/python/bin:$PATH"
if [[ $STAGE == pyanalysis ]]; then
    data="${IO_DATA:-$(realpath "$repo/../../../../GROOVE-main/target/pbs/377792.bcm11")}"
    mkdir -p "$run/observations"
    while read -r digest file; do
        dest="$run/observations/$file"
        mkdir -p "$(dirname "$dest")"
        cp "$data/$file" "$dest"
        gzip -n -c "$dest" > "$dest.gz"
    done < "$run/source/rust/reports/ionerdss/377792.files.sha256"
    (cd "$run/observations" && sha256sum -c "$run/source/rust/reports/ionerdss/377792.files.sha256")
fi
"$python" -B "$run/source/rust/python/tests/$STAGE.py"
echo "PASS $STAGE"
exit 0
