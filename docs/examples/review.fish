#!/usr/bin/env fish
# Same example for Fish. Supply a new destination for each export.
if test (count $argv) -ne 2
    echo 'Usage: fish review.fish STUDY NEW_EXPORT' >&2
    exit 2
end
set columns --column 'A(c)' --column 'A(q)' --column 'A(c!1).A(q!1)'
groove experiment columns "$argv[1]"; or exit 1
groove experiment compare "$argv[1]" $columns --row 2; or exit 1
groove experiment compare "$argv[1]" $columns --last; or exit 1
groove experiment export "$argv[1]" $columns --out "$argv[2]"; or exit 1
