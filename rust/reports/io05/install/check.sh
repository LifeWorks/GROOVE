mkdir "$run/source"
git archive "$REVISION" LICENSE gui.py rust/{python,pbs/io05_wheels.sh,reports/io05/environment,reports/io05/visuals/codec.sha256,tests/fixtures/io05} | tar -xf - -C "$run/source"
cd "$run"
old=$repo/target/pbs/378422.bcm11
diff -qr "$old/source/rust/python/python" source/rust/python/python
diff -qr "$old/source/rust/python/src" source/rust/python/src
cmp "$old/source/rust/python/pyproject.toml" source/rust/python/pyproject.toml
bash source/rust/pbs/io05_wheels.sh "$run/source" "$repo/target/pbs/378345.bcm11/wheels" "$repo/target/pbs/378389.bcm11/wheels" "$run/wheelhouse"
wheel=$(echo "$old"/artifacts/*.whl)
export HOME=$run/home
test_install() {
  mode="$1"; prefix="$run/new $mode"; shift
  "$py" -IB source/rust/python/install.py "$wheel" "$prefix" "$@" >"$run/$mode.log" 2>&1 || { tail -15 "$run/$mode.log"; return 1; }
  if "$py" -IB source/rust/python/install.py "$wheel" "$prefix" > "retry-$mode.txt" 2>&1; then exit 1;fi
  grep 'already exists' "retry-$mode.txt"
  "$prefix/bin/python" -Im pip --isolated check
}
test_install bare
"$prefix/bin/python" -IB source/rust/python/tests/pyextras.py bare
test_install full --profile full --wheelhouse "$run/wheelhouse"
"$prefix/bin/python" -IB - <<'PY'
from pathlib import Path
import groove,ionerdss
from importlib.metadata import version
from groove import Analyzer, Simulation, System
import imageio_ffmpeg, nbclient, simulariumio, PyQt6, pyqtgraph, tkinter
print(groove.__version__,version("ioNERDSS"),version("PyQt6"))
assert System is ionerdss.System
assert not (Analyzer is ionerdss.Analyzer or Simulation is ionerdss.Simulation)
assert len(Analyzer("bare").get_simulation(0).data.copy_numbers)==5
print("PASS complete extra group and data loading")
PY
