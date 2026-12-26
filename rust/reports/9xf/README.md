# Free-rate selection and serial representation

[9409decc](queue.tsv) groups each eligible free reaction in declaration
order. [Selection](../../src/simulation.rs) chooses the last matching
rate for a free site, including a matched zero. A site with no matching
row consumes no draw. [The grouped rows](../../src/reaction.rs) retain
the first reaction's observable, ID and target. Labels with different
meanings and alternative targets are outside this grouping.

[367011](367011.log.txt) passed five site tests. The new test checks
the generator against the corresponding single selected rate. The
previously rejected [9xe cases](../9xe/README.md) now pass [367017](grouped.tsv)
with the same driver. All 44 count and XYZ frames, 40 post-step MT
states, four native splits, four stock imports, four stock returns
and four standalone reopens agree. Every standalone comparison
checks the remaining counts, final XYZ and paired generators.

The [exchange files](exchange.zip) include both writers at step one,
the new generator, the count trajectory and both return paths. Rust
writes 4 and 9 for the two species totals. The [reader](../../src/legacy.rs)
checks the two historical quantities together and accepts their
precise #464 shortfall for grouped rates. Templates, actual state
and product IDs, guard states, row counts and individual rates remain
checked. The test rejects a one-sided total change or an altered guard.
The [binary rule comparison](../../src/legacy_assembly.rs) also requires the
whole table to match.

[367024](367024.log.txt) retains the 29/30 outcome and exit 101 from
the old cross-batch assumption. See [9xg](../9xg/README.md) for the
independent correction in #465. The [module transcript](module.txt.gz)
preserves its original trailing blank line from 367011.
