# Local CUDA contact search experiment

This standalone workspace contains the [G2 experiment](../reports/9acj/README.md)
for [#102](https://github.com/LifeWorks/GROOVE/issues/102). The default
serial, Rayon and MPI runners continue to use their existing CPU searches.
There is no production CUDA command-line option.

The optional `candidate-search` feature exposes a batch of sites, a cutoff
and an independent Rust reference. The probe uses cudarc 0.19.10 to load
precompiled PTX. The GPU calculates cell IDs, builds counts, scans those
counts into offsets, sorts by cell and enumerates the neighboring cells.
The CPU evaluates distances, excludes sites with the same owner, orders
the result deterministically, and handles the rest of the simulation.
The endpoint identities and the solver's random stream stay on the CPU.

The prototype handles complete local point batches. Assembly searches,
domain ownership and MPI exchange keep their existing implementation.
The experiment supports up to 1,048,576 sites, 2²⁵ dense cells and 2²⁴
candidate pairs in a batch. A wide box can use larger power-of-two
cells. Dense or strongly clustered populations can be expensive.
See the [measured limits and decision](../reports/9acj/README.md)
before considering this path.

## Reproduce on Kodiak

The report checker runs on a CPU with Python 3 and uses archived results.
Prepare the optional crates on a connected host only if a new device
measurement is needed. The PBS builds use Cargo offline.

```bash
python3 -B rust/reports/9acj/check.py
cargo fetch --manifest-path rust/cuda/Cargo.toml --locked
```

Run from a full checkout with the revisions in the [job register](../reports/9acj/queue.tsv).
The drivers use CUDA 12.9 under `/usr/local/cuda-12.9` and one PBS-assigned
GPU. Check the queues and device allocations immediately before each job.
Set `QUEUE` to the least busy eligible queue among the five listed below.
G1 is CPU only. G2 requests 32 CPU cores and one GPU. Each line below the
queue check is an independent reproduction command. Run only the relevant
one. To exercise a new build replace its revision with the full commit ID.

```bash
mkdir -p target/pbs-logs
qstat -Q maggard craven capybara kevlishvili zeke
pbsnodes -av -F json
qsub -o target/pbs-logs/ -q "${QUEUE:?}" -v REVISION=4197e7a2f26583bf47a4ea53a882f25903fc05bd rust/pbs/cuda_survey.pbs
qsub -o target/pbs-logs/ -q "${QUEUE:?}" -v REVISION=3eab66f8264f45302cf5a75c44e68dab89614dbc rust/pbs/batch_cpu.pbs
qsub -o target/pbs-logs/ -q "${QUEUE:?}" -v REVISION=aad91d5957e2d839645bd71ef988e26256353450 rust/pbs/cuda_bench.pbs
qsub -o target/pbs-logs/ -q "${QUEUE:?}" -v REVISION=72752b2ee02b46e5b9a53fe4b23529fe40922f29,G2_LARGE=1 rust/pbs/cuda_bench.pbs
```

Inspect `target/pbs/<job>.bcm11/job.log` and the PBS exit status. For G2
read `runs.tsv`, `outputs.tsv`, `summary.tsv` and the setup time in the log.
A zero exit requires identical snapshots, matching output files and
the expected number of GPU calls. The small trajectory checks an earlier
serial baseline directly. The scale trajectory checks the in-job serial
files. The [report checker](../reports/9acj/check.py) also compares the
large checkpoint with the original scaling study.
