# Physical site identity in optimized cluster sweeps

[376219](376219.log.txt) reproduced #627 on the existing trimer fixture. With opposing visits present, the old `--nerdss-1.4 --serial-neighbors` case selected multiple substeps at 28 physical contacts plus two virtual visits. [376220](376220.log.txt) on `a92ed80d` passed all nine unit controls, 19 compartment integration tests and Clippy.

| Original 28 pairs | Extra carrier visits | Multi-step sweep |
|---|---:|---|
| Historical directed comparison | 2 or 3 | Yes |
| Optimized directed comparison | 2 | No |
| Optimized directed comparison | 3 | Yes |

The physical key orders two complete endpoints by particle and site. Reverse visits share a key while an alternative site on the same partner creates its own entry. The first occurrence keeps its direction for the sweep. The fixed bodies stayed stationary. In the original cleared-reverse control the 30/31 boundary and rigid distances remained intact. This preserves the purpose of the original [cluster correction](https://github.com/JohnsonBiophysicsLab/NERDSS/commit/499d0c09). The older comparison flag without 1.4 remains available for historical studies.

The related [bond bookkeeping corrections](https://github.com/JohnsonBiophysicsLab/NERDSS/commit/3f887239) target a different representation. In Rust `src/complex.rs::Complexes::build` installs both directions keyed by an exact endpoint. The assembly release path removes the requested bond and retains other sites, including a second link to the same molecule. [376217](../9adj/README.md) covers the double link, one-edge release, in-range closure and refusal after a same-step join. Ordinary rank messages carry structured decisions and stable identities as in [9adh](../9adh/README.md). The remaining transfer selection behavior is tracked separately in [#628](https://github.com/LifeWorks/GROOVE/issues/628).

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=a92ed80defe277656b91441e005c4bc178112751,CASE=cluster_sites,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9adk && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376220.log.txt). Logs omit trailing whitespace. The [PBS driver](../../pbs/upstream_cases.pbs) runs the focused Rust checks from the recorded Git revision. The main assertion is in [the test source](../../src/assembly/cluster.rs).
