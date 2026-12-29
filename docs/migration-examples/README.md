# Compare a known result

[Tool instructions](../migration-tool.md) · [Observed comparison](../../rust/reports/studio06/migration/comparison.json)

The [script](read_counts.py) and [notebook](counts.ipynb) do the same
calculation. They read a completed run named `one` under the working
directory. The input files in [the sample](../../rust/tests/fixtures/io05/one/DATA/)
are gzip compressed. Expand the three files into `one/DATA` in a fresh
working directory before trying the examples. Keep the original names
without `.gz`. The original example uses the pinned upstream environment.
The converted script needs analysis and the notebook needs the notebook
profile. [PBS 378568](../../rust/reports/studio06/migration/) used a clean
installation with no provider for both converted examples.

Check all three arrays. Times in seconds are `0, 3e-7, 6e-7, 9e-7, 1.2e-6`.
Counts of the specified composition are `3, 1, 3, 1, 3`. The copy column
`A(c)` reads `3, 2, 3, 2, 3`. Converting these examples changes only
the import source in the code. The sample requirements file is a separate
manifest. Keep original results available for comparison.
