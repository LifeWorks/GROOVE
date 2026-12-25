# Eight orders of free, contact and binding declarations

[350883](350883.log.txt) used the original box and sphere programs
from 317103, with [the capture driver](../../pbs/point_mixed_reference.py)
at `5c8c96e8efefa77ed788020a17326300cf7472c4`. [640 cuts](archive.tsv)
in the [archive](mixed.tar.gz) include 183 with a live bond. There
are 64 independent inputs and seeds. Each contributes ten consecutive
observations to the [sums](summary.tsv). The `down` counter includes
the initial copy in U, while `up` starts at zero.

For `box-before-1`, `B(P) -> B(U)` precedes a reversible contact.
The forward and reverse contact indices are 1 and 0 respectively.
The state U list reads `1 1 0`. The state P list reads
`2 0 -1 0 1` with the free change first, then the reverse contact
and its conjugate. See [#409](https://github.com/LifeWorks/GROOVE/issues/409).

```bash
python3 -B rust/reports/9rq/check.py | diff -u rust/reports/9rq/summary.tsv -
```

The [PBS exchange](../../pbs/point_mixed_exchange.pbs) adds `--archive`
to verify every member before comparing continuations.
