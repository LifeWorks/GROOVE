# A third channel changes the secondary catalyst's pose

[349083](receipts.tsv) compared 36 placement and rate cases at both
steps using solver `1a701dc0`, driver `d9bfc062` and stock 316507.
All [72 rows](routes.tsv) match in complete XYZ frame, generator
state, species and observed counts. The generator comparison uses
the same first 4,996 bytes as the original time series. The two
catalyst orders and both label settings agree on the outcome.

| Input with first catalyst syn | Step-one distance in nm | Step-two state |
|---|---:|---|
| [Two channels](two/trajectory.xyz.txt) | 1.0054831270041265 | Q |
| [Three channels, shortcut rate zero](three/trajectory.xyz.txt) | 1.6386484618568937 | P |

Both runs use the [same centers](two/coords.txt). The second
catalyst has a new eligible encounter even when its conversion
rate is zero. Its first motion and generator state differ. Repeating
with rates 1 and 10,000,000 and reversing the rule order reproduces
the three-channel frames at this seed. The near-contact expectation
in [9qc](../9qc/README.md) was specific to the original graph.
[9qe](../9qe/protocol.md) calibrates with the full graph in place.

```bash
python3 -B rust/reports/9qd/check.py | diff -u rust/reports/9qd/summary.tsv -
cmp rust/reports/9qd/two/coords.txt rust/reports/9qd/three/coords.txt
```
