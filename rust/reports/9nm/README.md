# Verifying each mode against the corresponding serial column

[348019](348019.log.txt) used `9540c5d1` with driver `f14d18a2`.
The [209 rows](control.tsv) cover the first 128, the 65 path changes
(one already in the prefix) and all 17 rare arrivals from [9nl](../9nl/README.md).
For every seed the ordinary CLI reproduced the 9nj path and the
compatibility CLI reproduced 9nl. The earlier 128 digests repeated.
All 209 compatibility controls matched stock counts, observations,
XYZ and 2,090 generator states. Both serial imports, the native cut
and the return succeeded for each start. This targeted sample does
not give a new rate estimate.

The [3,793 visits](visits.tsv) include the selection draw and the
threshold before applying each proposal. [check.py](check.py) replays
the states and partitions the first differences. In 50 the draws
differed. In 13 draws agreed but thresholds differed. Two had a visit
in only one mode. There were no first differences attributable to
rejection of a selected pose.

At seed 58082 the first draw was 0.81937 at distance 1.55490 nm in
both modes. Both remained at U. The printed positions and generator
state differed after propagation. On step two the default mode selected
0.04322 against 0.08653 and reached P. The compatibility run drew
0.80131 against 0.03329 and remained at U. See [9no](../9no/README.md).
