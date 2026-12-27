# Phase timing and optional point-search verification

[376437](376437.log.txt) instrumented the code at `54b035ba` on [n049](376437.hardware.txt) after the [five targeted comparisons](../9aef/README.md). The [42 output hashes](376437.agreement.tsv) agree with the pilot. In the [inclusive profile](376437.profile.tsv), selection and movement still used 37.1% of a planar step. Candidate search, component rebuild and conflict sweep each account for less than 14%. The next bounded change targets the existing two-site translation and particle staging operations. For the catalyst, 36.2% of the time went to probabilities and 34.3% to candidate generation. These shares overlap with their own subphases. Use the uninstrumented paired jobs for speed comparisons.

[376438](376438.log.txt) at `417dd6ad` compiled the optional candidate-search feature, passed Clippy, generated documentation and passed all 11 spatial tests. The new [backend test](../../src/spatial/batch.rs) observed 2, 0, 0 and 0 participating sites for two consecutive steps and their sweeps. Both native states matched serial execution. The CPU reference exercises the interface. GPU performance requires separate device measurements.

## Recheck

```bash
diff -u rust/reports/9adr/376254.agreement.tsv <(cut -f1,3,4 rust/reports/9aeh/376437.agreement.tsv)
(cd rust/reports/9aeh && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
