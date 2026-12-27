# Restoring the 1.4 checkpoint corpus

PBS 376140 on `74a7e8aeeb5ffbf5931fb029e0b92477d783419b` passed all
[33 import checks](376140.imports.tsv). The [reference set](../9acr/README.md)
contains eleven independently produced serial archives. Each loaded as JSON,
as version 3 positional data, and as JSON with the original input and templates.
The first two use the archive's declarations. The third verifies those records
against an independently compiled model. The files used a new explicit seed,
so this test makes no claim of the original stream continuing across engines.
See [the exchange tests](../9acu/README.md) for RNG files and actual C++ reloads.

| PBS | Passing imports | Additional result |
|---|---:|---|
| [376119](376119.imports.tsv) | 24 | Three distinct blockers across all entry paths |
| [376126](376126.imports.tsv) | 24 | Displacement counters restored, revealing a second pose check. Two-site input reached a required population edit |
| [376129](376129.imports.tsv) | 27 | Reversible free changes passed. Fixed two-site populations still rejected the sampling list |
| [376134](376134.imports.tsv) | 30 | All secretion paths passed. Two arms still used the earlier anchor height |
| [376137](376137.imports.tsv) | 33 | Functional checks passed, Clippy rejected a constant-size transfer split |
| [376140](376140.imports.tsv) | 33 | Fixed-size records, tested the same revision as 376138. Negative pose check, both targeted tests and Clippy passed |

## Reaction and occupancy evidence

- #596. [The two-site input](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/benchmarks/nerdss_optimized/regression/restart_continuation/two_site/parms.inp)
  needs two equal perpendicular capture arms without a creation or removal
  rule. The first capture gives one downward arm. The second contact, or
  release of either link, can retain that pose. The expected lowest tip is
  the carrier offset plus sigma plus the reflection offset, 1.75502708396527 nm.
  The ordered bound list and 183 occupied sites survive export. Implementation
  in `input.rs`, `site_rules.rs`, `angles.rs`, `reservoir.rs`,
  `legacy_assembly.rs` and `export.rs` at `40c509eb`, `6b6e9ca4`,
  `71e45b05` and `a68c323b`.
- #597. `legacy_binary.rs` and `legacy_assembly.rs` now count declaration
  order, forward indices, conjugate indices and bound species independently
  (`9c3699ed`). The original file has four forward and three reverse records.
  Two opposite one-way declarations retain separate forward indices.
- #598. `assembly.rs`, `legacy_pairs.rs` and `checkpoint.rs` retain both
  additional displacement bins for implicit groups. The input has 139
  associations and two mixed displacement rejections. The nested native
  layout still has to satisfy the underlying model checks (`a2ae857e`).
- #599. The optimized [box join](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/src/reactions/associate_box.cpp)
  reorients both groups relative to one partner. A symmetric contact with
  zero twist is a half turn about the shared transverse component of the
  two unit legs. With leg length L, contact direction q and angle theta,
  the center separation along the vertical is
  `(2 L cos(theta) - sigma) q_z`. The four declared angles predict the
  signed shifts of 0.00013383632319 and 0.00001819430054 nm found here.
  The independent Python calculation on all 115 attachments had maximum
  error 5.83e-13 nm or less. The Rust check reconstructs every site's
  projection, retaining rigid geometry checks. A rigidly translated
  monomer off the permitted planes by 0.00006 nm still failed
  (`angles.rs`, `reservoir.rs`, `d377f8ff`).

Each affected model also advanced from 1999 to 2000 with the inclusive
endpoint. The continuous and native-split outputs had identical SHA-256
for each model. The [transcript](376140.log.txt) includes all three pairs.
The original headers, reference files and negative checks are unchanged.
Use the same archived objects and job ID for the reference set, or follow
the [fixture procedure](../9acr/README.md) and substitute its new job ID.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=74a7e8aeeb5ffbf5931fb029e0b92477d783419b,CASE=imports,SERIAL=376070,LEGACY=376072,MPI=376071,ARCHIVES=376111 rust/pbs/upstream_cases.pbs
(cd rust/reports/9act && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376140.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/imports.py) writes individual commands, outputs and diagnostics under each job directory.
