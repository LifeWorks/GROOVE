# Reconcile system holds before and after termination

[349689](349689.log.txt) passed the positive and negative fixture
checks for [#407](https://github.com/LifeWorks/GROOVE/issues/407).
The [21 matched reports](summary.tsv) show 21 failed startup attempts
on n097 for each job and a PBS system hold. None produced a job
directory. Only the held jobs were cancelled. Each was resubmitted
with its original command, limit and solver on other hosts. The table
shows the first replacement. Later MPI interruptions (#246) and
their repeats stay in [9qa](../9qa/attempts/issues.tsv).

[9rh](../9rh/README.md) preserves the release build and its
interrupted request. The 9qa replay verifies the actual selection
against both captured reports and the terminal receipt. These jobs
have no solver payload and do not contribute completion credit.

```bash
python3 -B rust/reports/9rj/check.py | diff -u rust/reports/9rj/summary.tsv -
```
