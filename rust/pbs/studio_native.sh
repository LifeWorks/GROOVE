#!/bin/bash
# Invoked in a private PBS working directory with two absolute executable paths.
set -euo pipefail
app=$1
driver=$2
"$app" --version
"$app" --help
if env -u DISPLAY "$app" >headless.log 2>&1; then exit 1; fi
grep 'groove inspect' headless.log
mkdir -p project/one/DATA
gzip -dc source/rust/tests/fixtures/io05/one/DATA/copy_numbers_time.dat.gz > project/one/DATA/copy_numbers_time.dat
timeout 50s xvfb-run -a -s '-screen 0 1440x920x24 +extension GLX' bash -eu -c '
    "$1" project --out export > explorer.log 2>&1 &
    app_pid=$!
    trap "kill $app_pid 2>/dev/null || true" EXIT
    "$2"
    wait "$app_pid"
    trap - EXIT
' test "$app" "$driver"
python3 -IB - <<'PY'
import csv
import xml.etree.ElementTree as ET
from pathlib import Path
original = list(csv.reader(Path("project/one/DATA/copy_numbers_time.dat").read_text().splitlines()))
out = list(csv.reader(Path("export/counts.csv").read_text().splitlines()))
assert out[0] == [original[0][0], original[0][3]]
assert [(float(a), int(b)) for a,b in out[1:]] == [(float(t), int(y)) for t,_,_,y in original[1:]]
svg = ET.parse("export/counts.svg").getroot()
assert "A(c!1).A(q!1)" in svg.findtext("{*}title")
points = [(float(e.attrib["data-x"]), float(e.attrib["data-y"])) for e in svg.findall(".//{*}circle")]
assert points == [(float(t), int(y)) for t,_,_,y in original[1:]]
print("PASS exact CSV and SVG title for the third field")
PY
identify view.png
