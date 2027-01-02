#!/bin/bash
# Used for the development wheel and again with the frozen independently installed CLI.
set -euo pipefail
: "${CLI:?}" "${WHEEL:?}" "${wheels:?}" "${PYTHON:?}" "${suite:?}" "${history:?}"
root=$PWD
doc="$root/source/docs/examples"
bindings="$root/source/rust/python"
checked(){
    local rc=0
    "$@" || rc=$?
    { printf '%s\t' "$rc"; printf '%q ' "$@"; echo; } >> "$root/python-commands.tsv"
    return "$rc"
}
"$PYTHON" --version
sha256sum "$WHEEL" "$CLI"
checked "$CLI" --version
checked "$PYTHON" -IB "$bindings/install.py" "$WHEEL" base
checked "$PYTHON" -IB "$bindings/install.py" "$WHEEL" notebook-env --profile notebook --wheelhouse "$wheels" \
    > install.log 2>&1 || { tail -24 install.log; exit 1; }
base/bin/python -Im pip --disable-pip-version-check list --format=freeze > base-packages.txt
notebook-env/bin/python -Im pip --disable-pip-version-check list --format=freeze > notebook-packages.txt
cp -a "$history/382242.bcm11/study" study
cp -a "$history/382175.bcm11/interrupted" interrupted
cp -a "$seven" review
cp study/plan.json plan.json
checked base/bin/python -IB "$bindings/tests/pyexperiments.py"
checked notebook-env/bin/python -IB "$bindings/tests/experiment_notebook.py" "$doc/experiments.ipynb"
cols=(--column 'A(c)' --column 'A(q)' --column 'A(c!1).A(q!1)')
checked "$CLI" experiment columns study > catalog.json
checked "$CLI" experiment export study "${cols[@]}" --out review-multi > all.json
checked "$CLI" experiment export study "${cols[@]}" --row 2 --out one-row > row.json
checked "$CLI" experiment compare study "${cols[@]}" --last > last.json
checked "$CLI" experiment export study --column 'A(c!1).A(q!1)' --out only-post > bond.json
checked base/bin/python -IBc 'import groove, sys, importlib.metadata as m
print("Reader", sys.executable, groove.__file__, m.version("groove-nerdss"))
assert groove.__version__ == m.version("groove-nerdss") == "1.2.0"
assert groove.__file__.startswith(sys.prefix + "/")'
mkdir offline
cp -a review-multi offline/
checked /usr/bin/python3.11 -IB "$suite/review12_guide.py" python "$root/source/docs" "$root/base/bin/python" "$root" "$root/offline"
checked base/bin/python -IB "$bindings/tests/review.py"
diff -qr retained-live-controls "$history/382242.bcm11/study"
diff -qr review "$seven"
cd "Archive β"
checked "$root/notebook-env/bin/python" -IB "$bindings/tests/experiment_notebook.py" "$doc/experiment-review.ipynb"
test ! -e ../study && test ! -e study
sha256sum executed-review.ipynb ../executed-experiments.ipynb
echo 'PASS both notebooks with isolated offline environments'
