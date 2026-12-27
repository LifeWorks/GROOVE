# Multi-state lipid JSON exchange

Reuse the [upstream lookup input](../9adc/README.md) with RNG output enabled and a cut at 4. The [two original failures](376192.log.txt) affected code paths distinct from the native format.

- [#619](https://github.com/LifeWorks/GROOVE/issues/619) affected paired import and export. Represent every free state and select the species of a bound carrier from its actual product. The unlabelled lipid on a bound declaration must keep its omitted label in the serial records. Its free counterpart and the bound species number identify the state.
- [#620](https://github.com/LifeWorks/GROOVE/issues/620) affected standalone import. A later conditional rate belongs to an existing product. Inherit that product's geometry even when the surface site is at the carrier center.
- [376194](376194.log.txt) stopped at compilation. [376195](376195.log.txt) passed Rust to C++ but rejected the original reaction record 28 in both Rust readers. The old writer introduced the free-state label on both bound records. Preserve the original field instead of relaxing the comparison.

[376196](376196.log.txt) verified both directions at `e27355fa`. [376198](376198.log.txt) added direct field and active-state checks on `e3bdd5b6`. Both incoming modes reached step 9 with the same final molecules, complexes, reactions, counters and generator. All serialized reaction fields agree with NERDSS 1.4. Rust split and uninterrupted streams agree. The original binary resumed a Rust JSON checkpoint and produced the expected 20 counts. A controlled A(m)–P capture preserved the occupied P product and its remaining free count in JSON despite U and Q sharing that same protein arm. Release returned P.

These checks cover the supplied profile. The original random run is short with no binding event. Active bound transfer is a separate Rust writer/reader test.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=e3bdd5b6acc4434a5b75fb525e72c1e8f98504e8,CASE=lipid_exchange,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9add && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376198.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/lipid_exchange.py) writes individual commands, outputs and diagnostics under each job directory.
