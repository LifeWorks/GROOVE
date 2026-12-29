#!/bin/bash
# Run inside studio_native.pbs after exporting the requested revision.
set -euo pipefail
run=$PWD
rev=$1
[[ $rev =~ ^[0-9a-f]{40}$ && $run == */target/pbs/"$PBS_JOBID" ]]
version=$(awk -F'"' '/^version = /{print $2; exit}' source/rust/studio/Cargo.toml)
[[ "$version" == 0.6.0 ]]
release="$version-${rev:0:12}"
binary="groove-studio-$release-linux-x86_64"
src="groove-studio-source-$release"
export SOURCE_DATE_EPOCH
SOURCE_DATE_EPOCH=$(git -C "$PBS_O_WORKDIR" show -s --format=%ct "$rev")
mkdir -p "$binary/bin" "$src/.cargo" artifacts unpack
cp -R source/{Cargo.lock,Cargo.toml,LICENSE,rust} "$src/"
cp "$src/LICENSE" "$binary/"
rustc -vV | tee toolchain.txt
grep -Fx "host: x86_64-unknown-linux-gnu" toolchain.txt
{
    echo "GROOVE Studio $version"
    echo "Source revision $rev"
    echo "PBS job $PBS_JOBID"
    cat toolchain.txt
} >"$binary/BUILD.txt"
cp "$binary/BUILD.txt" "$src/"
(
    cd "$src"
    cargo vendor --offline --locked --versioned-dirs --manifest-path rust/studio/Cargo.toml \
        vendor >.cargo/config.toml 2>"$run/vendor.log" || { tail -15 "$run/vendor.log"; exit 1; }
    test -s .cargo/config.toml
)
cat >"$src/README.md" <<'GUIDE'
# GROOVE Studio 0.6.0 native viewer source

The adjacent BUILD.txt identifies this build. Keep the hidden .cargo
directory, the vendor tree and the lockfiles together. Check the file
digests before compiling. With a Linux x86-64 Rust toolchain, Cargo and
a linker, from the extracted root use

    sha256sum --check --strict --quiet SHA256SUMS
    cd rust/studio
    cargo build --release --locked --offline --bin groove-studio

The binary is in target/release unless CARGO_TARGET_DIR is set. It needs
X11 and OpenGL for display. The viewer uses the same Rust table readers
as the serial engine. Rust 1.100.0 was used for qualification. Python
is only needed to run the optional verification scripts.
GUIDE
cat >"$binary/README.md" <<'GUIDE'
# GROOVE Studio 0.6.0 native results preview

Verify the matching archive digest before extracting into a new directory.
This Linux x86-64 application needs X11 and OpenGL. It works without the
Python wheel or a solver. With a display, use the extracted root and open
a run or a project containing runs with DATA/copy_numbers_time.dat.

    sha256sum --check --strict --quiet SHA256SUMS
    bin/groove-studio --version
    bin/groove-studio --help

Use F5 to load a project, F6 to select a column, F7 to export CSV and SVG
and Escape to close. Choose a new output folder. The files retain time
in seconds. To use the optional command alias, put this bin directory
on the current PATH and run groove studio --native from a matching solver
installation. For editing, simulation control or trajectory playback
use the separate Python desktop profile.

See BUILD.txt for the source revision, LICENSE for GROOVE, and
licenses/index.tsv for the Linux dependency inventory including fonts.
The matching groove-studio-source archive supplies the sources, locks,
offline dependencies and build instructions for this binary.
GUIDE

pack() {
    local folder=$1
    (cd "$folder" && find . -type f ! -path ./SHA256SUMS -print0 |
        LC_ALL=C sort -z | xargs -0 sha256sum >SHA256SUMS)
    tar --sort=name --owner=0 --group=0 --numeric-owner --mtime="@$SOURCE_DATE_EPOCH" \
        -cf - "$folder" | gzip -n >"artifacts/$folder.tar.gz"
    tar -xzf "artifacts/$folder.tar.gz" -C unpack
    (cd "unpack/$folder" && sha256sum -c --strict --quiet SHA256SUMS)
}

pack "$src"
mkdir "$run/empty-cargo"
export CARGO_HOME="$run/empty-cargo"
(
    cd "$run/unpack/$src/rust/studio"
    cargo fmt --all --check
    cargo metadata --offline --locked --filter-platform x86_64-unknown-linux-gnu \
        --format-version 1 > "$run/metadata.json"
    cargo build --release --offline --locked --bin groove-studio --example x11_smoke
    cargo clippy --release --locked --offline --no-deps --all-targets -- -D warnings
)
(cd "unpack/$src" && sha256sum -c --strict --quiet SHA256SUMS)
python3 -IB source/rust/tools/studio_notices.py metadata.json "$binary/licenses"
install -m755 "$CARGO_TARGET_DIR/release/groove-studio" "$binary/bin/"
pack "$binary"
app="$run/unpack/$binary/bin/groove-studio"
test "$("$app" --version)" = "groove-studio $version"
sha256sum "$app"
ldd "$app" | tee runtime.txt
if grep -E 'not found|libpython|libmpi|libQt' runtime.txt; then exit 1; fi
bash source/rust/pbs/studio_native.sh "$app" "$CARGO_TARGET_DIR/release/examples/x11_smoke"
(cd "unpack/$binary" && sha256sum -c --strict --quiet SHA256SUMS)
(cd artifacts && sha256sum *.tar.gz | tee SHA256SUMS)
echo "PASS native Studio binary, offline source rebuild and isolated X11 interaction"
