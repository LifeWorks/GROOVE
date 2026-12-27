# Orientation and closed-loop kinetics

PBS 376099 exercised `6864e536` with ordinary and legacy-stream NERDSS
at `64827a11`. Six Rust tests, the CLI comparison, formatting and Clippy
passed. The six-step comparison uses three A and three B particles from
the official reversible-state model, just the association channel and
seed 123. These templates supply three and two genuine off-center sites.

## #588 · Initial rotations

For each mode, all 63 components (six centers and 15 sites) agreed with
the corresponding upstream initial frame at six decimal places. The first
center is shared. The two orientation streams then differ as intended.
Both Rust modes gave identical native snapshots for serial execution,
two deterministic ranks and continuation after step 3. Both rejected
the other mode's checkpoint. This comparison concerns initial poses,
not subsequent Gaussian diffusion across solvers.

With 65,536 unit quaternions the four component fourth moments were
0.12386–0.12530 (target 1/8). The rotated axis means were within 0.00260
of zero, the second moments within 0.00204 of 1/3 and the fourth moments
within 0.00192 of 1/5. Tests independently check the draw cursor and
unit lengths. The #593 encounter-history control passed.

## #589 · Release within a connected group

With `F(x) = (1 − exp(−x))/x` and `F(0) = 1`, the acceptance is
`min(1, F(forward)/F(reverse))`. The forward mean uses the fastest
closing rate. The reverse mean is the product's dissociation rate in
per-second units times the step in microseconds divided by one million.
The test holds the forward mean at 3.01 and independently checks reverse
means 0, 1e−16, 1, 3.01 and 50. The two-bond ring retained two bonds
under the historical rule and one under the new rule at seed 42.
Continuation reproduced the corrected event and draw cursor. A single
bridge was released identically. The existing ring reopening and geometry
checks still pass. State-dependent rate selection is a separate review.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=6864e5368235e0cd777853912bfa333ca7532d13,CASE=rotations,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9aco && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376099.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/rotations.py) writes individual commands, outputs and diagnostics under each job directory.
