# Mixed declarations read back by the original program

[350361](350361.log.txt) completed the [protocol](protocol.md) with
solver `a6551356336c44fb49fcc049649e68b1140c5edb` and driver
`558550a9653557720e404c4c1d3f2c532274290e`. The original program
read all 1,722 supplied restarts. The [six refused imports](../9rm/refused.tsv)
have no corresponding translation. The [table](return.tsv) retains
these rows explicitly.

| Writer and reference | Restarts | Frames | State | Pose | Labels | Associations | GSL |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| C++ vs uninterrupted C++ | 576 | 2880 | 2880 | 2880 | 2880 | 2880 | 2880 |
| Rust vs uninterrupted Rust | 576 | 2880 | 2654 | 1840 | 2654 | 2667 | 1857 |
| C++ through Rust vs C++ self restart | 570 | 2840 | 2840 | 2840 | 2840 | 2840 | 2840 |

Eight independent Rust exports carry `PB1`. The original program
finishes each run. For translations without an intervening step,
all frames match the original self restart within 1e-10 nm for
positions and exactly for all other columns. This isolates the
transfer from the two programs' subsequent decisions. For independent
runs retain the measured disagreements and the separate investigations
[#126](https://github.com/LifeWorks/GROOVE/issues/126),
[#130](https://github.com/LifeWorks/GROOVE/issues/130) and
[#131](https://github.com/LifeWorks/GROOVE/issues/131). The frame
denominators include overlapping tails.

```bash
python3 -B rust/reports/9rn/check.py | diff -u rust/reports/9rn/summary.tsv -
```
