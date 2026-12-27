# Conjugate records and immediate history recovery

[PBS 376168](376168.log.txt) at `9a084f4e` produced matching reaction records and two successful peer continuations. It also exposed two centered-model reader failures. [PBS 376169](376169.log.txt) passed all paths at `4efa88f8` after both corrections.

* #609 keeps separate forward, back and bound-product numbering. The original centered and displaced catalyst inputs are shortened only to nItr 11. The complete template state records and reaction fields agree with the original optimized writer, including 2/2 and 3/2 forward/back entries. Both have one bound species. Both use reverse index zero for the contact. The respective conjugate forward IDs are 0 and 1.
* #610 restores the 0.0001 nm point radius for an unbound centered monomer. All 300 component radii now agree with the centered C++ file to the existing 1e-7 nm threshold. The loader retains the earlier Rust zero-radius encoding.
* #611 reconstructs survival from the pre-conversion reaction at a cut where K 3 and A 110 are at the product distance. It checks the corresponding source, contact pose and probability against the unmodified survival test. The peer cut includes a conversion between K 25 and A 171.

Both original JSON files loaded standalone and with the paired input. The upstream executable advanced both Rust cuts from step 4 to 10. Rust reloaded the same cuts. The two independent continuous runs matched both resumed streams byte-for-byte and all states exactly. Maximum center errors were 0 and 3.56e-14 nm, below 1e-8 nm. The old one-way contact control, numbered coupled restarts, point archive control and Clippy also passed. See [the full kinetic controls](../9acx/README.md) for the unshortened models.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=4efa88f8f40243ad0e0ac75a220b5924e93f883c,CASE=conjugates,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9acy && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376169.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/conjugates.py) writes individual commands, outputs and diagnostics under each job directory.
