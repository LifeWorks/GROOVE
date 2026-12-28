# Choosing a GROOVE solver and MPI layout

Use the serial program as the first reference for a new model. Fix the seed, step count, cadence, initial coordinates and restart policy before timing. Check that a chosen solver supports every reaction and geometry in your model. A deterministic run follows the serial RNG ordering. The [distributed solver](mpi/README.md) uses keyed streams and its own restart manifest. Choose the required scientific execution mode before choosing the fastest layout.

## Where to start

| Workload | First configuration | Reason |
|---|---|---|
| Small or short jobs, few reacting sites | Serial, one physical core per independent replicate | A fresh MPI process group and per-step synchronization can exceed useful work. Keep separate seeds and directories for genuinely independent replicates. |
| Medium, dense reversible contacts | Serial, then try a single-node Rayon run only when the work per step grows | For 2,000 particles in [377233](reports/9agv/377233.runs.tsv), serial took 3.64 s, eight workers 4.05 s and eight native ranks on two hosts at least 9.06 s. |
| Complex reaction networks | Start serial and verify the input profile, including `--nerdss-1.4` when required | The 300-particle catalyst control measures serial performance only. A marginal gain on a simpler pair model cannot predict this cost. |
| Large independent motion and state changes | Use `--resident-motion` on eight pure MPI ranks if wall time matters and the model supports it. Use serial for low core cost | For [65,536 particles over 6,000 steps](reports/9agv/377231.runs.tsv), native 5 took 38.60 s, versus 47.89 s for 4×2 hybrid, 65.92 s for eight Rayon workers and 69.92 s serial. Motion still advances the serial random sequence. |
| Large, spatially distributed reversible model | Start with pure MPI and contiguous domains. Try 8–16 ranks for throughput per CPU or 32 for low latency on a similar EPYC 7662 host | For 32,768 particles over 480 steps, one host with 32 ranks was fastest. Two hosts with 32 total ranks beat 64. See the [measurements](PARALLEL_SCALING_REPORT.md). |

### What 32 cores bought on Kodiak

[377257](reports/9agv/377257.runs.tsv) used the same four EPYC 7662 nodes and Open MPI 5 + UCX for all scaling layouts. The following native timings apply to D with the same 32,768 particles, seed 123 and output cadence. At the 32-rank minimum, rsmpi took 2.705 s and native took 2.715 s. Their ranges overlap.

| Resources | Measured recommendation |
|---|---|
| One node | With 8 ranks, 5.696 s at 95.3% wall efficiency versus one rank. With 16 ranks, 3.494 s at 77.7%. With 32 ranks, 2.715 s at 50.0%. Prefer 8 if core-hours dominate and 32 for minimum elapsed time. |
| Two nodes required | Start with 16 ranks per host. The 32-rank run took 3.751 s versus 4.026 s at 64 ranks. Splitting a single 32-rank job over two hosts cost more than keeping all ranks local. |
| Four nodes required | Eight ranks per host took 3.946 s. At 32 ranks per host the same work took 5.951 s and exchange consumed 86.7% of step time. Use multiple independent simulations instead when scientifically appropriate. |
| Hybrid required | Two workers per rank gave the lowest hybrid time on both one and two hosts. Native 16×2 was still 22.1% and 10.1% slower than 32×1 respectively. Use pure MPI for this workload. |

The effective number of particles per rank and local interaction work matter. These timings do not establish a universal particle threshold or an optimum on another CPU. For a new study, compare two plausible layouts on one representative segment including its regular output before committing a long allocation.

### Selecting a layout

1. Count physical cores available to the job. For `R` ranks per node and `W` workers per rank request at least `R × W` CPUs per node. Keep `R × W` constant when comparing layouts. Use `RAYON_NUM_THREADS=W` with a hybrid executable. Each pool belongs to one rank. Only the initiating thread makes MPI calls.
2. Keep a rank's CPUs close together on the same NUMA domain when possible. Inspect `--report-bindings` on each host and avoid overlapping masks. The measurements select distinct physical CPUs from the granted set and [check each effective mask](pbs/rsmpi_rank.sh). Ordinary launches can let MPI bind cores directly.
3. For domain runs use exactly as many cells in `XxYxZ` as ranks. Split a long axis first. Look at owned population, remote bytes, waiting, empty ranks and the largest rank time. Narrower slabs can increase halo traffic. Compare the maximum solve time and total elapsed time with the same data writes. Choose the smallest layout near the minimum if allocation cost matters.
4. Use `--local-contacts` only in the supported deterministic contact mode. For native restarts pass `-r DIR/restart.rsdat`. For a spatial restart use `-r DIR/restart-STEP/manifest` with the new grid and repeat the same model options. Never overwrite the earlier output tree. Use `nerdss-data domains --ranks N DIR` to read physical frames from a distributed run.

## Kodiak transport

