# Interior and exterior resident slot coverage

PBS 361148 passed all [195 segments](segments.tsv) with solver
`c558c653` and driver `ef6e9387`. See the [protocol](protocol.md),
[launch](queue.tsv) and [receipt](receipts.tsv). The [302 events](transfers.tsv)
include repeated segments. The fifteen distinct histories had 117
transfers over the old routes. Original slot 0 had four transfers
through step three and two after reopening. Original slot 3 had six
and nine, including new and preexisting partners. Both directions
of the original placement now have witnesses in the two active
intervals. See [9ul](../9ul/README.md) for the original seed.

```sh
python3 -B rust/reports/9um/check.py | diff -u rust/reports/9um/summary.tsv -
```
