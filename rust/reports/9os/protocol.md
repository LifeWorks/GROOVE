# Free rigid proposals across Rust and C++ slab owners

Use the two original 316182 neighbor messages as in 9oj and 9ok.
Test 62 groups including a dimer and a separate dimer-only case.
Keep the two, three and four slab layouts, seven paths, rank-local
streams and 0.125 microsecond step. Give group 0 rotational coefficients
0.5, 0.125 and 0.25 per microsecond. The other groups cycle between
no rotation, z rotation and three-axis rotation. Draw positive axes
in x,y,z order for translation and then for rotation.

Use 8159fc9 Complex::propagate on a trial group with a non-spherical
boundary. Project its new member positions, site positions and mass
center onto the original records. Supply group coefficients again at
the next step. Keep the owner responsible for migration and ghosts.
The peer receives a leading 1 before the ordinary dt and GSL payload.
The earlier translation controls keep their unprefixed request.

Require exact records and stream agreement for all 1,890 comparisons
per population. Additionally compare the ID-ordered axis of the dimer
at every step with the all-Rust run. Require a changed direction on
each time advance and absolute length drift below 1e-9 nm. Count
arrivals once per layout and keep all three original routing controls.
This is an unconstrained free-motion test without reaction selection.
