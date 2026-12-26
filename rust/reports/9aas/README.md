# Selected point associations

The [four short controls](../../pbs/point_limits.py) reuse the supplied
pair contact with a 0.002 nm initial gap, seed 1 and an active capture rate.
[370724](370724.log.txt) records C++ 316507 and Rust `1b0cb8af`. The
[retained inputs and outputs](originals.zip) include the first and final
C++ saves. Each simulator's return code is in [limits.tsv](limits.tsv).
The initial rows and two actual cancellation attempts per rejected first
contact distinguish these decisions.

| Control | C++ | Original Rust |
|---|---|---|
| plain | one association | rejected the template flag |
| partner | two partner cancellations | one association |
| system | two third-body cancellations | one association |
| motion | two displacement cancellations | rejected the scale field |

The serial loop attempts the second endpoint after a canceled first visit.
Both centers remain at the supplied positions and the survival history
persists. See [9aat](../9aat/README.md) for the replay.
