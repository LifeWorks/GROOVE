# MPI compatibility for GROOVE 0.3.1

## Scope

This branch starts at [v0.3.0](releases/v0.3.0.md). Only MPI discovery, launch, measurement and packaging are in scope. The original [deterministic and distributed contracts](mpi/README.md) and [P11 references](reports/9aca/README.md) stay in force. The default on Kodiak remains Open MPI 4 until the matched comparison is complete.

## Kodiak inventory

The [module and runtime log](reports/9agl/377088.log.txt) records the actual paths, wrappers, launcher versions, linked dependencies, component lists and four-rank reduction. [PBS 377088](reports/9agl/README.md) verified two physical hosts per MPI implementation with the allocated nodes only.

| Module | Prefix | Observed configuration |
|---|---|---|
| `openmpi4/gcc/4.1.8` | `/cm/shared/apps/openmpi4/gcc/4.1.8` | Built with GCC 14.2.0. ORTE, RAS and PLM tm, libmpi.so.40, external hwloc, OB1 with self, vader and TCP. |
| `openmpi/5.0.8` | `/usr/local/openmpi/5.0.8` | Built with GCC 11.5.0. PRRTE, RAS pbs, PLM tm, libmpi.so.40, bundled PMIx and hwloc, system UCX libraries, OB1 with self, sm and TCP. The module sets PATH and library paths without MPI_HOME. |
| `mpich/ge/gcc/64/4.1.1` | `/cm/shared/apps/mpich/ge/gcc/64/4.1.1` | GCC wrapper, CH4 OFI, libmpi.so.12 and Hydra. The installation recognizes PBS allocations. Use fork on one host and the allocated host list with Hydra across hosts, with the TCP provider from [#579](reports/9aci/build.md). Requires the separate rsmpi build. |
| `gcc/11.5.0` | system GCC | Active compiler for all three probe builds. The module adds no compiler directory. |
| `gcc/15.2.0` | `/usr/local/gcc/15.2.0` | The module selects the corresponding GCC and runtime library paths. |
| `ucx` | `/cm/local/apps/ucx/1.18.0` | The module exposes UCX 1.18.0, including TCP and verbs transports. Both Open MPI builds list the UCX PML. The comparison uses the same OB1 and TCP configuration on both, without loading an additional UCX. |

## Migration references

* Open MPI documents [C ABI compatibility](https://docs.open-mpi.org/en/v5.0.8/version-numbering.html) with the 4.x series. A common library name does not identify the selected runtime. Use a matched build and installation throughout each allocation.
* The [5.0 change log](https://docs.open-mpi.org/en/v5.0.8/release-notes/changelog/v5.0.x.html) and [transport guide](https://docs.open-mpi.org/en/v5.0.8/tuning-apps/networking/shared-memory.html) document the transition from `vader` to `sm`. The native launch settings use each version's canonical name.
* The [MCA migration guide](https://docs.open-mpi.org/en/v5.0.8/mca.html) and [launcher options](https://docs.open-mpi.org/en/v5.0.8/man-openmpi/man1/mpirun.1.html) distinguish Open MPI parameters from PRRTE and PMIx settings. Keep PML and BTL settings in the MPI layer. Use PRRTE settings for its runtime.
* Follow the [PBS guide](https://docs.open-mpi.org/en/v5.0.8/launching-apps/tm.html) to inspect the scheduler components. On Kodiak `ompi_info` reports the Open MPI 4 runtime components and `prte_info` reports the 5.0.8 components. The latter shows `ras: pbs` alongside `plm: tm`. Do not edit `PBS_NODEFILE`.
