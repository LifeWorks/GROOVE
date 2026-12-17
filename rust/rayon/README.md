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
first integration stage only wires the pool into the validated model.
Use the PBS comparisons before changing execution modes for a workload.
