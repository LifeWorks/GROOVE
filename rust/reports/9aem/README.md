# Phase costs at the start of the catalyst follow-up

PBS [376472](376472.log.txt) instrumented a temporary export of [734566d3](https://github.com/LifeWorks/GROOVE/commit/734566d319de80daf72be61a80099e79661b5ad7) on CPU 0 of [n049](376472.hardware.txt). The original pilot directory came from 376274. All [42 file digests](376472.agreement.tsv) match the [frozen Rust output manifest](../9adr/376254.agreement.tsv). This use of 376274 concerns its output files only. Elapsed comparisons use the [corrected timing driver](../9adz/README.md).

The [catalyst profile](376472.profile.tsv) attributes 35.96% of step time to candidate generation and 36.03% to probability evaluation. Site search accounts for 20.45% of step time inside candidate generation. Selection and motion account for a further 18.88%. The sphere also spends 25.69% in the initial site search. Nested phases overlap. Only the paired, uninstrumented builds provide speed measurements.

## Recheck

```bash
diff -u rust/reports/9adr/376254.agreement.tsv <(cut -f1,3,4 rust/reports/9aem/376472.agreement.tsv)
(cd rust/reports/9aem && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
