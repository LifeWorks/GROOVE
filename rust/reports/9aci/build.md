# Optional rsmpi build and collective contract

The [build driver](../../pbs/rsmpi_build.pbs) exports the solver and optional
workspaces from Git. It prepares the locked vendor tree offline, switches to
an empty Cargo home and verifies the export after compilation. The optional
crate uses mpi 0.8.2 with its default features disabled. The serial workspace
keeps the existing lock file. The compiler was Rust 1.100.0 with Clang and
libclang 22.1.8. The logs record the wrapper, linked library and version.
Trailing blanks in the log copies have been trimmed.

| PBS | Implementation | Result |
|---|---|---|
| [375891](375891.log.txt) | Open MPI 4.1.8, `69278ae4` | The one-rank contract passed. MPI_Scatterv rejected an empty root assignment during the four-rank test. Exit 13, [#578](https://github.com/LifeWorks/GROOVE/issues/578). |
| [375892](375892.log.txt) | MPICH 4.1.1, `69278ae4` | The default OFI endpoint failed to initialize on n045. Exit 143, [#579](https://github.com/LifeWorks/GROOVE/issues/579). |
| [375894](375894.log.txt) | Open MPI 4.1.8, `5cd82848` | Exit 0, one and four ranks, ordinary and profiled sparse exchanges, MPI and hybrid. |
| [375895](375895.log.txt) | MPICH 4.1.1, `5cd82848` | Exit 0 on the same tests. The Kodiak [environment](../../pbs/rsmpi_env.sh) selected the TCP provider. |

[Job revisions](queue.tsv) · [accounting](receipts.tsv) · [nodes](scheduling/hosts.tsv)
· [Open MPI binaries](375894.binaries.sha256) · [MPICH binaries](375895.binaries.sha256)
· [13 file digests](smoke.tsv).

[The live contract](../../rsmpi/examples/contract.rs) tests roots zero and
last, empty assignments, work replies, broadcasts, ordered aggregation,
six directed neighbor rounds and the same rounds with split post and wait
timings. [b2894164](https://github.com/LifeWorks/GROOVE/commit/b2894164387c7c32aafb251e284c148623f3e4d1)
keeps empty rank arguments distinct from MPI special arguments while
sending zero bytes. [5cd82848](https://github.com/LifeWorks/GROOVE/commit/5cd8284882ccfee85743b65aab1696c3f76d11c6)
selects TCP only in the Kodiak MPICH test environment. No global setting
or solver equation changed. The five-particle rigid fixture used seed 17
through step 10. Every file, including the native checkpoint, matched
across both serial controls, four-rank MPI and four ranks with two Rayon
threads each. Concurrent stderr may interleave lines in these smoke logs.
The timing comparison records each rank separately.

To repeat the builds after preparing the Cargo cache, choose an available
queue for each job. The build does not install system packages.

```bash
cargo fetch --locked --manifest-path rust/rsmpi/Cargo.toml
cargo fetch --locked --manifest-path rust/hybrid/Cargo.toml
cargo fetch --locked --manifest-path rust/rayon/Cargo.toml
mkdir -p target/pbs-logs
rev=5cd8284882ccfee85743b65aab1696c3f76d11c6
qsub -q "$QUEUE" -o target/pbs-logs/ -v REVISION="$rev",BACKEND=ompi rust/pbs/rsmpi_build.pbs
qsub -q "$QUEUE" -o target/pbs-logs/ -v REVISION="$rev",BACKEND=mpich rust/pbs/rsmpi_build.pbs
```
