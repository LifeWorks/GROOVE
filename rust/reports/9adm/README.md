# Independent reference values for the 1.4 planar review

PBS 376230 ran the original [reaction table accuracy program](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/run_code_tests/table_2d_accuracy_check.cpp) and [implicit lipid accuracy program](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/run_code_tests/implicit_lipid_2d_accuracy_check.cpp) with the serial build from 376070. Both passed their original checks. The job also extracted their independent values through a temporary caller of the same reference functions. Each program first ran its complete original entry point. No production output was substituted for an independent integral.

* [Table](table.dat) uses the original eight finite keys and one absorbing limit. Each key row gives its zero-based ordinal, radius, diffusion, rate, step and grid length. For finite keys the 51 capture probabilities use refB on a stride of 7. All nine keys have 256 transition densities from refPir on stride 23. The bounds are 1e-6 absolute on each of 2,712 samples and exact density symmetry.
* [Implicit lipid](implicit_lipid.dat) has all 14 original keys. After the ordinal come radius, diffusion, forward rate, reverse rate, step, area, protein count and free site count. Remaining columns hold the original release probability, the two independent refA integrals multiplied by four times the forward rate, selected capture area and branch (0 for contact, 1 interior and 2 outer endpoint). Compare each area on the scale of the unblocked contact value to 1e-8 as in the original check.
* Verify the stored outputs with `(cd rust/reports/9adm && sha256sum -c reference.sha256)`. These values stay pinned through the Rust review. The reference job alone establishes no Rust result.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=2848ae7873f3fcf07f01be85ea04712b56f73b97,CASE=planar_reference,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9adm && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376230.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/planar_reference.py) writes individual commands, outputs and diagnostics under each job directory.
