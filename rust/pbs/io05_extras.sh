#!/bin/bash
# Exercise each advertised light environment independently. Run from the PBS directory.
set -euo pipefail
wheel=$1
cache=$2
py=$3
mkdir -p extras
for mode in bare analysis plots notebook; do
    interpreter="extras/$mode/bin/python"
    "$py" -m venv "extras/$mode"
    spec=$wheel
    if [[ $mode != bare ]]; then spec+="[$mode]"; fi
    "$interpreter" -Im pip --isolated --disable-pip-version-check --no-cache-dir install \
        --no-index --find-links "$cache" --no-compile "$spec" >"extras/$mode.log" 2>&1 || {
            tail -15 "extras/$mode.log"
            exit 1
        }
    "$interpreter" -Im pip --isolated check
    "$interpreter" -IBu source/rust/python/tests/pyextras.py "$mode"
    if [[ $mode == notebook ]]; then
        "$interpreter" -IBu source/rust/python/tests/pynotebook.py
    fi
done
