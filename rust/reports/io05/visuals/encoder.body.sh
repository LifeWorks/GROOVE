cd "$run"
export HOME=$run/home XDG_RUNTIME_DIR="$run/tmp/runtime"
mkdir -m 700 "$XDG_RUNTIME_DIR"
type -a ffmpeg
ffmpeg -hide_banner -encoders 2>/dev/null | grep -E '264|VP9|mpeg4'
export python=$repo/target/pbs/378345.bcm11/python/bin/python
"$python" -B -m pip --isolated --disable-pip-version-check --no-cache-dir download --only-binary=:all: --no-deps -d wheels imageio-ffmpeg==0.6.0
"$python" -B -m pip --isolated --disable-pip-version-check --no-cache-dir install --no-index --no-compile --no-deps --target "$run/extras" wheels/*.whl
(cd wheels; sha256sum *.whl > SHA256SUMS)
export PYTHONPATH="$run/extras"
exe=$("$python" -B -c 'import imageio_ffmpeg; print(imageio_ffmpeg.get_ffmpeg_exe())')
"$exe" -hide_banner -encoders 2>/dev/null | grep libx264
echo "$exe"
