# Open MPI 4 and 5 comparison

## Protocol fixed before measurement

Use one two-node allocation. Single-host runs use only the lead node. Match CPU placement across MPI implementations, check the physical hostname and mask of every rank and keep the same application, model, seed 123, output cadence and step count throughout each comparison. Use release builds, OB1 with the local shared transport and TCP on the same interface between nodes. MPICH uses rsmpi and the OFI TCP provider as a supplemental reference.

* The 2,000-particle reversible model uses [the original 3D input](../sample_inputs/VALIDATE_SUITE/bimolecular_reversible/rev_3D/parms3d.inp) through step 64 with local contact work, as in [the adapter evaluation](reports/9aci/README.md).
* The motion model uses the 65,536-particle, 1,800 nm [resident benchmark](pbs/resident_scale.pbs) through step 48 with the original unimolecular rates.
* Use serial, Rayon on 1, 2, 4 and 8 CPUs, direct Open MPI 4 and 5 on 1, 2, 4 and 8 ranks and 4 ranks with two Rayon workers per rank. Two-host layouts start at 2 ranks. Include MPICH at 4 and 8 ranks. The serial and Rayon controls use the lead node. The single-host and two-host MPI runs use identical total core counts at a given layout.
* One warmup and three measured rounds per configuration. Rotate execution order. Retain individual elapsed times, launch time through initialization, rank-wise collective profiles and file digests. Include I/O and launcher shutdown in elapsed time. Report medians, serial speedup, efficiency per allocated application CPU and two-host scaling at fixed total CPUs. Check all deterministic results against serial.
* Treat overlapping timing ranges cautiously. Examine startup, repeated differences and absolute time alongside ratios. Keep both versions available. A default change requires correct outputs, stable launches and a practical benefit across supported use cases. No tuning sweep or repeated best-of selection.
