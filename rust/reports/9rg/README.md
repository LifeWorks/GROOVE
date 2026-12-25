# Mixed point declarations in the original text format

[349538](349538.log.txt) used the [capture driver](../../pbs/point_mixed_reference.py)
at `293a6dcec2d0a2d2f1a6d4645025d36989ec8f47`. Two verified binaries from
317103 produced [640 paired cuts](archive.tsv) and their [inputs](mixed.tar.gz).
The [eight forms](summary.tsv) cover 64 runs. 163 saves contain one
or two bonds. The table counts occurrences across time.

The original forward ID counts declarations. A reverse ID counts
preceding reversible declarations, including a declared zero-rate
conversion. A bond pool ID instead counts only preceding binding
products after the free-state species. For example, after a reversible
conversion the first bond has relative reverse ID 1 and relative
product 0. Its site record and both reverse references must agree.

```bash
python3 -B rust/reports/9rg/check.py | diff -u rust/reports/9rg/summary.tsv -
```

Use `--archive` on PBS to also verify every saved text and stream.
This step records reference behavior only.
