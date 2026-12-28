# Clippy rejected an unused declaration before timing

PBS [376994](376994.log.txt) ran [4953e15d](https://github.com/LifeWorks/GROOVE/commit/4953e15dbe3ab25fa9c3a933cd4842818bb7e6c6) on maggard. All 271 targeted tests passed and 12 extended cases were skipped. The Clippy step exited 101 because the private `Bits` alias in `rust/src/spatial/compact.rs` was unused. No timing data was produced. Keep the nonzero job in the record and exclude it from speed comparisons.

[Issue #638](https://github.com/LifeWorks/GROOVE/issues/638) tracks this development build failure. The [fix](https://github.com/LifeWorks/GROOVE/commit/3286d023395871906fb75b484ba9828978b01ac4) deleted the unused line. [376996](../9afo/queue.tsv) uses the same tests, warning policy and baseline revision.

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
