#!/bin/bash
# Run inside an allocation, from the source export corresponding to the wheel.
set -euo pipefail
wheel=$1
records=$2
output="$records/installed-interpreters.tsv"
printf "interpreter\texit\n" > "$output"
rc=0
sha256sum "$wheel"
for version in 3.10.4 system311 3.12.8 3.13.0 3.14.6; do
    exe=/usr/local/python/$version/bin/python3
    if [[ $version == system311 ]]; then exe=/usr/bin/python3.11; fi
    if [[ ! -x $exe ]]; then echo "Unavailable host interpreter $exe"; continue; fi
    log="$records/python-$version.log"
    code=0
    env LD_LIBRARY_PATH="/usr/local/python/$version/lib:${LD_LIBRARY_PATH:-}" \
        "$exe" -IB rust/python/tests/wheel_smoke.py "$wheel" linux-x86_64 >"$log" 2>&1 || code=$?
    if ((code)); then tail -20 "$log"; rc=1; else tail -1 "$log"; fi
    printf "%s\t%s\n" "$version" "$code" >>"$output"
done
exit "$rc"
