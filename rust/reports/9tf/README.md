# Planar rate changes through distributed continuations

Solver `d961a139` ran PBS 357886, 357889 and 357895. All 1,056 segments
agree, covering 4,620 frames and 2,508 transition reports. Each of the
132 combinations starts at a native or text serial cut and continues
through two changes of rates and two hybrid pauses. Both arrows edited
together reproduce the signed declaration. Editing only the reverse
arrow remains an independent control.

The first 136 rows per assignment match [9te](../9te/README.md)
exactly. The return count starts at the initial B copy. The independent
population check now subtracts only completed returns (#426).
The 201 observed changes across the segments include repeated paths.

```sh
python3 -B rust/reports/9tf/verify.py
```
