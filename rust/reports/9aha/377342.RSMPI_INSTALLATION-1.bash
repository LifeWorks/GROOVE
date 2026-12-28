export BACKEND=mpich FI_PROVIDER=tcp
mpi=/cm/shared/apps/mpich/ge/gcc/64/4.1.1
export PATH="$mpi/bin:$PATH"
export LD_LIBRARY_PATH="$mpi/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export MPICC="$mpi/bin/mpicc" LIBCLANG_PATH=/usr/lib64
