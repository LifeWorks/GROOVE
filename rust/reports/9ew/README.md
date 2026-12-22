# Spherical cluster replay with stored carrier poses

Revision `71a3423d2c5209123b0be45f2ef471a3076fba45` repeats the
[9eq controls](../9eq/README.md). The 51 selected rings and 24 threshold
cases, 3,800 shared sites and ten steps are unchanged. The two columns
of reference jobs use the stock 316507 executable and the job-local
partner reflection from [#185](https://github.com/LifeWorks/GROOVE/issues/185).

| Cases | Stock job | Stock counts, MT, XYZ | Reflection job | Reflected counts, MT, XYZ |
|---|---:|---:|---:|---:|
| 51 rings | [317790](rings.tsv) | 31, 31, 1 | [317801](rings-reflected.tsv) | 31, 31, 31 |
| 24 threshold | [317798](threshold.tsv) | 24, 23, 0 | [317800](threshold-reflected.tsv) | 24, 24, 24 |

317800 passes the strict assertion. The three other drivers exit 1.
The earlier [9er](../9er/README.md) result for the 55 separated
histories is preserved. Comparing with 9eq, the first printed coordinate
difference is delayed in five stock runs and disappears from 19 reflected
runs. Every other result column agrees, including all retries and
fallbacks. The diagnostics use a local C++ build. The reference source
in the repository is unchanged.

317804 measures [all centers and tips](geometry.tsv) from the original
restart files. For the 55 separated controls the maximum absolute
coordinate difference against the reflected partner is below 1.1e-19 nm,
including 53 exact histories. All 56 comparable unmarked imports after
step one agree with the direct Rust run at recorded precision. This
includes the conflict arising *after* step one. Keep the 19 initial
conflicts under [#32](https://github.com/LifeWorks/GROOVE/issues/32),
the subsequent fallback under [#187](https://github.com/LifeWorks/GROOVE/issues/187)
and the threshold case with a step 8 MT difference under #185.

317785 and 317786 pass 680 serial checks and 589 functional tests with
overlapping coverage. The 317787 exchange and 317788 sequence and
fresh tables are byte identical to 317764 and 317765. The [reproduction
commands](../../TESTING.md#repeat-the-spherical-rod-clusters) include
the independent geometry and continuation checks.

317815 independently reconstructed both [9ev](../9ev/README.md)
and this report, checking the archived tables against raw PBS output.
