# One original label for up, down, contact and bonds

[351811](351811.log.txt) ran the [protocol](protocol.md) on
`15cb293e0fdd92756b331b4b4fb11379d683f529`. All [640 original
saves](archive.tsv) have the same streams as their counterparts in
[9rq](../9rq/README.md). The [observed sums](summary.tsv) agree
with the four components after adjusting the initial value. A free
P to U change listed first contributes the original B copy. For
the 320 rows where a free P to U change follows a different first
declaration the independent counter starts one higher. The totals
sum individual snapshots across seeds and time.

```bash
python3 -B rust/reports/9rw/check.py | diff -u rust/reports/9rw/summary.tsv -
```

[The exchange driver](../../pbs/point_mixed_exchange.pbs) repeats
the checks on both original archives with `--archive`.
