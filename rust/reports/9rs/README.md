# Free reaction geometry in mixed point records

[351231](351231.log.txt) used `c0ff7d2fb3a403e6d57d36052f2bcc64b341ac71`
with the [9rr protocol](../9rr/protocol.md). The free record now
marks physical quantities with decimal points. Forward, reverse
and species IDs still require the correct integer fields. The
[tests](../../tests/gui_pairs.rs) include a wrong reverse pair,
an ID written as a decimal and an altered geometry.

All 640 independent saves agree with native restart. All 640 original
reaction tables now pass. The [623 imported saves](exchange.tsv)
agree at the cut and reach identical final states through direct,
native and text restarts. [Seventeen original cuts](refused.tsv)
put A and product-state B inside 2 nm, with 7 in the box and 10
in the sphere. Retain the strict exit 1 and
[#402](https://github.com/LifeWorks/GROOVE/issues/402).

[351237](351237.log.txt) passed 922 serial tests and
[351244](351244.log.txt) 802 release tests with overlap. The
[summary](summary.tsv) records subsequent frame agreement with
the C++ trajectory. The [stock return](../9rt/README.md) tests
the other direction.

```bash
python3 -B rust/reports/9rr/check.py 9rs | diff -u rust/reports/9rs/summary.tsv -
python3 -B rust/reports/9rs/distances.py | diff -u rust/reports/9rs/refused.tsv -
```
