# Field-level restart format comparison

PBS 376112 exercised the internal record map at `3ac2d5c0` and used the
[eleven verified upstream archives](../9acr/README.md) without rerunning
the simulations. The driver checks the 33 original digests before
calling the Rust code. Both archive tests passed.

For each model the test decoded the upstream JSON, produced the
corresponding 1.4 positional records in Rust and rebuilt JSON. Every
field matched, including reaction direction, changing interface, rate
guards, transition matrices, implicit tables, compartment parameters,
empty slots and encounter records. The independent upstream converter
accepted every result with zero differing fields after reserialization.
Reading the original positional files also matched the source JSON at
the upstream absolute precision of 1e−19. Integer identity is exact.
All three comparisons are listed separately for each case. This is
format validation only. Loading models in the simulator and advancing
them remain separate acceptance steps.

Rebuild the reference corpus with the [9acr driver](../9acr/README.md)
if necessary and substitute that job number for `ARCHIVES`.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=3ac2d5c0db73b0800d9f26545be060e20eae42fd,CASE=mapping,SERIAL=376070,LEGACY=376072,MPI=376071,ARCHIVES=376111 rust/pbs/upstream_cases.pbs
(cd rust/reports/9acs && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376112.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/mapping.py) writes individual commands, outputs and diagnostics under each job directory.
