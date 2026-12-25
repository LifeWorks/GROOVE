# Five paired launches after Open MPI interruptions

All five [local session probes](receipts.tsv) and all five ordinary
[9qa retries](../9qa/receipts.tsv) completed. Their [ten paired
tables](summary.tsv) comprise 4,512 rows and are identical to each
other and to the original controls. The ordinary jobs ran on craven.
The probes ran on capybara and maggard. Queue placement and system
load also differed. Leave the launch configuration unchanged and
retain all interrupted attempts under #246.

The first comparison used 352492. After the tenth round is archived
omit the argument to use its full Git table manifest.

```bash
python3 -B rust/reports/9rz/check.py target/pbs/352492.bcm11/tables.tsv | diff -u rust/reports/9rz/summary.tsv -
```
