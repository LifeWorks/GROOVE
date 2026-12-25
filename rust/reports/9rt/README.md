# Returning the eight free and contact orders to C++

[351378](351378.log.txt) used solver `c0ff7d2fb3a403e6d57d36052f2bcc64b341ac71`
and driver `f426939b7f202404be1b8614727ccb987f5b3f08`. All 1,711
original reader launches finished. The [17 refused transfers](../9rs/refused.tsv)
remain in the [table](return.tsv) with no reader launch.

| Writer and reference | Cuts | Frames | State | Pose | Labels | Associations | GSL |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| C++ vs uninterrupted C++ | 576 | 2880 | 2880 | 2880 | 2880 | 2880 | 2880 |
| Rust vs uninterrupted Rust | 576 | 2880 | 2314 | 1156 | 2275 | 2612 | 1185 |
| C++ through Rust vs C++ self restart | 559 | 2781 | 2781 | 2781 | 2781 | 2781 | 2781 |

The [protocol](protocol.md) compares every subsequent frame, including
the two free labels and the signed contact count when present. Cut
points share suffixes. The immediate translations match the original
reader within 1e-10 nm for positions and exactly for the other fields.
Keep the independent comparisons with #126, #130 and #131.

```bash
python3 -B rust/reports/9rt/check.py | diff -u rust/reports/9rt/summary.tsv -
```
