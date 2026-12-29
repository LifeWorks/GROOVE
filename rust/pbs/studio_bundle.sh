#!/bin/bash
# Run inside studio_native.pbs after exporting the requested revision.
set -euo pipefail
run=$PWD
rev=$1
[[ $rev =~ ^[0-9a-f]{40}$ && $run == */target/pbs/"$PBS_JOBID" ]]
version=$(awk -F'"' '/^version = /{print $2; exit}' source/rust/studio/Cargo.toml)
[[ "$version" == 0.7.0 ]]
release="$version-${rev:0:12}"
binary="groove-studio-$release-linux-x86_64"
src="groove-studio-source-$release"
export SOURCE_DATE_EPOCH
SOURCE_DATE_EPOCH=$(git -C "$PBS_O_WORKDIR" show -s --format=%ct "$rev")
mkdir -p "$binary/bin" "$src/.cargo" artifacts unpack
cp -R source/{Cargo.lock,Cargo.toml,LICENSE,rust} "$src/"
mkdir -p "$binary/examples"
cp -R source/rust/tests/fixtures/sites/replay "$binary/examples/"
cp "$src/LICENSE" "$binary/"
rustc -vV | tee toolchain.txt
grep -Fx "host: x86_64-unknown-linux-gnu" toolchain.txt
{
    echo "GROOVE Studio $version"
    echo "Source revision $rev"
    echo "PBS job $PBS_JOBID"
    echo "Linux x86-64 • X11, XKB, XCB and OpenGL • local serial solver"
    echo "Open bin/groove-studio in a graphical session. Guide in docs/studio.md."
    echo "Matching offline source archive $src.tar.gz"
    cat toolchain.txt
} >"$binary/BUILD.txt"
cp "$binary/BUILD.txt" "$src/"
(cd "$PBS_O_WORKDIR" && python3 -IB "$run/source/rust/tools/package_guides.py" --desktop --prepare "$rev" "$run/$binary")
cp -R "$binary"/{docs,examples} "$src/"
cp -R "$binary"/rust/{reports,releases} "$src/rust/"
(
    cd "$src"
    cargo vendor --offline --locked --versioned-dirs --manifest-path rust/studio/Cargo.toml \
        vendor >.cargo/config.toml 2>"$run/vendor.log" || { tail -15 "$run/vendor.log"; exit 1; }
    test -s .cargo/config.toml
)
cat >"$src/README.md" <<'GUIDE'
# GROOVE Studio 0.7.0 offline source

The adjacent BUILD.txt identifies this build. Keep the hidden .cargo
directory, the vendor tree and both lockfiles in place. Check the
digests before compiling. On Linux x86-64, use a Rust toolchain with
Cargo and a linker. Use these commands from the extracted root.

    sha256sum --check --strict --quiet SHA256SUMS
    export CARGO_TARGET_DIR="$PWD/compiled"
    cargo build --release --offline --locked --bin groove --bin nerdss-data
    cargo build --release --offline --locked --manifest-path rust/studio/Cargo.toml --bin groove-studio
    compiled/release/groove-studio --version

The three programs share compiled/release. Open groove-studio there.
Use Browse to select examples/replay/model.inp. The desktop needs X11,
XKB, XCB and OpenGL. docs/studio-tutorial.md covers the local workflow.
Qualification uses Rust 1.100.0. Python is only used to prepare packages
and for optional tests. See LICENSE and the notices in vendor.
GUIDE
cat >"$binary/README.md" <<'GUIDE'
# GROOVE Studio 0.7.0 for Linux x86-64

Open bin/groove-studio in a graphical session with X11 and OpenGL.
Select Open example model or Browse to open a project. Follow
[the illustrated tutorial](docs/studio-tutorial.md) and
[installation instructions](docs/studio-installation.md).
Read [the desktop guide](docs/studio.md) for all six workspaces.
Work in a separate project folder to keep your data across upgrades.

From this folder you can also verify the package and the display.

    sha256sum --check --strict --quiet SHA256SUMS
    bin/groove-studio --version
    bin/groove studio --native --check-display

The local serial solver and data tools are in bin. No Python, MPI, Qt,
Rust compiler or registry is required. The unqualified groove studio
command still requests the optional Python desktop.

See BUILD.txt for the source revision, LICENSE for GROOVE and
licenses/index.tsv for the Linux dependencies, including fonts.
The matching groove-studio-source archive provides the sources, locks,
vendored dependencies and offline build instructions.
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
    cd "$run/unpack/$src"
    cargo build --release --offline --locked --bin groove --bin nerdss-data
    cargo build --release --offline --locked --manifest-path rust/studio/Cargo.toml --bin groove-studio
    cd rust/studio
    cargo fmt --all --check
    cargo metadata --offline --locked --filter-platform x86_64-unknown-linux-gnu \
        --format-version 1 > "$run/metadata.json"
    cargo build --release --offline --locked --bin groove-studio --example x11_smoke --example x11_drive --example map_time
    cargo clippy --release --locked --offline --no-deps --all-targets -- -D warnings
)
(cd "unpack/$src" && sha256sum -c --strict --quiet SHA256SUMS)
python3 -IB source/rust/tools/studio_notices.py metadata.json "$binary/licenses"
install -m755 "$CARGO_TARGET_DIR"/release/{groove,groove-studio,nerdss-data} "$binary/bin/"
pack "$binary"
python3 -IB source/rust/tools/package_guides.py --desktop "$run/unpack/$binary"
app="$run/unpack/$binary/bin/groove-studio"
test "$("$app" --version)" = "groove-studio $version"
sha256sum "$app"
ldd "$app" | tee runtime.txt
if grep -E 'not found|libpython|libmpi|libQt' runtime.txt; then exit 1; fi
bash source/rust/pbs/studio_native.sh "$app" "$CARGO_TARGET_DIR/release/examples/x11_smoke"
(cd "unpack/$binary" && sha256sum -c --strict --quiet SHA256SUMS)
(cd artifacts && sha256sum *.tar.gz | tee SHA256SUMS)
bash source/rust/pbs/native_install.sh "$binary" "$CARGO_TARGET_DIR/release/examples"
mkdir terminal
(
    cd terminal
    ln -s ../artifacts/"$binary.tar.gz" .
    ln -s ../artifacts/SHA256SUMS .
    guide="$run/unpack/$binary/docs/studio-installation.md"
    awk '/^```bash$/{in_block=1;next}/^```$/{in_block=0}in_block' "$guide" > check.sh
    awk '/^```fish$/{in_block=1;next}/^```$/{in_block=0}in_block' "$guide" > check.fish
    grep -F 'sha256sum --check --strict' check.sh
    grep -F 'bin/groove studio --native --check-display' check.fish
    xvfb-run -a -s '-screen 0 1440x920x24 +extension GLX' bash check.sh
    cd desktop
    xvfb-run -a -s '-screen 0 1440x920x24 +extension GLX' fish --no-config ../check.fish
)
echo "PASS native desktop package, offline source, independent X11 and literal Bash and Fish guides"
