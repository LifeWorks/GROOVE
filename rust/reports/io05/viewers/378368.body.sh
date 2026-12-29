cd "$run"
mkdir wheels
unset PYTHONPATH
"$py" -V
getconf GNU_LIBC_VERSION
"$py" -m venv python
p="$run/python/bin/python"
pipcmd(){ "$p" -m pip --isolated --disable-pip-version-check --no-cache-dir "$@"; }
cat >requirements.in <<'REQ'
ioNERDSS[ovito_rendering]==2.2.5
ovito>=3.15
numpy>=2
pandas<3
pytest
REQ
pipcmd download --no-input --only-binary=:all: --retries 2 --timeout 40 --index-url https://pypi.org/simple -r requirements.in -d wheels >fetch.log 2>&1 || { tail -18 fetch.log; exit 1; }
(cd wheels; sha256sum *.whl > ../SHA256SUMS)
pipcmd install --no-index --no-compile --find-links wheels -r requirements.in >install.log 2>&1 || { tail -12 install.log; exit 1; }
pipcmd check
pipcmd freeze >py312.lock
du -sh wheels
export HOME="$run/home" QT_QPA_PLATFORM=offscreen OVITO_GUI_MODE=0
"$p" -I -B - <<'PY'
import importlib.metadata as md
for d in ["ovito","numpy","ioNERDSS","PySide6-Essentials","pandas","imageio"]:
    print(d,md.version(d))
import ovito
from ovito.vis import Viewport
from ionerdss.ovito_visualizer import visualize_trajectory_ovito
from ionerdss.analysis.visualization.trajectory_movie import render_trajectory_movie
print(ovito.version_string,Viewport,visualize_trajectory_ovito,render_trajectory_movie)
PY
