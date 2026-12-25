# Initial mixed import results

[349577](349577.log.txt) ran [the protocol](protocol.md) on
`4be62d05d1962eb5b1d4d4ba314781b28ed8af45` with driver
`596daea8fc288d443fb662701f75940d5b2cc87f`. Exit 1 is retained.
The first 163 [rows](exchange.tsv) have live bonds in the C++ reference.
The Rust writer can have a different state at the same cut.

628 of 640 original imports preserve the specified fields immediately
and agree after both kinds of restart. Six cases have product-side
overlap under #402. Six retain a binding entry after another contact
changed the substrate (#406). Of 640 independent Rust text saves,
632 reproduce the native final state. [9rk](../9rk/README.md) separates
the seven bond-order differences (#405) from one coordinate (#408).
The [summary](summary.tsv) also gives subsequent frame comparisons
to the original program. These counts cover overlapping suffixes.

```bash
python3 -B rust/reports/9ri/check.py | diff -u rust/reports/9ri/summary.tsv -
```
