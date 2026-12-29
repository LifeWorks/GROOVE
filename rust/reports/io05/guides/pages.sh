mkdir "$run/source"
git archive "$REVISION" docs rust/{tools/io05_examples.py,src,Cargo.toml,python,tests/fixtures/sites/replay} LICENSE gui.py | tar -xf - -C "$run/source"
old="$repo/target/pbs/378409.bcm11"
release="$repo/target/pbs/378424.bcm11"
diff -qr "$old/source/rust/src" "$run/source/rust/src"
cmp "$old/source/rust/Cargo.toml" "$run/source/rust/Cargo.toml"
diff -qr "$release/source/rust/python" "$run/source/rust/python"
export PATH="$(dirname "$py"):$old/target/debug:$PATH" HOME="$run/home"
export GROOVE_PYTHON="$repo/target/pbs/378423.bcm11/new full/bin/python"
cd "$run"
ln -s "$release/build/wheels" packages
ln -s "$release/wheelhouse" wheelhouse
"$GROOVE_PYTHON" -IBu source/rust/tools/io05_examples.py source --installation --media
