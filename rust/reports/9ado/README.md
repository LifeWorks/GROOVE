# Two implicit disk endpoints from the same radial solve

[376238](376238.log.txt) on `8ca8a137` compared both endpoints and all selected areas to the [original 14 keys](../9adm/README.md). The original failing [376234](../9adn/376234.log.txt) remains available. [#631](../9adn/README.md) documents the one shared release rounding error. The numerical bounds are unchanged.

In `Plane::configured` each inverse-Laplace term solves a radial finite-volume problem. For any grid radius, sum the transformed equations over all cells strictly outside it. Interior face currents cancel. The remaining integral is the current through the outward face divided by the Laplace variable, plus the weighted mass of the outer half of the boundary cell. Apply this identity at contact and six diffusion lengths beyond contact. Both use the existing fine-grid solutions and Richardson weights. The old Simpson sum stopped at seven diffusion lengths. The new sum reaches the original solved outer boundary. It needs no additional radial solve or iterative search.

`Contact::planar` caches the two resulting areas by mobility and rate. The interior solution is the forward rate times the release probability divided by the reverse rate in inverse microseconds. Limit it to the available annulus range. Exactly zero reverse rate uses the full area. A nonzero reverse rate below the effective release threshold selects the outer limit. This behavior applies with the numerical settings enabled, including `--nerdss-1.4`. Historical defaults retain the earlier integration path.

| Quantity | Largest error scaled by unblocked area | Required |
|---|---:|---:|
| Contact integral, 14 keys | 2.882e-9 | ≤ 1e-8 |
| Outer integral, 14 keys | 3.821e-13 | ≤ 1e-8 |
| Selected area using the independent release, 14 keys | 2.882e-9 | ≤ 1e-8 |
| Direct peer area, 13 unaffected keys | 2.882e-9 | ≤ 1e-8 |
| Raw peer area on key 6 | 2.0731e-7 | Preserved and explained by the [80-digit control](../9adn/376237.release_precision.txt) |

For key 6 both original integral comparisons passed. The selected Rust area differs from the independent calculation by 2.81e-17 of unblocked area. The test also verifies the direct upstream result using the original release and checks its full deviation. There are two contact cases, eleven interior cases and one outer case. All 2,712 table comparisons, eleven ordinary tests and Clippy passed. The two optional upstream checks run explicitly. The historical high-rate probe is separate in [376109](../9acp/376109.log.txt).

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=8ca8a137b3408c4194d2f1b67f8ad18adb8afe62,CASE=planar_values,SERIAL=376070,LEGACY=376072,MPI=376071,VALUES=376230 rust/pbs/upstream_cases.pbs
(cd rust/reports/9ado && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376238.log.txt). Logs omit trailing whitespace. The [PBS driver](../../pbs/upstream_cases.pbs) runs the focused Rust checks from the recorded Git revision. The main assertion is in [the test source](../../src/reservoir.rs).
