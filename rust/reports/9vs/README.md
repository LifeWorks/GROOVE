# Replaying the sixteen first differing steps

On solver `2cd6812b` and driver `2061b2aa`, the two
[launches](queue.tsv) follow [the diagnostic protocol](protocol.md).
See [receipts](receipts.tsv), [364009 bulk](bulk.tsv) and
[364014 plane](plane.tsv). Each five-digit code compares site and
bond state, coordinates within 1e-10 nm, labels, association totals
and MT state, in that order. All sixteen original C++ replays
match the stock path. Importing those same checkpoints into Rust
gives the independent Rust result each time.

For the twelve paused cases (#448), removing only A's last
encounter with B from a copy of the incoming stock file changes
the next C++ step to the Rust result. The previous survival was
nonzero. The site had changed to P and could recover to U immediately
before the next scan. The [correction](../9vt/README.md) retains
this encounter for that opportunity.

In the four planar reactivations (#449), shifting C's reverse
index from zero to one does not change either reader's result.
Continue with [9vw](../9vw/README.md). The two archives
[bulk.zip](bulk.zip) and [plane.zip](plane.zip) preserve every
incoming checkpoint and both outgoing frames with their random
streams, plus the diagnostic variant. Run
`python3 -B rust/reports/9vs/check.py` to reconcile the tables.
