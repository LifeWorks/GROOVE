# Source this file inside a PBS allocation. Keep the implementation,
# compiler wrapper, launch command and shared libraries together.
case "${BACKEND:?}" in
    ompi)
        prefix=/cm/shared/apps/openmpi4/gcc/4.1.8
        export OPAL_PREFIX="$prefix"
        ;;
    mpich)
        prefix=/cm/shared/apps/mpich/ge/gcc/64/4.1.1
        unset OPAL_PREFIX
        # The default OFI device failed during startup on n045 (#579).
        export FI_PROVIDER=tcp
        ;;
    *) echo "Expected BACKEND=ompi or mpich" >&2; return 2 ;;
esac
export PATH="$prefix/bin:$HOME/.cargo/bin:$PATH"
export LD_LIBRARY_PATH="$prefix/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export MPICC="$prefix/bin/mpicc"
unset MPI_PKG_CONFIG
export LIBCLANG_PATH=${LIBCLANG_PATH:-/usr/lib64}
export OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1
