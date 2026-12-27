# Extended tests for GROOVE v0.2.0

PBS [376427](376427.log.txt) on capybara passed **63 of 63** tests excluded by the ordinary run. The [inventory](376427.results.tsv) matches the target and name of every ignored test in [376268](../9adx/tests.log.txt). The published solver at `6139f182` is unchanged from `eccdb633`. This run uses release optimization. Keep the original 1,046 default passes and these results as separate observations.

The library accounts for 14 tests. The coupled module contributes 41. The remaining eight cover assembly, binding, bonded JSON, population, serial ensembles and turnover. The driver compares [376111 archive data](../9acr/README.md) and [376230 numerical inputs](../9adm/README.md) with their pinned manifests. It stages the six embedded lipid files from the upstream 1.4 commit and regenerates the independent release calculation. It does not modify the original job directories.

## Recheck

```bash
python3 -B rust/tools/extended_checks.py rust/reports/9aea/376427.log.txt | diff -u rust/reports/9aea/376427.results.tsv -
(cd rust/reports/9aea && sha256sum --check --strict logs.sha256)
```

For a new PBS run, fetch the [upstream objects](../../UPSTREAM.md) and use [current availability](../../TESTING.md#queue-selection). Ensure `target/pbs-logs/` exists. Use the variables in [queue.tsv](queue.tsv), replacing `ARCHIVES` if the original inputs have been rebuilt and verified. The [PBS script](../../pbs/extended_checks.pbs) exports the solver at `REVISION` and the test driver at `DRIVER`. The [checker](../../tools/extended_checks.py) rejects missing, duplicate, unexpected, failed and still ignored cases.

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
