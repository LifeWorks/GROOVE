# Comparing the first 128 successive conversion histories with C++

[348016](348016.log.txt) terminated before the first return under
[#372](https://github.com/LifeWorks/GROOVE/issues/372). Driver
`2cf8c5bc` formats the seed as text. [348017](review/348017.log.txt)
used unchanged solver `04674a52` and the original 316507 binary.
The [128 rows](review/control.tsv) match the original copy, observation,
trajectory and generator records (1,280 steps). All 128 native splits,
128 Rust serial imports, 128 C++ imports and 128 returns at five match.

The [registered check](protocol.md) against 9nj had **127/128** exact
serial paths. The [joined table](summary.tsv) preserves the exception.
For seed 58082 the default serial solver reaches P at step two.
With `--serial-neighbors` both programs stay at U. The original
comparisons to C++ all used this flag in Rust. Keep
[#373](https://github.com/LifeWorks/GROOVE/issues/373) distinct from
the launch error. No compatibility-mode start in this prefix reached R.
