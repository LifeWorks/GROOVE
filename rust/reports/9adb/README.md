# Implicit lipid role order and reverse conversion

[PBS 376183](376183.log.txt) at `e3671a7c` passed eight paths, the existing one-way #514 control and Clippy. See the [original inventory](../9ada/README.md) and the [driver](../../tools/upstream_cases/lipid.py).

* #612 evaluates the forward and reverse encounter rates against a snapshot of the corresponding free pools. Each successful conversion transfers exactly one lipid and leaves the soluble catalyst unbound. The reverse control starts with all 15000 in P. With rates 173.59 and 88, the sphere first converted at step 8 and ended at U/P = 1/14999. The equal-area box first converted at step 37 and ended at 23/14977. Signed observations equal the negative U count throughout. Every saved frame conserves both lipid count and the one soluble catalyst. See #615 for the optimized peer's partitioning failure on conversion-only inputs.
* #613 separates partner order in declarations and files from the protein and lipid roles in geometry. Swapping reactants preserved all counts and coordinates for both conversions and ordinary reversible binding in both geometries. Each trajectory passes the geometry and rigid-length checks. The two lipid-first binding controls also ran on the optimized peer. The reaction endpoints, detailed products, rates and column order agree with its JSON and output headers. No claim of equal trajectories between independent solvers is made.
* #616 reconstructs the initial pool in a standalone conversion archive using the saved pool and signed observable. Without a counter the current pool is a sufficient origin for the future dynamics. Native splits match byte-for-byte. All eight paired and eight standalone JSON continuations match the final stream, counts and printed positions.
* #617 keeps the original high-density box rejection. The valid box uses lateral width 200√π nm at the original 200 nm height to equal the surface area of the 100 nm sphere. The short planar prefix was inactive. Its exact no-change counts are still required through step 10, followed by real events on the same seed. The first binding was at step 13.

[376174](376174.log.txt) exposed the initial-state and density problems. [376181](376181.log.txt) preserved both inactive prefixes. [376182](376182.log.txt) detected that the harness still compared lateral positions to the 100 nm vertical half-width. The final control checks each coordinate against its own physical side with the original 2e-6 nm allowance for printed coordinates. No solver threshold was changed.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=e3671a7c6722cf60460e76b72d212e1fc0f89dbb,CASE=lipid,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9adb && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376183.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/lipid.py) writes individual commands, outputs and diagnostics under each job directory.
