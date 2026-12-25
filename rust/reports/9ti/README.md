# Appending a point with a free return

Solver `3a6de70a` accepts free changes on new fixed point types and
applies each declaration's initial observation exactly once. PBS
358144 passed all 69 spatial tests. Serial 358146 and release 358147
reached the new test and failed at the mixed geometry with a second
planar participant. The contact rule was subject to the one-class
dimer limit even though the product remains free (#430). Retain
both exits of 101. See the [repeat](../9tk/README.md).
