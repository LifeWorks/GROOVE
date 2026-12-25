# The second visit starts at the opposite endpoint

[342814](342814.log.txt) on `7b05a1d6` with driver `3bb04e99`
reproduced all 12 original trajectories from 342710 for each program.
[The trace](trace.tsv) shows the same temporary centers to within
0.000000001 nm on the first proposal for seed 17 and 3 nm clearance.
Both programs reject it. Center 4 would be 5.615202 nm from 5, below
the 7 nm minimum. Seed 832 at 1 nm shows the same rejection at
4.555071 nm.

Both contacts are cd2–cd2. C++ tries 4→3 on the second visit, and
the new reflection moves both partners further inward. Rust tries
3→4 twice and then binds particle 5. See
[perform_bimolecular_reactions.cpp](../../../src/reactions/perform_bimolecular_reactions.cpp)
and [the retry protocol](../9kn/protocol.md).
