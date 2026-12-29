#!/usr/bin/env bash
# Build the CPython wheel with the unpacked source, installed Rust and a local maturin wheel.
set -euo pipefail
if [[ $# != 2 ]]; then
    echo "Usage: bash rust/python/build-wheel.sh WHEELHOUSE NEW_BUILD_DIRECTORY" >&2
    exit 2
fi
cache=$(cd "$1" && pwd -P)
mkdir "$2"
build=$(cd "$2" && pwd -P)
root=$(cd "$(dirname "$0")/../.." && pwd -P)
py=${PYTHON:-python3}
"$py" -m venv "$build/tools"
"$build/tools/bin/python" -Im pip --isolated --disable-pip-version-check --no-cache-dir install \
    --no-compile --no-index --only-binary=:all: --find-links "$cache" 'maturin==1.17.3'
export CARGO_TARGET_DIR="$build/target" CARGO_NET_OFFLINE=true
export PYO3_PYTHON="$build/tools/bin/python"
if [[ -f $root/.cargo/config.toml && -d $root/vendor ]]; then
    mkdir "$build/cargo"
    export CARGO_HOME="$build/cargo"
fi
cd "$root/rust/python"
"$build/tools/bin/maturin" build --offline --locked --release \
    -i "$PYO3_PYTHON" --compatibility manylinux_2_34 -o "$build/wheels"
(cd "$build/wheels" && sha256sum *.whl | tee SHA256SUMS)
