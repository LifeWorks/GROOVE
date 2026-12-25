# The first mixed free and contact imports

[351150](351150.log.txt) ran the [protocol](protocol.md) using solver
`7c2884cf628adadfb393012c39967bdcfb7d1c1a` and driver
`d1b768cac63d301dc73d056e01e6133fb2c50ba4`. All [640](summary.tsv)
Rust text restarts match native continuation to step ten. Each
original file now passes the site lists in [#409](https://github.com/LifeWorks/GROOVE/issues/409),
but all 640 fail the mixed reaction table. The input geometry of a
free change uses fixed decimals in C++ and integer tokens in Rust.
The shared comparison treated those tokens as exact identifiers.
See [#410](https://github.com/LifeWorks/GROOVE/issues/410) and
[the replay](../9rs/README.md).

[351152](351152.log.txt) with the earlier archive reproduced
[9rm](../9rm/exchange.tsv) byte for byte. The [prior run](prior.tsv)
still has the original six overlaps. Both strict jobs exited 1.
[351101](351101.log.txt) passed 67 spatial tests,
[351107](351107.log.txt) 922 serial and [351113](351113.log.txt)
802 release tests. The selections overlap.

```bash
python3 -B rust/reports/9rr/check.py | diff -u rust/reports/9rr/summary.tsv -
cmp rust/reports/9rr/prior.tsv rust/reports/9rm/exchange.tsv
```
