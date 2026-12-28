# MPI environment on Kodiak

[377088](377088.log.txt) used [n048 and n049](377088.allocation.txt) under PBS. Independent module loads on the lead host exposed the system GCC 11.5.0, GCC 15.2.0, UCX 1.18.0, Open MPI 4.1.8 and 5.0.8 and MPICH 4.1.1. Each MPI implementation compiled a short C collective probe using its own wrapper and GCC 11.5.0.

All four ranks reported a sum of six and thread level FUNNELED. Each physical node ran two ranks. See [Open MPI 4](377088.ompi4.ranks), [Open MPI 5](377088.ompi5.ranks) and [MPICH](377088.mpich.ranks). This establishes the launch environment. The [compatibility guide](../../MPI_COMPATIBILITY.md) tracks the separate Rust tests.

The log preserves both PRRTE warnings about placing temporary runtime files on the shared filesystem. The application tests use node-local runtime temporary directories. The PBS receipt reports zero elapsed time despite distinct start and stop times, as in [375905](../9aci/README.md). Use application timings for performance.

[Request](queue.tsv) · [five queues](scheduling/decisions.tsv) · [receipt](receipts.tsv) · [log digests](logs.sha256) · [job script](../../pbs/mpi_environment.pbs)
