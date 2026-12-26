# Recover complete fallback declarations

At `1b2b4a65`, [366129](366129.log.txt) read 122 of 127 cuts.
The remaining cases are four compartment files without TX1 and the
previously parked surface. All sixteen missing unconditional declarations
now include the actual geometry. See [table](archives.tsv), [raw table](archives.tsv.gz),
[options](queue.tsv) and [receipts](receipts.tsv). A dash denotes an
empty diagnostic in the display table.

[366128](366128.log.txt) failed at the existing step-four parked surface.
The file has four prior associations and four extant anchors. The current
on-rate is zero. The original rate history is absent and cannot be used to
derive the earlier height. The new inputless path needs the recorded
height and the geometry check for the specific contact. This failure is
part of [#457](https://github.com/LifeWorks/GROOVE/issues/457).
