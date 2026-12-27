# Compartment transfer and later contact selection

The [optimized partner-crossing change](https://github.com/JohnsonBiophysicsLab/NERDSS/commit/6b01636b) removes a transferred molecule from its former partners' lists. Rust assigns the destination species to the same identity. The previous implementation prevented a second reaction but still sampled two uniforms for an obsolete encounter before reaching the eligibility check.

The [existing passage fixture](../../tests/fixtures/compartment/partners/model.inp) supplied the two transfer paths and two resident pairs. Put the transferring B ahead of its I partner and retain O and A as an independent encounter. The control omits only visits to B at search time. Both paths use the same starting frame, transfer decision and seed 7.

| PBS | Revision | Cursor with the full list | Cursor omitting the old contact |
|---|---|---:|---:|
| [376226](376226.log.txt) | ff7fde48 | 81 | 79 |
| [376227](376227.log.txt) | b12d5401 | 79 | 79 |

On a successful transfer optimized selection now drops all entries naming the old source from its direct partners, including exclusion visits and encounter history. This happens before the next partner draws. Unrelated contacts keep their order. The two complete snapshots matched and native continuation matched the direct next step. Moving the source out of the transfer region left B eligible, with a distinct cursor from the control omitting its valid visit. The historical comparison keeps its original scan.

Four focused unit tests and 19 integration tests passed, as did Clippy. The integration tests include both directions, inactive and bound sites, rate edits, asymmetric geometry, additions and stateful sources. See [the multi-site review](../9adk/README.md) and [the current loop test](../9adj/README.md) for the remaining association changes.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=b12d5401948742ed0ad3821b7cd78062c7fa8dff,CASE=passage,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9adl && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376227.log.txt). Logs omit trailing whitespace. The [PBS driver](../../pbs/upstream_cases.pbs) runs the focused Rust checks from the recorded Git revision. The main assertion is in [the test source](../../src/assembly.rs).
