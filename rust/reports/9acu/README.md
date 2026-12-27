# Optimized checkpoint exchange and continuations

PBS 376138 on `74a7e8aeeb5ffbf5931fb029e0b92477d783419b` passed all
[17 checks](376138.exchange.tsv), the selected archive and legacy restart tests
and Clippy. The [33 import checks](../9act/README.md) passed in 376140 on
the same revision. [Original corpus](../9acr/README.md) and
[format-only comparisons](../9acs/README.md) provide separate evidence.

## Executable checks

| Path | Evidence |
|---|---|
| JSON with state histograms | The upstream converter accepted the Rust step-4 cut. Its simulator used the Rust companion RNG, advanced through step 10 and wrote a readable archive. Rust restored the flag, matching its continuous molecules, complexes, counters, reactions and final stream. |
| Positional version 3 | The upstream converter and simulator both reopened a Rust cut, continued to step 10 and preserved the positional workflow. Rust matched its continuous RNG file. |
| Forced JSON from a historical model | Upstream resumed the JSON and stream. Rust retained the model's historical numerical and orientation settings. |
| Historical positional | Existing output omitted the version-3 settings section. Rust resumed with the same final stream. |
| Occupied mixed point pairs | At step 4 at least one bound interface was present. Rust and the original 1.4 simulator each reopened the Rust export and reached step 24. |
| Upstream to Rust | The original 1.4 step-4 JSON and RNG resumed with and without original input. Both Rust runs ended with identical streams, particles, complexes, reactions and counters. |
| Eleven original archives and one gathered MPI file | Every Rust re-export opened in the pinned converter and in Rust. Checked absolute and relative reaction indices, conjugate pairs, integer participants, state-change endpoints, serialized parameters, full event arrays and declared surface state populations. Gathered data from PBS 376095 is a global checkpoint. No rank RNG reconstruction is implied. |

The five controls include the upstream-to-Rust check in the JSON case.
The remaining twelve are the file checks. Source settings and the complete
counter arrays matched. In `create_destroy`, the original header retained
one complex and 6,192 coordinate units. The actual 2,432 live one-site
particles require 2,432 groups and 4,864 coordinate units. Rust writes
these derived counts. See [#58](https://github.com/LifeWorks/GROOVE/issues/58)
for the earlier count discrepancy. Neither the original file nor any active
slot was altered for comparison. Implicit lookup tables are solver caches
which Rust rebuilds from the stated model. The native format remains
the choice for identical Rust continuation.

## Follow-up cases

- #596. The original two-site order and 183 occupied sites survived
  conversion. A fresh 100-step run of the upstream input attached both
  arms, with 29 occupied sites and 12 doubly bound bodies.
- #598 and #599. The original secretion checkpoint reloaded after export,
  including 139 associations and two mixed-dimensional rejections.
- #602. [set_rMaxLimit.cpp](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/src/system_setup/set_rMaxLimit.cpp)
  gives a mean translational diffusion of 10 + 1/3 for the pair and a
  horizontal lever of zero for the lipid. The computed search width was
  9.932032607662448 nm, identical to the reference. The earlier export
  gave 9.991753974393193 nm under the historical grid convention.
- 376131 exposed #600 and #601 in the driver. It confused the Rust and
  upstream numbered directories and passed integer JSON steps directly
  to the process launcher. `09a51ea1` corrected both. [376132](376132.exchange.tsv)
  failed the two outstanding surface cases. [376135](376135.exchange.tsv)
  passed the functional cases and stopped at Clippy. `60f372e1` changed
  the transfer records to groups of three with a checked remainder.
  A dash in the detail column means the case succeeded without diagnostics.

The data checks use PBS 376111 and the gathered file under
`target/pbs/376095.bcm11/cases/upmpi_on/DATA/restart.json`.
For a new cluster follow [the reference procedure](../9acr/README.md)
and [the output procedure](../9acn/README.md) to reproduce the inputs.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=74a7e8aeeb5ffbf5931fb029e0b92477d783419b,CASE=exchange,SERIAL=376070,LEGACY=376072,MPI=376071,ARCHIVES=376111 rust/pbs/upstream_cases.pbs
(cd rust/reports/9acu && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376138.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/exchange.py) writes individual commands, outputs and diagnostics under each job directory.
