#!/bin/bash
# Run in a separate writable directory. On Kodiak run inside a PBS allocation.
set -euo pipefail
examples=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
destination=${2:?use prepare NEW_PROJECT or run PROJECT}
case "${1:-}" in
    prepare)
        mkdir -- "$destination"
        cd -- "$destination"
        cp "$examples/experiment.json" .
        groove model example --out example
        groove check example/model.inp
        groove experiment create experiment.json --out plan.json > frozen.json
        groove experiment preview plan.json --out study --check-source experiment.json > preview.json
        test ! -e study
        cat preview.json
        ;;
    run)
        cd -- "$destination"
        groove experiment preview plan.json --out study --check-source experiment.json
        groove experiment run plan.json --out study --jobs "${JOBS:-2}" --check-source experiment.json
        groove experiment status study
        groove experiment compare study --row 2
        groove experiment export study --out review
        ;;
    *) echo "Choose prepare or run" >&2; exit 2 ;;
esac
