# Point conversion imports through step ten

The strict [349360](receipts.tsv) result is **exit 1**.
Solver [9qx](../9qx/README.md) ran the [protocol](protocol.md)
using driver `c7466aa243294e181e3de76bc5bf7bda296d986e` and [9qw](../9qw/README.md).
All 1,600 Rust numbered saves recover the uninterrupted final
snapshot. Of the C++ saves 1,597 import. For every accepted cut
the site fields, coordinates, stored labels and generator at
the cut are identical. Direct continuation, native intermediate
and immediate text intermediate agree throughout the suffix.

[Three input frames](exchange.tsv) from the original box program
have two free particles at 1.9635090941188706 nm with sigma 2 nm
and a positive reverse rate. They are seed 4, reverse step 3,
back step 2 and equal-back step 2. [#402](https://github.com/LifeWorks/GROOVE/issues/402)
records the geometry. The [check](check.py) reads these original
pairs from the archive and compares their adjusted counterparts.
Keep all three strict refusals.

For each accepted input the [summary](summary.tsv) compares each
later frame to its own C++ run. The corrected controls have 3,600
of 3,600 matching site, label and generator rows. 3,055 poses
are exact and the largest component difference is 4.45e-16 nm
or less. The original controls have 3,524 of 3,577 exact state and
label rows, 2,716 matching generators and 2,286 exact poses.
These suffixes reuse frames. Retain the original reverse-index
and spherical controls (#130 and #131). Species values derived
from sites can differ from the stock species file (#126).

```bash
python3 -B rust/reports/9qy/check.py | diff -u rust/reports/9qy/summary.tsv -
```
