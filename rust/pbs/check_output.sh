#!/bin/bash
# Check the directive block that qsub reads before the first command.
set -eu
cd "$(dirname "$0")"
shopt -s globstar nullglob
for script in **/*.pbs; do
    bash -n "$script"
    if ! awk '
        /^[[:space:]]*[^#[:space:]]/ { exit }
        $1 == "#PBS" && $2 == "-R" { remove = ($3 == "oe" || $3 == "eo") }
        END { exit !remove }
    ' "$script"; then
        echo "$script needs #PBS -R oe before the first command" >&2
        exit 1
    fi
    if ! grep -Eq '^[[:space:]]*exec[[:space:]]+>.*job\.log.*2>&1' "$script"; then
        echo "$script needs to redirect stdout and stderr to its own job.log" >&2
        exit 1
    fi
done
