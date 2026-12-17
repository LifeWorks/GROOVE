# Two-site encounters and restart verification

The packaged revision is `b42a5d7a2e1cebd6f0cbe0d06701f336aa5292b6`.
All job IDs below use the suffix `.bcm11`. The binaries and detailed
logs are in `target/pbs` on the cluster. The tables in this directory
can be checked without access to the compute nodes.

```bash
bash rust/reports/b42a5d7a2e1c/verify.sh
bash rust/reports/b42a5d7a2e1c/verify.sh --local
```

## What changed

When a free site survives binding at the other end of the same
particle, the old encounter probability contributes to the next
step even though the particle now moves as part of a dimer. Either
or both ends of a contact between two dimers can have changed mobility.
Restarts retain the previous relative mobility and apply the density
ratio for the new one. The v5 file layout remains unchanged.

The [earlier diagnostics](../8ba42fc05fab/README.md) exposed four
residual differences in the two seed 123 runs. The corrected solver
agrees with C++ across all 24,976 retained contact weights checked in
[the full comparison](contacts.tsv). The maximum absolute difference
was 1.36 × 10⁻¹³, within the original 10⁻¹² threshold. The comparison
covers 1,000 particles in each of `homoTrimer` and `closed_homoTrimer`,
seeds 1, 17 and 123 and steps 97 and 200. It tests the Rust survivors
against the original per-particle arrays. C++ can also retain consumed
encounters. Those extra records are excluded from this weight count.

Relative to [cb130a4ac782](../cb130a4ac782/README.md), two step 97
and six step 200 snapshots differ. Apart from checksums the only
changes are [18 encounter weights](reference.tsv). Final XYZ files
agree with C++ for all six runs. The other 86 terminal Rust checkpoints
are byte-identical to the older build. The previous version discarded
information in some earlier steps. Loading an old file cannot recover
arbitrary missing history. For exact replay keep the binary that created
the file together with the inputs and random state.

## PBS checks

| Job | Evidence |
| --- | --- |
| 313559 | 482 offline release tests passed using the committed tree. The separate debug run passed 425 tests. |
| 313560, 313561 | Local serial and MPI archives with [SHA-256 digests](archives.sha256). Extracted examples include a chain that closes on the next update and a ring restart. |
| 313562 | Serial, replicated and local MPI modes. The two added cases compare four replicated and two local-contact ranks with serial outputs. |
| 313563 | 480 assembly imports and [48 three-way C++ reloads](paired.txt) comparing original files, immediate conversions and scheduled exports. |
| 313564, 313565 | [23 primary](validation.tsv) inputs ran ten updates. [66 of 68 secondary](other.tsv) inputs ran. The conflicting rate and missing base model diagnostics are preserved. |
| 313566 | [92 simulation runs](continuation.tsv) with a native restart at step 97 and readback at step 200. |
| 313567 | Independent stock serial comparison using build 311340. All 18 imports from steps 97, 194 and 200 matched the uninterrupted final XYZ and GSL state. |
| 313568 | [92 upgrades](upgrades.tsv) from the files produced by job 313528. Compare each resumed state with the new full run and coordinates and copy tables with both versions. |
| 313569 | [Data reader checks](downstream.tsv) on 92 runs, including 276 joins and 253,028 PDB atom records. |

## Limits

Serial two-site exchange covers one fixed, stateless species, one
unconditional reversible product and a reflecting box. Chain and ring
formation were exercised on three particles. The two overlapping
seed 7 initial conditions must start from a completed C++ step.
See [the reproduction procedure](../../TESTING.md#chain-growth-and-ring-closure)
and [the compatibility guide](../../COMPATIBILITY.md) before selecting
a solver. The short tests do not establish full-duration statistical
equivalence, distributed ownership for all reaction decisions or general
C++ checkpoint compatibility. The original executable remains available.
