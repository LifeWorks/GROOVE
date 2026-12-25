# Original substrate-order comparison

[347817 and 347819](receipts.tsv) ran `e8587376` with driver `d0acc4b9`.
All 72 starts reached their terminal products. All 288 native and 288
exported serial cuts agreed within Rust. The [summary](summary.tsv)
records 36 failed stock imports under slow edits
([#362](https://github.com/LifeWorks/GROOVE/issues/362)) and 36
failed step-one returns in three-state sequences
([#363](https://github.com/LifeWorks/GROOVE/issues/363)).
All 72 step-four returns passed. [check.py](check.py) preserves
these verdicts. Use [9na](../9na/README.md) for the revised physics.
