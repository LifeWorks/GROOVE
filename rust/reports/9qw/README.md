# Matched cuts for soluble point conversions

[349291](receipts.tsv) checked five executable digests and repeated
[9db](../9db/results.tsv) at `55d99d38bca2ff91d0670baf37b2d1157aa9b173`.
All 160 writers matched their own earlier trajectory, observable,
species and final coordinate files from 317163 byte for byte.
The [archive](serial.tar.gz) contains the inputs, these four
outputs and paired text and GSL files at steps 1–10. See the
[index](archive.tsv) and [producer counts](summary.tsv).

The original box writer and the soluble sphere control expose
the original labels. The other programs use separate declarations
or corrected counts and sphere geometry as in [9db](../9db/README.md).
The 320 cuts with one reverse record and the 240 cuts with two
forward records have distinct interpretations. Keep #126, #130
and #131 separate when assessing each direction of exchange.
This stage certifies the sources. Solver continuation needs its
own comparison against the matching cut and generator.

```bash
python3 -B rust/reports/9qw/check.py | diff -u rust/reports/9qw/summary.tsv -
```
