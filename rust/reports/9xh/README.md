# First resident-only rigid switch test

PBS [367117](receipts.tsv) tested [8183a133](queue.tsv). The new
declaration reached the resident rigid compiler without a new
template or binding radius (#466). The [module](367117.log.txt)
then failed 2 of 31 tests. The same-template path returned before
initializing a new state counter. The immediate native reload of
the first labeled switch rejected its own header (#467). Another
assertion still classified a new reverse switch as an invalid edit
(#468). See [9xi](../9xi/README.md) for both corrections.
