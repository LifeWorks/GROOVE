# Immobile point creation

The original `creation_placement_crowding/check.sh` ran on both the pinned upstream executable and the optimized Rust interface. [PBS 376170](376170.log.txt) used seed 20260810 and the unchanged 6000-step input. The former Rust rejection is in [376141](../9acv/README.md).

Each solver retained 1000 A and created 36234 B. Every A stayed at its original center. Zero A–B pairs were closer than 5 nm. The shortest reported distance was 5.000032 nm. The independent source mean over 0.0005999 s was 36126.8224 molecules, placing the observed count 0.564 standard deviations above the mean. The [hashes](products.sha256) match byte-for-byte for initial coordinates, final coordinates and copy numbers. The full native snapshot is identical after resuming at step 93. Standalone JSON and direct output have identical coordinates at step 94. Three existing turnover tests and Clippy also passed.

Stationary pairs carry a physical placement radius and no diffusive encounter. No diffusion value is substituted. The dedicated path covers centered, immobile, free bulk particles with source rows and pair exclusions. It includes other births in the same batch where the entry permits a self-interaction. Bound initial particles, parent sources, removal and state changes are outside this stationary path. Existing moving and mixed-dimensional kernels retain their original contracts. To check the additional output digests run `sha256sum -c "$ROOT/rust/reports/9acz/products.sha256"` from that job's cases directory with ROOT pointing at the checkout.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=9044e9f1274e88b9b0aa679836b5f5f81b396769,CASE=creation,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9acz && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376170.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/creation.py) writes individual commands, outputs and diagnostics under each job directory.
