mkdir "$run/source"
git archive "$REVISION" Cargo.toml Cargo.lock gui.py rust/{Cargo.toml,src,rayon,python,mpi,hybrid,rsmpi,cuda} | tar -xf - -C "$run/source"
archive="$repo/target/pbs/378404.bcm11"
(cd "$archive"; sha256sum -c SHA256SUMS)
gzip -cn "$archive/manifest.tsv" > "$run/manifest.tsv.gz"
cd "$run/source"
for f in Cargo.toml rust/{rayon,mpi,hybrid,rsmpi,python,cuda}/Cargo.toml; do
   cargo metadata --locked --offline --manifest-path "$f" --no-deps --format-version 1 | "$py" -c 'import sys,json;d=json.load(sys.stdin);p=d["packages"][0];print(p["name"],p["version"]);assert p["version"]==("0.1.0" if p["name"]=="groove-cuda-probe" else "0.5.0")'
done
bridge="$repo/target/pbs/378346.bcm11"
cp "$bridge/vendor.toml" "$CARGO_HOME/config.toml"
export PYO3_PYTHON="$py"
cargo build --locked --offline --release --lib
cd rust/python
"$bridge/build/bin/maturin" build --locked --offline --release -i "$py" --compatibility linux -o "$run/artifacts"
cd "$run"
"$py" -m venv "$run/python"
python="$run/python/bin/python"
"$python" -Im pip --isolated --disable-pip-version-check --no-cache-dir install --no-index --no-compile "$run"/artifacts/*.whl
stack="$repo/target/pbs/378345.bcm11"
local_site=$("$python" -Ic 'import sysconfig; print(sysconfig.get_path("purelib"))')
ref_site=$("$stack/python/bin/python" -Ic 'import sysconfig; print(sysconfig.get_path("purelib"))')
printf '%s\n' "$ref_site" >"$local_site/io05.pth"
"$python" -Im pip --isolated check
"$python" -IBu - "$archive" <<'PY'
import sys, tarfile, tempfile
from pathlib import Path
import groove, ionerdss
import numpy as np
from groove.analysis.io import parser as gp
from ionerdss.analysis.io import parser as ip
from ionerdss.analysis import Analyzer
print("versions",groove.__version__,ionerdss.__version__)
with tempfile.TemporaryDirectory(dir="/tmp") as tmp, tarfile.open(Path(sys.argv[1]) / "observations.tar.gz") as t:
    keys=["series/","history/","collection/r0000/","collection/r0018/","collection/r1000/"]
    t.extractall(tmp,filter="data",members=(i for i in t if i.name.startswith(tuple(keys))))
    history=Path(tmp)/"history/transition_matrix_time.dat"
    for p,a in [(ip,Analyzer),(gp,groove.Analyzer)]:
        ts,lt=p.parse_transition_file(history)
        print(a.__module__,[(r["time"],r["matrix"].shape,r["matrix"].sum()) for r in ts],len(lt))
        for key in ("collection","series"):
            for s in a(Path(tmp)/key).simulations:
                d=s.data
                print(s.id,d.copy_numbers.shape,d.hist_matrix.shape,len(d.transitions),len(d.lifetimes),d.hist_comps[:2])
print("PASS preflight")
PY
