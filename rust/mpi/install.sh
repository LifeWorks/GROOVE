#!/bin/bash
# Build from a checkout or the offline distribution into a new private prefix.
set -euo pipefail
if [[ $# != 1 || -z $1 ]]; then
    echo 'Usage: bash rust/mpi/install.sh NEW_PREFIX' >&2
    exit 2
fi
dest=$1
[[ $dest = /* ]] || dest="$PWD/$dest"
backend=${GROOVE_MPI_BACKEND:-rsmpi}
case $backend in
    rsmpi|native|both) ;;
    *) echo 'Expected GROOVE_MPI_BACKEND=rsmpi, native or both' >&2; exit 2 ;;
esac
if [[ -e $dest || -L $dest ]]; then
    echo "Choose a new installation directory ($dest already exists)" >&2
    exit 2
fi
cd "$(dirname "$0")/../.."
source rust/mpi/openmpi.sh
unset MPI_PKG_CONFIG
printf 'GROOVE backend=%s Open MPI %s via %s\n' "$backend" "$GROOVE_OMPI_VERSION" "$MPICC"
mkdir -p -- "$(dirname "$dest")"
mkdir -- "$dest"
# Give every new installation its own target tree. mpi-sys discovers the MPI
# library at build time, so cached bindings from another MPI must not be reused.
export CARGO_TARGET_DIR="$dest/target" CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-1}
args=(--release --locked --offline)
binaries=()
if [[ $backend != native ]]; then
    cargo build "${args[@]}" --manifest-path rust/rsmpi/Cargo.toml --features hybrid \
        --bin groove-mpi --bin groove-hybrid
    binaries+=(groove-mpi groove-hybrid)
fi
if [[ $backend != rsmpi ]]; then
    for mode in mpi hybrid; do
        cargo build "${args[@]}" --manifest-path "rust/$mode/Cargo.toml" --bin "groove-$mode-native"
        binaries+=("groove-$mode-native")
    done
fi
for exe in "${binaries[@]}"; do
    groove_mpi_link "$CARGO_TARGET_DIR/release/$exe"
done
mkdir "$dest/bin"
for exe in "${binaries[@]}"; do
    install -m 755 "$CARGO_TARGET_DIR/release/$exe" "$dest/bin/"
done
# Keep historical commands on their original adapters after relocation.
if [[ $backend != native ]]; then
    ln -s groove-mpi "$dest/bin/nerdss-rs-rsmpi"
    ln -s groove-hybrid "$dest/bin/nerdss-rs-rsmpi-hybrid"
fi
if [[ $backend != rsmpi ]]; then
    ln -s groove-mpi-native "$dest/bin/nerdss-rs-mpi"
    ln -s groove-hybrid-native "$dest/bin/nerdss-rs-hybrid"
fi
printf 'Installed in %s/bin\n' "$dest"
