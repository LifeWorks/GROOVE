cd "$run"
export HOME=$run/home XDG_RUNTIME_DIR="$run/tmp/runtime" LIBGL_ALWAYS_SOFTWARE=1
mkdir -m 700 "$XDG_RUNTIME_DIR"
export python=$repo/target/pbs/378345.bcm11/python/bin/python
export MAMBA_ROOT_PREFIX="$run/mroot" CONDA_PKGS_DIRS="$run/mroot/pkgs"
mm=$repo/target/pbs/378369.bcm11/bin/micromamba
plugin="$(dirname "$python")"/../lib/python3.12/site-packages/PyQt6/Qt6/plugins/platforms/libqxcb.so
ldd "$plugin" | grep 'not found' || true
"$mm" create --no-rc --yes --override-channels -c conda-forge -p "$run/x11" xcb-util-cursor >create.log 2>&1 || { tail -15 create.log; exit 1; }
"$mm" list --no-rc -p "$run/x11" --explicit > explicit.txt
export LD_LIBRARY_PATH="$LD_LIBRARY_PATH:$run/x11/lib"
ldd "$plugin" | grep 'not found' || true
xvfb-run -a -s '-screen 0 1440x1024x24 +extension GLX' "$python" -Bu - <<'PY'
import tkinter
import ionerdss.nerdss_guis.gui as tk
root = tkinter.Tk()
root.update()
print("Tk", root.winfo_screenwidth())
root.destroy()
from ionerdss.nerdss_guis.nerdss import SimulationApp
from PyQt6.QtWidgets import QApplication
app=QApplication([])
win=SimulationApp()
win.show()
app.processEvents()
print("Qt",win.windowTitle())
win.close()
PY
