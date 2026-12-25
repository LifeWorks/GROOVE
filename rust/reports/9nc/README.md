# Different rates on consecutive substrates

[347869 and 347870](receipts.tsv) used solver `9ed49c77` with driver
`6046dfd4`. All 48 native splits agree with the uninterrupted Rust
runs. All 48 original serial imports and 48 self-generated serial
imports fail under [#365](https://github.com/LifeWorks/GROOVE/issues/365).
At rate 10 all 24 original and returned jobs reach Q while the Rust
runs stay in P ([#366](https://github.com/LifeWorks/GROOVE/issues/366)).
At 10000 the original trajectories and 240 RNG states agree.
[check.py](check.py) verifies the [table](summary.tsv) and defines
the original comparison columns for 9nd, 9ne and 9ng.
