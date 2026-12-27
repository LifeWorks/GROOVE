# GROOVE Rust 0.1.0 distribution

The release candidate is [1aae781f](https://github.com/LifeWorks/GROOVE/commit/1aae781f413aaafd7df0f3ccb1444148783f07bb).
All three assets have that exact source revision. The independent
[installation and compatibility checks](../9ace/README.md) include the GitHub run
and PBS receipts. The serial and parallel runners share the original
[validated solver](../../FINAL_ACCEPTANCE_REPORT.md).

| Archive in [SHA256SUMS](SHA256SUMS) | Content | Build / test |
|---|---|---|
| `nerdss-rs-1aae781f413a-x86_64-unknown-linux-gnu.tar.gz` | Linux x86-64 GNU serial simulator, analysis program, examples, source and API docs | [375873](375873.log.txt) |
| `nerdss-rs-1aae781f413a-x86_64-unknown-linux-gnu-mpi.tar.gz` | Same tools plus the optional Open MPI 4 executable | [375859](../9ace/375859.log.txt) |
| `nerdss-parallel-1aae781f413a.tar.gz` | Source and vendored crates for offline serial, Rayon, Open MPI 4 and MPI with Rayon builds | [375860](../9ace/375860.log.txt) |

For the standalone serial package see [the request](queue.tsv),
[queue selection](scheduling/decisions.tsv), [node](scheduling/hosts.tsv)
and [receipt](receipts.tsv). All builds used Rust 1.100.0. The tests used
Linux on Kodiak and Open MPI 4.1.8 where applicable. An MPI runtime must
be installed separately. The source package includes a `REBUILD.md` file.
Build locally for other environments.

Download the checksum list and your preferred archive. For the serial package
use a new directory and run the following from it. On a cluster use a compute
allocation for the simulation.

```bash
file=nerdss-rs-1aae781f413a-x86_64-unknown-linux-gnu.tar.gz
grep -F "  $file" SHA256SUMS | sha256sum --check --strict -
tar -xzf "$file"
cd "${file%.tar.gz}"
sha256sum --check --quiet --strict SHA256SUMS
bin/nerdss-rs -f example/short.inp -c example/contact.txt -s 123 --out demo
bin/nerdss-data counts demo/copy_numbers_time.dat
```

Rebuild the packages on Kodiak with a fresh queue choice before each
submission. Keep the reported revision fixed. Binary hashes identify the
supplied artifacts. Compilers, local libraries and build environments may
affect hashes when rebuilding.

```bash
rev=1aae781f413aaafd7df0f3ccb1444148783f07bb
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "${QUEUE:?}" -v REVISION="$rev",INCLUDE_MPI=0 rust/pbs/package.pbs
qsub -o target/pbs-logs/ -q "${QUEUE:?}" -v REVISION="$rev",INCLUDE_MPI=1 rust/pbs/package.pbs
qsub -o target/pbs-logs/ -q "${QUEUE:?}" -v REVISION="$rev" rust/pbs/thread_package.pbs
```
