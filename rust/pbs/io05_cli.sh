#!/usr/bin/env bash
# Exercise the published commands with isolated, identical working directories.
set -euo pipefail
run=$1
py=$2
examples="$PWD/docs/examples"
fixture="$PWD/rust/tests/fixtures/sites/replay"
export PATH="$CARGO_TARGET_DIR/debug:$PWD/rust/tools:$PATH"
groove study --help >"$run/study-help.txt"
grep -q 'doctor' "$run/study-help.txt"
fish --version
for shell in bash fish; do
    mkdir "$run/$shell"
    (
        cd "$run/$shell"
        cp "$fixture"/{model.inp,A.mol,coords.txt} .
        if [[ $shell == bash ]]; then
            bash --noprofile --norc "$examples/workflow.sh"
        else
            fish --no-config "$examples/workflow.sh"
        fi
        nerdss-rs -f model.inp -c coords.txt -s 123 --out old
        nerdss-data counts --column 'A(c)' old/copy_numbers_time.dat > old.csv
        cmp old/restart.rsdat direct/restart.rsdat
        cmp second/restart.rsdat direct/restart.rsdat
        cmp direct/restart.rsdat replicas/1/DATA/restart.rsdat
        cmp counts.csv old.csv
        cmp direct/copy_numbers_time.dat joined.csv
        groove plot - --y 'A(c)' --out - < counts.csv > pipe.svg
        "$py" - "$shell" <<'PY'
import csv
import json
import sys
from xml.etree import ElementTree as ET

def read(name):
    with open(name + ".json") as file:
        return json.load(file)

assert read("model")["kind"] == "inp"
assert len(read("runs")) == len(read("status")) == 2
summary = read("ensemble")
assert len(summary) >= 4 and all(row["n"] == 2 for row in summary)
rows = list(csv.DictReader(open("counts.csv")))
for name in ["counts.svg", "pipe.svg"]:
    doc = ET.parse(name)
    samples = doc.findall(".//{http://www.w3.org/2000/svg}circle")
    assert [(float(s.get("data-x")), float(s.get("data-y"))) for s in samples] == [
        (float(row["Time (s)"]), float(row["A(c)"])) for row in rows
    ]
    if name == "counts.svg":
        assert doc.getroot().get("data-ymax") == "4"
        assert doc.find("{http://www.w3.org/2000/svg}title").text == "Sites & time"
        assert all(float(s.get("cy")) == 425 - 350 * float(s.get("data-y")) / 4 for s in samples)
print(sys.argv[1], "validated", len(rows), "samples, SVG coordinates, title, stdin/stdout, JSON, old flags, seeds and replay")
PY
    )
done
for item in counts.svg pipe.svg direct/restart.rsdat ensemble.json sizes.csv lifetimes.csv transitions.csv; do
    cmp "$run/bash/$item" "$run/fish/$item"
done
echo "Bash and Fish produce identical results"
