#!/usr/bin/env bash
# Read a completed tutorial study. Run from outside the study in a compute allocation on Kodiak.
set -euo pipefail
[[ $# == 2 ]] || { echo "Usage: bash review.sh STUDY NEW_EXPORT" >&2; exit 2; }
columns=(--column 'A(c)' --column 'A(q)' --column 'A(c!1).A(q!1)')
groove experiment columns "$1"
groove experiment compare "$1" "${columns[@]}" --row 2
groove experiment compare "$1" "${columns[@]}" --last
groove experiment export "$1" "${columns[@]}" --out "$2"