Use a fresh job for each implementation. The 0.4.0 defaults are rsmpi and, on a clean Kodiak shell, Open MPI 5.0.8. For a controlled direct comparison install the `-native` binaries. Set `GROOVE_OPENMPI=4` to select 4.1.8. Use a separate target directory for each build. The [installation guide](MPI_COMPATIBILITY.md) covers prebuilt packages and the [default adapter guide](RSMPI_INSTALLATION.md) covers rsmpi on both Open MPI versions and MPICH. Set `FI_PROVIDER=tcp` for the qualified MPICH 4.1.1 setup. A TCP control is not a measurement of a verbs provider.

For one host, OB1 with `self,vader` on 4 or `self,sm` on 5 is sufficient. Add `tcp` for the OB1 cross-host baseline. Compare UCX only where all nodes have a compatible active port. On the measured Kodiak nodes, Open MPI 4 resolved UCX 1.20.0 and 5 resolved 1.21.0. Both used [rc_mlx5 on mlx5_0 port 1](reports/9agv/377230.transports.tsv). Do not preload the separate UCX 1.18.0 module on top of either installation. The [failed probe and corrected measurements](reports/9agr/README.md) explain why. The MPI launcher can use TCP even when the solver uses InfiniBand.

### Two-host PBS example

Save this Bash script outside the source directory. Run from a full checkout or extracted parallel source. The example needs the locked rsmpi sources and libclang. It uses the supplied small pair input for launch verification. Set `MODEL` to an absolute input path with its molecule files for an actual supported spatial calculation. For a hybrid comparison on these same eight CPUs, set `WORKERS=2` or `4` and use matching MPI development libraries and vendored dependencies. Set `PML=ucx` only after checking the site installation. Set `UCX_LOG_LEVEL=info` in a short verification run and inspect the reported inter-node endpoint before drawing conclusions. Keep extra diagnostics off for routine work.

```bash
#!/bin/bash
#PBS -N groove-domains
#PBS -l select=2:ncpus=4:mpiprocs=4:mem=8gb
#PBS -l place=scatter
#PBS -l walltime=00:30:00
#PBS -j oe
#PBS -o target/pbs-logs/
#PBS -R oe
set -euo pipefail
cd "${PBS_O_WORKDIR:?}"
out="$PWD/target/pbs/${PBS_JOBID:?}"
mkdir -p "$out"
exec >"$out/job.log" 2>&1
export PATH="$HOME/.cargo/bin:$PATH" CARGO_TARGET_DIR="$out/build"
export RAYON_NUM_THREADS="${WORKERS:-1}"
source rust/mpi/openmpi.sh
case "$RAYON_NUM_THREADS" in
    1) runner=groove-mpi ;;
    2|4) runner=groove-hybrid ;;
    *) exit 2 ;;
esac
ppn=$((4 / RAYON_NUM_THREADS))
ranks=$((2 * ppn))
cargo build --locked --offline --release -j4 --manifest-path rust/rsmpi/Cargo.toml --features hybrid --bin "$runner"
exe="$CARGO_TARGET_DIR/release/$runner"
echo "rsmpi $GROOVE_OMPI_VERSION $runner"
groove_mpi_link "$exe"
case "${PML:-ob1}" in
    ob1) net=(--mca pml ob1 --mca btl "self,$GROOVE_OMPI_SHM,tcp") ;;
    ucx) net=(--mca pml ucx --mca pml_ucx_tls any --mca pml_ucx_devices any) ;;
    *) exit 2 ;;
esac
model=${MODEL:-rust/tests/fixtures/pair/distributed.inp}
mpiexec -n "$ranks" --map-by "ppr:$ppn:node:PE=$RAYON_NUM_THREADS" \
    --bind-to core --report-bindings -x RAYON_NUM_THREADS "${net[@]}" \
    "$exe" --distributed "${ranks}x1x1" --profile-exchange \
    -f "$model" -s 123 --out "$out/domains"
```

Use `qstat -Q` and the [queue procedure](TESTING.md#queue-selection) to choose the least busy suitable queue with two matched nodes. Set `queue` and `script` to that queue name and the absolute job script path. Do not edit `PBS_NODEFILE`. Check [#641](https://github.com/LifeWorks/GROOVE/issues/641) if PBS cannot start the launcher on a particular host pair.

From Bash, submit the default MPI job. Insert `-v GROOVE_OPENMPI=4` before the script to use 4.1.8.

```bash
mkdir -p target/pbs-logs
qsub -q "$queue" -o target/pbs-logs/ "$script"
```

From Fish, submit the Open MPI 5 hybrid example on an allocation with verified UCX support.

```fish
mkdir -p target/pbs-logs
qsub -q "$queue" -o target/pbs-logs/ -v GROOVE_OPENMPI=5,PML=ucx,WORKERS=2 "$script"
```

Use the [benchmark protocol](PERFORMANCE_BASELINE.md) and [raw runs](reports/9agv/README.md) for reproducible comparisons. The sample job illustrates launching a workload. It does not replace the matched placements, transport probes or repeated timing protocol. In a distribution archive consult the repository for reports and PBS helpers omitted from the archive.
