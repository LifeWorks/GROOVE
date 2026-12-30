#!/bin/bash
set -euo pipefail
sources=${1:?installed sources}
wheel=${2:?candidate wheel}
py=${3:?system Python}
scripts=$sources/rust/python/tests
name=groove_nerdss-0.8.0-cp310-abi3-manylinux_2_34_x86_64.whl
[[ $(uname -sm) == "Linux x86_64" ]]
# Exercise an offline in-place wheel upgrade in a disposable venv.
(
    cd "$STUDIO_PREVIOUS"
    test "$(awk -v target="$name" '$2 == target {n++} END{print n+0}' SHA256SUMS)" = 1
    grep '  groove_nerdss-0\.8\.0-.*\.whl$' SHA256SUMS | sha256sum -c --strict -
)
"$py" -IB "$sources/rust/python/install.py" "$STUDIO_PREVIOUS/$name" \
    "$PWD/upgrade" > previous.log
upgrade="$PWD/upgrade/bin/python"
"$upgrade" -IBc 'import groove, platform; assert platform.machine() == "x86_64"; assert groove.__version__ == "0.8.0"'
"$upgrade" -Im pip --isolated --disable-pip-version-check --no-cache-dir install \
    --no-compile --no-index --only-binary=:all: --upgrade "$wheel"
"$upgrade" -Im pip --isolated check
"$upgrade" -IB "$scripts/wheel_smoke.py" "$wheel" linux-x86_64 --installed
"$upgrade" -IB -m groove migrate inspect "$sources/docs/migration-examples" --json > upgraded.json
echo "PASS isolated 0.8.0 to 0.9.0 upgrade, data, model and migration"
