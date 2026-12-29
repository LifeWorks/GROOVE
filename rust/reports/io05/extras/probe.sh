wheel=$(echo "$repo"/target/pbs/378417.bcm11/artifacts/*.whl)
stack=$repo/target/pbs/378345.bcm11
cd "$run"
"$py" -IB - "$wheel" <<'PY'
import sys,zipfile
with zipfile.ZipFile(sys.argv[1]) as z:
 names=z.namelist()
 print("license assets", [n for n in names if 'LICENSE' in n])
 print(z.read(next(n for n in names if n.endswith('METADATA'))).decode())
PY
probe() {
  local mode=$1
  "$py" -m venv "$mode"
  "$mode/bin/python" -Im pip --isolated --disable-pip-version-check install --no-index --no-cache-dir --no-compile --find-links "$stack/wheels" "$wheel[$mode]" >"$mode.log" 2>&1 || { tail -6 "$mode.log"; return 1; }
  "$mode/bin/python" -Im pip --isolated check
  "$mode/bin/python" -IB - "$mode" <<'PY'
from importlib.util import find_spec
import sys,groove
print(sys.argv[1], {mod:find_spec(mod) is not None for mod in ('ionerdss','numpy','pandas','scipy','matplotlib','nbformat')},flush=True)
from groove import Analyzer
print(Analyzer)
PY
}
failed=0
for mode in plots notebook; do probe "$mode" || failed=1; done
exit "$failed"
