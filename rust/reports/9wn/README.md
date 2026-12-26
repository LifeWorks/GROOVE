# Existing serial cuts at the first standalone reader

[366122](366122.log.txt) at `6de3b9c4` found 127 serial cuts by header
in the committed fixtures. It read each saved step and requested a native
save at that same step with an explicit seed. No steps were advanced.
The [inventory](archives.tsv) records 79 successful reads, 41 incomplete
conditional declarations, five compartment rejections, one retired slot
case and one paused assembly. The inventory command records all outcomes.
A zero job exit means the inventory finished. It does not certify every cut.

See [original table](archives.tsv.gz), [options](queue.tsv) and [receipt](receipts.tsv).
The display table uses a dash for an empty diagnostic. Continue at [9wp](../9wp/README.md).
