# Marked point origins with five writers

[364524](364524.log.txt) and [364526](364526.log.txt) ran the
[protocol](protocol.md) on `b108030a` with driver `c5ed49eb`.
Each [bulk](bulk.tsv) and [planar](plane.tsv) table contains 16
initial conditions with 23 segments each. For every start,
native one-rank, inferred four-rank hierarchical and explicit
two-rank hybrid imports agreed at all seven cuts. Both legacy
controls agreed with their native references. Each input also
declined two incorrect stage numbers, 64 collective refusals
across the two runs. They are separate from the 736 successful
segments and 3,008 observation frames.

Recheck all positive tables from the repository root.

```sh
python3 -B rust/reports/9vz/check.py
```

The [check](check.py) compares all three merged digests, extrema
and the final serial digest against [9vv](../9vv/README.md).
The seed changes when distributed streams start. The comparison
uses the native origin at each cut, with no assumption of equivalence
between the serial and owner random streams. See
[queue](queue.tsv) and [receipts](receipts.tsv).
