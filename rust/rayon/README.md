# Optional Rayon runner

This separate Cargo workspace depends on the serial library. Its
`rayon` feature enables a private thread pool and the
`nerdss-rs-rayon` executable. It uses the shared CLI and checkpoint
code. The default root workspace has no registry dependencies.

Prepare the optional Cargo cache once from the repository root.

```bash
cargo fetch --locked --manifest-path rust/rayon/Cargo.toml
cargo check --offline --locked -j1 --manifest-path rust/rayon/Cargo.toml --features rayon
```

On a compute node with four allocated CPUs, run the following commands.

```bash
cargo build --release --offline --locked -j1 --manifest-path rust/rayon/Cargo.toml --features rayon
RAYON_NUM_THREADS=4 rust/rayon/target/release/nerdss-rs-rayon -f sample_inputs/VALIDATE_SUITE/unimolecular_reverse/uni_reverse.inp -s 123 --until 10 --out threaded
```

Set `RAYON_NUM_THREADS` to a positive number within your PBS allocation.
The default is one worker. The runtime has no checkpoint fields. The
worker pool computes grid probes and distances against a per-query
read-only cell index. It merges results in the original site and cell
order. Independent bulk particles use the serial stream for proposals
and disjoint ranges for transforms. Reaction decisions, retries,
rigid groups, early-exit overlap queries and the direct point-pair
search for at most 128 particles stay serial. The threaded grid and
motion paths allocate additional buffers. No speedup is assumed.
Use the PBS comparisons before changing execution modes for a workload.
