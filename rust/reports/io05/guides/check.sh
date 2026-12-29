mkdir "$run/source"
git archive "$REVISION" docs rust/{src,Cargo.toml,tests/fixtures/sites/replay,python/python} gui.py | tar -xf - -C "$run/source"
old="$repo/target/pbs/378409.bcm11"
diff -qr "$old/source/rust/src" "$run/source/rust/src"
cmp "$old/source/rust/Cargo.toml" "$run/source/rust/Cargo.toml"
export PATH="$old/target/debug:$PATH" HOME="$run/home"
python="$repo/target/pbs/378423.bcm11/new full/bin/python"
diff -qr "$repo/target/pbs/378422.bcm11/source/rust/python/python" "$run/source/rust/python/python"
cd "$run"
cp -R source/rust/tests/fixtures/sites/replay shell
cd shell
sed -n '/^```bash$/,/^```$/p' ../source/docs/analysis.md | sed '/^```/d' > commands.sh
test -s commands.sh
bash -e commands.sh
cd ..
"$python" -IBu source/docs/examples/replay.py "$(command -v groove)" "two runs"
for r in 1 2;do diff -qr "shell/replicas/$r/DATA" "two runs/nerdss_output/$r/DATA";done
"$python" -IB - <<'PY'
import pandas as pd
a=pd.read_csv("shell/ensemble.csv")
b=pd.read_csv("two runs/ensemble.csv")
pd.testing.assert_frame_equal(a,b,check_exact=True)
print("PASS CLI and Python seed-specific outputs and full statistics")
PY
