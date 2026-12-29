cd "$run"
export HOME="$run/home"
export MAMBA_ROOT_PREFIX="$run/mroot" CONDA_PKGS_DIRS="$run/mroot/pkgs"
unset PYTHONPATH
"$py" -B - <<'PY'
import hashlib,json,urllib.request,pathlib
root=pathlib.Path(".")
def get(url):
    with urllib.request.urlopen(url,timeout=50) as f:
        return f.read()
data=get("https://api.anaconda.org/package/conda-forge/micromamba")
(root/"micromamba.json").write_bytes(data)
entries=[r for r in json.loads(data)["files"] if r["basename"].startswith("linux-64/") and r["basename"].endswith(".tar.bz2") and "main" in r["labels"] and r.get("sha256")]
info=max(entries,key=lambda r:r["upload_time"])
print(info['basename'],info['sha256'],flush=True)
content=get("https://conda.anaconda.org/conda-forge/"+info["basename"])
assert hashlib.sha256(content).hexdigest()==info["sha256"]
(root/"micromamba.tar.bz2").write_bytes(content)
PY
tar -xjf micromamba.tar.bz2 bin/micromamba
bin/micromamba --version
bin/micromamba create --no-rc --yes --override-channels -c conda-forge -p "$run/python" python=3.12 pymol-open-source pillow 'numpy<2' >create.log 2>&1 || { tail -15 create.log; exit 1; }
bin/micromamba list --no-rc -p "$run/python" --explicit > explicit.txt
unset LD_LIBRARY_PATH
"$run/python/bin/python" -IB - <<'PY'
from pymol import cmd
import numpy
print("PyMOL",cmd.get_version(),"NumPy",numpy.__version__)
PY
