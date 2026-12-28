# Source this file inside a PBS allocation. Keep the implementation,
# compiler wrapper, launch command and shared libraries together.
export PATH="$HOME/.cargo/bin:$PATH"
export BACKEND=${BACKEND:-ompi}
case "$BACKEND" in
    ompi|ompi4|ompi5)
        case "$BACKEND" in
            ompi) export GROOVE_OPENMPI=${GROOVE_OPENMPI:-auto} ;;
            *) export GROOVE_OPENMPI=${BACKEND#ompi} ;;
        esac
        source "$(dirname "${BASH_SOURCE[0]}")/../mpi/openmpi.sh" || return $?
        prefix=$(dirname "$(dirname "$MPICC")")
        ;;
    mpich)
        prefix=/cm/shared/apps/mpich/ge/gcc/64/4.1.1
        unset OPAL_PREFIX GROOVE_OMPI_SHM GROOVE_OMPI_VERSION
        # The default OFI device failed during startup on n045 (#579).
        export FI_PROVIDER=tcp
        export PATH="$prefix/bin:$PATH"
        export LD_LIBRARY_PATH="$prefix/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
        export MPICC="$prefix/bin/mpicc"
        ;;
    *) echo "Expected BACKEND=ompi, ompi4, ompi5 or mpich" >&2; return 2 ;;
esac
unset MPI_PKG_CONFIG
export LIBCLANG_PATH=${LIBCLANG_PATH:-/usr/lib64}
export OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1
