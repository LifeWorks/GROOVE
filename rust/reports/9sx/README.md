# Distributed planar conversion controls

PBS 356879, 356889 and 356894 exercised the two planar roles separately
and together on `d7c8d724`. All 424 segments across 60 decks agreed
under the [protocol](protocol.md), including 3280 frames and 1212
reports. These cover fresh starts, load balancing, native and text
continuations, hybrid rank changes, and all 32 completed mixed stock
step-one transfers. No later stock cuts or failed stock histories
contribute to the 32 transfers.

```sh
python3 -B rust/reports/9sx/check.py
```
