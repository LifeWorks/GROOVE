#!/bin/bash
# Build a private, local CPython 3.12 cache from the exact saved files.
set -euo pipefail
src=$1
stack=$2
codec=$3
dest=$4
mkdir "$dest"
cat "$src/rust/reports/io05/environment/SHA256SUMS" \
    "$src/rust/reports/io05/visuals/codec.sha256" > "$dest/SHA256SUMS"
cp "$src/rust/reports/io05/environment/py312.lock" "$dest/requirements.txt"
echo 'imageio-ffmpeg==0.6.0' >> "$dest/requirements.txt"
while read -r digest name; do
    [[ $digest =~ ^[a-f0-9]{64}$ && $name == *.whl && $name != */* ]]
    from=$stack
    if [[ $name == imageio_ffmpeg-* ]]; then from=$codec; fi
    cp "$from/$name" "$dest/$name"
done < "$dest/SHA256SUMS"
(cd "$dest" && sha256sum -c --quiet --strict SHA256SUMS)
echo "Verified $(wc -l < "$dest/SHA256SUMS") cached wheels for local use only"
