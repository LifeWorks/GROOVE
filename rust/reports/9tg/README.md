# Original mixed reader on the 9ra solver

PBS 357939 used solver `fb8cc61c` with driver `f5c1987b`. It verifies
that all six [9rm](../9rm/README.md) exclusions are overlapping pairs.
The corrected selection restores the [9rn](../9rn/README.md) control.
All 1,722 calls returned as expected. The table with 1,728 outcomes
matches the archived original byte for byte. The [log](357939.log.txt)
records the digest checked by the job. Retain 357867 as a separate
failure before the first reader call (#427).

```sh
cmp rust/reports/9tg/return.tsv rust/reports/9rn/return.tsv
```
