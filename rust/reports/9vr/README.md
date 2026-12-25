# Original C++ continuations from seven contact prefixes

Solver `2cd6812b` and driver `7d9bda97` follow the [protocol](protocol.md)
with stock job 317103. Each geometry includes 112 cuts and 768 later
frames. Both [receipts](receipts.tsv) are exit 1. See [variables](queue.tsv).

| PBS | Native and text | Stock comparison | Different frames |
|---|---:|---:|---|
| [363867 bulk](bulk.tsv) | 768/768 | 744/768 | 24 after suspension (#448) |
| [363869 plane](plane.tsv) | 768/768 | 744/768 | 20 after suspension (#448) and four after reactivation (#449) |

All Rust text imports agree with the native end snapshot and every
state, label, association count, MT state and position. Preserve
the [first-difference controls](../9vs/README.md) separately from
the [new solver returns](../9vu/README.md).
