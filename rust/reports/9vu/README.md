# Cross-language returns with recovery history

[Jobs](queue.tsv) 364118 and 364126 repeat the
[seven cuts](../9vr/protocol.md) on `5137d8e6` with the same
driver `7d9bda97`. All 1,536 Rust continuations agree across
the two formats. The original C++ reader matches [768/768 bulk](bulk.tsv)
and [764/768 plane](plane.tsv) frames, recovering all 44
paused differences from #448. Four differences remain under
#449, all at step ten for seed 1, both orders of the free recovery
and the two cuts following reactivation. Keep the plane
[exit 1](receipts.tsv). Reconcile with [9vv/check.py](../9vv/check.py).
