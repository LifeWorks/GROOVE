# Two-site checkpoint verification for cb130a4ac782

The Rust solver and MPI source are identical at
`cac6f4ecceef8df70f53d71f56f6dd6b62743902` and the packaged revision
`cb130a4ac782d45883b57b4f71999605e9969356`.
The PBS IDs below have suffix `.bcm11`. The original C++ build remains
available and the Rust packages are local test builds.

## Checkpoint exchange

The supported assembly case has one species, two distinct sites,
a single unconditional binding product and a history of only dimer
formations. A cluster that grew larger needs native checkpoints.
See [the serial guide](../../README.md#two-site-assembly-restarts)
and [test instructions](../../TESTING.md#two-site-assembly-restarts).

- 313519 imported each of ten updates from eight C++ runs, including two
  populations of 1,000. Resumed counts, pairs, final XYZ, GSL bytes and
  native readback passed in all 80 cases.
- For the [24 saved steps](paired.txt) the original C++ executable
  produced identical trajectories, counts, terminal XYZ and RNG streams
  after reading its own files, immediate Rust re-exports or the matching
  files from new Rust runs.
- 313520 repeated all 200 implicit surface imports and 60 three-way
  comparisons after the shared reaction code changed. The
  [stock C++ restart discrepancy](../9810d7386ec1/README.md) remains.
  The full-duration checks in that report used the preceding revision.
- 313518 checked the assembly example with four replicated MPI ranks
  and two ranks using local contacts. Both matched the serial output.
  313524 and 313525 tested the [serial and MPI archives](archives.sha256)
  after extraction. Both include `example/assembly` and `example/implicit`.

## Regression and recovery

The [23 primary runs](validation.tsv) in 313522 passed at the original
populations for ten updates. In [the second inventory](other.tsv), 313526
ran 66 inputs and detected the [two known issues](../2c5403a6df37/README.md#why-two-entries-are-blocked).
These entries are unchanged from the previous inventory. A successful
job includes checking that both incomplete inputs still fail safely.

The archived release suite 313521 passed 478 tests, including the
PBS-only cases. The local single-threaded quick suite passed 421.
The [92 split runs](continuation.tsv) in 313528 cover all 23 cases
for seeds 1, 17, 123 and 4096. The final checkpoint digests at step
200 match the earlier [581e1d1 solver](../01f1bfa170a1/README.md).
Job 313529 reads step 97 from the earlier job 313480. For each run
it compares the checkpoint, count suffix and final coordinates with
both revisions. See the [per-run hashes](upgrades.tsv).

Check the saved results offline from the repository root. The second
command also compares the original job files on this cluster.

```bash
bash rust/reports/cb130a4ac782/verify.sh
bash rust/reports/cb130a4ac782/verify.sh --local
```

These tests cover selected serial formats and short runs. The
[compatibility guide](../../COMPATIBILITY.md) lists limitations that
remain relevant before changing the production entry point.
