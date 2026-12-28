#!/bin/bash
# Fast tests for selection and version mismatch handling. Real launch tests
# are performed in PBS with both production installations.
set -euo pipefail
helper=$(cd "$(dirname "$0")" && pwd)/openmpi.sh
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
mkdir -p "$scratch"/{bin,lib}
cat >"$scratch/bin/mpicc" <<'WRAPPER'
#!/bin/bash
case $1 in
    --showme:version) echo "mpicc: Open MPI $COMPILER (Language: C)" ;;
    --showme:libdirs) echo "$GROOVE_MPI_PREFIX/lib" ;;
    *) exit 2 ;;
esac
WRAPPER
for executable in mpiexec mpirun; do
    cat >"$scratch/bin/$executable" <<'LAUNCHER'
#!/bin/bash
[[ $1 == --version ]] || exit 2
case ${0##*/} in
    mpiexec) echo "mpiexec ($RUNTIME) $EXEC_VERSION" ;;
    mpirun) echo "mpirun (Open MPI) $RUN_VERSION" ;;
esac
LAUNCHER
done
chmod +x "$scratch"/bin/*
export GROOVE_MPI_PREFIX=$scratch
check() (
    export COMPILER=$1 RUNTIME=$2 EXEC_VERSION=$3 RUN_VERSION=$4 GROOVE_OPENMPI=$5
    export GROOVE_MPI_IFACE=eth0
    source "$helper" || exit $?
    [[ $OMPI_MCA_btl_tcp_if_include == eth0 ]] || exit 1
    if [[ $COMPILER == 4.* ]]; then
        [[ $OMPI_MCA_oob_tcp_if_include == eth0 ]] || exit 1
    else
        [[ $PRTE_MCA_prte_if_include == eth0 ]] || exit 1
    fi
    [[ $GROOVE_OMPI_VERSION == "$COMPILER" && $GROOVE_OMPI_SHM == "$6" ]]
)
reject() {
    if check "$@" 2>"$scratch/error"; then echo "Unexpected success $*" >&2; exit 1; fi
    grep -Eq 'Unsupported mpicc|Incompatible mpi(exec|run)|Requested Open MPI' "$scratch/error"
}
# A selected prefix must win even if the Kodiak default is available.
(
    unset GROOVE_OPENMPI MPICC
    export COMPILER=4.1.8 RUNTIME=OpenRTE EXEC_VERSION=4.1.8 RUN_VERSION=4.1.8
    source "$helper"
    [[ $GROOVE_OMPI_VERSION == 4.1.8 && $MPICC == "$scratch/bin/mpicc" ]]
)
check 4.1.8 OpenRTE 4.1.8 4.1.8 auto vader
check 5.0.8 'Open MPI' 5.0.8 5.0.8 auto sm
reject 5.0.8 'Open MPI' 4.1.8 5.0.8 auto sm
reject 4.1.8 OpenRTE 4.1.8 4.1.7 4 vader
reject 5.0.8 'Open MPI' 5.0.8 5.0.8 4 sm
reject 6.0.0 'Open MPI' 6.0.0 6.0.0 auto sm
echo "Open MPI selection checks passed"
