# Activity on a newly added route with both sides populated

[348129](348129.log.txt) used `06c6a677` with driver `9e6f380a`
and the [mixed start](protocol.md). Each population now has 160
particles after both additions. All 72 segments passed. Of 216 frames
including shared endpoints, the comparable path pairs give 162
matching [digests](passage_batches.tsv). Four of the eight initial
bonds crossed ranks. All eight dissociated.

[check.py](check.py) reconstructs [33 events](summary.tsv) from
[all copies](transfers.tsv) on the selected four-rank paths. The
original routes contribute 2 A to B, 4 B to A, 8 C to D and 7 D to C.
Two E particles enter and ten F particles exit using the third route.
All twelve events occur before the edit at three. No changes on
that route follow the pause, including the three-rank tail after six.
The paired geometries and insertion orders test the event and state
records, with no statistical inference from these counts.
