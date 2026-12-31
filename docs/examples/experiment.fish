#!/usr/bin/env fish
# Use this instead of the Bash run step, or inspect a completed study.
if test (count $argv) -ne 2
    echo 'Use run PROJECT or report STUDY' >&2
    exit 2
end
switch $argv[1]
    case run
        cd -- "$argv[2]"; or exit 1
        groove experiment preview plan.json --out study --check-source experiment.json; or exit 1
        groove experiment run plan.json --out study --jobs 2 --check-source experiment.json; or exit 1
        groove experiment export study --out review; or exit 1
        set root study
    case report
        set root "$argv[2]"
    case '*'
        echo 'Choose run or report' >&2
        exit 2
end
groove experiment status "$root"; or exit 1
groove experiment compare "$root" --time 3e-07; or exit 1
groove experiment compare "$root" --last; or exit 1
